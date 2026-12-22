<div align="center">

<img src="assets/peerbrush-logo.png" alt="PeerBrush P" width="132" />

# PeerBrush

### You and your AI. Same canvas.

[![Build](https://github.com/Deftr0y/PeerBrush/actions/workflows/ci.yml/badge.svg)](https://github.com/Deftr0y/PeerBrush/actions/workflows/ci.yml)
[![License: GPL v3](https://img.shields.io/badge/license-GPLv3-orange.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/built_with-Rust-dea584.svg)](Cargo.toml)
[![MCP](https://img.shields.io/badge/AI_interface-MCP-5aaaff.svg)](docs/mcp.md)

[Website](https://peerbrush.com/) · [Watch the trailer](https://peerbrush.com/#demo) · [Windows Store](https://apps.microsoft.com/detail/9PNR6T1Q2ZL9) · [macOS and Linux downloads](https://peerbrush.com/#downloads) · [Published releases](https://github.com/Deftr0y/PeerBrush/releases) · [Get started](docs/getting-started.md) · [Connect your AI](docs/mcp.md) · [Development guide](docs/development-guide.md) · [Backlog](BACKLOG.md)

</div>

Paint on one layer while a connected agent works on another. You can see the agent’s edits in blue, reserve a layer or region, and take over an edit. You can also use PeerBrush on its own.

![The native PeerBrush workspace editing a mountain lake at sunset](docs/images/workspace.png)

*Native workspace with ImageGen example artwork. Ember orange marks your actions and blue marks agent activity.*

## Run PeerBrush

**[PeerBrush 0.5.0](https://github.com/Deftr0y/PeerBrush/releases/tag/v0.5.0)** is available for [Windows x64](https://apps.microsoft.com/detail/9PNR6T1Q2ZL9) and [Apple silicon Macs and Ubuntu 24.04 amd64](https://peerbrush.com/downloads.html). See the [release notes](docs/release-0.5.0.md) for changes and upgrade instructions.

**Upgrading from 0.30.1 on Mac?** Download the signed disk image and drag PeerBrush into Applications to replace your previous copy. The old updater cannot detect the new version numbering.

Start with **File → New canvas** or open an existing image. Middle-drag to pan, scroll to zoom and press **F** to frame the canvas. **W**, **E** and **R** select Move, Rotate and Scale. **Q** hides the gizmo. See [getting started](docs/getting-started.md) for shortcuts and project setup.

## A shared creative workspace

- Paint with pressure-sensitive brushes, clone or heal pixels, and refine soft selections. Hold **Alt** to sample a color and press **X** to swap colors. [Learned selection](docs/segmentation.md) is optional.
- Organize layers in folders, drag across [project tabs](docs/projects.md) and edit [text and vector shapes](docs/editable-sources.md). [Retained transforms](docs/retained-transforms.md) let you rotate and scale from the original pixels.
- Switch between **Color** and **Mask** to edit separate effect stacks. Top effects run last. Drag a setting to preview it and release to commit one change. Use [filters](docs/filters.md) to adjust the whole composite.

## Connect an AI agent

Choose **Connect AI** to configure a detected Codex, Claude Desktop, Cursor or Gemini CLI installation. Restart or reload the client. In development builds, **MCP available** means the local server is ready and **MCP connected** confirms a live connection. Choose the model in your client.

Agents can inspect a layer or crop as a PNG with document coordinates, then edit through the same commands as the desktop app. See [MCP and CLI setup](docs/mcp.md), [task review and undo](docs/collaboration.md) and [live code](docs/live-code.md).

## Status

PeerBrush is experimental. Keep a copy of important originals.

Supported 8-bit and 16-bit RGB PSD and PSB files retain native precision through editing and PSD or PNG output. Saved projects include standard raster layers, masks and a current merged composite alongside PeerBrush’s editable sources. Supported Photoshop features include raster clipping stacks, isolated and pass-through groups, and a subset of blend modes.

Unsupported Photoshop structures and profiles stay read-only. When available, an explicit flattened copy keeps the original bit depth. See [Photoshop compatibility and color profiles](docs/photoshop-fidelity.md) and [large-document limits](docs/large-documents.md) before choosing a workflow.

## Build from source

Install Rust 1.92.0 and the [native JPEG XL prerequisites](docs/jpeg-xl-build.md), then run the desktop editor from the repository root.

```sh
python scripts/jxl_build.py -- run --locked --bin peerbrush
```

The editor uses egui/eframe and wgpu. See the [development guide](docs/development-guide.md) for platform setup and release checks, [implementation notes](docs/development.md) for engine details, and the [backlog](BACKLOG.md) for outstanding work.

## License

GNU General Public License v3. See [LICENSE](LICENSE). Bundled fonts and dependencies retain their own licenses. Portable packages include source and third-party notices.

<sub>This project is developed with AI assistance.</sub>
