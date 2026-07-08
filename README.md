# Freally Capture

A **local-first**, **cross-platform** live-streaming & recording **studio** (OBS-class) for **Windows,
macOS, and Linux** — by [Havoc Software](https://github.com/mikesruthless12). Build a scene from sources,
compose it on the **GPU**, **record** multi-track, and **go live** — to **several platforms at once** —
all from **one clean app**. Scenes · sources · a real-time **wgpu compositor** · filters & transitions ·
**Studio Mode** · multi-track recording (hardware encoders + the **owned `freally-video`** lossless
codec) · broadcasting & **multistream** over RTMP/RTMPS/SRT/WHIP · a **virtual camera** · a **replay
buffer** · a **WebSocket remote API**. **No accounts, no telemetry, no cloud** — the only thing that
leaves your machine is the stream you chose to send.

> **Tagline:** *Record and stream like a studio — scenes, sources, multistream, one clean app.*

> **Status: in development — Phase 4 (recording) complete; 0.56.0 adds the native GPU preview on
> all three OSes.** Real capture is in: per-OS
> screen/window capture (Windows DXGI + Windows.Graphics.Capture, macOS ScreenCaptureKit, Linux
> ScreenCast portal + X11) and webcams/capture cards. The **owned wgpu GPU compositor** (per-item
> move/scale/rotate/crop, seven blend modes, 60 fps @ 1080p verified on hardware), the **owned
> scene/source model** (shared sources, autosaved scene collection), the **on-GPU filter chain**
> (chroma key, color correction, LUT, blur, mask, sharpen, scroll, crop), **Image/Color/Text
> sources** (real shaping incl. RTL), and the **Scenes/Sources rails with on-canvas transform
> handles** are all in. The **owned audio engine** mixes mic + desktop audio across **up to 6 tracks**
> with the owned classic-DSP filter set (**spectral denoise — no ML** — plus gate, compressor,
> limiter, EQ, gain, ducking), monitoring, push-to-talk/mute, and a LUFS meter. **Phase 4 adds
> recording**: the **owned `freally-video` (`.frec`) lossless codec**, per-OS **hardware encoders**
> (NVENC/Quick Sync/AMF/VAAPI/VideoToolbox) + x264/x265/AV1 fallback, **multi-track** mp4/mkv/mov/webm
> + file splitting + **pause/resume**, HEVC/AV1 + **remux-to-mp4**, and a **Media source** (video/image
> files, audio in the mixer) — with the patent-encumbered wire codecs driven through the
> **clearly-labeled, on-demand, hash-verified ffmpeg bridge** (never bundled). **0.56.0 makes the
> preview feel like OBS:** a **native GPU preview** paints the compositor's GPU output straight to the
> screen with no read-back/encode round-trip — **Windows** (DirectComposition), **macOS** (CAMetalLayer),
> and **Linux** (X11/Vulkan; Wayland keeps the JPEG preview) — with the interactive selection box +
> transform handles drawn into the GPU frame; the JPEG preview stays as the universal fallback. The
> **Window Capture picker shows live thumbnails** (in-memory only), lists **minimized** windows,
> **re-binds to the same window across a restart**, and errored captures **auto-recover**. Streaming
> lands next (0.70.0). The detailed planning + design set (product vision, PRD, roadmap, build-prompts guide, and
> go-to-market plan) is **maintained privately** and is not published here.
> **Installers for every release are on the
> [releases page](https://github.com/MikesRuthless12/freally-capture/releases) — 0.85.0 (the
> studio + streaming depth) is the latest.**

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

1. **Build a scene** — add sources (display, window, game, webcam, capture card, browser, media, image, text, color, audio) and arrange them on a GPU canvas (move/crop/scale/rotate), with per-source **filters** (chroma key, color correction, LUT, blur, mask, sharpen) and scene **transitions** (cut/fade/slide/stinger/luma-wipe).
2. **Compose** — the owned real-time **wgpu** compositor composes every source into the program frame on the GPU, with **Studio Mode** (preview/program) so you stage changes before they go live.
3. **Record** — multi-track, with your GPU's **hardware encoder** (NVENC/Quick Sync/AMF/VAAPI/VideoToolbox) + an **x264** fallback, to **mp4/mkv/mov/webm** — or in the **owned `freally-video`** codec for fully-lossless local capture, on up to **6 audio tracks**, with file splitting and a **separate-track local copy while streaming**.
4. **Go live** — broadcast over **RTMP/RTMPS/SRT/WHIP** to **Twitch / YouTube / Kick / Facebook / Trovo / custom**, with auto-reconnect and a configurable stream delay — including **multistream** to several platforms **at once**, **direct from your machine** (no restream server).
5. **Extras** — a rolling **replay buffer** with a save hotkey, a **vertical/multi-canvas** second output (recordable + streamable independently), a **live chat overlay** (YouTube/Twitch/Kick — **no key or sign-in, ever**) and **floating reactions** baked into the program, **nested scenes / source groups / per-scene audio**, stinger + luma transition packs, **recording chapter markers**, **global hotkeys** for everything, **profiles + scene collections**, and a live **stats dock** (fps/dropped frames/CPU/GPU/bitrate).
6. **Extend it** — a password-protected **WebSocket remote-control API** (Stream Deck / Companion-style; **off by default**, loopback unless you opt into LAN), **browser docks** (chat popouts / alerts / web buttons as their own window), **sandboxed Lua scripting** (react to go-live/scene/recording events, drive the studio — no file or OS access), and a **plugin SDK** (add a source or filter without touching core). A **virtual camera** and a true **browser source** follow as their own signed-driver / on-demand-component milestones.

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

Freally Capture is **proprietary, source-available** software — **© 2026 Mike Weaver. All Rights
Reserved.** The source is **public so you can read it and build/run it for your own personal
evaluation**, but it is **not open source**: you may not copy, modify, redistribute, or reuse it. See
[`LICENSE`](LICENSE). Bundled third-party components keep their own licenses — see
[`THIRD-PARTY-NOTICES.md`](THIRD-PARTY-NOTICES.md). The pre-built application is **completely free to
download and run — every feature, for everyone. No paid tier, no payments, no license keys, no ads.**

## Security & privacy

**Local-first and account-free** — no accounts, no cloud, no telemetry; composition/recording/streaming
run on your machine and your stream goes direct to the platform. To report a vulnerability, see
[`SECURITY.md`](SECURITY.md) (please report **privately**, not via a public issue). The intended terms of
use are in [`EULA.md`](EULA.md) and the privacy policy in [`PRIVACY.md`](PRIVACY.md) (both DRAFT pending
legal review).

## Stack

> The **Tauri v2 + React shell, the workspace, CI, and packaging are built** (Phase 0), **per-OS
> capture (screens, windows, webcams) is live** (Phase 1), the **wgpu compositor, scene/source
> model, GPU filters, and the scenes/sources UI compose in real time** (Phase 2), and the **owned
> audio engine + mixer (capture, 6 tracks, classic-DSP filters, monitoring, PTT, LUFS)** is in
> (Phase 3); the remaining engine pieces below land per the release ladder.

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
targets** and **SRT/WHIP**, the **virtual camera**, Studio Mode + all transitions (including the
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
    libasound2-dev libpulse-dev libv4l-dev libdbus-1-dev libclang-dev
  ```
  (`libv4l-dev` is for the webcam; `v4l2loopback` is needed for the **virtual camera** on Linux.)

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

These mirror exactly what CI runs (`.github/workflows/ci.yml`) on Windows, macOS, and Linux.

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
| macOS | `.app` / `.dmg` | **notarized**; ships the **CoreMediaIO virtual-camera plugin** |
| Linux | AppImage / `.deb` / `.rpm` / Flatpak | virtual camera needs `v4l2loopback` |

Signed/notarized installers and a self-hosted auto-updater arrive in **Phase 8 — Distribution**.

A **Releases & Updates** web page lives in [`docs/`](docs/) (a static site). Publish it via
**Settings → Pages → Deploy from a branch → `main` / `docs`** to serve it at
`https://mikesruthless12.github.io/freally-capture/`.

## Workspace layout

```
.
├── README.md                # this file
├── CHANGELOG.md             # Keep a Changelog
├── SECURITY.md              # security policy
├── PRIVACY.md               # privacy policy (DRAFT)
├── EULA.md                  # end-user license agreement (DRAFT)
├── THIRD-PARTY-NOTICES.md   # bundled / downloaded / driven components
├── LICENSE                  # proprietary, source-available — All Rights Reserved
├── Cargo.toml               # Rust workspace (src-tauri + crates/*)
├── src-tauri/               # `freally-capture` app crate (Tauri v2)
├── crates/                  # owned: capture, compositor (wgpu), encode, stream, audio, sources, scene
├── ui/                      # React + TypeScript control UI (Vite)
└── docs/                    # GitHub Pages site (Releases & Updates + Documentation)
```

> The planning, spec, roadmap, build-prompts, and go-to-market documents are kept **private** and are deliberately **not** part of this public repository.

## Roadmap

The detailed build plan is maintained privately. Public release ladder:
**0.10.0** (foundation — **done**) → **0.25** (capture core — **done**) → **0.40** (compositor +
scenes/sources — **done**) → **0.55** (audio + recording — **done**) → **0.70 (studio MVP —
single-target streaming + virtual cam)** → 0.85 (multistream/SRT/WHIP + scene/source/encoder depth) →
**1.0.0**. Progress is published on the [project site](https://mikesruthless12.github.io/freally-capture/).

---

© 2026 Havoc Software · Mike Weaver &lt;freallyproducts@gmail.com&gt; · All Rights Reserved · _Project started: June 30th, 2026 · Early development builds on the [releases page](https://github.com/MikesRuthless12/freally-capture/releases); studio MVP at 0.70.0._
