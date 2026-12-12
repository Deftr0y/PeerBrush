//! Compiled native-16 topology; source samples never pass through an 8-bit projection.
use super::{Gray16 as GrayMask, Image16 as Image};
use crate::{
    compositor::layout::{Kind, Layout},
    compositor::{clip_fill_factor, folder_merge_blend, passes_backdrop, restore_clip_coverage},
    engine::Document,
    psd::blend_channels,
    raster::{blend16 as blend, fill_blend::SpecialFill, Pixel16 as Pixel},
};
use std::sync::Arc;
type Masks = [Option<Arc<GrayMask>>];
type Colors = [Option<Arc<Image>>];
fn mix(a: Pixel, b: Pixel, t: f64) -> Pixel {
    let aa = a[3] as f64 / 65535.;
    let ba = b[3] as f64 / 65535.;
    let alpha = aa * (1. - t) + ba * t;
    if alpha <= 0. {
        return [0; 4];
    }
    if a[3] == b[3] {
        return color_adjust(a, b, t, "normal");
    }
    let mut out = [0, 0, 0, (alpha * 65535.).round() as u16];
    for c in 0..3 {
        out[c] = ((a[c] as f64 * aa * (1. - t) + b[c] as f64 * ba * t) / alpha)
            .round()
            .clamp(0., 65535.) as u16;
    }
    out
}
fn color_adjust(a: Pixel, b: Pixel, t: f64, mode: &str) -> Pixel {
    if mode == "normal" {
        let mut out = a;
        for c in 0..3 {
            out[c] = (a[c] as f64 * (1.0 - t) + b[c] as f64 * t)
                .round()
                .clamp(0.0, 65535.0) as u16;
        }
        return out;
    }
    let mut dst = a;
    let mut src = b;
    dst[3] = 65535;
    src[3] = 65535;
    let out = blend(dst, src, t, mode);
    [out[0], out[1], out[2], a[3]]
}
fn backdrop_adjust(a: Pixel, b: Pixel, t: f64, mode: &str) -> Pixel {
    if mode == "normal" {
        mix(a, b, t)
    } else {
        color_adjust(a, b, t, mode)
    }
}
/// Immutable composition topology, compiled once instead of filtering every layer per pixel.
pub struct Plan16<'a> {
    doc: &'a Document,
    masks: Vec<Option<Arc<GrayMask>>>,
    colors: Vec<Option<Arc<Image>>>,
    layout: Layout<'a>,
    opacity: Vec<(f64, Option<SpecialFill>, Option<crate::psd::blend_ranges::Ranges>, u8)>,
}
impl<'a> Plan16<'a> {
    pub fn new(doc: &'a Document) -> Result<Self, String> {
        Self::new_checked(doc, &|| Ok(()))
    }
    pub(crate) fn new_checked(doc: &'a Document, check: &crate::render::Check<'_>) -> Result<Self, String> {
        let masks = super::prepare_masks_checked(doc, check)?;
        let colors = super::prepare_with_masks_checked(doc, &masks, check)?;
        Ok(Self::from_images(doc, masks, colors))
    }
    pub fn pixel(&self, x: i32, y: i32) -> Pixel {
        self.sample(0, x, y)
    }
    pub fn mask(&self, index: usize, x: i32, y: i32, raw: bool) -> f64 {
        let layer = &self.doc.layers[index];
        super::mask::value(
            layer,
            x - layer.x,
            y - layer.y,
            self.masks[index].as_deref(),
            raw,
        )
    }
    pub fn adjustment_input(&self, index: usize, x: i32, y: i32) -> Pixel {
        let group = self.layout.parent_group[index];
        let below = |above| self.sample_below(group, above, x, y, self.group_backdrop(group, x, y));
        let Some(base) = self.layout.clip_base[index] else {
            return below(index + 1);
        };
        let ranged = self.opacity[base].2.is_some();
        let outside = if ranged { below(base + 1) } else { [0; 4] };
        let (mut pixel, visible) = self.unit_from(base, index + 1, x, y, outside);
        if ranged {
            let scale = self.amount(base, x, y) * visible;
            pixel[3] = (f64::from(pixel[3]) * scale).round() as u16;
        }
        pixel
    }

    fn group_backdrop(&self, group: usize, x: i32, y: i32) -> (Pixel, u8) {
        let Some(&Some(i)) = self.layout.group_owner.get(group) else {
            return ([0; 4], 0);
        };
        if !passes_backdrop(&self.doc.layers[i].blend, self.opacity[i].2.is_some()) {
            return ([0; 4], 0);
        }
        let parent = self.layout.parent_group[i];
        let backdrop = self.group_backdrop(parent, x, y);
        let out = self.sample_below(parent, i + 1, x, y, backdrop);
        (out, backdrop.1 | self.opacity[i].3)
    }

    pub fn with_prepared(doc: &'a Document, masks: &Masks, colors: &Colors) -> Self {
        Self::from_images(doc, masks.to_vec(), colors.to_vec())
    }
    pub(super) fn from_images(
        doc: &'a Document,
        masks: Vec<Option<Arc<GrayMask>>>,
        colors: Vec<Option<Arc<Image>>>,
    ) -> Self {
        Self {
            doc,
            layout: Layout::new(doc, |i| colors[i].as_ref().map(|image| [image.width, image.height])),
            masks,
            colors,
            opacity: doc.layers.iter().map(|layer| {
                let (opacity, fill) = crate::psd::fill_opacity::render(layer.opacity, &layer.blend, &layer.psd_metadata);
                (opacity, fill, crate::psd::blend_ranges::ranges(&layer.psd_metadata), blend_channels::excluded(&layer.psd_metadata))
            }).collect(),
        }
    }
    /// Read the backdrop or the folder's children before applying its own effects.
    pub(crate) fn effect_input(&self, index: usize, x: i32, y: i32) -> Pixel {
        match self.layout.kinds[index] {
            Kind::Group(group) => self.sample(group, x, y),
            Kind::Adjustment => self.adjustment_input(index, x, y),
            _ => self.raw(index, x, y),
        }
    }

    pub fn group(&self, parent: Option<&str>) -> usize {
        self.layout.group(parent)
    }
    /// Isolated layer colors omit layer opacity/mask, matching Document::preview.
    pub fn layer(&self, index: usize, x: i32, y: i32) -> Pixel {
        self.raw(index, x, y)
    }
    pub fn sample(&self, group: usize, x: i32, y: i32) -> Pixel {
        self.sample_below(group, 0, x, y, ([0; 4], 0))
    }
    fn sample_below(&self, group: usize, above: usize, x: i32, y: i32, backdrop: (Pixel, u8)) -> Pixel {
        let (mut out, inherited) = backdrop;
        let Some(children) = self.layout.groups.get(group) else {
            return out;
        };
        for &i in children {
            if i < above {
                break;
            }
            let excluded = inherited | self.opacity[i].3;
            if excluded == blend_channels::ALL {
                continue;
            }
            let before = out;
            if let Kind::Group(children) = self.layout.kinds[i] {
                if passes_backdrop(&self.doc.layers[i].blend, self.opacity[i].2.is_some()) {
                    out = mix(
                        out,
                        self.sample_below(children, 0, x, y, (out, excluded)),
                        self.amount(i, x, y),
                    );
                    out = blend_channels::keep(before, out, excluded, 65535);
                    continue;
                }
            }
            if matches!(self.layout.kinds[i], Kind::Adjustment) {
                if let Some(image) = &self.colors[i] {
                    let source = image.get(x, y);
                    let amount = self.gated_amount(i, out, source, self.amount(i, x, y));
                    out = backdrop_adjust(out, source, amount, &self.doc.layers[i].blend);
                }
            } else {
                if self.layout.bounds_at(i, x, y).is_none() {
                    // A transparent unit still clears hidden RGB when the rounded alpha is zero.
                    if out[3] == 0 {
                        out = [0; 4];
                    }
                    continue;
                }
                let (source, visible) = self.unit_from(i, above, x, y, out);
                let amount = self.amount(i, x, y) * visible;
                out = self.compose_layer(i, out, source, amount);
            }
            out = blend_channels::keep(before, out, excluded, 65535);
        }
        out
    }
    fn gated_amount(&self, i: usize, dst: Pixel, src: Pixel, amount: f64) -> f64 {
        self.opacity[i].2.map_or(amount, |ranges| amount * ranges.coverage(dst, src, 65535))
    }
    fn compose_layer(&self, i: usize, dst: Pixel, src: Pixel, amount: f64) -> Pixel {
        if let Some(fill) = self.opacity[i].1 {
            fill.compose(dst, src, amount, 65535)
        } else {
            compose(dst, src, amount, folder_merge_blend(&self.doc.layers[i].blend), self.layout.normal[i])
        }
    }
    fn amount(&self, i: usize, x: i32, y: i32) -> f64 {
        let layer = &self.doc.layers[i];
        if layer.mask.as_ref().is_none_or(|mask| !mask.enabled) {
            self.opacity[i].0
        } else {
            self.opacity[i].0
                * super::mask::value(
                    layer,
                    x - layer.x,
                    y - layer.y,
                    self.masks[i].as_deref(),
                    false,
                )
        }
    }
    fn raw(&self, i: usize, x: i32, y: i32) -> Pixel {
        let Some([left, top, _, _]) = self.layout.bounds_at(i, x, y) else {
            return [0; 4];
        };
        if let Some(image) = &self.colors[i] {
            return image.get(x - left, y - top);
        }
        let layer = &self.doc.layers[i];
        match self.layout.kinds[i] {
            Kind::Group(group) => self.sample(group, x, y),
            Kind::Fill => layer.color.map(|v| u16::from(v) * 257),
            Kind::Adjustment => [0; 4],
            Kind::Raster => layer.pixels.get16(x - layer.x, y - layer.y),
        }
    }
    fn unit_from(&self, base: usize, above: usize, x: i32, y: i32, outside: Pixel) -> (Pixel, f64) {
        let mut pixel = self.raw(base, x, y);
        let mut visible = self.opacity[base].2.map_or(1., |ranges| ranges.coverage(outside, pixel, 65535));
        if visible == 0. {
            pixel[..3].fill(0);
        }
        for &i in &self.layout.clips[base] {
            if i < above {
                break;
            }
            let excluded = self.opacity[i].3;
            if excluded == blend_channels::ALL {
                continue;
            }
            let (before, before_visible) = (pixel, visible);
            let mut source = self.raw(i, x, y);
            let t = self.amount(i, x, y);
            let t = self.opacity[i].2.map_or(t, |ranges| {
                let scale = self.amount(base, x, y) * clip_fill_factor(self.opacity[base].1);
                t * ranges.coverage_scaled(pixel, source, 65535, scale * visible)
            });
            if matches!(self.layout.kinds[i], Kind::Adjustment) {
                if self.colors[i].is_none() || visible == 0. {
                    continue;
                }
                pixel = color_adjust(pixel, source, t, &self.doc.layers[i].blend);
            } else {
                if visible != 1. {
                    visible = restore_clip_coverage(visible, source[3], 65535, t, self.opacity[i].1);
                }
                let alpha = pixel[3];
                let mut opaque = pixel;
                opaque[3] = 65535;
                source = self.compose_layer(i, opaque, source, t);
                pixel = [source[0], source[1], source[2], alpha];
            }
            pixel = blend_channels::keep_clipped(before, pixel, excluded, before_visible, visible);
        }
        (pixel, visible)
    }
}
// These identities preserve straight-alpha bytes, including hidden RGB at zero rounded alpha.
fn compose(dst: Pixel, src: Pixel, opacity: f64, mode: &str, normal: bool) -> Pixel {
    if src[3] == 0 || opacity == 0.0 {
        return if dst[3] == 0 { [0; 4] } else { dst };
    }
    if opacity == 1.0 && ((normal && src[3] == 65535) || dst[3] == 0) {
        return src;
    }
    blend(dst, src, opacity, mode)
}
