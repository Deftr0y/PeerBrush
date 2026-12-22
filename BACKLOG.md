# PeerBrush backlog

This file tracks requests, priorities, acceptance, verification and release status. Update it in the same change as the relevant implementation, verification or release. GitHub issues may link to a PB item for discussion. Historical evidence stays in [FOLLOWUPS.MD](FOLLOWUPS.MD).

The [0.5 owner intake](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#peerbrush-05-owner-requested-intake) defines the 15 checks for this milestone. Earlier work with outstanding acceptance is tracked under Later. A change in `main` or a passing development check does not establish shipment. The latest public release at reconciliation was [v0.30.1](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1). The [0.4 development baseline](https://github.com/Deftr0y/PeerBrush/commit/102970a0aeb8dd33fc90a999f435913626a00790) was on `main` and the 0.5 worktree has additional local changes. The records reviewed include [open issues](https://github.com/Deftr0y/PeerBrush/issues?q=is%3Aissue+is%3Aopen), [open PRs](https://github.com/Deftr0y/PeerBrush/pulls?q=is%3Apr+is%3Aopen) and [release tags and assets](https://github.com/Deftr0y/PeerBrush/releases).

| Status | Evidence required |
| --- | --- |
| Open | A request or report has a remaining fix or reproduction. |
| In progress | Work has started and some acceptance criteria still require implementation or investigation. |
| Implemented / verification pending | Source addresses the criteria. Record acceptance still owed, including its platform. |
| Verified but unreleased | Record the exact build, platforms and passed checks. |
| Shipped | Record the release tag, platform or distribution channel, and actual published evidence. |

## 0.5 owner checklist

**Shipped December 22, 2026.** [PeerBrush 0.5.0](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.5.0) ships from [6db1d798](https://github.com/Deftr0y/PeerBrush/commit/6db1d7989df58de37fe59ca4b815798f65023038). [Official downloads](https://peerbrush.com/downloads.html) include Windows x64 through Microsoft Store (2.5.0.0), a signed and notarized Apple silicon DMG and an Ubuntu 24.04 amd64 DEB. The [site verification](https://github.com/Deftr0y/PeerBrush/actions/runs/51111385429) passed. The candidate notes below record earlier verification stages.

| Intake | Check | Canonical item |
| --- | --- | --- |
| 01 | Autosave at the 256 MiB channel limit | [PB-080](#pb-080), recovery |
| 02 | Save with a full previous-version store | [PB-138](#pb-138), full store |
| 03 | Image drops into consecutive existing project tabs | [PB-079](#pb-079), image drops |
| 04 | Close blocked after an operation | [PB-080](#pb-080), close |
| 05 | Folder composite thumbnail | [PB-029](#pb-029), icon |
| 06 | Contextual layer creation | [PB-049](#pb-049) |
| 07 | Darker hidden rows | [PB-014](#pb-014) |
| 08 | Predictable layer and folder drag sort | [PB-029](#pb-029), insertion |
| 09 | Large multi-layer Duplicate and Copy/Paste | [PB-046](#pb-046) |
| 10 | Stroke appears on the canvas | [PB-136](#pb-136) |
| 11 | Minimal AI reservations and human takeover | [PB-069](#pb-069), scope |
| 12 | AI-created layers paintable after task end | [PB-069](#pb-069), task end |
| 13 | Active task animation in the top bar | [PB-002](#pb-002) |
| 14 | Arrow-key nudges in W/E/R and Ctrl+T | [PB-004](#pb-004), includes Free Transform ([PB-153](#pb-153)) |
| 15 | Reduced-resolution previews opt-in | [PB-157](#pb-157) |

**Release-candidate gate.** The 0.5.0 candidate ([Deftr0y/PeerBrush#66](https://github.com/Deftr0y/PeerBrush/pull/66)) passed the essential gate at `27a56c25` after two failed runs. For the current candidate see [PB-154](#pb-154). Native acceptance and signed release packages remain pending. [Run 45225398868](https://github.com/Deftr0y/PeerBrush/actions/runs/45225398868) at `505357cf` failed on all three platforms before the essential cases ran. Linux failed to compile because `src/clipboard.rs` used `Arc` without importing it. macOS image `20261117.0516` ships CMake 4.5.0, which was not yet allowlisted. Windows image `20261116.315.1` moved to Visual Studio 18.12, whose MSVC 14.52 STL requires Clang 22, so the image's standalone LLVM 20.1.8 failed libjxl's atomics probe. Source now imports `Arc`, allows CMake 4.5.0 on macOS, and selects Visual Studio's bundled clang-cl (allowlisted at 22.1.3) on Windows. [Details](docs/jpeg-xl-build.md). [Run 45472015724](https://github.com/Deftr0y/PeerBrush/actions/runs/45472015724) at `599fdce6` confirmed those fixes: all three platforms built the JPEG XL worker. All three then failed to compile the library tests with the same 7 errors. Two `src/psd/composite.rs` tests omitted the `compress_oversize` argument, and three `src/ui/action_tests.rs` calls still passed the earlier `(kind, name)` adjustment tuple and expected the old name. The tests now pass `false` (matching ordinary saves) and expect `adjustment::DEFAULT_NAME`. [Run 45476292972](https://github.com/Deftr0y/PeerBrush/actions/runs/45476292972) at `27a56c25` passed on 2026-11-24: native builds and essential cases on `windows-2025`, `macos-26` and `ubuntu-24.04`, plus the attribution, branch-policy and inspect checks. The later PB-046 placement fix changes duplicate ordering only and needs its targeted recheck before promotion. Native desktop acceptance for the 15 checks below remains pending. That recheck, [run 46267826999](https://github.com/Deftr0y/PeerBrush/actions/runs/46267826999) at `53a5de1c`, stopped on macOS at tool qualification: image `20261123.0526.1` moved to CMake 4.5.1, a patch release that only reverts a CUDA module change. macOS now also accepts 4.5.1. [Run 46269208914](https://github.com/Deftr0y/PeerBrush/actions/runs/46269208914) on 2026-11-29 passed all six jobs at `23b92ecd`, including Windows, macOS, Ubuntu and package inspection. That gate did not select the PB-046 regression. The later compositor changes and duplicate shortcut fix require a new candidate result. See [PB-154](#pb-154) for the publication request.

### PB-080

**Recovery and close lifecycle · 0.5 · first batch · Implemented / verification pending**

- **01 Recovery.** Reproduce `Autosave failed: Uncompressed Photoshop channels alone exceed the 256 MiB file limit` on the affected build. Capture, discover and reopen a usable checkpoint for a representative large editable project. Compare native depth, hierarchy, masks and pixels and verify that the original and earlier good recovery survive. Verify the default native document path and the resident path that emits this error. [PB-105 investigation](docs/large-document-investigation.md) · [File safety](docs/file-safety.md) · [Legacy checkpoint](src/recovery.rs) · [Native checkpoint](src/recovery/native/autosave.rs)
  - Reproduced on signed Windows Store package 1.30.1.0 (v0.30.1) with a synthetic 4096 × 2048, 16-bit, three-layer document. The worker reported `Autosave failed · Untitled.psd: Uncompressed Photoshop channels alone exceed the 256 MiB file limit; use a smaller canvas or fewer full-frame layers`. The new compressed standard channels and recovery/reopen regression are in source. Runtime acceptance for the fix is pending. [Published package evidence](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)
  - **2026-12-12 · Native recovery blocked on Unix.** Linux 0.5.0 candidate [`5a15815b`](#pb-154), 192 × 128 PNG at both depths. The worker refused native autosave because [handle-bound checkpoint discard](docs/mcp.md) is unavailable on Unix. Do not enable deletion by name. Linux and macOS users of native storage must save manually. The warning and draft notes now explain that requirement. Windows native rotation and the separate 256 MiB resident case require targeted execution.
  - **0.5.0 [50c8e855](#pb-154), 2026-12-12.** The layered 16-bit 256 MiB resident recovery case passed on Ubuntu. [Windows](https://github.com/Deftr0y/PeerBrush/actions/runs/48960966184/job/150589896830) reached the save call after checking rotation and deduplication, then failed at `backed.rs:1482`. The fixture includes blur, a mask and a retained transform. It now checks refusal without review, accepts the report for the exact document and revision and uses the application storage limits for simultaneous staging and publication. Both depths and cleanup still require a Windows pass.
  - **[Windows 2025](https://github.com/Deftr0y/PeerBrush/actions/runs/48965334043/job/150603750109) · 0.5.0 `3a419caa`.** Reviewed save, clean recovery list and document identity passed for the first depth. The final source census failed at `backed.rs:1520`. It counted regular publication journals as checkpoints before testing their names. The scan now validates each regular single-link journal against its registered file identity and SHA-256. Recheck rotation and cleanup at both depths on Windows and the existing same-timestamp journal mutation case on Ubuntu.
  - **0.5.0 `9c989898` · [Windows 2025](https://github.com/Deftr0y/PeerBrush/actions/runs/48969884887/job/150618115464).** Native rotation, duplicate suppression, reviewed save, cleanup and the final census passed at 8 and 16 bits. Ubuntu passed the registered-journal mutation check. [Restart](#pb-079) still blocked the candidate.
- **04 Close.** Reproduce the “finish the current operation” stall. While a file or edit operation is genuinely active, prevent destructive closure. After completion or cancel, reach the normal close review. Preserve unsaved work on Cancel or Save failure and keep other tabs intact. Exercise tab close and app exit. [Project behavior](docs/projects.md) · [Close review](src/ui/lifecycle.rs)
  - A queued close waits for the owning tab's operation and any resulting image-content choice before resuming unsaved-work review. The regression covers job success, job cancellation, and canceling a content choice without canceling the queued close. Canceling unsaved-work review preserves both dirty projects. Exact baseline reproduction and native close acceptance remain pending.
  - **Linux [3a419caa](#pb-154).** A pending Save As deferred tab close (8-bit) and window exit (16-bit). Canceling the file picker opened the appropriate close review in both cases. Cancel retained the same dirty layers and active project.

### PB-138

**Save safety · 0.5 · first batch · Implemented / verification pending**

- **02 Full backup store.** Fill the previous-save store and save from the normal editor workflow. Reopen the current editable PSD and compare layers, masks, native samples and merged composite. Confirm original file and backup bytes remain intact. If the current destination cannot be safely replaced, provide a guarded way to save to a fresh PSD with the user's choice of path. Test Cancel, failed saves, existing targets and external changes. Keep the earlier stale-overwrite incident and its unknown original cause in the [file-safety audit](docs/file-safety.md). [File lease](src/file_safety.rs) · [Native publication](src/server/native_save.rs)
  - Normal Save now offers a fresh-file picker when backup capacity is exhausted. Both save paths require an absent destination under the existing lease for this fallback. Regression source covers a full resident store, refusal to replace the original, and editable 16-bit reopen. Native execution remains pending.
  - The signed Windows v0.30.1 baseline refused overwrite at the 1 GiB previous-save cap, retained the original SHA-256 and the backup length, and saved to a fresh PSD path. The new automatic prompt still needs candidate UI acceptance. The older two-instance report remains a later reproduction under this ticket. [Historical audit](docs/file-safety.md)
  - **Linux, 2026-12-12.** On [`5a15815b`](#pb-154), after a fresh 16-bit save, renaming a layer and trying to overwrite with a 1 GiB previous-save store hit inventory contention before the capacity response. Recheck after the [shared fix](#pb-046).
  - **Linux [50c8e855](#pb-154).** Native storage accepted 1 GiB of prior saves. At its 64 GiB limit a sparse backup blocked overwrite. A new name in the same folder failed with a generic storage error. Saving to another folder through the shared API reopened editable at 16 bits with the renamed layer. Original bytes, backup prefix, length, identity and modification time matched. The native preflight now reports a full folder before encoding. Added a Linux regression. Picker and Cancel remain pending.
  - **Linux [3a419caa](#pb-154).** With 64 GiB of sparse prior saves, Ctrl+S offered a new destination. Cancel retained the edit. A new name in the full folder was refused before publication. A different folder selected in the picker saved and reopened an editable 16-bit PSD with the renamed layer. The original hash, backup prefix, length, identity and modification time matched.

### PB-079

**Independent project tabs and cross-tab editing · 0.5 · first batch · Implemented / verification pending**

- **03 Image drops.** With two existing tabs, drop a different image into each and switch while the first import is pending. Verify native drag-and-drop, on-tab and canvas routing, correct projects, unchanged original layers and independent undo. Exercise concurrent inspections and cancel a content choice in one project without touching the other. Keep empty-strip new-project drop under the existing PB-119 behavior. [Project behavior](docs/projects.md) · [File-drop entry point](src/ui/file_drop.rs)
  - Source routes file drops to visible tab targets and owns import inspection, content choices and commits by project. Native inspection retries transient source contention for the same destination. Regression source covers independent 16-bit image data and undo in two tabs, and native admission during transient contention. Native drag-and-drop execution remains pending.
- Earlier cross-tab typed clipboard, copy/move preview, independent undo and AI isolation have development evidence. Recheck the affected flows alongside the import change. [Historical cross-tab record](FOLLOWUPS.MD#earlier-requested-work--implementation-records)
- **Linux [3a419caa](#pb-154).** Consecutive GTK file drops onto existing 8-bit and 16-bit tabs imported blue and green images into the correct tabs. Existing layer records were unchanged and Undo restored each tab independently. Concurrent content choices remain pending.
- **Startup delivery · 2026-12-12.** The [Ubuntu 24.04 job](https://github.com/Deftr0y/PeerBrush/actions/runs/48969884887/job/150618115449) for `9c989898` timed out at `test_deb_installed_gui.py:267` on restart. On the preceding [Linux build](#pb-154) `3a419caa` under Ubuntu 26.04 Xvfb, opening four saved 8/16-bit PSD and PSB files at launch opened only the first file in 30 seconds. Recovery inspection reported an error and blocked the queue. Delivering the same files after inspection reopened all four on three consecutive launches. Activation now waits for discovery and any required review. Native source registration uses the bounded foreground inventory lock. Recheck the installed restart and the pending-inspection regression.

### PB-029

**Folder preview and tree drag sorting · 0.5 · layer batch · Implemented / verification pending**

- **05 Folder icon.** Show the composited contents inside the icon. Use the shared renderer with masks, visibility, nesting and actual pixels. Verify refresh on a child edit and no stale preview after a tab switch.
- **08 Drag.** Show before, after and into-folder insertion, including collapsed folders and multi-selection. The committed tree and rendered canvas must match the preview. Reject folders into their own descendants, honor locks/reservations and verify one-step undo. [Historical tree behavior](FOLLOWUPS.MD#implemented-work-and-historical-acceptance-records) · [Layer panel](src/ui.rs)
- Folder icons request the existing rendered group preview. Outdenting over a nested row now uses the actual top-level anchor. Verify both against rendered native UI, especially a child edit, a collapsed folder and a different tab. [Layer panel](src/ui/layers.rs)
- The [responsiveness audit](#pb-108) also covers selection, rename, visibility sweeps and thumbnail refresh. Verify the inspector follows a clicked row in the same frame, a sweep touches only visible eyes, and switching projects discards stale thumbnail replies.
- **Linux [3a419caa](#pb-154).** At 16 bits a folder thumbnail changed from orange to teal after a child fill, cleared on hide and returned after a tab switch. The [hidden child and folder](#pb-014) each had a darker selected row. Dragging a top-level layer below two siblings at 8 bits changed the actual canvas before commit. Preview and committed canvas crops matched pixel for pixel. Undo restored the original order. Collapsed folders and multi-selection remain pending.

### PB-049

**Contextual layer creation · 0.5 · layer batch · Implemented / verification pending**

- **06 Creation.** With a folder selected, create the new layer inside it. With a layer selected, insert immediately above it in the same parent. Verify nested and root cases, Color/Mask target and one-step undo. Retain explicit placement for shared engine callers and existing folder collection behavior. [Historical layer creation](FOLLOWUPS.MD#implemented-work-and-historical-acceptance-records)
- The paint-layer action now sends a relative layer ID through the shared engine, which resolves an insertion slot and validates the parent and reservations. [Shared placement](src/grouping.rs)

- **Linux, 2026-12-12.** On [`5a15815b`](#pb-154), the new folder collected an 8-bit PNG layer and its thumbnail showed the orange artwork. Creation with that folder selected added a new first child, the next creation inserted a sibling immediately above it, and one Undo restored the first three rows. See also [PB-029](#pb-029).
- **Linux [50c8e855](#pb-154).** On the 8-bit desktop a new folder collected the selected paint layer. New paint went inside the selected folder, then above the selected child. Undo restored the prior hierarchy.

### PB-014

**Hidden layer rows · 0.5 · layer batch · Implemented / verification pending**

- **07 Visibility styling.** Shade hidden rows slightly darker gray. Verify readable selected, hovered, locked, reserved and AI states, including a hidden folder. Preserve existing visibility gestures and keyboard access. [Historical layer controls](FOLLOWUPS.MD#implemented-work-and-historical-acceptance-records)
- The layer panel now shades hidden rows and uses a darker selected state while retaining the existing selection and AI markers. [Layer panel](src/ui/layers.rs)

### PB-046

**Whole-layer Duplicate and Copy/Paste · 0.5 · layer batch · Implemented / verification pending**

- **09 Large selections.** Reproduce intermittent failures with many selected layers and folders. Check selected roots, sibling order, folder relationships, editable effects and masks, native depth and undo. Exercise both Duplicate and Copy/Paste, including an explicit error when a real clipboard or document limit prevents the full operation. PB-110 separately tracks selection-pixel copying. [Clipboard behavior](docs/projects.md) · [Earlier layer clipboard verification](FOLLOWUPS.MD#implemented-work-and-historical-acceptance-records)
- The active clipboard target mode now follows its project tab. An immediate Paste can follow a pending layer Copy with the observed clipboard receipt. Source coverage exercises a 31-layer forest, an intervening replacement and one-step Duplicate and Paste undo. The original intermittent Duplicate report and native clipboard flows still need reproduction and acceptance. [Clipboard worker](src/clipboard.rs)
- The layer context menu previously duplicated only the clicked layer and disabled Duplicate on folders. It now uses the shortcut's whole-selection command. The menu regression covers a selected folder and sibling, preserved child pixels and mask, and one-step undo. Native context-menu acceptance remains pending. [Layer menu](src/ui.rs)
- Duplicate placed every copy at the first selected root whenever any copied layer used clipping. A copy from another folder became that folder's top child or fell below its original. Both the resident and native paths now insert each copy above its own original's clipping unit. The native forest regression covers a clipped folder plus a layer in another folder, at 8 and 16 bits. Native UI acceptance remains pending. [Shared placement](src/layer_clipboard.rs) · [Native duplicate](src/engine/native/duplicate.rs)
- **2026-12-12 · 0.5.0 candidate.** A canvas press cleared the clipboard target even with multiple rows selected, so Ctrl/Cmd+J could silently do nothing. The shortcut now handles an idle multi-layer selection after that press, leaving pixel selections, mask targeting and Copy/Cut intent unchanged. The UI regression exercises both clipboard modes, selection and one-step undo/redo. Recheck the native forest ordering and 31-layer clipboard cases as well. The original intermittent report still needs native desktop confirmation.
- **Linux reproduction, 2026-12-12.** Installed [v0.30.1](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1) (`2ea41951`, Ubuntu 26.04 x86_64, X11 virtual display, temporary profile). Open a 192 × 128 RGBA PNG, add 30 paint layers, click the first name and Shift-click the last. Ctrl+J from the rows produced 62 layers and Undo restored 31. With the same 31 rows highlighted, H and a canvas click followed by Ctrl+J left 31. With the pointer on the last name, Ctrl+C copied the name and Ctrl+V left 31 on three consecutive attempts. Moving the pointer away before copying retained the layer marker and Paste produced 63 rows including the destination group. The 0.5 layer list now disables label text selection while retaining inline rename. Recheck both paths on the candidate.
- **[Ubuntu recheck](https://github.com/Deftr0y/PeerBrush/actions/runs/48955468855/job/150572385186), 2026-12-12.** 0.5.0 `5a15815b` (PR merge `192ce9bd`, identical tree) passed all six focused checks including native 8/16-bit duplication, tracked Copy/Paste, row text selection and Ctrl+J.
- The signed Windows v0.30.1 baseline passed five shared-engine Duplicate and Undo passes with 32 selected layers and folders, preserving both 15-child groups. This protocol test did not reproduce the intermittent UI failure. [Published Windows build](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)

- **Linux, 2026-12-12.** On [`5a15815b`](#pb-154), Ctrl+J after a pan-tool canvas click created 62 correctly interleaved rows from 31 at 16 bits. Undo left 62 rows and reported source inventory contention. Observation and Save also failed intermittently. Foreground sessions now use the existing bounded read retry only for a contended inventory lock, retaining ownership validation, immediate refusal for background checks and single application of commands. Recheck the native UI and clipboard.
- **Linux [50c8e855](#pb-154).** At each depth, Ctrl+J after a canvas click and again with row focus produced 62 correctly ordered rows from 31. Three Ctrl+C / Ctrl+V cycles with the pointer over the last selected row each produced 63 rows including the paste folder. One Undo after each operation restored all 31 row IDs, names, types and parents.

### PB-136

**Native Stroke effect · 0.5 · layer batch · Implemented / verification pending**

- **10 Rendering.** Reproduce Stroke doing nothing on an affected layer. Inspect the actual canvas at 8 and 16 bits when adding or editing Stroke. Compare inside/outside placement and a masked layer, verify bypass and undo, and preserve editable source and live preview. The broader Photoshop authored-style import criteria remain in [PB-122](#pb-122). [Native layer styles](docs/layer-styles.md) · [Original acceptance](FOLLOWUPS.MD#other-open-features-refinements-and-acceptance)
- The Windows v0.30.1 baseline returned identical rendered PNGs before and after adding default Outside Stroke to a full-canvas opaque layer. Explicit Inside produced a different rendered PNG. New Stroke effects now default to Inside. Candidate canvas and existing saved settings still need verification. [Layer style implementation](src/effects/styles.rs)
- **Linux reproduction, 2026-12-12.** Installed v0.30.1 (`2ea41951`, Ubuntu 26.04 x86_64, X11 virtual display) left the sampled edge and center unchanged after adding default Outside Stroke to a full-canvas opaque 192 × 128 PNG at both 8 and 16 bits. Inside at 4 px changed the edge to black and preserved the center. Bypass restored the original edge, Undo restored the stroke, and a full-white mask retained it. Check the 0.5 default and reopen the saved PSD on the candidate.
- **Linux 16-bit canvas, 2026-12-12.** [`5a15815b`](#pb-154) selected Inside by default. On opaque 192 × 128 artwork the displayed edge changed from (221, 101, 24) to (55, 25, 6) while the center stayed unchanged. Explicit Inside at 4 px made the edge black, bypass restored the original, Undo restored black, and Outside left the edge unchanged. Adding a mask then failed on [inventory contention](#pb-046). Repeat with both depths and verify save/reopen.
- **Linux [50c8e855](#pb-154).** At 8 and 16 bits the default Inside stroke darkened the displayed edge from (221, 101, 24) to (55, 25, 6) with an unchanged center. Explicit Inside, Outside, bypass and Undo passed. After reviewing the standard effect loss, a masked PSD reopened editable with the effect, mask, depth and rendered samples intact. A busy close was refused on the first 8-bit attempt. Closing after completion worked.

### PB-069

**AI reservation scope and task end · 0.5 · collaboration batch · Implemented / verification pending**

- **11 Scope.** Update agent instructions and help to reserve only the layers or regions that need protection for the current edit. Verify unrelated user edits proceed. Verify user takeover interrupts the AI and that the agent cannot silently reclaim the target.
- **12 Task end.** Have an AI task create a layer, finish or surrender it, and paint as the user. Test normal release, expiry and takeover. Respect an intentional document lock and any independent reservation. PB-069 was priority 7 in the older queue. [Collaboration](docs/collaboration.md) · [MCP](docs/mcp.md) · [PB-100 historical behavior](FOLLOWUPS.MD#earlier-refinements--implementation-records)
- MCP initialization and contributor instructions now describe minimal reservations, task release and takeover. Regression source covers human painting outside a reservation, normal release, expiry, takeover and an intentional lock. [Collaboration engine](src/collaboration.rs)
- **12 baseline shipped and verified.** Windows Store 1.30.1.0 (v0.30.1) let human work proceed outside the reservation and allowed painting on the AI-created layer after task end. An explicit layer lock still blocked paint. The resulting two-layer 16-bit PSD reopened editable. Candidate coverage includes expiry and takeover. [Published Windows build](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)
- **Linux 16-bit desktop, 2026-12-12.** On [`5a15815b`](#pb-154), a scoped task created a layer, but a separate paint operation encountered [source inventory contention](#pb-046). The task was released. Check the repaired build before accepting the workflow.
- **Linux [50c8e855](#pb-154).** The 16-bit task blocked conflicting paint, allowed unrelated paint and released the created layer for human painting. A separate layer lock still blocked paint. Takeover and expiry remain pending.

### PB-002

**Current AI task area animation · 0.5 · collaboration batch · Implemented / verification pending**

- **13 Presentation.** Animate the current task area while AI work is active, including when the same text remains visible. Settle on stop and clear the animation on project switch. Verify readable blue presentation, human interruption and no effect on document history. [AI collaboration](docs/collaboration.md) · [Historical activity text](FOLLOWUPS.MD#implemented-work-and-historical-acceptance-records)
- The top-bar area now pulses during active AI reservations, code runs and MCP work. Switching tabs refreshes the indication from the new project. Native desktop acceptance remains pending. [Top bar](src/ui.rs)
- **Linux [50c8e855](#pb-154).** The blue indicator pulsed between captures 375 ms apart with stable task text and unchanged document revision. Ending the task restored the idle bar. Project switch remains pending.

### PB-004

**Transform arrow-key nudges · 0.5 · editing batch · Implemented / verification pending**

- **14 Nudging.** In W/E/R and Ctrl+T (Cmd+T on macOS), each position arrow press moves exactly one document pixel independent of zoom. Rotation and scale use fine mode-appropriate increments. Verify selected pixels, layers, linked/unlinked masks, text or number focus, cancellation and undo. Respect reservations and the current mode's appropriate preview/apply behavior. Check Free Transform and editable text against [PB-153](#pb-153). [Transform behavior](docs/retained-transforms.md)
- Move uses one document pixel, Rotate uses 0.1°, and Scale uses 1% per press. Free Transform updates the draft for one guarded Apply. Regression source checks zoom-independent Move and draft Move/Rotate/Scale. [Free Transform](src/ui/free_transform.rs)
- **Linux [3a419caa](#pb-154).** On a 192 × 128 16-bit layer, Right in W moved the bounds one pixel. The retained E and R matrices matched 0.1° and 1.01 scale. Ctrl+T + Right deferred revision until Enter, then moved one pixel. Undo restored the original bounds and transform source each time. Mask, text focus and zoom variations remain pending.

### PB-157

**Full-resolution editing previews by default · 0.5 · editing batch · Implemented / verification pending**

- **15 Default and opt-in.** Verify fresh and previously unset profiles use full resolution for live edits. Exercise the saved reduced-resolution setting, persistence, toggling, and final full-quality render. Audit normal edits, AI presentation and preview commands; source dimensions, native precision, saves and exports must stay exact. [Settings](docs/settings.md) · [Original requirements](FOLLOWUPS.MD#next-version-requests--2026-11-05)
- Source inspection confirms an absent preference initializes full resolution and only an explicit saved opt-in enables reduced previews. Existing tests cover preference and rendering paths. Candidate results remain pending. [Preview settings source and tests](src/ui/preview_quality.rs)
- **Linux [3a419caa](#pb-154).** Full resolution was selected in a fresh profile. Adaptive persisted through restart and switching back preserved the 16-bit document revision and dirty flag. Large-image preview fidelity remains pending.

## Later work and historical reconciliation

Priority numbers in this section preserve the original reliability ordering. High-priority installation foundations remain high priority. Pending platform or receiving-editor checks apply to the specific development work recorded below. The older combined queues do not determine the 0.5 owner gate.

### PB-108

**Investigate slow startup and editing responsiveness · Later · priority 1 · In progress**

Reproduce and measure cold/warm startup, first present, editing, pan and tablet latency on an exact native build. Compare representative native 8/16-bit canvases and layer/effect counts and record hardware/cache conditions. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L541)

**2026-12-12 · Project audit and cleanup · 0.5.0 unreleased** (`version/0.5`, based on `23b92ecd`). Review editing speed, usability and unnecessary duplication across the project. Source changes are in place. Native verification and timing remain open.

- The 8-bit and 16-bit resident plans now share clipping, folder and sparse bounds indexes. Native regional composition finds the nearest clipping bases in one reverse pass. Filters render without cloning the document. Regional previews reuse effect order and engine padding calculations. PNG cancellation reaches mask, effect and filter preparation.
- [Layer controls](#pb-029) follow the current selection and avoid per-frame row maps. The [preview](#pb-157) and filter keys now include Photoshop Fill, Blend If and channel exclusions. Added same-revision 8/16-bit regression cases in [filters](tests/filters.rs) and adjustment comparisons with the [reference compositor](src/compositor.rs). Consolidated setup, compatibility and development guidance.
- Linux x86_64 source checks passed. Parsed 838 first-party Rust files, 134 Python files, 11 JSON files, 6 TOML files and 4 lockfiles. All 2,925 source manifest paths exist, including all 726 Rust files under `src`. Local links in the edited guides resolve. Git whitespace checks passed.
- No build, test run, native UI check or benchmark for this source. Rust 1.92.0 and native JPEG XL build tools were unavailable. Verify reference pixel parity, full versus regional masked strokes, draft blending changes, layer interactions and export cancellation on a matching build before promotion.

### PB-122

**Complete editable Photoshop layer-feature support · Later · priority 2 · In progress**

Verify remaining native-depth Photoshop adjustment, masks, compositing, style, text and smart-object compatibility with actual Photoshop reopen and editable round trips. Keep unsupported sources protected and compare standard layer/mask/composite data. Includes the broader Photoshop style-import follow-up from PB-136. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L465) · [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L542)

### PB-110

**Fix selection correctness, including selected copy/paste and W/E/R transforms · Later · priority 3 · In progress**

Replay reported Wand selection-copy and W/E/R scope failures with same-frame and delayed native edits. Check feathered coverage, exact position, selected Cut/Delete, reservation/clipboard takeover and native 8/16-bit undo. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L543)

### PB-145

**Installed PeerBrush and standard platform installers · Later · priority high · In progress**

The Store package, Apple silicon DMG and Ubuntu DEB shipped in v0.30.1. Qualify remaining installed upgrade/uninstall and supported delivery. A direct Windows installer requires a delivery decision consistent with current Store-only policy. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L513) · [v0.30.1 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)

### PB-146

**PSD/PSB/project file associations, Open with and default-editor choice · Later · priority high · Implemented / verification pending**

The default-editor choice shipped on the three supported platforms in v0.30.1. Complete remaining installed Open With/association lifecycle checks, passing actual PSD/PSB paths through native launch and native OS consent. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L514) · [v0.30.1 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)

### PB-147

**Safe auto-update experience for installed software · Later · priority high · In progress**

Verify channel-owned discovery, opt-in updates, editing/quit guards, native upgrade, interruption, rollback and document/preferences retention. Check the Update and website What’s New actions and the requested post-install What’s New video separately. Current source has platform-specific update actions and release information. No post-install video acceptance is recorded. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L515) · [Update UI](src/ui/updates.rs) · [Update channels](docs/updates.md)

### PB-154

**Main-to-production release and store automation · Later · priority high · In progress**

Qualify exact-source native artifacts, signing/provenance, immutable publication, website history, and Store certification/availability as distinct guarded operations. Review draft notes digest for the exact candidate. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L517)

**2026-12-22 0.5.0 Mac installation on Quit.** [PR #75](https://github.com/Deftr0y/PeerBrush/pull/75) passed [61 focused cases and inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50855038065). At `bd4ad116`, [all three builds](https://github.com/Deftr0y/PeerBrush/actions/runs/50885627286) passed. [Mac revision 8](https://github.com/Deftr0y/PeerBrush/actions/runs/50925374046) passed signing, notarization and six installed scenarios. On normal Quit, the replacement matched the signed target, but Sparkle reported an abort before editor verification. Remove the second install and relaunch request after target exit. Require the native installation callback without relaunch, the sealed settings, the exact signed selection and a verified editor before reopening. Fresh qualification pending. Unreleased.

**2026-12-21 0.5.0 Mac editor launch check.** [PR #74](https://github.com/Deftr0y/PeerBrush/pull/74) passed [61 focused cases and inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50821223851). At `95114cce`, [three-platform builds](https://github.com/Deftr0y/PeerBrush/actions/runs/50838557399) and [Windows SDK verification](https://github.com/Deftr0y/PeerBrush/actions/runs/50853022884) passed. [Mac revision 7](https://github.com/Deftr0y/PeerBrush/actions/runs/50836290153) passed signing, notarization and six installed scenarios, including both interruption and recovery cases. The normal Quit recorded the final settings and replacement, but the installed editor receipt did not arrive. Add fixed stage labels in the private starting build to locate the failure. The full rendered launch, signed identity, clean exit, receipt, relaunch and project checks remain required. Unreleased.

**2026-12-21 0.5.0 Mac interruption at Ready.** [PR #73](https://github.com/Deftr0y/PeerBrush/pull/73) passed [61 focused cases and package inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50759098227). At `1512fc80`, [three-platform builds](https://github.com/Deftr0y/PeerBrush/actions/runs/50767722850), [Windows SDK checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50777908167) and [Ubuntu installation](https://github.com/Deftr0y/PeerBrush/actions/runs/50777884344) passed. [Mac revision 6](https://github.com/Deftr0y/PeerBrush/actions/runs/50767760690) passed signing, notarization, four scenarios and recovery workspace checks before the old executable assertion failed. [Sparkle can install on termination at Ready](https://sparkle-project.org/documentation/api-reference/Protocols/SPUUserDriver.html). Require the starting executable through Ready, the exact signed replacement after forced exit, an unsealed checkpoint and the original signed recovery copy. Keep all seven scenarios and repeat qualification on each platform. Unreleased.

**2026-12-21 0.5.0 Mac recovery confirmation.** [PR #72](https://github.com/Deftr0y/PeerBrush/pull/72) passed [all 61 focused cases and package checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50716838166). At `c3bc9dd3`, [three-platform builds and inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50726527484), [Windows SDK validation](https://github.com/Deftr0y/PeerBrush/actions/runs/50735462740) and [Ubuntu installed checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50735443376) passed. [Mac revision 5](https://github.com/Deftr0y/PeerBrush/actions/runs/50726549263) passed signing, notarization and four installed scenarios. The interrupted update reached the ready state, then the test timed out looking for the recovery choice on relaunch. Show this choice in a PeerBrush window. The Mac preflight recognized Cancel but could not verify a clear click target. Finish AppKit launch before the standalone dialog, confirm the prompt and both choices, and exercise Escape and Return in that foreground app before packaging. Initialize AppKit without activating the driver. Check ordinary editor clicks with AppKit hit testing as well as the foreground process and window identity. Keep the preserved app, checkpoint and settings checks and require all seven installed scenarios on the new build. Unreleased.

**2026-12-21 0.5.0 Mac update timing.** [PR #71](https://github.com/Deftr0y/PeerBrush/pull/71) passed [the gate](https://github.com/Deftr0y/PeerBrush/actions/runs/50700022098). At `bb7df491`, [package inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50708696079) and [Windows SDK validation](https://github.com/Deftr0y/PeerBrush/actions/runs/50715938830) passed. [Mac revision 4](https://github.com/Deftr0y/PeerBrush/actions/runs/50708714393) passed signing, notarization and four installed scenarios including cancellation during download. The next run timed out during signature checks before the native feed request. Start a separate 30-second window only on the accepted transition to native checking. The focused Mac regression checks the deadline, repeated requests and cancellation. All seven installed scenarios and qualification for the new source remain required. Unreleased.

**2026-12-21 0.5.0 Mac download check.** [PR #70](https://github.com/Deftr0y/PeerBrush/pull/70) passed [the gate](https://github.com/Deftr0y/PeerBrush/actions/runs/50685559017). At `787e6355`, [three-platform package inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50692181769), [Windows SDK qualification](https://github.com/Deftr0y/PeerBrush/actions/runs/50698659300) and [Ubuntu installed checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50698643719) passed. [Mac revision 3](https://github.com/Deftr0y/PeerBrush/actions/runs/50692215109) passed signing, notarization, no-update, network-error and cancel-check scenarios. The next scenario timed out waiting for the download button. The test now checks for a delayed request even after that button disappears. On failure it reports fixed stage labels from the private starting build. The installed tests still require all seven scenarios, including the actual download, installation and recovery. Unreleased.

**2026-12-20 0.5.0 Mac input preflight.** [PR #69](https://github.com/Deftr0y/PeerBrush/pull/69) passed [the candidate gate](https://github.com/Deftr0y/PeerBrush/actions/runs/50672177015). At `59f9be42`, [all three builds and inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50678834865) passed. [Mac revision 2](https://github.com/Deftr0y/PeerBrush/actions/runs/50678861596) passed signing and notarization, but the installed test found the first-launch button without observing the saved choice. Check the choice and Updates panel on a disposable Apple Silicon Mac before signing again. This check produces no upgrade evidence. All seven signed upgrade scenarios and fresh qualification remain required. Unreleased.

**2026-12-20 0.5.0 installed Mac upgrade.** [PR #68](https://github.com/Deftr0y/PeerBrush/pull/68) passed [the candidate gate](https://github.com/Deftr0y/PeerBrush/actions/runs/50643830103). At `b0144638`, [all three builds and inspection](https://github.com/Deftr0y/PeerBrush/actions/runs/50650718056), [Windows SDK validation](https://github.com/Deftr0y/PeerBrush/actions/runs/50657474806) and [Ubuntu installed checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50657458970) passed. [Mac signing and notarization](https://github.com/Deftr0y/PeerBrush/actions/runs/50664313356) completed for revision 1. The installed test timed out opening Updates on the fresh starting profile. The driver now declines the first-launch default-editor offer and verifies the saved choice before opening File. All seven installed scenarios and fresh package qualification remain required. Unreleased.

**2026-12-20 0.5.0 production recheck.** [PR #66](https://github.com/Deftr0y/PeerBrush/pull/66) passed [all six checks](https://github.com/Deftr0y/PeerBrush/actions/runs/50633223026) at `78571b16` (Windows 20, Ubuntu 30, macOS 10 selected cases). Verified all five checksums and the 13 installed Ubuntu captures. [Production build](https://github.com/Deftr0y/PeerBrush/actions/runs/50638528716) at `b4f54ece` passed the two Windows clipboard cases. Ubuntu could not retrieve the historical upgrade inputs. On macOS the signed 0.5.0 test feed still pointed to a 0.4.0 DMG. The corrected fixture checks rejection of that mismatch and acceptance of a matching 0.5.0 URL. A fresh three-platform build, native qualification and publication remain pending.

**2026-12-20 · 0.5.0 desktop qualification · In progress.** [Run 48973917936](https://github.com/Deftr0y/PeerBrush/actions/runs/48973917936) passed all six jobs for `2dd1d3e0` (PR merge `fdddcbc1`). Verified the five checksums and source of [the candidate bundle](https://github.com/Deftr0y/PeerBrush/actions/runs/48973917936/artifacts/16618058985) and the Ubuntu installed captures, including restart. Windows x64, macOS arm64 and Linux x64 archives remain unsigned. The DEB uses a test identity. New Windows and Ubuntu checks cover simultaneous import choices (PB-079), nested and locked folder drops (PB-029), mask nudging and rename focus (PB-004) and full-resolution preview refinement (PB-157). The installed Ubuntu check compares a keyboard move and undo against 16-bit pixels. These additional checks, signed builds, installed upgrades and public release remain pending.

**2026-12-12 · Prepare and publish 0.5.0 · In progress.** Complete the [15 owner checks](#05-owner-checklist) and release through [PR #66](https://github.com/Deftr0y/PeerBrush/pull/66). [0.30.1](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1) at `2ea41951` remains the latest public release. The [draft notes](docs/release-0.5.0.md) cover the one-time macOS upgrade and the [PB-108](#pb-108) and [PB-046](#pb-046) changes. Reviewed draft SHA-256 `72136425746a16e19ae6cfe2426be47e7a28658184a34b77bc31a10332812a01`.

- **2026-12-12 · [9c989898](https://github.com/Deftr0y/PeerBrush/actions/runs/48969884887).** All three platforms passed ten essentials. Windows and macOS packaged successfully. [Windows recovery](#pb-080) and all ten focused Ubuntu checks passed. The [installed Linux restart](#pb-079) failed and cross-platform inspection was skipped. The next revision selects eleven focused Ubuntu cases including the startup queue check. The original GUI timeout, restart and native pixel comparisons remain unchanged. [PR #66](https://github.com/Deftr0y/PeerBrush/pull/66) tracks the exact build and remaining acceptance.
- **2026-12-12 · [3a419caa](https://github.com/Deftr0y/PeerBrush/actions/runs/48965334043).** [Ubuntu](https://github.com/Deftr0y/PeerBrush/actions/runs/48965334043/job/150603750000) passed ten essentials, nine focused checks, installation and restart. Verified all 13 captures and matched binary and source hashes to PR merge `3569661a`. [Portable Linux ZIP](https://github.com/Deftr0y/PeerBrush/actions/runs/48965334043/artifacts/16614261861) SHA-256 `b745a60ddf7cc0fb0ce968e6e2de22b42b1e8aca1d62450ae8b0307632200a6f`. Ubuntu 26.04 x86_64 virtual desktop with disposable profiles confirmed [31-layer editing](#pb-046) and [masked Stroke PSD reopen](#pb-136) at both depths, [contextual creation](#pb-049), [AI status switching](#pb-002), scoped edits, normal release, five-minute expiry, [takeover and explicit locks](#pb-069). Windows passed the essentials but [PB-080](#pb-080) blocked promotion. Source selection found all ten Ubuntu rechecks and the Windows recovery case for the repair. [PR #66](https://github.com/Deftr0y/PeerBrush/pull/66) carries the exact candidate result.
- **2026-12-12 · [50c8e855](https://github.com/Deftr0y/PeerBrush/actions/runs/48960966184).** The [Ubuntu build](https://github.com/Deftr0y/PeerBrush/actions/runs/48960966184/job/150589896792) passed ten essentials, eight rechecks and installed launch and restart for four 8/16-bit PSD/PSB projects. Reviewed twelve captures and verified the source and executable against the [Linux artifact](https://github.com/Deftr0y/PeerBrush/actions/runs/48960966184/artifacts/16612138264) from PR merge `36e32979`. Portable ZIP SHA-256 `ee81e40b839a5bcfa9e6b9b7c71cb24d0569fcea1e6ba17a2b9ae6cf29380b53`. Desktop checks referencing this build used Ubuntu 26.04 x86_64, X11 virtual display and disposable profiles. [Windows recovery](#pb-080) blocked promotion. Source selection now covers nine Ubuntu and one Windows recheck. [PR #66](https://github.com/Deftr0y/PeerBrush/pull/66) tracks the next exact revision.
- The initial Linux x86_64 selector check at `5a15815b` found all ten essential tests and six candidate-specific regression cases including [PB-046](#pb-046) row selection. No application tests ran in that source check. The PR runs the existing three-platform gate once and adds only the focused 0.5 rechecks on Ubuntu. Native desktop acceptance, exact production packages, Store certification, macOS signing and notarization, Linux installation, public downloads and site verification remain pending.
- **Linux desktop, 2026-12-12.** [PR build 48955468855](https://github.com/Deftr0y/PeerBrush/actions/runs/48955468855) completed Windows and Ubuntu packaging for 0.5.0 `5a15815b`. On Ubuntu 26.04 x86_64, checked the [Linux artifact](https://github.com/Deftr0y/PeerBrush/actions/runs/48955468855/artifacts/16610344321) digest, embedded source and executable against the exact PR merge `192ce9bd`. Portable ZIP SHA-256 `7984af2828e92f8f2defa59ce648818b3a6d4a4b8e8e5a5a626b82a9ffd8d304`. Private virtual display and new temporary profiles. [Folder creation](#pb-049) worked, [Undo](#pb-046) and [Save](#pb-138) hit contention, and [native autosave](#pb-080) was unavailable. The same editor source is in [`ad29f334`](https://github.com/Deftr0y/PeerBrush/actions/runs/48959253054). The following candidate additionally checks the inventory lock and layered 16-bit recovery on Ubuntu and native checkpoint rotation on Windows. All nine focused test names were found in source.
- **macOS image detach, 2026-12-12.** [Run 48955468855](https://github.com/Deftr0y/PeerBrush/actions/runs/48955468855) at `5a15815b` passed the ten essentials on Windows and Ubuntu, plus [six Ubuntu rechecks](#pb-046). The [macOS 26 job](https://github.com/Deftr0y/PeerBrush/actions/runs/48955468855/job/150572385126) passed both first-launch checks but failed the synthetic installer check when `hdiutil detach` returned 16 after Finder layout. Release blocked. Layout, read-only inspection and upgrade checks now retry a busy device twice, each time rechecking the image and device. No force detach or cleanup of a retained mount.
- Linux x86_64 synthetic detach checks passed for a busy device, identity change, retry exhaustion, partial attach, retained mount, exact whole-device selection, ambiguous inventory and payload validation (four `ImageRoundTrip` and three targeted `FinalImage` cases). One fixture first rejected a temporary directory inside a Git boundary and passed in an isolated directory. Native macOS recheck required.
- **Release blocked, 2026-12-12.** [Ubuntu job 150561830612](https://github.com/Deftr0y/PeerBrush/actions/runs/48952169912/job/150561830612) at `4bb1ab3d` passed the ten essentials, Ctrl+J, composition parity and draft cache checks. The [PB-046](#pb-046) native forest and tracked clipboard cases failed. The resident preview keeps its revision while the prepared native edit advances once. Pasting 31 rows onto a top-level paint layer in a 32-row document also adds a destination folder (64 rows). Updated the expected revision and count, asserted both parent relationships, and retained the pixel, metadata and undo checks. The next candidate must pass both cases and the layer-name regression. Failed checks now report the source line of a Rust panic without publishing raw test logs.
- **Unsigned upgrade fixture.** Linux x86_64 at `76a554f2` derived an isolated 0.29.99 checkout with the reviewed patch. Both source inventories passed the 2,926-entry package policy.
- **macOS upgrade preflight, 2026-12-12.** The 0.5.0 version and package source policy passed at `4bb1ab3d` (2,926 entries). [PR check 48952169912](https://github.com/Deftr0y/PeerBrush/actions/runs/48952169912) tracks that revision. A separate unsigned preflight found the upgrade target and private starting-build patch still pinned to 0.4.0. The patch failed for both Cargo files. Updated the target to 0.5.0 and pinned the reviewed patch for the isolated 0.29.99 starting build. Historical records remain bound to their own commit, version, hashes and run.
- Linux x86_64 source checks passed for the corrected five-file patch (`git apply --check --whitespace=error`), both targeted `InstalledSparkleReceipt` tests, the draft notes digest, and upgrade ordering from 0.30.1. The package mappings are MSIX `2.5.0.0`, Debian `1:0.5.0-1` and macOS bundle `1.5.0`. The source archive instructions now identify the pinned compiler and JPEG XL build helper. A signed two-version exercise on macOS remains required.

### PB-155

**Per-user persistent settings and migration · Later · priority high · Implemented / verification pending**

Per-user preferences preservation shipped in v0.30.0. Qualify remaining legacy migration, invalid data, backup/retry, uninstall retention and package upgrade on native installs. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L516) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-158

**Scoop, Homebrew, apt and Nix distribution ([GitHub #59](https://github.com/Deftr0y/PeerBrush/issues/59)) · Later · priority existing queue · In progress**

Verify Scoop, Homebrew, signed apt and Nix separately for immutable download, install, upgrade, launch/MCP, uninstall and settings preservation. Close [GitHub #59](https://github.com/Deftr0y/PeerBrush/issues/59) only after actual publication and native readback. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L464)

### PB-023

**Reliable keyboard shortcuts across keyboard layouts and control focus · Later · priority existing queue · In progress**

Replay shortcuts when switching English/Hebrew keyboard layouts and with ordinary control focus. Confirm text stays isolated and actions trigger once. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L565)

### PB-043

**Reliable local MCP registration, discovery and connection for smaller models · Later · priority existing queue · In progress**

Verify registration, discovery and real MCP connection with smaller or less capable clients. Preserve user settings and redacted diagnostics. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L567)

### PB-066

**Non-destructive text fields/layers, installed fonts and editable vector shapes · Later · priority existing queue · In progress**

Verify installed fonts and fallback/replacement, editable text and vector sources, preview and exact native save/undo in representative native sessions. Coordinate direct text editing with PB-161. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L568)

### PB-068

**Large-document handling up to 16000 × 16000 pixels · Later · priority existing queue · In progress**

Qualify 16000 × 16000 native source handling across supported platforms, precision and commands. Expand beyond the earlier Windows sparse exports and dense single-layer PSB round trip. The owner recovery regression is PB-080. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L569)

### PB-070

**Color management and stronger Photoshop fidelity · Later · priority after canvas/tablet · In progress**

Exercise receiving-application and production color-profile/compositing round trips for the supported subset and explicit protection for unsupported data. Own the remaining receiving check for PB-118. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L570)

### PB-072

**General brush improvements, preset library and canvas/tablet ergonomics · Later · priority after recovery · Implemented / verification pending**

Verify real tablet and eraser-end input, calibration and brush ergonomics; do not infer hardware acceptance from offscreen output. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L571)

### PB-106

**Improve effects-stack UI/UX · Later · priority existing queue · Implemented / verification pending**

Verify the native effects inspector, held previews, focus, removal and guarded prefix bake. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L572)

### PB-133

**Cut selected content from the original layer and paste onto a new layer · Later · priority existing queue · Implemented / verification pending**

Verify real native clipboard transport for selected Cut and Paste, exact coverage/origin and failure safety. Coordinate selected pixels with PB-110. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L574)

### PB-141

**Use system fonts for multilingual UI and reduce package size · Later · priority existing queue · Implemented / verification pending**

Verify installed system font selection and multilingual filenames on macOS/Linux and retain Windows and size evidence. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L578)

### PB-142

**Slightly reduce slider sensitivity for more precise adjustments · Later · priority existing queue · Implemented / verification pending**

Verify fine sensitivity and full-range reachability in native controls with precise entry and live preview. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L579)

### PB-143

**JPEG XL (.jxl) opening, import and export · Later · priority existing queue · Implemented / verification pending**

Native-depth JPEG XL export shipped in v0.30.0. Qualify remaining Open/import/export and representative native 8/16-bit, transparent and unsupported-format cases. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L580) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-144

**Complete WebP support with image export · Later · priority existing queue · Implemented / verification pending**

Lossless WebP export shipped in v0.30.0. Verify remaining cross-platform/receiving checks, alpha, animated frame selection and explicit 8-bit output for 16-bit sources. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L581) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-148

**In-app Info section with the installed version · Later · priority existing queue · Implemented / verification pending**

Version/source information shipped in v0.30.0. Verify installed and prerelease presentation across supported platforms. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L582) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-149

**Visually connected main-menu buttons · Later · priority existing queue · Implemented / verification pending**

Windows development presentation checked. Verify connected menu focus, accessibility and native interaction on remaining platforms. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L583)

### PB-150

**Cohesive, polished popup messages · Later · priority existing queue · Implemented / verification pending**

Verify popup readability, safe/default actions and focus at native window sizes and display scaling. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L584)

### PB-151

**Suggest clipboard image dimensions for a new canvas · Later · priority existing queue · Implemented / verification pending**

Clipboard-size suggestions shipped in v0.30.0. Finish remaining native clipboard checks including invalid clipboard input and manual overrides. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L585) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-152

**Link or unlink layer masks and content for transforms · Later · priority existing queue · Implemented / verification pending**

Linked and independent mask transforms shipped in v0.30.0. Verify receiving-editor agreement for standard PSD/PSB state and exact reopen. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L586) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-153

**Photoshop-style Ctrl/Cmd+T unified Free Transform, including Warp · Later · priority existing queue · In progress**

Free Transform and nine-point Warp shipped in v0.30.0. Finish native coverage of newer Distort, Perspective, presets and editable text interactions. PB-004 owns the 0.5 keyboard-nudge check. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L587) · [v0.30.0 release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)

### PB-156

**Ctrl+E selects the Eraser · Later · priority existing queue · Implemented / verification pending**

Verified but unreleased on the earlier Windows 0.4 development build for Ctrl+E Eraser. Check remaining platforms, focus, layout changes and preservation of custom bindings. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L462)

### PB-159

**Start canvas tools in the surrounding workspace · Later · priority existing queue · Implemented / verification pending**

Verify remaining gray-workspace starts across supported paint/drawing/selection/fill tools, platform input, clipping and cancellation. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L559)

### PB-160

**Photographic whole-image filter thumbnails and a single Canvas view popup · Later · priority existing queue · Implemented / verification pending**

Earlier Windows development evidence covers photographic preset thumbnails and the Canvas popup. Recheck the draft comparisons, cache changes, canvas output and broader native behavior. PB-081 retains the historical filter-library implementation. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L560)

### PB-161

**Direct canvas text editing and Free Transform · Later · priority existing queue · Implemented / verification pending**

Verify in-canvas text editing, caret, sizing/reflow under transforms, installed font behavior and rotation/scale. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L561)

### PB-162

**Settings controls suited to their values · Later · priority existing queue · In progress**

Qualify accessible controls and their actual continuous preview across color, icons, angles, pressure, gradients and style comparisons. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L562)

### PB-163

**Shift+D Duplicate with Transform · Later · priority existing queue · Implemented / verification pending**

Earlier Windows and native8/16 development checks exist. Verify latest Shift+D selected copy transforms, repeated offsets, editable text, active roots and undo/redo on native builds. [Historical criteria and evidence](https://github.com/Deftr0y/PeerBrush/blob/15da63fe42a821eabd805f33bcc49fcaa9f54260/FOLLOWUPS.MD#L563)

### PB-164

**Adjustment layer naming and a distinct layer-stack icon · Later · priority higher refinement · Implemented / verification pending**

Verify Adjustment layer naming and the distinct normal/drag icon, with explicit names preserved across UI/MCP/CLI, no unused color thumbnail, and ordinary mask thumbnails. [Implementation](docs/release-0.5.0.md) · [Layer panel](src/ui.rs)

### PB-165

**Layer color labels from the right-click menu · Later · priority higher refinement · Implemented / verification pending**

Verify the layer-context presets, Cyan and Custom picker on paint, folders and adjustments. Check saved/reopened color data, duplication, native picker and distinct blue AI styling, undo and reservations. [Implementation](docs/release-0.5.0.md) · [Layer color handling](src/engine.rs)

## Shipped slices and other decisions

- **Shipped in v0.30.1.** Standard installers (PB-145) and default-editor choice (PB-146) on macOS Apple silicon DMG, Ubuntu 24.04 amd64 DEB and Windows Microsoft Store build 1.30.1.0. The release records those slices. [v0.30.1 assets and notes](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.1)
- **Shipped in v0.30.0.** Installed fonts (PB-066), JPEG XL and WebP export (PB-143/PB-144), version/source information (PB-148), clipboard canvas sizing (PB-151), linked masks and basic Free Transform/Grid Warp (PB-152/PB-153), per-user preferences (PB-155), and the documented 16-bit Photoshop output correction (PB-122). macOS Apple silicon and Ubuntu 24.04 amd64 assets are attached to the tag. Windows delivery is through the Microsoft Store; the v0.30.1 release provides the explicitly confirmed live Store package version. [v0.30.0 assets and notes](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.30.0)
- **PB-074 shipped** in [v0.1.4 for Windows x64](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.1.4). **PB-103 shipped** in [v0.2 for Windows x64, macOS Apple silicon and Linux x64](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.2). Its historical signing scope was deferred.
- **PB-118.** Earlier production export implementation and verification remain in the historical record. Its open receiving-editor work maps to [PB-070](#pb-070).
- **PB-042 deferred.** Keep the existing historical logo/design record. The separate November 16 logo change was withdrawn and has no active item.
- **PB-139 deferred.** Retain archival review and approval evidence. Historical maintenance does not authorize destructive work. [Corrections record](docs/release-packaging-corrections.md)
- **PB-105 and PB-140 completed historical decisions.** Keep the completed limit investigation and README attribution decision. Large-document engineering remains PB-068. [Limit investigation](docs/large-document-investigation.md) · [README](README.md)
- **PB-081.** The full-image filter library has earlier implementation and rendered verification. Keep the newer thumbnail and native inspection work in [PB-160](#pb-160). Favorites, recents and reusable stacks remain historical ideas.

## Old-to-new mapping

- **Same ID in 0.5:** PB-002, PB-004, PB-014, PB-029, PB-046, PB-049, PB-069, PB-079, PB-080, PB-136, PB-138, PB-157. PB-100 remains the earlier reservation-status evidence.
- **Same ID in Later:** PB-023, PB-043, PB-066, PB-068, PB-070, PB-072, PB-106, PB-108, PB-110, PB-122, PB-133, PB-141, PB-142, PB-143, PB-144, PB-145, PB-146, PB-147, PB-148, PB-149, PB-150, PB-151, PB-152, PB-153, PB-154, PB-155, PB-156, PB-158, PB-159, PB-160, PB-161, PB-162, PB-163, PB-164, PB-165. PB-164 and PB-165 retain the IDs assigned in the 0.5 source after two older draft labels collided with the established PB-104 and PB-105 records.
- **Preceding release or completed/deferred decision:** PB-042, PB-074, PB-103, PB-105, PB-139, PB-140. See the decisions above.
- **Remaining acceptance combined:** PB-118 → PB-070. PB-136 remains the single 0.5 Stroke ticket, with authored-style import under PB-122.
- **Historical transform implementation retained:** PB-067 preserves the verified non-destructive transform work, originally priority 5.
- **Historical records retained in place:** PB-001, PB-003, PB-005, PB-006, PB-007, PB-008, PB-009, PB-010, PB-011, PB-012, PB-013, PB-015, PB-016, PB-017, PB-018, PB-019, PB-020, PB-021, PB-022, PB-024, PB-025, PB-026, PB-027, PB-028, PB-030, PB-031, PB-032, PB-033, PB-034, PB-035, PB-036, PB-037, PB-038, PB-039, PB-040, PB-041, PB-044, PB-045, PB-047, PB-048, PB-050, PB-051, PB-052, PB-053, PB-054, PB-055, PB-056, PB-057, PB-058, PB-059, PB-060, PB-061, PB-062, PB-063, PB-064, PB-065, PB-071, PB-073, PB-075, PB-076, PB-077, PB-078, PB-081, PB-082, PB-083, PB-084, PB-085, PB-086, PB-087, PB-088, PB-089, PB-090, PB-091, PB-092, PB-093, PB-094, PB-095, PB-096, PB-097, PB-098, PB-099, PB-100, PB-101, PB-102, PB-104, PB-107, PB-109, PB-111, PB-112, PB-113, PB-114, PB-115, PB-116, PB-117, PB-119, PB-120, PB-121, PB-123, PB-124, PB-125, PB-126, PB-127, PB-128, PB-129, PB-130, PB-131, PB-132, PB-134, PB-135, PB-137. Their old implementation and verification wording remains evidence for the recorded checkpoint. Use a matching tag and platform record for any new shipment claim.

The mapping accounts for all 165 distinct PB IDs in the compared repo backlog and local 0.5 source. PB-122 had two legacy scopes and now has one canonical entry. The intake table accounts for all 15 numbered checks. Reconciliation is limited to the repository records.
