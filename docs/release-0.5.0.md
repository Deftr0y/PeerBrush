# PeerBrush 0.5.0

Published December 22, 2026. Get [Windows package 2.5.0.0](https://apps.microsoft.com/detail/9PNR6T1Q2ZL9) from Microsoft Store. The [GitHub release](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.5.0) includes the signed and notarized Apple silicon DMG, the unsigned Ubuntu 24.04 amd64 DEB, source and SHA-256 checksums.

## Upgrading from 0.30.1

Version 0.5 follows the 0.30 line. On macOS, the 0.30.1 updater cannot recognize the new numbering. Download the signed DMG from [official downloads](https://peerbrush.com/downloads.html) and replace PeerBrush in Applications. Keep a backup of important projects before upgrading.

On macOS, the native update check gets its own 30-second window after local verification. Preparing the recovery copy and checking signatures could previously leave too little time to request the update. Once an update is ready, the Sparkle updater can install it even if the editor quits unexpectedly. On normal Quit, PeerBrush lets that installation finish and checks the new editor before reopening your workspace. If an update is interrupted, PeerBrush shows the recovery choice in its own dialog. Opening the last working version keeps recovery settings separate.

## Saving, recovery and projects

- On Linux and macOS, projects using native storage still require manual saves. Save to a PSD or PSB before closing. Automatic recovery for these projects is unavailable on both platforms.
- Save offers a new editable PSD or PSB destination when previous-save storage is full. The original file and backups remain intact.
- Legacy large projects can use compressed Photoshop channels in their recovery checkpoints. Recovery retains native depth, editable layers and masks, and the current merged composite.
- Drop images on an existing project tab to import them there. A close request waits for a busy operation to settle before offering the normal unsaved-work choices.

## Editing

- Layer controls follow the selected row immediately. Creation controls are disabled while the project is busy or read-only.
- Adjustment layers have a dedicated stack icon and a consistent default name. Existing names and names supplied when creating a layer are preserved.
- Right-click a layer or folder and choose **Color** for presets or a custom RGB color. The custom picker previews the accent on the layer row and applies it with one undo step. Cyan and custom colors are preserved in PeerBrush editable sources.
- Duplicating several layers and folders keeps each copy directly above its original, including when the selection spans folders or contains clipped layers. Ctrl/Cmd+J also works after a canvas click when several layers remain selected and no pixel selection or mask is active.
- Shift-clicking layer names selects rows without letting label text replace the copied layers. Inline rename still supports text selection.
- Copy followed by Paste during a selection edit waits for the selected pixels to be copied and confirms that the clipboard still contains that copy.
- Folder icons show rendered contents. New paint layers go inside a selected folder or immediately above the selected layer in its current folder. Hidden layer rows are darker.
- Arrow keys nudge by one document pixel in Move. Rotate and Scale use fine increments, and Free Transform shows the draft before applying it.
- New Stroke effects start inside the layer boundary. Existing Stroke settings are retained.
- Live edits default to full resolution. Reduced previews are opt-in and leave the saved image at its original resolution.
- The top bar indicates active AI work. Reservations can be scoped to the layers or regions needed for the task.

## Photoshop files and responsiveness

- Opening a thumbnail while editing could interrupt Undo or Save with a busy message. Foreground operations now wait briefly for file inventory access and recheck ownership before proceeding.
- Filtered and regional previews refresh when Photoshop Fill, Blend If or channel exclusions change during a draft.
- PNG export checks for cancellation while preparing masks, effects and filters.
- The protection report identifies unsupported document-level Photoshop settings. Protected documents show the saved composite at its original precision.
- Layer thumbnails reuse the source metadata already available in the layer stack. Edits that retain the same display profile also reuse its digest.
