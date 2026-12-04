# Freally Capture

**Licence: [AGPL-3.0-only](LICENSE), dual-licensed.** Free for everyone, forever. A closed-source
commercial licence is available on request: freallyproducts@gmail.com ([License](#license-important)).

A **local-first**, **cross-platform** live-streaming & recording **studio** (OBS-class) for **Windows,
macOS, and Linux** — by [Havoc Software](https://github.com/mikesruthless12). Build a scene from sources,
compose it on the **GPU**, **record** multi-track, and **go live** — to **several platforms at once** —
all from **one clean app**. Scenes · sources · a real-time **wgpu compositor** · filters & transitions ·
**Studio Mode** · multi-track recording (hardware encoders + the **owned `freally-video`** lossless
codec) · broadcasting & **multistream** over RTMP/RTMPS/SRT/WHIP · a **virtual camera** · a **replay
buffer** · a **WebSocket remote API**. **No accounts, no telemetry, no cloud** — the only thing that
leaves your machine is the stream you chose to send.

> **Tagline:** *Record and stream like a studio — scenes, sources, multistream, one clean app.*

> **Status: stable — 1.0.0 completes the counted 100-feature roadmap (all 26 must-haves + all 74
> nice-to-haves) and caps it with the launch polish: a "Starting Soon" countdown slate with
> image/GIF/video/music backdrops, a Background Music source, a social & channels bar, a featured
> chat message banner, modal depth-of-field, and scene-history hygiene.** The engine is
> complete end to end. Real per-OS **capture** (Windows DXGI + Windows.Graphics.Capture, macOS
> ScreenCaptureKit, Linux ScreenCast portal + X11), webcams/capture cards, the **owned wgpu GPU
> compositor** (60 fps @ 1080p verified on hardware), the **owned scene/source model**, the **on-GPU
> filter chain**, and the **owned audio engine** (up to 6 tracks; **spectral denoise — no ML** — plus
> gate, compressor, limiter, EQ, gain, ducking; monitoring, push-to-talk, LUFS) are all in.
> **Recording** (0.55.0) ships the **owned `freally-video` (`.frec`) lossless codec**, per-OS
> **hardware encoders** (NVENC/Quick Sync/AMF/VAAPI/VideoToolbox) + x264/x265/AV1 fallback,
> multi-track mp4/mkv/mov/webm with splitting and pause/resume — the patent-encumbered wire codecs
> run through the **clearly-labeled, on-demand, hash-verified ffmpeg bridge** (never bundled). The
> preview **feels like OBS** (0.56.0): a **native GPU preview** with no read-back round-trip
> (DirectComposition / CAMetalLayer / X11-Vulkan; the JPEG path stays as the universal fallback, and
> covers Wayland). **Streaming** is in — single-target (0.70.0) and **simultaneous multistream**
> over RTMP/RTMPS/SRT/WHIP with a vertical 9:16 canvas, nested scenes, a replay buffer, and a
> **no-key** chat overlay (0.85.0) — plus the **extensibility surface** (0.90.0: WebSocket remote
> API, browser docks, sandboxed Lua, a plugin SDK) and **distribution** (0.95.0: a signed,
> self-hosted auto-updater, per-app audio, an NDI seam, the EULA gate). The interface speaks **18
> languages**, is keyboard-operable and screen-reader-audible, and themes light/dark/custom
> (0.96.0). The **26 CAP-M must-haves** then landed as three batches: **scene authoring &
> monitoring** (0.97.0 — undo/redo, an OBS importer, a missing-file doctor, multi-select +
> guides, a keying workbench, multiview, projectors), **broadcast safety & reliability** (0.98.0 —
> a go-live pre-flight, always-on alarms, a source-health dashboard, mid-session encoder failover,
> crash-safe recording with next-launch repair, a quit guard, a panic button, filename templates, a
> redacted diagnostics bundle), and **sources, devices & calibration** (0.99.0 — test signals, an
> A/V sync calibration workbench, timer/clock sources, text bound to a watched file, a hotkey map
> with conflict detection, mixer pan/solo/mono, deinterlacing, and camera controls with per-device
> profiles). **0.200.0** then adds two themed phases at once — **Automation** (a rules engine, macros
> with studio variables, MIDI and OSC control surfaces, hotkey chords/layers, a LAN touch panel, a
> tally-light service, PTZ camera control, and a timed show rundown — every surface sharing one fixed,
> off-by-default command allowlist) and **Capture & Device Depth** (a low-latency passthrough monitor,
> pixel-perfect scaling, punch-in zoom, auto black-bar crop, window↔app-audio auto-linking, and
> HDR→SDR tone-mapping), alongside a scene backdrop/wallpaper and true reverse media playback.
> **1.0.0 shipped the complete product**, not just the must-haves. **1.2.0** adds the last three:
> the **virtual camera**, a true **browser source**, and **game capture** via GPU hooking — all
> three Windows-first, with the macOS/Linux gaps and the not-yet-signed components stated plainly
> in [the docs](https://mikesruthless12.github.io/freally-capture/documentation.html). The planning notes kept today (the
> build-prompts guide and the handoff) are in this repository with the code, under the AGPL-3.0.
> **There are no downloads yet:** every release is a draft until its installers' third-party
> notices are checked.

> **🔒 Local-first, no account, no cloud.** Composition, recording, and streaming all run **on your
> machine**. There is **no account** (a streaming tool should never become "connect your channel"), **no
> telemetry**, and **no cloud restreaming we run** — your stream goes **direct to the platform**. The
> only network actions are the **stream targets you configure**, the opt-in **remote guests** session
> you start (invite-only P2P WebRTC — camera/mic/screen flow **directly between peers**, encrypted in
> transit; only the tiny connection handshake crosses a signaling broker, and joining is always an
> explicit click), an optional **live chat overlay** you
> point at a channel (public chat reads only — **never an API key, account, or sign-in**), an
> optional **update check**, and the on-demand download of one clearly-labeled, non-bundled component:
> **ffmpeg** (for the patent-encumbered wire codecs the platforms require). There are **no AI/ML
> features and no model downloads**. See [`PRIVACY.md`](PRIVACY.md) and
> [`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md).

## What it does

1. **Build a scene** — add sources (display, window, game, webcam, capture card, browser, media, image, **text — including text bound to a watched `.txt`/CSV/JSON file**, **timers & clocks**, **test signals**, color, audio) and arrange them on a GPU canvas (move/crop/scale/rotate), with per-source **filters** (chroma key, color correction, LUT, blur — Gaussian/directional/radial/zoom, pixelate, mask, sharpen, **freeze-frame**), a **3D perspective tilt**, scene **transitions** (cut/fade/slide/stinger/luma-wipe), and **downstream keyers** (persistent overlays on the program output).
2. **Compose** — the owned real-time **wgpu** compositor composes every source into the program frame on the GPU, with **Studio Mode** (preview/program) so you stage changes before they go live.
3. **Record** — multi-track, with your GPU's **hardware encoder** (NVENC/Quick Sync/AMF/VAAPI/VideoToolbox) + an **x264** fallback, to **mp4/mkv/mov/webm** — or in the **owned `freally-video`** codec for fully-lossless local capture, on up to **6 audio tracks**, with file splitting and a **separate-track local copy while streaming**.
4. **Go live** — broadcast over **RTMP/RTMPS/SRT/WHIP** to **Twitch / YouTube / Kick / Facebook / Trovo / custom**, with auto-reconnect and a configurable stream delay — including **multistream** to several platforms **at once**, **direct from your machine** (no restream server).
5. **Extras** — a rolling **replay buffer** with a save hotkey, a **vertical/multi-canvas** second output (recordable + streamable independently), a **live chat overlay** (YouTube/Twitch/Kick — **no key or sign-in, ever**) and **floating reactions** baked into the program, **nested scenes / source groups / per-scene audio**, stinger + luma transition packs, **recording chapter markers**, **global hotkeys** for everything (with a searchable **hotkey map** that flags conflicts), **profiles + scene collections**, a live **stats dock** (fps/dropped frames/CPU/GPU/bitrate), and a **teleprompter** — an operator dock, a stream-safe **fullscreen projector**, and LAN control — with caesura **pause chips**, a **start countdown**, **chars/sec or BPM** pacing, per-OS **read-aloud**, and **18-language ghost-text autocomplete**.
6. **Keep the show safe** — a **go-live pre-flight checklist**, always-on **safety alarms** (silent audio, clipping, a black/frozen picture, a low-disk forecast), a **source-health dashboard**, **mid-session encoder failover**, **crash-safe recording** with a next-launch repair, a **quit guard**, and a **panic button** that cuts to a privacy slate and hard-mutes everything.
7. **Calibrate the chain** — built-in **test signals** (SMPTE bars, a calibration grid, a motion sweep, a 1 kHz lineup tone, an A/V flash+beep) and a guided **A/V sync calibration workbench** that measures your camera/mic offset and applies it; plus **deinterlacing** and cross-platform **camera controls** (exposure, white balance, focus, zoom) with per-device profiles that survive hotplug.
8. **Extend it** — a password-protected **WebSocket remote-control API** (Stream Deck / Companion-style; **off by default**, loopback unless you opt into LAN), **browser docks** (chat popouts / alerts / web buttons as their own window), **sandboxed Lua scripting** (react to go-live/scene/recording events, drive the studio — no file or OS access), and a **plugin SDK** (add a source or filter without touching core).
9. **Reach further** — an OS-level **virtual camera** (your program as a webcam in Zoom/Meet/Discord/Teams), a true **browser source** (any http/https page rendered offscreen, every navigation allowlist-gated so a redirect to `file://` is cancelled), and **game capture** via an injected GPU present-hook for exclusive-fullscreen titles — strictly per-title opt-in after you accept the anti-cheat risk, degrading to Window Capture rather than crashing. Windows-first; the browser runtime is an on-demand, hash-verified component that is never bundled.

It is **OBS-class power in one clean app** — an owned GPU compositor and an owned lossless codec, fully
local and account-free, the same on all three desktop OSes, and integrated with the Freally suite.

## Relationship to Freally Snipper

Freally Capture is the **sibling** of **Freally Snipper** in the Freally suite — they share owned
technology but do different jobs:

- **[Freally Snipper](https://github.com/MikesRuthless12/freally-snipper)** = screenshots + quick screen recording + image/video **editing** (the capture-and-edit tool).
- **Freally Capture** = the **live production / streaming studio** (OBS-class): a real-time scene compositor, live broadcasting/multistream, a virtual camera, a replay buffer, and multi-track recording (the go-live tool).

They share the owned **`freally-video`** codec (Capture: lossless local recording; Snipper: default
`.fvid` record format) and overlay-object/font concepts, plus the Havoc theme and the privacy invariants
— but they are **deliberately separate, focused apps**. Capture is the dedicated, full-depth home for
live production.

## License (important)

Freally Capture is **free software** under the **GNU Affero General Public License, version 3 only**
(`AGPL-3.0-only`) — © 2026 Mike Weaver. You may run it for any purpose, study and change its source, and
share it, changed or not, as long as you pass on the same freedoms with the source; whoever lets people
use a changed version over a network offers them its source too. See [`LICENSE`](LICENSE).

**Dual licensing.** For anyone who wants to build the code into a closed-source product without the AGPL's
obligations, a commercial licence is available on request from freallyproducts@gmail.com. It covers the
author's own code only (third-party parts keep their own terms) and never the Freally name or icons. The
application itself stays free for everyone, forever.

**Earlier versions.** Every version from 2026-12-04 on is AGPL-3.0-only. Those published from 2026-12-01
until then are GPL-3.0-only and stay so; the versions released before 2026-12-01 were proprietary.

**Contributions.** Issues and ideas are welcome. Code from others can't be merged yet: the dual licence
needs the author to hold the copyright of all of it, so a contribution would first need a contributor
licence agreement ([`CONTRIBUTING.md`](CONTRIBUTING.md)).
Bundled third-party components keep their own licenses — see
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md) and [`THIRD-PARTY.md`](THIRD-PARTY.md). The name
**Freally** and the icons are not covered by the licence: a fork uses its own (see
[`TRADEMARKS.md`](TRADEMARKS.md)). The application is **free, forever — every feature, for everyone. No
paid tier, no payments, no license keys, no ads.**

## Security & privacy

**Local-first and account-free** — no accounts, no cloud, no telemetry; composition/recording/streaming
run on your machine and your stream goes direct to the platform. To report a vulnerability, see
[`SECURITY.md`](SECURITY.md) (please report **privately**, not via a public issue). The agreement shown
on first run is [`EULA.md`](EULA.md) (the GPL notice and the warranty disclaimer) and the privacy policy
is [`PRIVACY.md`](PRIVACY.md).

## Stack

> Every engine piece below is **built and shipping**: the Tauri v2 + React shell, the workspace, CI
> and packaging; per-OS capture; the wgpu compositor + GPU filters; the owned audio engine and
> mixer; multi-track recording (owned codec + hardware encoders); streaming and multistream; the
> remote API, docks, scripting and plugin SDK; and the signed self-hosted auto-updater. What
> remains before 1.0.0 is polish, not engine work.

**Tauri v2** shell + **React + TypeScript (Vite)** control UI (Havoc dark) · a **Rust** Cargo workspace
(the `src-tauri` app crate + owned crates `capture`, `compositor`, `encode`, `stream`, `audio`,
`sources`, `scene`) · the GPU compositor on **`wgpu`** · per-OS capture (**Windows** DXGI +
Windows.Graphics.Capture, **macOS** ScreenCaptureKit, **Linux** PipeWire portal + X11) · webcam via
**`nokhwa`** · audio via **`cpal`** (+ owned classic-DSP filters incl. denoise — no ML) · the **owned `freally-video`**
lossless codec · hardware encoders (**NVENC/Quick Sync/AMF/VAAPI/VideoToolbox**) + **x264** fallback · a
clearly-labeled, on-demand **ffmpeg** bridge for the patent-encumbered wire codecs · the **WebSocket
remote API** via **`tungstenite`** · the **Tauri bundler** per-OS installers.

## Free for everyone

**Everything is free.** There is no Pro tier, no payments, no license keys, no ads, and no account —
the full studio for everyone: scenes/sources/compositor, all video + audio filters, multi-track
recording (hardware encoders + `freally-video` lossless), streaming **including multistream to many
targets** and **SRT/WHIP**, the **virtual camera** (Windows in 1.2.0), Studio Mode + all transitions (including the
stinger/luma packs), the **replay buffer with presets**, **vertical/multi-canvas output**, scripting/
plugins, and **remote-control automation**.

## Requirements

- [Rust](https://rustup.rs) (stable; pinned via `rust-toolchain.toml`) + Node (for the Vite UI).
- A GPU with up-to-date drivers (the `wgpu` compositor uses the GPU; x264 CPU fallback exists).
- **Linux only** — system libraries for the GUI/webview, PipeWire capture, audio, and webcam:
  ```sh
  sudo apt-get install -y \
    pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev librsvg2-dev \
    libxcb1-dev libxrandr-dev libxkbcommon-dev libxkbcommon-x11-dev \
    libpipewire-0.3-dev libwayland-dev libegl-dev \
    libasound2-dev libpulse-dev libv4l-dev libdbus-1-dev libclang-dev \
    libudev-dev
  ```
  (`libv4l-dev` is for the webcam; `libudev-dev` is for gamepad detection (the input overlay).
  `v4l2loopback` will be needed for the **virtual camera** on Linux when that component ships —
  the Linux camera is not part of 1.2.0.)

## Build & run

```sh
# UI + Tauri app
npm install                      # install the React/Vite UI deps
npm run tauri dev                # run the studio (dev build; keeps a console for logs)
npm run tauri build              # optimized per-OS installer (Windows .exe has NO console window)
```

```sh
# Rust workspace checks (mirror CI)
cargo fmt --all -- --check                   # format check
cargo clippy --all-targets -- -D warnings    # lint (warnings = errors)
cargo test                                   # tests (incl. compositor golden frames)
```

```sh
# One command that runs the WHOLE CI suite locally, before you push
npm run ci:local                 # rustfmt · clippy · test · deny/audit · UI (prettier/eslint/i18n/
                                 # theme/vitest/build) · Playwright e2e · Tauri debug compile
npm run ci:local -- --no-e2e --no-tauri-build   # fast inner-loop subset
```

These mirror exactly what CI runs (`.github/workflows/ci.yml`) on Windows, macOS, and Linux — `npm run
ci:local` runs every job in one pass and prints a pass/fail summary, so a green run means CI will be green.

> **Windows release = GUI app, no console window.** `src-tauri/src/main.rs` keeps
> `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` and the release job builds
> `--release`, so the shipped `.exe` never pops a terminal (only *debug* builds keep the console, for
> logs).

## Packaging & releases

The Tauri bundler produces a per-OS installable artifact. Pushing a version tag triggers
[`.github/workflows/release.yml`](.github/workflows/release.yml), which builds the app on all three OSes,
packages each, and opens a **draft GitHub Release** with the downloadable installers (reviewed, then the
**agent publishes for Mike** — Mike never clicks Publish):

| OS | Produces | Notes |
|----|----------|-------|
| Windows | `.msi` / `.exe` (NSIS) | GUI app, no console window |
| macOS | `.app` / `.dmg` | **notarized**. The CoreMediaIO virtual-camera extension is its own component — **not in 1.2.0** |
| Linux | AppImage / `.deb` / `.rpm` / Flatpak | The `v4l2loopback` virtual camera is its own component — **not in 1.2.0** |

Signed/notarized installers and the **signed, self-hosted auto-updater** shipped in **0.95.0** — the
updater refuses any package it can't verify against a public key baked into the binary.

The docs site lives in [`docs/`](docs/): built by the Freally site kit (`docs/kit/`, the same
byte for byte on every Freally site — never edited here) from `docs/site.json` and `docs/src/`,
dark only, in 18 languages — Home, Features, Documentation (written in `docs/manual.md`) and
Changelog (rendered from `CHANGELOG.md`) — plus the remote guest's join page (`docs/join.html`,
its own page, with its strings in `docs/i18n/join/`). It offers no downloads.
`npm run site:build` regenerates its derived parts; `npm run site:check`, `npm run check:downloads`
and `npm run test:site` gate it (all three run in `npm run ci:local`). It is published with the
other Freally sites at `https://freallyproducts.com/freally-capture/`.

## Workspace layout

```
.
├── README.md                # this file
├── CHANGELOG.md             # Keep a Changelog
├── SECURITY.md              # security policy
├── PRIVACY.md               # privacy policy
├── EULA.md                  # first-run agreement: the GPL notice + warranty disclaimer
├── THIRD-PARTY-NOTICES.md   # bundled / downloaded / driven components
├── THIRD-PARTY.md           # data + platform components (dictionaries, OS speech)
├── TRADEMARKS.md            # the Freally name and icons (not covered by the licence)
├── LICENSE                  # GNU Affero General Public License, version 3 (AGPL-3.0-only)
├── Cargo.toml               # Rust workspace (src-tauri + crates/*)
├── src-tauri/               # `freally-capture` app crate (Tauri v2)
├── crates/                  # owned: capture, compositor (wgpu), encode, stream, audio, sources, scene
├── ui/                      # React + TypeScript control UI (Vite)
└── docs/                    # the docs site (Home, Features, Documentation, Changelog), 18 languages
```

> The planning documents are part of this repository, in the open with the code: the build guide
> (`build-prompts-guide.md`), the session handoff (`HANDOFF.md`) and the legal review
> (`docs/legal-review.md`).

## Roadmap

The release ladder:
**0.10.0** (foundation — **done**) → **0.25** (capture core — **done**) → **0.40** (compositor +
scenes/sources — **done**) → **0.55** (audio + recording — **done**) → **0.70** (studio MVP — **done**)
→ **0.85** (multistream/SRT/WHIP — **done**) → **0.95/0.96** (distribution + launch polish — **done**)
→ **0.99** (all 26 must-haves — **done**) → **0.100.0–0.900.0** (post-stable CAP-N phases — **done**)
→ **0.910.0** (teleprompter rework — **done**) → **1.0.0** (launch polish — **current, stable**).
Progress is published on the [project site](https://mikesruthless12.github.io/freally-capture/).

---

© 2026 Havoc Software · Mike Weaver &lt;freallyproducts@gmail.com&gt; · Free software under the AGPL-3.0 (commercial licence on request) · _Project started: June 30th, 2026 · No downloads yet; studio MVP at 0.70.0._
