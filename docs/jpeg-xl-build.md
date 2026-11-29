# JPEG XL build inputs (unreleased)

The JPEG XL codec uses GPL-compatible jpegxl-sys 0.13.0 with libjxl 0.12.0,
statically built from the full corresponding source in vendor/jpegxl-src.
The original jpegxl-src0.12.0 crate SHA256 is
`06f56a51e36f688517deebb0b7c10a11c598476936838938495c93764696180a`.
Its small build-helper patch selects committed native source, honors Cargo's
positive job count and permits the explicit Ninja/clang-cl generator route;
codec algorithms and native static/CRT definitions are unchanged.
Rust 1.92.0 is selected by rust-toolchain.toml. Existing installations of an
older Rust toolchain cannot compile these dependencies; select the committed
toolchain without changing another project's default.

Native builds require Clang, CMake and Ninja, plus the ordinary platform SDK
and C++ runtime. The candidate CI setup uses the tools already installed on
the hosted runner and checks their exact reviewed versions before configure;
it never downloads a latest compiler as a fallback. A moving runner-image
update can require a reviewed version-list adjustment. The initial native
matrix has not yet qualified this integration.

On Windows initialize the existing Visual Studio C++ developer environment
for amd64, use clang-cl for CC/CXX and CMAKE_GENERATOR=Ninja. This does not
require adding the VS ClangCL workload when a standalone reviewed clang-cl
already exists. On Linux use clang-18/clang++-18 and Ninja. On macOS use the
Xcode compiler/SDK and Ninja; retain MACOSX_DEPLOYMENT_TARGET=11.0. Standard
Cargo builds need these process-local variables set before compilation.
The Windows workflows capture the absolute clang-cl, CMake and Ninja executable
paths before starting DevShell and pass all three with --selected-clang-cl,
--selected-cmake and --selected-ninja. The explicit Application command filter
can enumerate multiple PATH matches; -TotalCount 1 keeps the first executable
in execution-precedence order, so an array cannot become extra native arguments.
Hosted workflows then replace the clang-cl selection with the absolute
`VC\Tools\Llvm\x64\bin\clang-cl.exe` from the same Visual Studio installation,
because MSVC 14.52's STL rejects Clang older than 22 (STL1000).
Qualification uses those exact files after
the SDK changes PATH. Partial or relative selections are rejected. CC/CXX and
CMAKE retain the selected executables; the process-local CMAKE_MAKE_PROGRAM is
also passed as an explicit CMake cache definition by the vendored helper, so
native build-tool discovery cannot select another Ninja. A later release-build
qualification on every platform rechecks the complete exported CC/CXX, CMAKE
and CMAKE_MAKE_PROGRAM tuple, including separate C and C++ compiler paths on
Linux and macOS. Without a complete tuple, all tools are selected afresh through
PATH; partial inherited values are never mixed with discovered selections.
No version fallback is added. Tool selection validates the selected file and preserves its absolute launch path when invoking/exporting it, including symbolic compiler-driver aliases. Resolving a C++ driver alias to its shared underlying binary can change driver mode or wrapper behavior; canonical target names do not replace the selected launch name. POSIX alias regression source is prepared, with native execution still pending.
`python scripts/jxl_build.py` reports whether the installed tool versions are
the reviewed versions. `python scripts/jxl_build.py -- run --locked -- --state-dir .runtime` selects them for a child
Cargo command without changing the calling shell; use test/check/build/clippy
similarly. The Windows scripts/dev.ps1 wrapper uses that same route;
 `scripts/build_release.py` performs the same selection for its
child Cargo release build. CI exports only named build environment values.

Use `cargo build --locked --jobs 2` or CARGO_BUILD_JOBS=2 for the initial bounded build. The
vendored helper uses the positive Cargo NUM_JOBS value for native parallelism
as well. Native source is always selected relative to the committed vendored
manifest. DEP_JXL_PATH and DEP_JXL_LIB overrides are rejected by the supported
release build route; do not substitute an external source tree or system JXL.

All native source/build files and the toolchain file must appear in the
corresponding-source manifest. The vendored helper retains its root BSD
notice and GPL source header; packages include the GPL text and exact nested
libjxl, Highway, Brotli and skcms notices. Full corresponding source contains
additional upstream source notices. No external compiler/tool archive is an
application source asset or runtime dependency.

Static JXL linkage does not mean every C++ runtime is static. Linux links the
system libstdc++, macOS the system libc++, and Windows retains the existing
normal Rust/MSVC runtime policy with native JXL built /MT. Inspect the actual
packaged executable dependencies and minimum OS version; never ship private
development DLLs or debug runtimes. Release path remapping covers native
source/macro paths alongside Rust, and the existing binary privacy check must
still pass. Clean installed-runtime and native 8/16-bit codec acceptance are
required before calling a platform build ready.

The original crate includes three generated CTest scheduling-cache ZIPs,
not compiler source. They are omitted while all native/build source and
licenses remain. BUILD_TESTING and native tools are disabled. Exact omissions:

- `libjxl/tools/scripts/test_cost-x64.zip` (75116 bytes), SHA256 `d3129b959d26cae5482fb9de6427d2de958107044fb11ffc920196136ed24db1`
- `libjxl/tools/scripts/test_cost-i386.zip` (74941 bytes), SHA256 `f23d5e567874bfd19f89296e7382ad1bab08c6492db1629f638f7f6ce570d4d7`
- `libjxl/tools/scripts/test_cost-armhf.zip` (70763 bytes), SHA256 `a51c4b2624b5d0b25d472db7b6ff408df568074c28dfd7b491f9183185e721e1`

Integration codec tests launch the application worker in the matching Cargo profile directory. Run `python scripts/jxl_build.py -- build --locked --bin peerbrush` before the corresponding test command. The development test helper and all current native CI callers do so. Installed launches use their exact current executable, including renamed installations; no PATH-selected or configurable worker executable is accepted.

The reviewed hosted-tool versions come from GitHub's official [Windows 2025](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md), [Ubuntu 24.04](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2404-Readme.md) and [macOS 26](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-Readme.md) inventories. Their presence is not a successful PeerBrush native build; CI must establish that separately.

[Candidate run 39495431220](https://github.com/Deftr0y/PeerBrush/actions/runs/39495431220)
used Windows VS2026 image `20261007.264.1` and macOS ARM64 image `20261013.0424.1`.
Their fixed official inventories ([Windows](https://github.com/actions/runner-images/blob/aee0669dd04510a11756664eb77f5630debabed3/images/windows/Windows2025-VS2026-Readme.md),
[macOS](https://github.com/actions/runner-images/blob/49bfbe040355338053d9ef330e4e7a1190c59714/images/macos/macos-26-arm64-Readme.md))
list CMake `4.4.4` and Ninja `1.13.2`, with LLVM `20.1.8` on Windows and
Clang/LLVM `21.0.0` on macOS. Both platform selectors include that exact CMake
version alongside previously reviewed versions. Both jobs stopped during tool
qualification before compiling PeerBrush; their errors did not report the selected
numeric version. Rejected versions now report only a bounded numeric candidate,
with no tool path or raw output. A subsequent native run must confirm the selected
versions and successful compilation and acceptance tests; the inventories alone
do not establish build compatibility.

CI647's Windows job selected the official VS2026 image `20261030.294.1` and
stopped before compilation because it contains CMake `4.4.5`. The
[fixed image inventory](https://github.com/actions/runner-images/blob/win25-vs2026/20261030.294/images/windows/Windows2025-VS2026-Readme.md)
confirms that version, LLVM `20.1.8` and Ninja `1.13.2`.
[Kitware's patch notes](https://cmake.org/cmake/help/v4.4/release/4.4.html)
report no documented feature/interface changes for 4.4.4/4.4.5. Windows now
accepts exactly `4.4.5` alongside its previous reviewed versions; other platform
allowlists, suffix refusal and all build/acceptance checks remain unchanged.
This source review is not native build qualification; new exact-head CI must
establish compilation and codec/application acceptance. No tool is downloaded.

The 0.5 release gate's Windows job selected VS2026 image `20261116.315.1`,
which contains CMake `4.5.0`, and stopped before compilation. Its
[fixed image inventory](https://github.com/actions/runner-images/blob/win25-vs2026/20261116.315/images/windows/Windows2025-VS2026-Readme.md)
lists CMake `4.5.0`, LLVM `20.1.8` and Ninja `1.13.2`.
[Kitware's 4.5 notes](https://cmake.org/cmake/help/v4.5/release/4.5.html)
remove only the Visual Studio 2015 generator and list no change to
`cmake_minimum_required` compatibility, clang-cl/MSVC handling or compile flags;
this build uses Ninja. Windows now also accepts exactly `4.5.0`. As before,
this source review is not native build qualification; exact-head CI must
establish compilation and codec/application acceptance.

That run failed for a different reason. Image `20261116.315.1` also moved
Visual Studio from 18.11 to 18.12, whose MSVC 14.52 STL requires Clang 22
([STL1000 check](https://github.com/microsoft/STL/blob/main/stl/inc/yvals_core.h)).
The standalone LLVM `20.1.8` therefore failed the first C++ configure probe
(libjxl `FindAtomics`, "Neither lock free instructions nor -latomic found").
The Windows workflows now select Visual Studio's bundled clang-cl and Windows
accepts Clang `22.1.3`, the version the STL changelog lists for this toolset.
The image inventory lists the component but not its compiler version, so the
qualification step must confirm it. macOS image `20261117.0516` likewise ships
CMake `4.5.0` with Clang `21.0.0` and Ninja `1.13.2`
([inventory](https://github.com/actions/runner-images/blob/macos-26-arm64/20261117.0516/images/macos/macos-26-arm64-Readme.md));
macOS now also accepts exactly `4.5.0`. Exact-head CI must still establish
compilation and codec/application acceptance.

macOS image `20261123.0526.1` then moved to CMake `4.5.1`, still with Clang
`21.0.0` and Ninja `1.13.2`
([inventory](https://github.com/actions/runner-images/blob/macos-26-arm64/20261123.0526/images/macos/macos-26-arm64-Readme.md)).
[Kitware's 4.5.1 notes](https://cmake.org/cmake/help/v4.5/release/4.5.html)
only revert a `FindCUDAToolkit` target change, which this build does not use.
macOS now also accepts exactly `4.5.1`.

The macOS 15 Apple Silicon upgrade test uses Apple Clang 17.0.0, CMake 4.4.4
and Ninja 1.13.2 from its [hosted image](https://github.com/actions/runner-images/blob/macos-15-arm64/20261028.0489/images/macos/macos-15-arm64-Readme.md).
The macOS 26 release producer still requires Clang 21.0.0.

## Native import row transport (unreleased)

Native import uses the existing worker executable, process protection and PBJXL001 handshake, with an optional inspected `Info` on Decode requests. Inspect still forbids supplied dimensions; legacy Decode requests retain their existing behavior. A supplied Decode shape is checked in the child at BASIC_INFO before output storage is allocated, and again in the parent's response validator. No in-process file-data decode fallback is introduced.

The supervisor now accepts bounded source writers and row receivers as well as legacy resident buffers. Native callers hold authenticated SessionBytes throughout both inspect and decode. A row receiver writes private canonical native tiles and does not gain document publication authority. Eight-bit samples expand exactly; sixteen-bit little-endian transport words retain all bits when written to canonical big-endian rows.

Child callback allocation (512 MiB), reviewed non-callback/CMS allowance (96 MiB), encoded input, decoded output and profile storage are reserved separately. Parent parsing/transport reservations and row buffers are also separate. Source input and child output are each capped at 64 MiB in this path until incremental decoding is audited. OS process limits remain unchanged, including the documented macOS limitation.

The original stop/reaper path owns both source-session retention and child reservations. Cleanup is allowed only after known exit, including early setup failure cleanup; an uncertain stop leaves registered input and row generations inventoried for verified recovery. Existing supervisor lifecycle tests and new native row/precision/command regression source must run at the authorized release gate. Compile checks do not qualify native acceptance or a release artifact.
