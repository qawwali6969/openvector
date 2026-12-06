# Agent setup: tracing images from a phone

This guide is for a **mobile AI assistant**: the assistant runs on a server, the person on the other
side has only a phone, and the image arrives as a photo in a chat. The assistant turns it into
vector artwork — an SVG logo, a PDF for print, an AI/EPS file for a designer, a DXF for a cutting
machine, or a cleaned-up PNG — and sends it back, so nobody needs a computer or a design app.

An assistant can install OpenVector in two formats, and they are different products: one keeps the
work in your hands, the other puts a screen in the user's. Ask which one is wanted before you
install anything — the section below spells out both. Most of this guide is the first of them, the
`openvector` command-line tool, installed from npm, driven from a shell, with no user interface at
all: no account, no MCP server, nothing for the user to open. Sections 4–10 — tracing, formats,
limits, checks, errors — apply to both formats, because a screen only drives this same binary.

Everything below was verified against **openvector 0.1.8** on Linux x64 with Node.js 22.20.0;
this fork's **v0.2.1** keeps that command surface, adds a hairline mode for line art and keeps the
multithreaded engine. Build it from source — see [System requirements](#system-requirements) and
[Building v0.2.1](#building-v021-from-source).
The deep reference for every option is the agent skill in [`skills/openvector/SKILL.md`](skills/openvector/SKILL.md);
this file is the short, practical path to a finished file.

---

## Choose the format first — ask the user

The two formats do not replace each other. Install only the one the user chose: setting up the chat
tool for someone who wanted a screen (or the reverse) leaves them with nothing they can open.

| | **Format 1 — in chat, on request** (CLI / headless) | **Format 2 — a screen on the phone** (interactive UI) |
|---|---|---|
| The user | sends a photo in the chat and asks for a vector | opens a page on the phone and works the image |
| You install | the `openvector` binary on your own host | the same binary, behind a small web server and page you write |
| You hand back | the finished SVG, PDF or PNG | a link the user opens |
| Settings chosen by | you, from what the user asked for | the user, on the screen |
| Host stays up | no — one command per image | yes — the page has to stay reachable |

### Format 1 — in chat, on request (CLI / headless)

The assistant installs the `openvector` binary on its own machine and runs it for each image that
arrives in the chat. Nothing is installed on the user's side and there is no screen: the photo comes
in, you trace it, check the file and send it back. This is the format the rest of this guide
covers, from install to a checked output file.

### Format 2 — an interactive app (mini-app, mobile web screen)

The assistant puts a light mobile interface in front of the same native binary — a small Flask or
Node server plus one HTML/JS page is enough — so the user opens it on the phone and drives the
conversion: a before/after slider, background removal, the palette (see the colours the trace found,
hide, replace or add one) and a download menu with SVG, PDF and PNG. Tracing stays inside the
`openvector` process; the page is a layer over it, not a second engine.

### No UI comes with this repository — ask about the design

The installed package contains no screen, and this edition ships no ready-made interface: the
desktop application and the browser editor in the repository are desktop tools with file dialogs,
not a phone screen, and they are not what you set up here. Format 2 is a screen you build.

So the design is the user's decision, not a default. Before building it, ask about the interface in
plain terms — light or dark, one page or a few, which controls they actually need (many people want
only the slider, background removal and a download button), and how the file should come back: a
download in the browser, the share sheet, or the chat. If they have no preference, say so, propose
one simple mobile-first layout, and show it on their phone before polishing it.

---

## 0. Short version (Format 1)

```sh
# 1. install once (needs Node.js 22.19+)
npm install -g openvector

# 2. prove it works
openvector --version          # -> 0.1.8
openvector --help

# 3. trace the image the user sent
openvector vectorize "/path/from/chat/image.png" --output /work/art/image.svg

# 4. hand the file back to the user
```

SVG is the default output. The output **suffix** picks the format (`--format` overrides it).
Nothing is uploaded anywhere: tracing runs locally in the process.

---

## 1. Requirements

| Item | Detail |
|---|---|
| Node.js | 22.19 or newer (`node --version`). |
| Disk | ~100 MB for the package, plus your images and outputs. |
| OS/arch | Linux x64/arm64, Windows x64, macOS arm64/x64. No Alpine/musl build; Windows on ARM must use x64 Node. |
| Rust, npm build tools | **Not needed** — the npm package ships prebuilt native binaries. |
| Display | Not needed for SVG/PDF/EPS/AI/DXF and raster output. Only EMF wants one (see §4). |

If Node.js is missing on the host, install it first (distro package, `nvm`, or the official tarball
from nodejs.org). A chat task needs no source build: the npm package (0.1.8, single-threaded) is
enough. Build v0.2.1 to get the multithreaded engine and the hairline export mode — see below.

## System requirements

These are for this fork's **v0.2.1**, the edition that traces on a worker pool.

| | Minimum | Recommended |
|---|---|---|
| CPU | 1 vCPU | 4+ vCPU — the more cores, the shorter the trace |
| RAM | 512 MB | 2 GB for full multithreaded tracing |
| Disk | ~100 MB for the npm package; ~2 GB for a source build (Rust `target/` included) | |
| OS/arch | Linux x64/arm64, macOS arm64/x64, Windows x64 | |
| Rust, C compiler | **Not needed** for the npm package; both needed for a source build | |

**Threads.** v0.2.1 sizes its pool from the host (`available_parallelism`) and traces each
region's contour on a worker, then merges the runs back in the original order — the export is
byte-identical to v0.1.2. On a host with a single usable CPU the engine never builds a pool and
runs the sequential path, so a 1–2 vCPU assistant loses nothing.

Take control with an environment variable:

```sh
OPENVECTOR_THREADS=2 openvector vectorize art.png --output art.svg   # cap the pool
OPENVECTOR_THREADS=1 openvector vectorize art.png --output art.svg   # sequential, smallest footprint
```

`RAYON_NUM_THREADS` is honoured when `OPENVECTOR_THREADS` is unset. Each worker keeps its own
record buffer for the regions it traced: peak RSS on the 600 px ornament measured 89 MB on 0.1.8,
96 MB with the pool and 90 MB with `OPENVECTOR_THREADS=1`, which is the reason to cap threads when
RAM, not CPU, is the limit. The variables are read per process, so a `batch` run passes them to the
workers it starts.

Measured on 2 vCPU (v0.1.2 → v0.2.0, same image, identical output): ornament 600 px 38.9 s →
29.4 s, patent drawing 512 px 54.9 s → 37.0 s, 280 px subpixel tracing 20.1 s → 15.4 s. A
single-thread run takes the same time it did before, and images whose time goes to segmentation
rather than smoothing (for example a 1200 px palette run at 2.8 s) are unchanged.

## Building v0.2.1 from source

The npm package on the registry is upstream's 0.1.8; this fork's v0.2.1 is built from its own tree.
Only the CLI crate has to be compiled for a phone assistant:

```sh
# once: Rust and a C compiler (the engine compiles zlib 1.2.3 and jpeg-6b sources)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
sudo apt-get install -y build-essential          # or the platform's C toolchain

# build and verify
git clone https://github.com/qawwali6969/openvector.git && cd openvector
cargo build --release --manifest-path rust/Cargo.toml -p openvector-cli
rust/target/release/openvector --version        # -> 0.2.1
```

`-p openvector-cli` compiles the CLI and its engine only, but Cargo still resolves the whole
workspace, which lists the desktop GUI. That resolution needs the locked crates **and Git
sources, including Zed's GPUI** (see [`docs/building.md`](docs/building.md)), so a first build
needs network access to GitHub and room for about 2 GB; the GUI itself is not built. A host that
cannot reach those sources cannot build at all — use the npm package (0.1.8, single-threaded)
there.

Copy `rust/target/release/openvector` wherever the assistant runs it; there is no installer and no
`PATH` entry.

## 2. Install and verify

```sh
npm install -g openvector        # global CLI
# or, without a global install:
npx --yes openvector@0.1.8 --version
# or, inside a project:
npm install openvector && ./node_modules/.bin/openvector --version
```

Verification is three commands, all expected to succeed:

```sh
openvector --version            # 0.1.8
openvector --help               # usage with vectorize, batch, profiles, export-*
openvector vectorize --help     # all conversion flags
```

If `openvector` is not on `PATH`, use `npx openvector ...` or `./node_modules/.bin/openvector ...`
everywhere below.

## 3. Smoke test (no assets needed)

Run this once after installing, to be sure the native engine actually loads on this host. It builds a
tiny synthetic PNG with the Python standard library (no third-party packages), traces it, and checks
the result.

```sh
mkdir -p /tmp/ov-smoke && cd /tmp/ov-smoke

python3 - <<'PY'
import struct, zlib
w = h = 256
rows = bytearray()
for y in range(h):
    rows.append(0)                                   # PNG filter byte
    for x in range(w):
        inside = (x-128)**2 + (y-128)**2 < 70**2     # red disc on white
        rows += bytes((220, 40, 40)) if inside else bytes((255, 255, 255))
def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag+data) & 0xffffffff)
open("probe.png", "wb").write(
    b"\x89PNG\r\n\x1a\n"
    + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
    + chunk(b"IDAT", zlib.compress(bytes(rows), 9))
    + chunk(b"IEND", b""))
print("probe.png written")
PY

openvector vectorize probe.png --output probe.svg && ls -l probe.svg
head -c 200 probe.svg
```

Expected: exit status 0, a non-empty `probe.svg` starting with `<?xml`, one `viewBox="0 0 256 256"`,
and two fills (`#dc2828` and `#ffffff`). It takes well under a second.

A failure here is an environment problem, not a tracing problem: `npm install` did not finish,
the platform has no native build (Alpine), or Node is older than 22.19. Fix that first.

## 4. Convert the image the user sent

The image arrives as a file in your workspace (whatever path your runtime stores chat attachments
at) or as bytes on stdin. Keep the original suffix — it feeds the image classifier — and do not
overwrite the source.

```sh
# one image, SVG (print/vector editing)
openvector vectorize /work/in/logo.png --output /work/out/logo.svg

# one image, PDF (print, e-mail, documents)
openvector vectorize /work/in/logo.png --output /work/out/logo.pdf

# bytes on stdin (runtime gives you a buffer, not a path)
cat /work/in/logo.png | openvector vectorize - --filename logo.png --output /work/out/logo.svg

# raster copy, 2x, for previews
openvector vectorize /work/in/logo.png --output /work/out/logo@2x.png --scale 2
```

Formats and when to pick them:

| Ask from the user | Command | Notes |
|---|---|---|
| "vector version", logo, icon, illustration | `--output x.svg` | Default. Editable, text-based. |
| Print, or a file anyone can open | `--output x.pdf` | Vector PDF, small. |
| Illustrator | `--output x.ai` | Real AI (PostScript) file. |
| Another designer tool | `--output x.eps` | Add `--compact` for a smaller file. |
| Laser/cutting/CAD | `--output x.dxf` | `--dxf-mode splines` (or `sparse-lines`) for smoother curves; default is dense polylines. |
| Windows metafile | `openvector export-emf` | Needs explicit device metrics; a headless chat host should offer PDF/AI instead. |
| PNG/JPEG/BMP/TIFF | `--output x.png --scale 2` | Rasterized from the fitted paths, not a resize. Non-PNG may need `--flatten`. |

Useful flags for chat work:

```sh
--shrink-source     # reduce sources above 1.6 megapixels before tracing (faster, smaller file)
--layout cutouts|stacked|grouped-cutouts   # path grouping, default grouped-cutouts
--thin-stroke       # hairline mode for line art and ornaments (see below); inspect the result
--force             # replace an existing output file (only when replacing is intended)
```

### Thin lines, ornaments and drawings

A photo of a print, an engraving, a patent drawing or an ornament is mostly **hairline ink**. The
default export draws every region as a filled outline and adds an opaque backing under each hole so
background seams do not show. Where a hole is itself hairline-thin, that backing is a second, paler
copy of the stroke, and its antialiased edge bleeds one pixel into the neighbouring ink — so curls
turn pale, gaps fill in and the drawing loses weight.

`--thin-stroke` switches to the hairline export added in v0.2.1:

- a hole whose ink is narrower than six source pixels stays open — no backing copy over the stroke;
- ink below 0.8 px is stroked up to one visible pixel with a round join, so a sub-pixel line
  neither disappears nor doubles;
- wider shapes, photos and flat logos keep the exact default output (a 256 px logo is byte-identical).

Measured on 2 vCPU, rendered with Skia at the source size (ΔE00 lower and SSIM higher is better):

| Input | Mode | ΔE00 | SSIM | Paths | SVG |
|---|---|---:|---:|---:|---:|
| ornament 280 px (phone app size) | default | 2.226 | 0.9539 | 214 | 149 KB |
| ornament 280 px | `--thin-stroke` | **1.788** | **0.9623** | 127 | **111 KB** |
| ornament 600 px | default | 0.909 | 0.9822 | 196 | 210 KB |
| ornament 600 px | `--thin-stroke` | **0.880** | **0.9838** | 125 | **174 KB** |
| patent drawing 512 px | default | 2.406 | 0.9586 | 673 | 341 KB |
| patent drawing 512 px | `--thin-stroke` | **1.963** | **0.9644** | 457 | **265 KB** |

When to use it: ornaments, filigree, engravings, line drawings, handwriting-style line art, and any
black-on-white source the phone has already scaled down. When not to: photographs, soft gradients,
and flat logos without thin ink (the mode is a no-op there but inspect the result anyway).

How to check the result before sending it: render the SVG at 1× and about 4× (`rsvg-convert`,
`resvg`, Chromium, or `cairosvg`) and look at the narrowest curls. They should be one line wide, not
two, and they should not break. The `thinStroke` export option in the low-level `export-svg` JSON
still means the old "stroke every outline by 0.09375" behaviour; do not mix the two.

## 5. Sizing: what a chat can afford

Measured on this host (Linux x64, synthetic inputs, your CPU will differ in absolute numbers):

| Input | Time | Output |
|---|---|---|
| 256 px flat artwork (smoke test) | < 1 s | ~1.2 KB SVG |
| 240–280 px illustration | 0.7–3 s | 1–7 KB SVG |
| 512 px flat shapes | ~0.3 s | 2.5 KB SVG, 2.2 KB PDF |
| 1600×1200 detailed photo-like image | minutes (≈5 min on a deliberately noisy test image) | ~1.3 MB SVG |
| 3024×4032 photo with `--shrink-source` | minutes (≈4 min) | ~1.2 MB SVG |

Practical rules:

- **Logos, icons, screenshots, flat artwork:** full size is fine, finishes in seconds, small files.
- **Photos:** downscale to a long edge of 1200–1600 px before tracing (`--shrink-source`, or with
  Pillow/ImageMagick yourself). Tracing a 12 MP photo produces a file too large to be pleasant in a
  chat and can outlast a short command timeout.
- If your runtime kills commands after a fixed number of seconds, run the conversion in the
  background and poll for the output file instead of holding one call open:

  ```sh
  nohup openvector vectorize /work/in/photo.jpg --shrink-source --output /work/out/photo.svg \
        > /work/out/convert.log 2>&1 &
  ```

- Photos also look better as **PDF** than as SVG in a chat: both are one file, but PDF viewers handle
  large path counts more gracefully than an inline SVG bubble.

## 6. Several images at once

```sh
mkdir -p /work/out/vectors
openvector batch /work/in/a.png /work/in/b.jpg /work/in/c.jpg --format svg --output-dir /work/out/vectors
```

- The export directory **must already exist**.
- `batch` defaults to **AI** and flattens transparency to white; always pass `--format` and
  `--output-dir`, and see §7 for keeping transparency.
- Existing outputs are skipped; `--overwrite replace` replaces them, `--overwrite cancel` stops at
  preflight with exit 130.
- It prints a JSON summary (`converted`, `failed`, `files[]`, `log`) and exits 1 if any file failed —
  read `files[].status`, do not assume every input was written.

## 7. Exact palette (brand colours)

`vectorize` has no colour-count or palette flags. For an exact palette, use one-input `batch` with a
settings JSON. Colours are **normalized BGRA**, not RGBA: `[b, g, r, a]` floats 0–1, opaque red is
`[0, 0, 1, 1]`.

```sh
cat > /tmp/palette.json <<'JSON'
{"advanced": true, "paletteMode": 0, "colorCount": 3, "backgroundMode": 0,
 "palette": [0.157,0.157,0.863,1.0,  0.784,0.353,0.118,1.0,  0.353,0.627,0.118,1.0]}
JSON

mkdir -p /work/out
openvector batch /work/in/logo.png --settings /tmp/palette.json --format svg --output-dir /work/out
```

Verified: the SVG fills come out exactly `#dc2828`, `#1e5ac8`, `#1ea05a` — the colours asked for.
`backgroundMode` 0 preserves transparency (1 is white, 3 automatic). Other advanced controls:
`sensitivity`, `antiAlias`, `complexity`, `minimumPixels`, `artifactRejection`, `clusterColors`,
`smoothness`, `detectCorners`, `curveComplexity`, `smoothingAntiAlias`.

## 8. Check before you send

1. **Exit status and stderr.** `0` with empty stderr means the conversion finished. Anything else:
   read stderr, do not send a partial file.
2. **The file exists and is not empty.** `ls -l` the output; a 0-byte file is a failure.
3. **The bytes match the format.** `%PDF` for PDF, `%!PS` for EPS/AI, `999\n` + `dxf` for DXF,
   `<?xml` + `<svg` for SVG, PNG/JPEG magic for raster.
4. **SVG looks structurally sane.** Paths present, a `viewBox` matching the source dimensions, fills
   limited to the palette you expected.
5. **Size is chattable.** Over ~1 MB: offer the PDF, or a downscaled/preview version, and say the
   big one exists.
6. **Dimensions.** SVG units are points (72 per inch): a 512 px image becomes a 512 pt SVG, which a
   web page renders at 683 CSS px. Say so if the user cares about display size.

Never call a result "verified" when only the syntax was checked: this checks bytes and structure, not
visual quality. If you can render the SVG/PDF, look at it before claiming it is good.

## 9. Errors you will meet

| Message / symptom | Cause | Fix |
|---|---|---|
| `Output already exists. Use --force to replace it.` | Target file written before | New path, or `--force` when replacement is intended |
| `Input and output must be different files.` | `--output` points at the source image | Different output name |
| `No such file or directory (os error 2)` | Output folder does not exist | `mkdir -p` the folder first |
| exit 1 with a decode error | Unsupported/corrupt input | Re-export the image as PNG/JPEG and retry |
| `Resource not available`/native load failure | No prebuilt binary for this platform (Alpine/musl), or Node < 22.19 | Different host or Node version |
| Very large SVG | Photo traced at full size | `--shrink-source`, downscale, fewer colours |
| Colour looks different in Illustrator | Palette supplied as RGBA | Use BGRA |

Do not invent flags: there is no `--colors`, `--quality`, `--preset`, `--recursive`, `--jobs`,
`--background`, and `vectorize` has no `--settings`.

## 10. Privacy

Tracing is local: the CLI reads the file, decodes it in memory and writes the output. It makes no
network request with the image. Keep it that way — if you move work to a remote service, that is a
new disclosure the user has not agreed to. Keep the user's images and outputs under a working
directory you clean up, and do not paste their contents into logs or messages.

## 11. Going deeper

- [`skills/openvector/SKILL.md`](skills/openvector/SKILL.md) — full agent skill: CLI routes, profiles,
  edit plans, numeric stages, reuse of fitted geometry, SVG inspection helper.
- [`docs/usage.md`](docs/usage.md) — CLI and Node API reference.
- [`docs/edits-and-tuning.md`](docs/edits-and-tuning.md) — every processing control and its effect.
- Node API (`CoreSession`, `saveVector`, `exportBitmap`, batch runner) — for programs that need
  tracing inside a longer pipeline; see `docs/usage.md`.
- Web editor (no install, runs in a browser tab, nothing uploaded): <https://openvector.app/editor/>.
