//! Layer relationships and sparse bounds shared by the resident 8- and 16-bit plans.
use crate::{
    engine::{reframe_scope::union, Document, Mask},
    psd::{blend_channels, blend_ranges, clipping, fill_opacity},
};
use std::collections::HashMap;

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Raster,
    Fill,
    Group(usize),
    Adjustment,
}

pub(crate) struct Layout<'a> {
    parents: HashMap<&'a str, usize>,
    pub(crate) groups: Vec<Vec<usize>>,
    pub(crate) group_owner: Vec<Option<usize>>,
    pub(crate) parent_group: Vec<usize>,
    pub(crate) kinds: Vec<Kind>,
    pub(crate) clips: Vec<Vec<usize>>,
    pub(crate) clip_base: Vec<Option<usize>>,
    pub(crate) normal: Vec<bool>,
    bounds: Vec<Option<[i32; 4]>>,
}

impl<'a> Layout<'a> {
    pub(crate) fn group(&self, parent: Option<&str>) -> usize {
        parent.map_or(0, |id| self.parents.get(id).copied().unwrap_or(usize::MAX))
    }

    // Prepared images occupy their entire frame. Its origin is also the
    // sampling offset, so pixels never need to inspect the effect stack.
    #[inline]
    pub(crate) fn bounds_at(&self, index: usize, x: i32, y: i32) -> Option<[i32; 4]> {
        self.bounds[index].filter(|b| x >= b[0] && y >= b[1] && x < b[2] && y < b[3])
    }

    pub(crate) fn new(doc: &'a Document, image_size: impl Fn(usize) -> Option<[u32; 2]>) -> Self {
        let count = doc.layers.len();
        let mut parents = HashMap::new();
        let mut group_owner = vec![None];
        let mut has_clips = false;
        for (i, layer) in doc.layers.iter().enumerate() {
            if layer.kind == "group" {
                parents.insert(layer.id.as_str(), group_owner.len());
                group_owner.push(Some(i));
            }
            has_clips |= layer.clip_to.is_some();
        }
        let mut groups = vec![vec![]; group_owner.len()];
        let mut kinds = Vec::with_capacity(count);
        let mut parent_group = Vec::with_capacity(count);
        let mut normal = Vec::with_capacity(count);
        let mut clips = vec![vec![]; count];
        let mut clip_base = vec![None; count];
        let mut ids = HashMap::with_capacity(if has_clips { count } else { 0 });
        for (i, layer) in doc.layers.iter().enumerate() {
            if has_clips {
                ids.insert(layer.id.as_str(), i);
            }
            kinds.push(match layer.kind.as_str() {
                "group" => Kind::Group(parents[layer.id.as_str()]),
                "fill" => Kind::Fill,
                "adjustment" => Kind::Adjustment,
                _ => Kind::Raster,
            });
            normal.push(super::folder_merge_blend(&layer.blend) == "normal");
            let group = layer
                .parent
                .as_deref()
                .map_or(0, |id| parents.get(id).copied().unwrap_or(usize::MAX));
            parent_group.push(group);
            if layer.visible && layer.clip_to.is_none() && group < groups.len() {
                groups[group].push(i);
            }
        }
        for children in &mut groups {
            children.reverse();
        }
        // Stacks paint bottom to top. Keep hidden bases for isolated adjustment inputs.
        if has_clips {
            for (i, layer) in doc.layers.iter().enumerate().rev() {
                if let Some(&base) = layer.clip_to.as_deref().and_then(|id| ids.get(id)) {
                    clip_base[i] = Some(base);
                    if layer.visible && i < base && layer.parent == doc.layers[base].parent {
                        clips[base].push(i);
                    }
                }
            }
        }
        fn envelope(
            index: usize,
            doc: &Document,
            image_size: &impl Fn(usize) -> Option<[u32; 2]>,
            kinds: &[Kind],
            groups: &[Vec<usize>],
            memo: &mut [Option<Option<[i32; 4]>>],
            depth: usize,
        ) -> Option<[i32; 4]> {
            if let Some(bounds) = memo[index] {
                return bounds;
            }
            if depth > 16 {
                return Some([-100000, -100000, 100000, 100000]);
            }
            let layer = &doc.layers[index];
            let bounds = if let Some([width, height]) = image_size(index) {
                let [x, y] = if crate::effects::canvas_frame(layer) {
                    [0, 0]
                } else {
                    [layer.x, layer.y]
                };
                Some([x, y, x + width as i32, y + height as i32])
            } else {
                match kinds[index] {
                    Kind::Fill => Some([
                        layer.x,
                        layer.y,
                        layer.x + layer.pixels.width as i32,
                        layer.y + layer.pixels.height as i32,
                    ]),
                    Kind::Adjustment => None,
                    Kind::Group(group) => {
                        groups[group]
                            .iter()
                            .filter_map(|&child| {
                                envelope(child, doc, image_size, kinds, groups, memo, depth + 1)
                            })
                            .reduce(union)
                    }
                    Kind::Raster => layer.pixels.tile_bounds().map(|b| {
                        [
                            layer.x + b[0],
                            layer.y + b[1],
                            layer.x + b[2],
                            layer.y + b[3],
                        ]
                    }),
                }
            };
            memo[index] = Some(bounds);
            bounds
        }
        let mut memo = vec![None; doc.layers.len()];
        let bounds = (0..doc.layers.len())
            .map(|index| envelope(index, doc, &image_size, &kinds, &groups, &mut memo, 0))
            .collect();
        Self {
            parents,
            groups,
            group_owner,
            parent_group,
            kinds,
            clips,
            clip_base,
            normal,
            bounds,
        }
    }
}

pub(crate) fn mask_layout(mask: &Mask) -> impl serde::Serialize + '_ {
    let steps = mask.steps.iter().map(|s| {
        (&s.id, &s.kind, s.enabled, s.weight, s.value, &s.settings, s.pixels.width, s.pixels.height)
    }).collect::<Vec<_>>();
    (mask.enabled, steps)
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum RenderKey {
    Composite,
    Filtered,
    Regional,
}

impl RenderKey {
    // Regional updates track changed rasters separately. Filter caches also
    // compare the actual tile owners, including for uncommitted drafts.
    pub(crate) fn encode(self, doc: &Document) -> Result<Vec<u8>, String> {
        let layers = doc.layers.iter().map(|layer| {
            let metadata = &layer.psd_metadata;
            let blending = (
                layer.visible, layer.opacity, &layer.blend, layer.color,
                fill_opacity::value(metadata), clipping::grouped(metadata),
                blend_ranges::bytes(metadata), blend_channels::excluded(metadata),
            );
            let keys = (self != Self::Regional).then_some((
                &layer.effect_key, layer.mask.as_ref().map(|mask| &mask.cache_key),
            ));
            (
                &layer.id, &layer.kind, &layer.parent, &layer.clip_to,
                layer.x, layer.y, layer.pixels.width, layer.pixels.height,
                blending, &layer.effects, layer.mask.as_ref().map(mask_layout), keys,
            )
        }).collect::<Vec<_>>();
        serde_json::to_vec(&(
            &doc.id, doc.width, doc.height, doc.bit_depth, doc.psd_rgb8_multiply,
            (self != Self::Composite).then_some(&doc.filters), layers,
        )).map_err(|error| error.to_string())
    }
}
