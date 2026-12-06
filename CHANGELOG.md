# Changelog

Notable changes to OpenVector follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versions use [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Dates are the GitHub release publication dates in UTC.

Fork editions are numbered on their own line — **v0.1.2**, **v0.2.0** and **v0.2.1** — and sit above
the upstream releases they build on. The upstream entries below are unchanged.

## [0.2.1] - 2026-12-06

### Added

- Hairline mode for line art, ornaments and drawings, selected with `--thin-stroke` (or
  `"hairline": true` in the export options of `save_vector_file` and `export-svg`). The exporter
  estimates every region's mean ink width from its fitted area and boundary length. When the ink
  inside a hole is narrower than six source pixels, the export leaves that hole open instead of
  painting the opaque backing that suppresses seams there: on hairline artwork that backing lays a
  second, lighter copy of the stroke beside the real one, diluting the ink. Ink below 0.8 px is
  stroked up to one visible pixel with a round join, and nothing wider than that is touched.
- `AGENT_SETUP.md` now documents the mode and when to reach for it; the guide, the CLI help and
  `skills/openvector/references/cli.md` list it among the vector-output flags.

### Changed

- `--thin-stroke` selects that hairline mode. The mode adds no stroke and no backing change to
  regions that are not hairline, so thick artwork exports byte-identically: a 256 px logo and a
  256 px illustration come out exactly as before.
- The previous same-colour outline stroke — every path widened by 0.09375 user units, with no
  backing at all — stays available as the low-level `thinStroke` export option. Stored profiles,
  the desktop application and the captured `svg/pdf/eps/ai/emf` reference exports are unchanged.
- `AGENT_SETUP.md` and the README header now open with the two formats an assistant can install —
  tracing in the chat from the CLI, or an interactive mobile screen the assistant builds on top of
  the same binary — with instructions to ask the user which one is wanted first, and to ask about
  design because no UI ships in the package.

### Measured

Rendered with Skia (the Chromium rasterizer) at the source size and scored against that source,
2 vCPU, same tracing settings; ΔE00 is the CIEDE2000 mean, SSIM uses the luminance channel.

| Input | ΔE00 | SSIM | paths | KB | Time |
|---|---:|---:|---:|---:|---:|
| ornament 280 px, default | 2.226 | 0.9539 | 214 | 149.2 | 10.3 s |
| ornament 280 px, `--thin-stroke` | **1.788** | **0.9623** | 127 | **111.3** | 10.7 s |
| ornament 600 px, default | 0.909 | 0.9822 | 196 | 209.7 | 27.8 s |
| ornament 600 px, `--thin-stroke` | **0.880** | **0.9838** | 125 | **174.1** | 28.4 s |
| ornament 1206 px, default | 0.867 | 0.9698 | 223 | 301.2 | 50.3 s |
| ornament 1206 px, `--thin-stroke` | **0.849** | **0.9708** | 177 | **275.4** | 49.5 s |
| patent drawing 512 px, default | 2.406 | 0.9586 | 673 | 340.8 | 40.6 s |
| patent drawing 512 px, `--thin-stroke` | **1.963** | **0.9644** | 457 | **265.1** | 40.2 s |
| icon 48 px, default | 0.852 | 0.9887 | 11 | 3.2 | 0.19 s |
| icon 48 px, `--thin-stroke` | **0.794** | **0.9901** | 9 | **2.8** | 0.19 s |
| logo 256 px, `--thin-stroke` | 0.106 | 0.9971 | 11 | 5.1 | 1.3 s (byte-identical) |
| photo 512 px, `--thin-stroke` | 1.782 | 0.7670 | 149 | 144.1 | 1.3 s (within noise) |

The visuals were checked as PNG renders at 1× and 4×: strokes stay single-weight, hairline gaps
stay open, and the hollow interiors that lost their edge to the backing now keep it.

## [0.2.0] - 2026-12-06

### Added

- Trace contour edges on a worker pool that sizes itself to the host (`available_parallelism`),
  so a phone assistant's server, a laptop and a shared build box each get the right number of
  threads without configuration. Limit it with `OPENVECTOR_THREADS` (or `RAYON_NUM_THREADS`);
  a host with one usable CPU, and every WASI build, keeps the sequential path with no pool and
  no scheduling overhead.
- [AGENT_SETUP.md](AGENT_SETUP.md) now states the system requirements (1 vCPU / 512 MB minimum,
  4+ vCPU / 2 GB for full multithreaded speed), how to cap threads, and how to build v0.2.0.

### Changed

- The image-measurement kernel traces each region's contour on its own and merges the runs back in
  region order, which is where smoothing spends most of its time (24 s of 38 s on the 600 px
  ornament). Merging in region order keeps records, per-pixel lists and touched-pixel order
  identical, so the exported SVG is byte-for-byte what v0.1.2 produced.
- Measured on 2 vCPU: ornament 600 px 38.9 s → 29.4 s, patent drawing 512 px 54.9 s → 37.0 s,
  the mini-app's 280 px subpixel path 20.1 s → 15.4 s. Single-thread runs time the same as
  v0.1.2, and every benchmark image exports an identical file.

## [0.1.2] - 2026-12-05

### Added

- Fork edition: a header on the README that frames the engine as vectorisation from a phone.
- [AGENT_SETUP.md](AGENT_SETUP.md) for chat-based AI assistants.

## [Unreleased]

## [0.1.8] - 2026-12-01

### Added

- Add PNG-to-SVG and JPG-to-SVG guides to the website.

### Changed

- License OpenVector application code under AGPL-3.0-only.

## [0.1.7] - 2026-11-27

### Fixed

- Quit OpenVector with Cmd+Q on macOS. The app menu now includes Quit OpenVector.

## [0.1.6] - 2026-11-26

### Added

- Use the OpenVector editor in a browser at [openvector.app](https://openvector.app/).
- Add AppImage and Flatpak desktop packages for Linux amd64 and arm64. Use the file chooser to open and save host files from the Flatpak sandbox.

### Fixed

- Preserve small accent colors during automatic tracing.
- Reduce visible seams around opaque cutouts in SVG exports.

## [0.1.5] - 2026-11-24

### Added

- Include macOS Apple Silicon and Intel CLI and Node.js binaries in the npm package

### Changed

- Speed up raster-to-vector conversion during smoothing, palette assignment and contour fitting.

## [0.1.3] - 2026-11-08

### Changed

- Reduce repeated pixel work during image-based smoothing while preserving evaluation order
- Accelerate exact 5×5 and 7×7 noise reduction, contour fitting, repeated-color palette assignment, and vector-export decimal formatting

### Fixed

- Correct corrupted colors when loading 16-bit interlaced RGB and RGBA PNG images
- Preserve painted colors when refitting segmentation edits on translucent images
- Keep short pencil strokes local to their sampled pixels

The smoothing cache adds eight bytes per image pixel. No combined-release speedup
is claimed. See the [release verification and coverage limits](https://github.com/Microck/openvector/releases/tag/v0.1.3).

## [0.1.2] - 2026-11-07

### Added

- Publish the CLI and Node.js library on npm for Linux amd64/arm64 and Windows x64, requiring Node.js 22.19 or later
- Expose text-field content and selections to assistive technology, including Unicode selection positions within graphemes

Full screen-reader support and Wayland remain unverified. This version was
published with missing private captures, incomplete strict-suite validation, no
fresh Windows 10 check, and incomplete manual platform coverage. See the
[release verification details](https://github.com/Microck/openvector/releases/tag/v0.1.2).

## [0.1.1] - 2026-11-06

### Added

- Provide Developer ID-signed, notarized, and stapled macOS downloads for Apple Silicon and Intel

### Changed

- Show the OpenVector icon in Windows setup and let you choose the installation folder
- Remove the SVG dimensions note from export screens without changing exported dimensions

### Fixed

- Avoid flashing the preparation label when changing drag formats for fast exports

## [0.1.0] - 2026-11-06

### Added

- Provide Linux amd64 archives and a Windows x64 installer alongside the portable downloads

### Fixed

- Retry busy files during Windows uninstall and preserve the installation and its registration when deletion remains blocked
- Preserve unrelated files during Windows uninstall
- Identify OpenVector in EMF exports without captured application metadata
- Use the OpenVector producer field in JavaScript PDF exports, matching the native engine

macOS downloads were withheld for this version. See the
[release coverage limits](https://github.com/Microck/openvector/releases/tag/v0.1.0).

## [0.0.0] - 2026-10-29

### Added

- Trace raster images, edit palettes and segmentation, and remove backgrounds
- Export SVG, PDF, EPS, AI, DXF, and EMF, or save raster output
- Convert batches and retain advanced profiles and recent basic settings
- Provide Windows x64 and Linux ARM64 desktop downloads with matching source, license notices, checksums, and build provenance

### Fixed

- Continue Windows scrollbar paging through held-button capture transfer and stop at the pointer
- Preserve the previous image and its export state when opening another image fails

This initial desktop release did not include macOS downloads or an npm package.
Its checks did not establish full reference parity or an entirely green strict
native suite. See the [historical verification report](https://github.com/Microck/openvector/blob/v0.0.0/docs/verification.md).

[Unreleased]: https://github.com/Microck/openvector/compare/v0.1.8...HEAD
[0.1.8]: https://github.com/Microck/openvector/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/Microck/openvector/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/Microck/openvector/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/Microck/openvector/compare/v0.1.3...v0.1.5
[0.1.3]: https://github.com/Microck/openvector/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/Microck/openvector/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Microck/openvector/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Microck/openvector/compare/v0.0.0...v0.1.0
[0.0.0]: https://github.com/Microck/openvector/releases/tag/v0.0.0
