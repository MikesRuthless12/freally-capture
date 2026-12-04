# Legal review — Freally Capture

Kept under the owner's rule *Always legal, always disclosed* (2026-11-30). Claude is not a lawyer: this records
what was checked, against which licence or rule, and what was done. It is clean by construction: the owner's own
work, others' only under a licence that already allows GPL-3.0, everything disclosed.

## The register (2026-12-01)

| What | Verdict | Why |
|---|---|---|
| Report a bug, with no server (2026-12-03) | cleared | the owner's own code. **Data and privacy:** nothing is sent by Capture: it fills in a GitHub issue in the public Freally Bugs repository (while Capture's is private), Gmail's compose window or the person's own mail app, with the exact text shown first and the home folder and account name taken out, and the person sends it. When they open Report themselves, a picture of the app's own window (never the screen) is put on their clipboard for them to paste, or not (`freally-window-picture`, Freally Bugs, GPL-3.0, the owner's own); a dialog opened for a crash takes none. **Platform terms:** GitHub's documented new-issue link, Gmail's compose link and `mailto:`, each opened by the person |
| The engine crates (`crates/*`: capture, sources, compositor, scene, audio, appaudio, encode, stream, preview, script, plugin, browser-host, game-hook, vcam-win, vcam-source) and the app (`src-tauri/`, `ui/`) | cleared | the owner's own code, written with Claude; no file says it was ported, copied or adapted from another project |
| `freally-video` / `.frec` (`crates/encode/src/freally_video.rs`, `flz.rs`) | cleared | the owner's own lossless format: PNG-style left-pixel prediction (designed patent-free in 1996) and an LZ77-family byte coder; both techniques are decades old and their patents have long expired |
| Game capture (`crates/game-hook`) | cleared | original code: a DLL the user opts a game into, which copies the presented frame to a shared texture. A game's own terms may forbid injection (anti-cheat); the agreement makes that the user's call (`EULA.md` § 2) |
| OBS scene-collection import (CAP-M02) | cleared | reads the user's own exported file format for interoperability; no OBS code, art or text is used |
| Rust dependencies (`Cargo.lock`) | cleared | `deny.toml` allows only MIT, Apache-2.0 (incl. LLVM-exception), BSD-2/3, ISC, Zlib, BSL-1.0, MPL-2.0, Unicode-3.0, CDLA-Permissive-2.0 and IJG (plus CC0 and NCSA for three named crates); every one can be combined with GPL-3.0 |
| npm dependencies (`package-lock.json`, 372 packages) | cleared | MIT, Apache-2.0, ISC, BSD, MPL-2.0, MIT-0, BlueOak-1.0.0, Python-2.0 and CC-BY-4.0 (a build-time browser-support table): all GPL-3.0-compatible |
| Noto Sans fonts (`crates/sources/fonts/`) | cleared | SIL Open Font License 1.1, its text beside them |
| PeerJS (`docs/vendor/peerjs.min.js`, bundled in the UI) | cleared | MIT, credited in `THIRD-PARTY-NOTICES.md` |
| The autocomplete word lists (`ui/src/dict/`) | cleared | data, not code, each under its own attribution licence (Tatoeba CC BY 2.0 FR, Leipzig CC BY 4.0, OpenTaal BSD-3-Clause / CC BY 3.0, OpenCC Apache-2.0, SCOWL, public domain, self-generated), each credited in `THIRD-PARTY.md` as the owner's rule requires for CC-BY data; no ShareAlike or NonCommercial data |
| ffmpeg (downloaded on demand, run as a separate program) | cleared | LGPL/GPL, its own binary from its own publisher; never linked into Capture; credited with its source in `THIRD-PARTY-NOTICES.md` |
| x264 | cleared | GPL-2.0-or-later, compatible with GPL-3.0 |
| CEF browser source (downloaded on demand) | cleared | BSD-3-Clause, verified by hash |
| VST3 and CLAP plugin hosting | cleared | both MIT (Steinberg relicensed the VST 3.8 SDK to MIT on 2025-10-29); the user's own plugins |
| Hardware encoders (NVENC, Quick Sync, AMF, VAAPI, VideoToolbox) | cleared | parts of the user's operating system and drivers, used through their system interfaces |
| NDI (optional; `crates/ndi`) | cleared, with a condition | Capture never bundles NDI and never calls it: it only checks whether the user installed the runtime. **Before** Capture ever sends or receives frames through NDI, the owner (the sole copyright holder) adds a GPL-3.0 § 7 additional permission allowing the program to be combined with the NDI runtime, or the feature stays out |
| Codec patents (H.264, AAC, HEVC, AV1) | cleared | only through the downloaded ffmpeg or the user's hardware encoders, never implemented in Capture; disclosed in `EULA.md` § 3 |
| The Freally and Freally Capture names and icons | kept back | the owner's brand: `TRADEMARKS.md` (GPL-3.0 § 7(e)) |

## Corrections

- **2026-12-02:** `THIRD-PARTY-NOTICES.md` gave `webpki-roots` (Mozilla's root certificate list, compiled in
  through `ureq`) as MPL-2.0. Both versions in `Cargo.lock` (0.26.11 and 1.0.8) declare
  **CDLA-Permissive-2.0**, the licence `deny.toml` already allows and the register above already clears. The
  notice now names it, links its text, and says what the TLS crates are used for: the ffmpeg download, and since
  this date the chat overlays too (Twitch's chat moved from plain IRC to TLS, Gemini's review S-37, using
  `rustls` and `webpki-roots` directly; nothing new is built or shipped). Found while making that change.

## The history (every commit, every branch)

- **Removed from every commit on 2026-12-01, the owner's yes:** `.claude/skills/dark-luxury-design/`, a design
  skill downloaded from someone else, with no licence and no author. A verified bundle of the repository as it was
  is kept on the owner's machine (`Havoc Software\_rewrite-backups\2026-12-01\Freally Capture.bundle`); the skill
  stays on his disk, ignored.
- **Checked across the whole history (2026-12-01), every line ever added on every branch and tag:**
  - no secret or key (private keys, GitHub, Anthropic, AWS, Slack, Google and Polar tokens) and no key file ever
    committed;
  - no audio, MIDI or video file has ever been committed; the 16 font files are Noto (OFL) and the docs site's
    Inter and JetBrains Mono (OFL), each with its licence;
  - no paid-plan wording at the tip;
  - "password" appears only as interface labels, settings fields and tests that prove no password is stored or
    logged; "seed phrase" only in documentation;
  - no real artist's or producer's name: every match of MIDI Master's former roster (2,352 names, exact case) is
    an ordinary word (for example "Future", "Problem", Portuguese "nas" and "tela", the company name Havoc
    Software), an IP address or an error number;
  - commit authors: the owner's own address (which he has said may be public) and GitHub's and Anthropic's
    no-reply addresses.
- **Settled by the owner on 2026-12-01 (his answers that night), checked again 2026-12-04:**
  - the owner's **personal Gmail address**, which older commits carried (164 times in `README.md`, `LICENSE`,
    `Cargo.toml`, `EULA.md`, `PRIVACY.md`, `SECURITY.md`, two source files and a test mock, and as the author of
    two commits): rewritten out of every pushed branch and tag, replaced by freallyproducts@gmail.com, a bundle
    kept first. On 2026-12-04 no pushed commit adds or removes it and no commit identity carries it; only the
    local backup refs, never pushed, still hold the old commits;
  - the English and Polish autocomplete word lists held two ordinary dictionary words that are also the names of
    two scrubbed sample packs: taken out of the lists on his word (`8d6b825`), and kept out of every rebuild. The
    lists' earlier versions in the history are the credited third-party word lists as published, the same as
    Freally Teleprompt's public history.
- **Checked again on 2026-12-04, before going public** (the pushed branches and tags): no secret, key or key file;
  none of the old report backend's keys, tokens or passwords (its hosting username and the report inbox are in the history, both public by design: the username was part of the retired backend's address); no media; no pack word at the tip; no real name (the roster
  matches are ordinary words, as above); commit identities the owner's own address, freallyproducts@gmail.com and
  no-reply addresses. Every critical and high security finding of Gemini's review is fixed. The 28 GitHub
  releases stay drafts.
- **Release signing, the free way only (2026-12-04):** Windows unsigned; macOS ad-hoc. The release workflow's
  dormant path to Apple's paid Developer ID signing, behind the `APPLE_*` secrets, is removed.

## The licence

GPL-3.0-only since 2026-12-01: `LICENSE` (the GNU text), the manifests' `license` fields, `EULA.md` (now the GPL
notice and the warranty disclaimer, version 2026-12-01; the reverse-engineering ban, indemnity and termination
clauses are gone, since the GPL allows no further restriction), the About line, `README.md`, `SECURITY.md`,
`PRIVACY.md`, `THIRD-PARTY-NOTICES.md`. Versions released before 2026-12-01 were proprietary; their 28 GitHub
releases are drafts until their installers' third-party notices are checked.

Free, forever: no paid tier, no ads, nothing to buy. The docs site says so in all 18 languages.
