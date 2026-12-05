# Bug fixes: Freally Capture

Every bug fixed in Freally Capture, newest first: what broke, why, and how it was fixed, in the
words of the commit that fixed it, with its hash and date. Part of the changelog.

Gathered from the history by Freally Bugs' `fixes/harvest.py` (the owner, 2026-12-03:
*"i need all my repos/apps bug fixes to be somewhere and how i fixed them, like the
cause and everything as a part of my changelogs"*). It is run again after each fix;
a fix's commit says what broke, why, and how it was fixed.

92 fixes, the newest on 2026-12-05.

## 2026-12

### fix: a scene's Backdrop, Move and Remove buttons reach the keyboard

`5a4eea3`, 2026-12-05

What broke: found 2026-12-05 by Capture's new app leg. The buttons were
`hidden group-hover:flex`: shown only while the mouse was over the scene's
row, so a keyboard user (the owner's accessibility rule, 2026-12-04: the whole
app works from the keyboard alone) could never move or remove a scene.

Fix: they show when the row holds the focus too (`group-focus-within:flex`):
a scene focused shows its buttons, and Tab walks into them.

Test: ui/src/__tests__/keyboard-reach.test.ts (watched failing first, on both
rows): no control anywhere in the interface is revealed on hover without being
revealed on focus. The app leg's @scenes.add-rename-remove focuses a scene and
finds its Remove shown.

### fix: typing quickly in the teleprompter's script editor no longer drops letters

`56ae975`, 2026-12-05

What broke: found 2026-12-05 by Freally Teleprompt's new app leg, in the same
editor Capture's teleprompter panel carries: "Good evening, and welcome to the
leg's own script." typed at speed kept "Goodevei,a loettelgs w scit.".

Cause: the editor's `value` is the engine's broadcast of the script, sent back
after every keystroke (`teleprompterSetScript`). A typist ahead of the engine
receives the echo of an older keystroke after newer letters are in the editor;
the editor took it for a new script, redrew itself to the older text, and the
newer letters were gone.

Fix: the editor keeps every text it sent until its echo comes back; an echo of
its own older text, or a value already seen, never redraws over what is shown.
A script from anywhere else still replaces it at once.

Test: ui/src/__tests__/caesura-editor-echo.test.tsx (watched failing first:
the editor showed "G" after "Goo" was typed).

### Lint: the title-bar test's setTheme mock typed instead of an unused parameter

`167dd3d`, 2026-12-05

### Format: rustfmt over main.rs (the intro's splash wiring)

`aa378ab`, 2026-12-05

### Idle: the studio's pollers run only while the window can be seen (Gemini's review, O-3)

`3f35245`, 2026-12-05

The preview's native-preview check (1 s), its region report (every 150 ms), the virtual camera's
status (2 s), the recorder (1 s), the settings' addresses (2 s), the backdrop playhead (500 ms) and
the source pickers (2 s, 3 s) all polled the backend for as long as their panels were mounted,
hidden or minimized. They now go through ui/src/lib/visibleInterval.ts: stopped while the page is
hidden, one read at once and resumed when it is shown. The preview's region follows layout through a
ResizeObserver and the window's resize, with a once-a-second check only while visible; the virtual
camera stops being polled once it is known unavailable. ui/src/lib/__tests__/still.test.ts pins the
helper and every panel (watched failing first); the UI suite is 276 green.

### Format: prettier leaves the synced intro kit alone

`db7ddb8`, 2026-12-05

prettier --check failed on the intro kit's files, which are synced byte for byte from Freally
Bugs/intro-kit and must never be reformatted in an app (Teleprompt's hosted CI caught it first).

### Three failures seen only on GitHub's runners: no audio device, a Windows-only home in a test, and a test that depended on order (2026-12-04)

`0a33a35`, 2026-12-04

What broke on the first hosted run (Capture public, 2026-12-04):
- Windows: list_audio_apps failed with "Element not found" on a machine
  with no audio output (GetDefaultAudioEndpoint). With no output device
  nothing is playing: it now lists no app instead of failing.
- Linux and macOS: scrub_redacts_every_spelling_of_the_home_and_the_name
  used a Windows home (C:\Users\Mike); a backslash is no separator
  there, so the account name was not found. Its Windows spellings stay
  Windows-only; the name check uses each system's own home form.
- Linux UI: the invite-expiry test failed because an earlier test's
  30-minute invite was restored from storage. It passed here only
  because Node 26 hides jsdom's localStorage (nothing was ever saved).
  The test setup now gives every run a working storage when the runtime
  hides it, and each remote test starts without a saved host id or
  invite.

Tests: with storage working, the old expiry test failed here exactly
as on GitHub, and passes with the fix (also in shuffled orders); all
260 UI tests, the app's 258 and appaudio's pass on Windows. The Linux,
macOS and no-audio paths are proven by the next hosted run.

### Browser source host: the Chromium renderer never runs without its sandbox: CEF's bootstrap on Windows, a checked sandbox on Linux, a refusal on macOS (Gemini's review, S-18)

`115900e`, 2026-12-04

What broke: build.rs linked cef_sandbox.lib only when the SDK had it and
otherwise built the host unsandboxed with a warning; CEF 138+ ships no
cef_sandbox.lib, so against the pinned CEF 151 every Windows build was
unsandboxed. On Linux and macOS the backend set no_sandbox = 1 always.
The host renders arbitrary web pages (one can arrive in an imported
pack), so a renderer exploit was code execution as the user. Nothing has
shipped it: no workflow builds the host component and no installer puts
it on a PC, so no user was exposed.

Why: CEF moved the Windows sandbox to a bootstrap executable that loads
the client as a DLL, and the host was still a plain executable.

(the rest: `git show 115900e`)

### Browser source host: every subresource load and redirect is gated, and no popup opens (Gemini's review, S-3)

`57af9a7`, 2026-12-04

What broke: the CEF host gated only top-level navigation
(on_before_browse). It had no resource-request handler and no life-span
handler, so a page it rendered could load subresources or follow
redirects to non-web schemes (file:// and UNC paths: on Windows, the
user's NTLM hash to the named host), and window.open could create a real
browser window on the desktop.

Why: the request handler implemented one callback, and the client handed
CEF no life-span handler.

The fix: is_allowed_subresource_url (main.rs, with is_allowed_url beside
it): http(s), ws(s), data: and blob: of an http(s) origin only. A
process-lived resource-request handler cancels any load it refuses
(on_before_resource_load: RV_CANCEL) and rewrites a refused redirect to
about:blank (on_resource_redirect). A life-span handler refuses every
popup (on_before_popup returns 1). Each refusal is logged on stderr.

(the rest: `git show 57af9a7`)

### CEF runtime download: HTTPS only with no redirects, capped index, download and unpack, plain file names, and the archive checked entry by entry (Gemini's review, S-17)

`3fac02a`, 2026-12-04

What broke: the Browser source's CEF runtime downloader read the CDN's
index.json with no size limit, put the index's `name` into the download
URL unchecked, followed any redirect (cross-host, HTTPS to HTTP: ureq's
default), downloaded with no byte cap, and unpacked the archive with
tar::unpack, which takes hard links, devices and symlinks pointing
anywhere.

Why: it trusted the index and the archive whole because the archive's
SHA-1 comes from the same index.

The fix: one agent() for both requests, https_only and redirects(0)
(the CDN serves both directly, checked today), and anything but a 200
refused. The index is read through take(64 MiB). A file name must be one
plain cef_binary_..._minimal.tar.bz2 of letters, digits and . _ + -. The
download stops past the size the index declared (1 GiB at most),
copy_capped. extract_entries unpacks entry by entry: plain path parts
under one top-level cef_binary* folder; files, folders and symlinks that
stay inside it (link_stays_inside) only; no hard links, devices or pipes;
4 GiB unpacked at most; and unpack_in refusing to write outside.

(the rest: `git show 3fac02a`)

### Native preview: the render thread's handle owns its target, the overlay takes a borrowed window handle, and Linux's Xlib calls are serialized (Gemini's review, S-5)

`8dc6b51`, 2026-12-04

What broke (unsound safe APIs in fcap-preview):
- CompositionHandle held raw pointers (the DComp visual, the
  CAMetalLayer, the X11 display) and was Copy, so a handle that outlived
  its CompositionOverlay built a wgpu surface on freed memory.
- CompositionOverlay::create(parent: isize) cast any number to an HWND,
  an NSWindow* or an X11 window; on macOS the overlay then kept that
  window as a raw, non-owning pointer.
- Both types claimed Sync; neither needs it.
- On Linux the overlay's own Xlib connection is not XInitThreads-locked
  (calling it after GTK started deadlocks), yet the UI thread moved the
  child window while the render thread presented on that connection.

(the rest: `git show 8dc6b51`)

### App audio and cursor: the activation event is shared and closed by its last holder, samples are read aligned or copied, the capture wait is bounded, and bitmap sizes are checked (Gemini's review, S-21)

`fd7b972`, 2026-12-04

What broke:
- Per-app audio capture activates asynchronously; the completion handler
  and the waiting thread shared a raw event HANDLE. On a timeout it was
  left open for good (a leak per failed start), because closing it could
  let a late signal hit whatever reused the value.
- WASAPI's buffer was taken as `&[f32]` with no alignment check:
  undefined behaviour on an odd address.
- The capture thread waited on its event with INFINITE.
- The cursor and key-badge bitmaps sized their buffers as
  `width * height * 4` in u32, unchecked: a huge or negative (cast) size
  wrapped to a short buffer that drawing then overran.

The fix: SharedEvent (an Arc around an owned event) is held by the
handler and the waiter, and closed by the last to let go. samples_at
reads in place when the pointer is aligned for f32 and copies out with
read_unaligned when not. The capture loop waits 250 ms at a time and
looks at `stop` again on every timeout. bgra_len() checks each side is
1..=4096 and multiplies with checked_mul before any buffer is sized
(cursor colour and monochrome paths, the DIB fill, the key badge).

(the rest: `git show fd7b972`)

### Game capture hook: the vtable slot is swapped atomically on a page never made newly executable, an unload waits for presents in flight, and a squatted control block is refused (Gemini's review, S-20)

`9f7d92e`, 2026-12-04

What broke, three ways:
- To patch `Present` the hook made the vtable's page
  PAGE_EXECUTE_READWRITE, turning DXGI's read-only data into writable code
  for that moment, and wrote the slot with a plain store while the game's
  render threads read it.
- An unload of the DLL alone (an anti-cheat sweep, an eject) restored the
  slots and returned at once, while a game thread could still be inside a
  hook, or inside the original present it calls, and come back into freed
  code.
- The control block's name is the game's pid, and CreateFileMapping hands
  back an existing object, so a process that made the name first received
  the game's frames.

Why: the protection was hard-coded; the slot was a raw pointer write; the
detach path had nothing to wait on; ERROR_ALREADY_EXISTS was not checked.

(the rest: `git show 9f7d92e`)

### Virtual camera: the shared frame buffer is reached only through pointers, its sequence atomically, and a buffer someone else made first is refused (Gemini's review, S-19)

`165810b`, 2026-12-04

What broke: the app and the frame server (another process) share the
camera's frames through a named mapping, and both sides took it as a Rust
slice: `&mut [u8]` in the app's writer, `&[u8]` in the source's reader,
over memory the other process changes at any moment. Over a `&[u8]` the
compiler may assume the bytes cannot change, so the seqlock's second read
of the sequence could be taken for its first and a torn frame pass as
whole. And the mapping's name is predictable (our pid): CreateFileMapping
hands back an existing object, so a process that made the name first
would have fed its frames to the camera.

Why: the transport was written generic over `AsMut<[u8]>` so it could be
tested over a Vec, and the OS halves handed it slices of the mapping.
ERROR_ALREADY_EXISTS was never checked.

(the rest: `git show 165810b`)

### Packs: an imported pack's network sources arrive held until the person presses Retry (Gemini's review, S-27)

`9b03594`, 2026-12-04

What broke: opening a .fcappack started its network sources at once. A
Browser source could load http://127.0.0.1:<port> or the cloud metadata
address (169.254.169.254) from this machine, a Freally Link dialled a
host the pack named, and a LAN ingest listened on every interface. The
pack's author chose all of it; the person importing it was never asked.
(c54077e had already stopped packs carrying passphrases and Link keys.)

Why: a pack is a shared document, but its sources were trusted like the
person's own: every source in a collection starts as soon as it loads.

(the rest: `git show 9b03594`)

### Remote guests: the host admits only a caller with the invite's key, and a ban retires the invite (Gemini's review, S-28)

`ce97d94`, 2026-12-04

What broke: the host let in any PeerJS caller that knew its session id.
An invite carried only that id and an expiry the guest checked; the host
checked nothing, kept its id across relaunches, and took a raw session id
as a join target. Anyone who had ever held an invite could call in after
it expired, and a banned guest came back with a fresh peer id from the
web join page, which mints a new id on every visit.

Why: the invite codec was written as a proof of concept with no secret
("nothing here is a security boundary on its own"), and the host's
connection and call handlers only checked the ban list.

(the rest: `git show ce97d94`)

### Report a bug: issues go where anyone can file them, and a picture of the window waits on the clipboard (the owner, 2026-12-03)

`d50d5d4`, 2026-12-03

The owner, 2026-12-03: reports with no server, the GitHub issue and the email
the same, "the same image on both"; picture copied automatically when the person
presses Report.

- Capture's repository is private, so its pre-filled GitHub issue was a 404 for
  everyone but its owner. Reports go to the public freally-bugs inbox until it
  goes public (bugreport::ISSUES; About's issues link too). The title still
  leads with the app's name.
- bug_report_picture: on Help > Report a bug the app puts a picture of its own
  window on the clipboard (freally-window-picture, Freally Bugs window-picture-v1)
  before the dialog shows, and the dialog says it is waiting to be pasted. Opened
  by itself for a crash at start-up, it takes none. Windows only; elsewhere the
  dialog says nothing of a picture. deny.toml allows the Freally Bugs git source.
- bugreport-picture-ready in all 18 locales; the e2e mock answers the command.
- docs/legal-review.md: the feature's row.

(the rest: `git show d50d5d4`)

### Join page: the app link offered only for a good invite (Gemini's review, S-45)

`fb63ef1`, 2026-12-02

The guest's join page filled in and showed the freally:// "open in the
app" link for any token in the address, before the invite was read, so
a malformed or expired link was offered a way into the desktop app. It
is shown only when inviteNow() says the invite reads and has not
expired.

Test (site.test.mjs, watched failing first: the condition was `token`):
the link's offer stands under inviteNow().ok. The site tests pass but
one that fails without this change: an untracked docs/search.js left in
this working tree by an earlier build (not in git) trips "nothing left
that the kit replaced". The page's CSP still wants its browser check
before the next site publish, as noted before.

### Bug reports: the home folder and the account name redacted in every spelling and case (Gemini's review, S-44)

`872de07`, 2026-12-02

scrub redacted the home folder only as the OS spells it, in its exact
case, and the account name only in its exact case. Windows paths turn
up lowercased, with forward slashes, or with {:?}'s doubled
backslashes, and kept the name. scrub_with now redacts all three
spellings of the home (the doubled form first, since it holds the
plain one) and then the bare name, all ignoring ASCII case.

Test (watched failing first: there was no scrub_with): an upper-case
forward-slash path, a lowercased path and a doubled-backslash path each
lose the home, a shouted name becomes <user>, and other text is left
alone. 255 tests pass; clippy -D warnings clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### CSP and no-referrer for the LAN panel and the guest join page, and a fuller app CSP (Gemini's review, S-43)

`4498b10`, 2026-12-02

- The LAN web panel is opened by a link that carries its password
  (`?k=`), and it was served with no Content-Security-Policy and no
  Referrer-Policy. Every response now carries both. The policy allows
  its own inline script and style, requests to itself only, nothing
  embedded, no base or form elsewhere, and no framing; the page sends
  no Referer. The header block is now response_head(), so it is tested.
- docs/join.html (the browser guest page) had neither. Older invite
  links carry their key in the address (?token=), so the page now has
  <meta name="referrer" content="no-referrer"> and a CSP meta that allows
  only what it ships: its own scripts and styles, PeerJS's signalling
  server (0.peerjs.com, https and wss, the page's `new Peer()`
  default), and the camera and mic as blob:/mediastream:. WebRTC's own
  connections are not governed by CSP. frame-ancestors cannot be set
  from a meta tag; that waits for a host that sends headers.
- The app's own CSP (tauri.conf.json) gains object-src 'none',
  base-uri 'none' and frame-ancestors 'none'. The UI uses no frames.

(the rest: `git show 4498b10`)

### Secrets on screen: the LAN ingest and web panel links and QR codes stay hidden until Show (Gemini's review, S-41)

`52bccac`, 2026-12-02

The SRT passphrase field (LAN ingest) and the web panel password are
masked, so a live Display Capture never shows them. Yet the connect link
(`?passphrase=…`, `?k=…`) and the QR code under each field carried the
same secret in the clear, and a scannable code is the secret too.

- LAN ingest: the passphrase field gains the Show/Hide button the web
  panel's password already had. Until Show, the link reads
  `passphrase=••••••` and the QR's place is an empty frame. Show reveals
  the passphrase, the full link and the QR together. An open listener
  (no passphrase) shows its link and QR at once: nothing to hide.
- Web panel settings: the panel and tally links and the QR follow the
  password's existing Show/Hide, masked as `k=••••••`, with no QR until
  Show.
Both reuse the existing "Show"/"Hide" strings, so no new text is needed
in the 18 languages.

Adjusted from Gemini's suggestion of a separate "Reveal link & QR"
toggle: one control for the secret and everything that carries it is
simpler, and needs no new strings.

(the rest: `git show 52bccac`)

### Remote guests: control messages are checked field by field, never cast (Gemini's review, S-40)

`53ba345`, 2026-12-02

Host and guest exchange control messages over PeerJS (mute gates, the
centre request, cues, the green room, goodbye). The desktop app cast
each one to its type as it arrived (`raw as ControlMsg`). A peer could
send a cue whose text was an object (React threw rendering it on a
desktop guest), a countdown of Infinity (it never ended), or a gate
that was not a boolean.

- ui/src/remote/control.ts: parseControl() returns a message only when
  every field has its type and range: booleans for the gates, a known
  view or reason, cue text cut to 200 characters, countdown seconds
  finite and held to 0..3600 (or null). Anything else is dropped. The
  host's and the guest's data handlers both use it.
- docs/join.html (the browser guest page): its cue text was already
  safe (textContent, cut to 200), but Infinity or NaN seconds passed its
  typeof check and the banner never hid. The same finite clamp now
  applies there.

(the rest: `git show 53ba345`)

### Slideshow: its slides share a decoded budget, and the slide past it is named (Gemini's review, S-39, part 3)

`6d917ff`, 2026-12-02

The slideshow decodes every slide up front (so a broken path fails
loudly before the show). Each image was capped on its own, at 16,384 px
a side, but the list had no total: a long list of large images, an
imported pack's for one, could take many gigabytes before a frame was
shown. decode_slides() now holds them to MAX_SLIDESHOW_BYTES (1 GiB of
decoded pixels, about sixty 4K slides), and refuses the slide that
would pass it, naming it.

S-39 is done with this: part 1 (b5b36fd) bounded text and font files and
the font cache; part 2 (dfd9ba8) the .cube LUTs.

Test (watched failing first: three slides decoded past a 150-byte
budget): two 64-byte slides fit in 150, the third is refused by name;
two alone decode. fcap-sources: 165 passing; clippy -D warnings clean.
Reviewed by Claude (simplify, code review, security review) before this
push.

### LUT filters: a .cube is bounded as it is read and parsed, and its numbers must be finite (Gemini's review, S-39, part 2)

`dfd9ba8`, 2026-12-02

- parse_cube kept every data row before comparing the count with
  LUT_3D_SIZE, so a file could grow the list without limit. A row past
  what the declared size holds (or past 129³, the largest size accepted,
  before the size is known) is now refused as it arrives, naming its
  line.
- "NaN" and "inf" parse as f32, and were taken as LUT data or as a
  domain. Data rows and DOMAIN_MIN/MAX now take finite numbers only.
- The app read the whole .cube into memory before parsing. A file over
  128 MB is now refused unread (the largest legal LUT is about 55 MB as
  text).

Tests (both watched failing first: nine rows for size 2 were all stored
and reported as a count mismatch; a NaN row parsed): a row past the
declared size is refused with "more data rows"; NaN data and an infinite
domain are refused. The existing parser tests pass unchanged.
fcap-compositor: 85 passing; clippy -D warnings clean on the compositor
and the app; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Text sources: bounded text, bounded font files, and one cached copy per face (Gemini's review, S-39, part 1)

`b5b36fd`, 2026-12-02

Text, timers, titles and the other face generators take their style from
scenes, and a scene can come from an imported .fcappack. Three costs had
no bound:
- the text was shaped in full before anything checked it; only the canvas
  size refused it, afterwards (a long text failed at "rendered text width
  16385 px" after all the shaping). Text over 64 KiB is now refused
  before shaping, with a new StaticSourceError::TooMuch.
- a font file was read whole, whatever its size. read_font_file()
  refuses one over 64 MB unread (room for a whole CJK collection) and
  reads through a cap in case it grows meanwhile.
- the font cache was keyed by the requested name, so every family the
  system lacks got its own entry holding a fresh copy of the same
  fallback face, megabytes each: names alone could fill memory. A family
  is now resolved to its face first and the face is the key. The cache
  holds at most 32 fonts and starts again past that.

(the rest: `git show b5b36fd`)

### Work files and caches move out of the shared temp folder into the app's own, owner-only (Gemini's review, S-38)

`77aa585`, 2026-12-02

Three kinds of file lived in the shared temp folder under guessable
names:
- the reversed-video copies (fcap-reversed-<tag>-<hash>.mp4), and an
  existing one was trusted as the cache;
- their work folders (fcap-reverse-work-<pid>-…), whose segments could
  be swapped mid-render;
- the playlist's work folder (fcap-playlist-<pid>-<id>) with its
  ffconcat script, which ffmpeg reads with `-safe 0`.
On Linux and macOS another local user could plant a file or a link there
first. A planted playlist script could make ffmpeg read any file the
user can.

private_dir::private_cache(name) gives `<the app's per-user cache>/
<name>` (the cache the ffmpeg component already lives in), created if
need be and owner-only (0700) on Unix; Windows keeps the profile
folder's ACL. Reversed copies go to .../reversed with their work folders
beside them, and playlist work goes to .../playlist. The reversal's
output was already moved into place whole, so a failed render never
left a half-file to be reused.

Not changed: Gemini also noted the playlist folder is left behind if the
app dies abnormally; that is tidiness, not security, and stays as it
was.

(the rest: `git show 77aa585`)

### Twitch chat over TLS; the notices give webpki-roots its true licence (Gemini's review, S-37, part 2)

`2c91ddf`, 2026-12-02

Twitch chat arrived over plain IRC (:6667). The feed is public, but in
plain text anyone on the path could write lines into a chat overlay
shown on stream. It now connects to irc.chat.twitch.tv:6697 over TLS:
rustls with ring, trusting the bundled Mozilla roots (webpki-roots).
That is the same rustls build and the same roots ureq already uses for
every download, now declared directly by fcap-sources. Cargo.lock gains
the two direct-dependency lines and no new package. One stream reads
and writes (a TLS session cannot be split across a cloned socket), so
the PONG goes out through it too. The 10 s connect deadline, the 2 s
read timeout and the 16 KiB line cap from part 1 carry over.

Tests: the TLS setup is made once, with the roots present (offline).
twitch_speaks_tls (#[ignore], network) does a real TLS handshake with
Twitch and reads up to the 001 welcome, sending only a guest nick and
joining no channel. Run by hand once, it passed. fcap-sources: 160
passing, 1 ignored; clippy -D warnings clean.

(the rest: `git show 2c91ddf`)

### Sources: ffmpeg's stderr tail in fixed memory, a bounded Twitch line buffer, and only a channel slug in Kick's API path (Gemini's review, S-37, part 1)

`a8e9062`, 2026-12-02

- LAN ingest read ffmpeg's whole stderr into one string for the
  session, though only its last three lines were wanted. A sender
  feeding it malformed packets made it print without end. last_lines()
  now reads to the end in fixed memory: the last 3 non-blank lines, each
  cut at 300 bytes.
- Twitch chat kept reading into a buffer that grew without limit while
  the server sent no line end. take_lines() hands out complete lines and
  ends the session (so it reconnects) once a partial line passes 16 KiB.
  The connect now has a 10 s deadline (a plain connect could hang for
  minutes on a dead route) and writes a 10 s timeout; the 2 s read
  timeout was already there. Overlays in one app shared one guest nick
  (the process id alone); a session counter now sets them apart.
- Kick's channel slug went into the API path unchecked, so `../` or `?`
  could aim the poll at another endpoint on the site. Only letters,
  digits, `_` and `-` (1 to 64) are accepted; anything else is logged
  and not polled.

Part 2, next: Twitch chat still arrives over plain IRC (:6667), where
anyone on the path could inject lines into an on-stream overlay. It
moves to TLS (:6697) on its own commit.

(the rest: `git show a8e9062`)

### SRT: a key cannot add options to the publish URL, and a target's Debug hides its ingest's secrets (Gemini's review, S-36)

`3bcd98c`, 2026-12-02

- The SRT key became the `streamid` query value as typed. A key holding
  `&` added options of its own (`&passphrase=…`, `&latency=…`), and `#`,
  `%` or `+` changed what the value meant. streamid_value() now encodes
  exactly those four. ffmpeg's SRT protocol URL-decodes `streamid` and
  reads `+` as a space, so the key arrives as typed. Every other
  character still goes as it is, so IDs like `publish:cam` and
  `#!::r=live` are unchanged apart from the `#`; the existing streamid
  tests pass untouched.
- StreamTarget's Debug already redacted the key but printed ingest_url
  whole, and an SRT or custom ingest can carry a passphrase or key in
  its query, path or login details. It now prints the scheme and host
  (and port) only, with "/[redacted]" where more was there.

Tests (both watched failing first: the injected &passphrase= reached
the URL; the passphrase printed): `cam&passphrase=x` stays one streamid;
`%`, `+` and `#` are encoded; Debug of ingests with a passphrase query,
a key path or a password login prints none of them and keeps the host.
fcap-stream 47 passing; clippy -D warnings clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Settings files are owner-only on Linux and macOS (Gemini's review, S-35)

`73841d2`, 2026-12-02

settings.json holds stream keys, the web panel and remote-control
passwords and the Freally Link key in plain text. write_atomic created
it, and every other config file the app saves (profiles, workspace,
snapshots, Quick Actions, dock presets, backups), with the default
umask: mode 644 on a typical Linux or macOS machine, readable by every
user on it.

write_atomic now creates its temp file with mode 0600 on Unix, as the
file is made, so it is never readable by others even for a moment. The
rename keeps the mode, and a rewrite keeps it too. On Windows nothing
changes: the files stay under the user's profile folder and its ACL.

Test (Unix only; watched failing first in WSL on the Linux build: mode
644): a saved file is 0600, and still 0600 after a rewrite. Settings
tests: 28 passing on Linux (WSL), 27 on Windows (the Unix test is not
compiled there); clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Quick Actions are checked before they are saved, and aux_window_close closes only aux windows (Gemini's review, S-34)

`e8c2871`, 2026-12-02

- aux_window_close closed any window by label, the main window included.
  It now refuses anything is_valid_label does not accept (projector-…
  and multiview only; the existing test pins that "main" is not one). No
  UI code calls it today; it stays registered for the opener.
- The Quick Actions grid was stored with any label, colour or command,
  unbounded. A command off the allowlist was only refused when its
  button fired. Saving now checks each button: a label, like a page
  name, of at most 64 characters; a colour that is #rrggbb or empty, as
  the type documents; a command on remote_api's allowlist; and a pad id
  that is present and at most 128 bytes. Firing still goes through the
  same allowlist. The LAN panel already drew labels with textContent and
  colours through style.borderColor, so this is bounds and tidiness, not
  an injection fix.

Checked against the editor: every command it can save (its presets,
setProgramScene, runMacro) is on the allowlist, and its colour input
always gives #rrggbb.

(the rest: `git show e8c2871`)

### Preview frames: a release build no longer lets the dev server's origin read them (Gemini's review, S-33)

`8cfd292`, 2026-12-02

The preview:// protocol's CORS allowlist held three origins in every
build: the two production webviews and `http://localhost:1420`, the
`tauri dev` server. A release build therefore allowed that origin too,
so whatever a user ran on port 1420 could read the live program,
preview and source JPEG frames cross-origin.

app_origins(dev) now gives the dev origin only in a dev build
(cfg!(debug_assertions)); a release build allows the two production
origins alone. An unknown origin is still answered with the first
production origin, never echoed.

Test (watched failing first: the release list held localhost:1420):
the release list has no dev origin, the dev list has it, and both keep
the production origins with tauri.localhost first. The app's preview
tests: 10 passing; clippy -D warnings clean in debug and in release
(check only).

### LAN servers: the web panel serves at most 16 clients, and neither password check reveals a length (Gemini's review, S-32)

`924e24f`, 2026-12-02

- The web panel's accept loop gave every connection a thread of its
  own, without limit, so a flood of connections from the LAN could
  exhaust the machine's threads. It now serves at most MAX_PANEL_CLIENTS
  (16) at once. Each served client holds a ClientSlot, given back when
  its thread ends, and a connection over the cap is closed unread.
- The panel's password check and Freally Link's key check were constant
  time across the bytes they compared, but both returned early on a
  length mismatch, which told a prober the secret's length. Both now go
  through secrets_equal() (fcap-encode's link module), which compares
  the two SHA-256 digests in full every time, whatever the lengths.
  An empty Link key still matches nothing.

Not changed: Link already serves one receiver at a time and holds that
slot behind the pairing check with JOIN_TIMEOUT, so a wrong-key peer
cannot hold it longer than that.

(the rest: `git show 924e24f`)

### Concat lists: a file name with a line break is refused, never written as directives (Gemini's review, S-31)

`97c0cb5`, 2026-12-02

The playlist's ffconcat script (decode.rs) and the replay buffer's
concat list (remux.rs) put each path into a single-quoted `file` line,
escaping only `'`. The concat demuxer reads its list a line at a time,
so a line break in a name (legal on Linux and macOS) ended the quoted
name, and the rest became directives of its own: `file` of any path,
which `-safe 0` lets ffmpeg open. Quoting cannot carry a line break.

concat_quoted() (decode.rs) now does the quoting for both writers and
refuses a path holding \n, \r or NUL with a plain error. The replay list
is built in full before its file is created, so a refused name leaves
no half-written list behind.

(the rest: `git show 97c0cb5`)

### Streaming: the rehearsal sink is truly loopback, and a WHIP token is never sent in the clear or with a line break (Gemini's review, S-30)

`05b19fd`, 2026-12-02

- The rehearsal lane's loopback-only rule was a prefix check,
  `starts_with("tcp://127.0.0.1:")`. ffmpeg reads `127.0.0.1:1234@` as
  login details, so `tcp://127.0.0.1:1234@elsewhere:9000` published raw
  TCP to `elsewhere`. The whole authority is now checked: exactly
  127.0.0.1, a numeric port, no login details. (The app's own sink URL
  is `tcp://127.0.0.1:{port}` and passes.)
- The WHIP bearer token went into ffmpeg's -authorization header
  unchecked: a line break in it wrote headers of its own. A token holding
  any control character is now refused.
- Over plain http:// the token went out readable. A token is now sent
  only over https:// or to this machine (127.0.0.1, localhost, [::1];
  login details never count, so `localhost@elsewhere` is elsewhere).
  Adjusted from Gemini's "require https for WHIP": without a token,
  plain http:// stays allowed. A LAN media server with no auth is a real
  setup, and there is nothing to give away.

The publish checks moved, unchanged otherwise, from spawn_rtmp into
check_publish(plan), so they can be tested without starting ffmpeg.

(the rest: `git show 05b19fd`)

### Linux screen capture: frames cut by the chunk, alpha by the row, and a dead stream ends the capture (Gemini's review, B-28)

`5e35a83`, 2026-12-02

The PipeWire (Wayland portal) capture path:

- Each buffer's chunk says where the frame starts (offset), how many bytes are
  valid (size), and whether the producer marked it damaged (CORRUPTED). All
  three were ignored. A frame not at the buffer's start was read from the wrong
  place, a short or empty chunk was read past its valid bytes, and a damaged
  frame was shown. cut_frame now takes the frame from the chunk's valid bytes
  only, and a corrupted chunk is dropped.
- For BGRx/RGBx, alpha was forced in 4-byte steps across the whole buffer. With
  row padding that is not a multiple of 4, it landed in the padding and then in
  the next row's colour bytes. It is now forced on each row's pixels only.
- Nothing listened to the stream's state. When the user stopped sharing, or the
  source went away, the capture waited on a dead stream for good. A
  state_changed listener now quits the loop on Error or Unconnected, and the
  capture ends with that reason (a requested stop is still a clean end).

cut_frame lives in its own module (crates/capture/src/chunk.rs), so it is tested
on every platform.

(the rest: `git show 5e35a83`)

### Game Capture: no hook in 32-bit games, a loaded hook is believed, D3D12 is given up on at once, consent on every path (Gemini's review, B-27)

`31e5565`, 2026-12-02

- The 64-bit hook DLL was injected into 32-bit (WoW64) games. The remote thread
  then started at our 64-bit LoadLibraryW address and crashed the game.
  Injection now asks IsWow64Process first and refuses a 32-bit game, or one
  whose bitness Windows will not report, which falls back to Window Capture.
- LoadLibraryW's module handle comes back as the remote thread's 32-bit exit
  code. A module mapped at a 4 GiB boundary read as 0, and so as "rejected",
  though it had loaded. A 0 is now checked against the process's module list
  (K32EnumProcessModulesEx, so the open adds PROCESS_VM_READ) before it counts
  as a refusal.
- A D3D12 game's hook says at once that it cannot capture (a control block
  naming D3D12, not alive), but the app's wait only looked for "alive" and sat
  out its whole 5 s first. hook_status now tells Missing, Armed and Unsupported
  apart, and the wait ends on Unsupported.
- Re-attaching to a game already hooked asked no consent at all, so a withdrawn
  consent, or a pid reused by another program, still attached. confirm_consent
  (the game named, and what the pid runs now) is asked on every path before
  anything else.

(the rest: `git show 31e5565`)

### Per-app audio: start() reports a capture that cannot start, and COM accepts an STA thread (Gemini's review, B-30)

`73f86e7`, 2026-12-02

- ProcessCapture::start returned Ok as soon as its thread was spawned, before
  WASAPI process-loopback activation had even run. An activation, Initialize
  or Start that failed (access denied, an old Windows, a process that cannot be
  captured) reached only a log line. The source sat silent with no error shown,
  and the app never retried, since the capture had "started". start() now waits
  for the capture thread to report that the stream started, or why not, and
  returns that error. The activation wait is bounded (5 s), so start() is never
  stuck behind it; on a timeout the completion event is left open rather than
  closed under a handler that may still signal it.
- COM init asked for the multithreaded apartment, and on a thread already in a
  single-threaded one it failed with RPC_E_CHANGED_MODE, and so did the whole
  call. Tokio's blocking-pool threads are reused, and the virtual camera
  initialises COM as STA on whichever one runs it. ComGuard now uses the thread's
  apartment as it is and does not tear it down.

(the rest: `git show 73f86e7`)

### Virtual camera: a restart stops the old device, a failed start removes the new one (Gemini's review, B-24)

`c563c8a`, 2026-12-02

- start() called while a camera was already running overwrote its handle. The
  old IMFVirtualCamera was dropped without Stop/Remove, so a zombie device
  stayed registered in Windows, beside its still-open shared mapping. start() now
  stops and removes a running camera first, as stop() does.
- When IMFVirtualCamera::Start failed, the device just created was left
  registered behind the error. It is now removed before the error returns.

No unit test: both need the virtual-camera source registered with Windows, which
it is not on this PC (start() refuses before reaching either). fcap-vcam-win 3 of
3; clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Virtual camera: frames cross processes under a seqlock (Gemini's review, B-32)

`0cd7235`, 2026-12-02

The app writes program frames into shared memory, and the virtual camera's
source DLL (inside Windows' Frame Server) copies them out. Header and pixels
crossed as plain byte copies with no ordering, so the source could copy a slot,
or a header, while the app was rewriting it and serve a torn frame, or one whose
size did not match its pixels.

The header's sequence is now a seqlock. The app makes it odd before it touches
a byte of a frame and even again (+2 a frame) once the frame and its header are
whole, with release fences between. read_streaming_frame, the source's only way
to a frame now, copies the frame out and keeps the copy only if the sequence
was even before it and unchanged after it (acquire fences). Otherwise it waits
a millisecond and tries again, up to 8 times. A write takes a few milliseconds
of a frame's ~33, so a collision is rare and short. TransportView no longer hands
out a slice into the live region; it is a header peek for the geometry.

The protocol version goes to 2, so an app and a source DLL from different builds
refuse each other ("no signal") rather than misread each other.

(the rest: `git show 0cd7235`)

### Remote guests: the green room holds screens, and no race leaks media or items (Gemini's review, B-41)

`ea14194`, 2026-12-02

The remote-guest session (ui/src/remote/spike.ts), host and guest sides:

(the rest: `git show ea14194`)

### Guest join: a malformed link no longer kills the page, and an ended session keeps its message (Gemini's review, B-42)

`2466368`, 2026-12-02

- decodeURIComponent was unguarded in the join page's parseToken and the app's
  parseInviteInput. A link with a malformed escape (`#token=%ZZ`) threw a
  URIError: on the join page before any listener was attached, so the page was
  dead. Both now read no token from it, and the page says the invite is missing
  or damaged, as for any other bad link.
- After Leave, a removal, a ban, the host ending the session, or giving up on
  reconnecting, the page called describeInvite(), which replaced that message
  with "You're invited". settleInvite() now re-enables Join while the invite is
  good and keeps the message; only an invite that is no longer good replaces it.
- teardown() left the cue countdown running and the cue and green-room banners
  up after a session ended. It now clears the timer and hides both.

(the rest: `git show 2466368`)

### Hotkeys: chords sharing a follower key, chord layers, and the Transition key's pair rule (Gemini's review, B-39)

`963988f`, 2026-12-02

- The chord follower table was keyed by the follower key alone. Two chords
  ending on the same key (Ctrl+K then A, Ctrl+J then A) overwrote one another,
  and only the last one set worked. It is now keyed by (leader, follower); the
  leader is spelled as its key is bound, so every chord on one leader arms
  together. A chord whose leader key is already a plain hotkey could never arm;
  it is now logged instead of stored.
- A layered macro fired by its own key only on its layer, but by a chord on any
  layer. Both now ask the same check (fires_now).
- The Transition hotkey started the default transition even where the scene
  pair had its own rule (CAP-N21). The UI's Take and the remote API applied the
  rule. The take is now one function (commands::studio::take) that all three
  use.

The macro bindings are built by macro_tables, a plain function, so the follower
table is tested without a running app.

Test: two chords may end on the same key (both found; watched failing first:
the first was overwritten). freally-capture 249 of 249; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Vertical-only streams count as live for Go Live, the tally, automation and MIDI (Gemini's review, B-33)

`f59ff88`, 2026-12-02

Four places asked the stream bridge wants_frames(), which is true only while the
main canvas is being streamed, when they meant "is a stream live at all". A
stream to the vertical canvas alone read as off:

- the Go Live hotkey tried a second start instead of stopping it;
- the LAN panel's tally stayed dark;
- automation's streaming signal stayed false;
- the MIDI surface's live LED stayed off.

All four now ask is_live().

No unit test: these read the running app's state. freally-capture 248 of 248;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### CEF runtime: one of another major no longer counts as installed (Gemini's review, B-12)

`6a0a2c9`, 2026-12-02

installed() accepted any verified marker. After an app update moved
PINNED_CEF_MAJOR, the old libcef still counted as installed: it was loaded and
failed CEF's API hash at launch, and Install returned early saying it was done,
so there was no way to upgrade short of removing it by hand. A runtime whose
marker is of another CEF major now does not count: the panel offers Install, and
install() replaces it as it does for a fresh install.

The marker check is split into installed_in(root) so it is tested without the
real cache.

Test: only the pinned major counts as installed (a marker one major older reads
as not installed; watched failing first). fcap-encode 122 of 122 (3 ignored, as
before); clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify,
code review, security review) before this push.

### Recording sinks: stderr held as a bounded tail, and an ffmpeg never left orphaned (Gemini's review, B-21)

`e2e1114`, 2026-12-02

- The recording, alpha-export and replay sinks read ffmpeg's whole stderr into
  memory and cut it to its last 4 KiB only when ffmpeg ended. Hours of warnings
  grew without bound. read_tail now keeps only the last 4 KiB as the bytes
  arrive. The stream sink already kept a bounded tail line by line; it now uses
  the same STDERR_TAIL cap.
- In all four sinks, an error after ffmpeg had started (a reader or writer
  thread that would not spawn, an audio lane that failed) returned with `?` and
  dropped the Child. A dropped Child is not killed, so ffmpeg ran on, orphaned.
  The child is now held in a ChildGuard that kills and reaps it unless the sink
  is made and keeps it.

Tests: only the tail of stderr is held (4 MB in, the last 4096 bytes out, under
64 KiB of capacity); a sink never made kills its ffmpeg (a sleeper process is
gone once its guard drops). Both were watched failing first (4 MiB held; the
child outlived its guard). fcap-encode 121 of 121 (3 ignored, as before); clippy
-D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Reverse playback: every ffmpeg pass is checked, and nothing is left behind (Gemini's review, B-20)

`1f58bd1`, 2026-12-02

reverse_wire_file renders a reversed copy of a clip in three ffmpeg passes:
split, reverse each segment, and join.

- None of the passes' exit status was checked. A failed split or reverse
  counted as done and the next pass worked on nothing. Each pass now goes
  through run_pass, which returns an error, with the tail of ffmpeg's own
  message, when the exit is not success.
- An error return left the work folder and its segments in the temp folder. The
  folder is the reversal's own (per process and per file), and it was already
  removed on success. It is now removed however the reversal ends.
- A join that failed partway left a partial dst. Both callers reuse an existing
  dst as their cache, so the broken reversal was served from then on. The join
  now writes in the work folder and is renamed into place only when whole (both
  callers keep the work folder and dst in the temp folder, one volume).

(the rest: `git show 1f58bd1`)

### Rundown: a cue runs its scene, then every step, in order (Gemini's review, B-36)

`8f15c3a`, 2026-12-02

Firing a rundown cue spawned one thread for its scene cut and one per action, so
they ran in no particular order: an action could land before the scene it was
written for. Only Action steps ran at all; a cue's Wait and SetVariable steps were
silently dropped.

A cue is now one macro run: cue_steps makes its scene cut the first step and keeps
every step as written. automation::run_steps queues the cue as a plan beside any
macro already running, the way run_macro_by_name does, so it runs in order with
its waits parked and its variables set, by the same runner macros use.

Test: a cue runs its scene, then every step, in order (scene cut, SetVariable,
Wait, action; watched failing first: the Wait and SetVariable were dropped).
freally-capture 248 of 248; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### MIDI: commands run in the order they came, on one thread (Gemini's review, B-35)

`00f887a`, 2026-12-02

Every inbound MIDI message that maps to a command spawned its own OS thread to
dispatch it. A fader sweep sends dozens of control changes a second, so its
threads raced. The last to finish, not the last sent, set the fader (it could
settle on a stale value), and every message cost a thread. Commands now go
through a channel to one dispatcher thread, which runs them in arrival order, off
midir's callback thread as before.

No unit test: dispatching needs the running app. freally-capture MIDI tests 5 of
5; clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code
review, security review) before this push.

### Post-record pipeline: no lost wakeup, and a panicking job no longer wedges it (Gemini's review, B-34)

`57bfd48`, 2026-12-02

The pipeline runs one drain worker: a push queues its files and starts a worker
only if `running` was clear.

- Lost wakeup: the worker found the queue empty and then cleared `running`. A
  push between the two saw `running` still set, started nothing, and its files
  waited until the next recording pushed again. After going idle the worker now
  looks at the queue once more and, if work came, takes it back (unless a new
  worker already has).
- Panic wedge: a job that panicked took the worker with it and left `running`
  set, so no worker ever started again. Each job now runs under catch_unwind; a
  panic is reported and the next job runs.

The loop is a plain drain() over the queue and the flag, so it is tested without
a running app.

Test: a job that panics does not stop the pipeline (jobs 1 and 3 run, the
pipeline ends idle; watched failing first). The lost-wakeup window is a race, so
it has no deterministic test. freally-capture 247 of 247; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### LAN panel teleprompter scrolls at the reading pace (Gemini's review, B-10, part)

`95f9592`, 2026-12-02

The desktop teleprompter's offset and speed are in characters (a reading pace,
12 characters a second by default). The LAN panel's /teleprompter view
translated them as lines, offset x font size x line height, so it ran about 70
times too fast and was past the script in seconds. The panel now places the
reading position where the browser lays out that character (a Range over the
track's text), or in proportion to the text when it cannot measure.

Left in the handoff: the panel does not yet mirror the desktop's caesura pauses
or countdown pre-roll.

No unit test: this is the panel page's own script, which no test drives. It parses
(node --check over the extracted script); freally-capture's web panel tests pass.
Reviewed by Claude (simplify, code review, security review) before this push.

### Backup restore on a fresh machine is no longer refused (Gemini's review, B-11)

`3277791`, 2026-12-02

A .fcapbackup strips its secrets, among them the LAN panel's and the remote
control's passwords and the browser docks' URLs, and a restore grafts this
machine's own back. A fresh machine has none to graft. An enabled panel or remote
control with no password, or a dock with no URL, fails validation, so the whole
restore was refused. As settings_to_restore already does for Link (no key, Link
off), a panel or remote control with no password now comes back off, and a dock
with no URL is left out. Where this machine has its own passwords and URLs,
nothing changes: they are grafted back and stay on.

Test: a restore on a fresh machine validates: both features come back off and the
URL-less dock is left out (watched failing first). freally-capture 246 of 246, the
existing Link and secret-graft restore tests included; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### LAN web panel: an encoded key matches, and a split request is read whole (Gemini's review, B-9)

`b35995c`, 2026-12-02

- The panel's key rides its link (and QR code) URL-encoded, but the server
  compared the raw query text with the password, so a password holding a space,
  &, + or % never matched. The key is now percent-decoded before the
  (constant-time) comparison.
- The request was one read() into a 16 KiB buffer: whatever the first TCP segment
  held. A POST whose body came in a later segment lost its command. The request is
  now read until its headers end and Content-Length's body has arrived, within
  the same 16 KiB cap and one I/O timeout overall (a trickling client cannot hold
  the panel).

Test: an encoded key matches its password (and an undecoded one does not); a
request split across reads is read whole (both watched failing first).
freally-capture 245 of 245; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Export: an absurd audio jump in a .frec is refused, not allocated (Gemini's review, B-19)

`a35ab22`, 2026-12-02

FfmpegSink::write_audio pads a gap in the audio (a block dropped upstream) with
silence so the stream ffmpeg reads stays aligned. On export the position comes
from the .frec file, and the gap was allocated whole, (sample_pos - next_pos) x 2
floats at once, so a damaged or crafted position asked for exabytes and the
export aborted. A gap longer than a minute of audio is now refused as damage (a
real gap is a few blocks), through silence_gap.

Not changed, after checking: B-22's .frec reader allocations are already bounded
(payloads and the index at 256 MiB, the canvas at 16384 x 16384), its u32
truncation is on the writer's side over in-memory data, and the 32-bit index
overflow does not arise on the 64-bit builds.

Test: an absurd audio jump is refused, not allocated (u64::MAX and a minute plus
one frame refused; a normal gap padded). fcap-encode 117 of 117; clippy -D
warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review, security
review) before this push.

### Media source: seeking or changing track while paused no longer hangs (Gemini's review, B-13)

`c6842f7`, 2026-12-02

Each media stretch runs an audio pump that, while paused, sleeps instead of
reading its pipe, and leaves that loop only on the studio's stop. A stretch that
ended because of a seek or a playlist track change killed the decoders and joined
the pump. But a paused pump was asleep, never saw its pipe close, and kept
waiting for a stop that was not coming, so the join, and with it the source,
hung for good. Each stretch now has its own "over" flag, set before the pump is
joined. The pump leaves its pause loop, reads its closed pipe's EOF, and ends.

No red test: this runs ffmpeg child processes, which the unit tests do not.
fcap-sources 156 of 156; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### LTC decoder: a dropout no longer stops it locking again (Gemini's review, B-17)

`75db31a`, 2026-12-02

The LTC decoder measures runs between sign changes and adapts its half-period
estimate toward what it sees. Silence is one long run with no sign change. Taken
as a bit, it pulled the estimate far up (5% toward half of a second-long run).
Every real transition after it was then shorter than a third of the inflated
half-period, so it was skipped as a glitch, and since only accepted intervals
adapt the estimate, it never came back. One dropout stopped timecode for good. A
run longer than four half-periods (two whole cells) is now a dropout: it breaks
the bit in progress and teaches the estimate nothing. 24, 25 and 30 fps differ by
far less than that, so a rate change still adapts.

Test: a dropout does not stop the decoder locking again (2 s of LTC at 01:00:00,
1 s of silence, 2 s at 02:00:00; watched failing first: still on hour 1).
fcap-audio 86 of 86, the round-trip at every rate included; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### HDR tone map: the brightest highlight draws white, not black (Gemini's review, B-29)

`c63c540`, 2026-12-02

An FP16 scRGB capture marks a highlight brighter than a half can hold as +inf.
half_to_f32 passed infinity on, and every operator then computed inf / (1 + inf)
(Reinhard, MaxRgb's ratio) or the like: NaN, which encodes as black. The
brightest part of a frame (a sun, a lamp) drew as a black hole. +inf now decodes
as the largest finite half, 65504, and every operator maps it to white. NaN halves
still decode as black, as before.

Test: the brightest highlight draws white under Clip, Reinhard, MaxRgb and
BT.2408 (watched failing first: Reinhard drew [0, 0, 0]). fcap-capture 58 of 58;
clippy -D warnings clean; rustfmt clean. Reviewed by Claude (simplify, code review,
security review) before this push.

### Native preview: the overlay never writes past its fixed buffers (Gemini's review, B-14, part)

`859a62c`, 2026-12-02

The overlay's vertex buffers are fixed (96 line vertices, 64 triangle vertices),
and writing more than they hold panics inside wgpu's write_buffer. Through the app
that cannot happen: its setter clamps the untrusted counts (at most 4 safe areas
and 16 guides, 74 line vertices in the worst case), so Gemini's 48-guide case
never reaches the compositor. The compositor crate did not hold the bound itself,
though, so any other caller could overrun it. The scratch vertices are now cut to
the buffers' capacity before they are written.

No red test: the overrun panics in the GPU write, which the unit tests do not
drive. The compositor's tests are green (83 of 83); clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Split timer: an absurd .lss time or a narrow face no longer panics (Gemini's review, B-18)

`43338e4`, 2026-12-02

A .lss file is untrusted. Its RealTime values were turned into milliseconds with
plain u64 arithmetic, so an absurd hours or days field overflowed: a panic in a
debug build, a wrapped time in a release one. The running sums for the
best-segments and average comparisons, and the average's history sum, could
overflow the same way. The timer face computed w - pad and h - pad as usize, which
underflowed when the face was narrower than its padding (a 12 px wide timer at a
96 px size).

The time is now built with checked arithmetic (an absurd field is no time), the
sums are checked (an overflow ends the comparison there), and the face's
positions saturate.

Test: an absurd time reads as no time; a face narrower than its padding still
draws (both watched failing first, with "attempt to multiply with overflow" and
"attempt to subtract with overflow"). fcap-sources green; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Teleprompter, telestrator, keyer opacity: a number from the window is finite (Gemini's review, B-40)

`76c3520`, 2026-12-02

f32::clamp passes NaN through, so a NaN from the webview became the teleprompter's
speed, font size, countdown, pause or scroll position, a telestrator stroke's
points, colour, width or fade time, or a downstream keyer's opacity, and stayed.
The teleprompter scrolled nowhere. A NaN step jumped to the end (min with NaN
takes the other side). A stroke with a NaN fade never faded, since age > NaN is
always false.

A small numbers::clamp_finite clamps a finite value and otherwise falls back.
Setters keep their current value; the stroke's parts fall back to plain
defaults. A non-finite fade means the stroke does not fade, and a non-finite step
is the usual step.

Test: a number that is not finite changes nothing (teleprompter: speed, font,
setSpeed, seek, stepForward) and is never drawn (telestrator: fade, colour, width,
point); both watched failing first. freally-capture 243 of 243; clippy -D warnings
clean; rustfmt clean. Reviewed by Claude (simplify, code review, security review)
before this push.

### Session report: its folder is made before it is written (Gemini's review, B-38)

`7ba2fb4`, 2026-12-02

write_session_report wrote the .md and .html straight into the report folder: the
first recording's folder, else the recordings folder. A session that recorded
nothing could leave that folder unmade, so both writes failed (logged, never
fatal) and no report appeared. The folder is now created first, and a failure
there is logged the way the writes' failures are.

No unit test: this needs the running app's settings and paths. freally-capture
report tests 21 of 21; clippy -D warnings clean; rustfmt clean. Reviewed by Claude
(simplify, code review, security review) before this push.

### Session report and AV-sync calibration: no panics on a restarted counter, a narrow frame or a NaN (Gemini's review, B-37, B-38)

`5959ea7`, 2026-12-02

- The session report's dropped-frame count was the last sample's counter minus
  the first's. A counter that restarted mid-session (a capture source re-opened)
  ends lower, so the u64 subtraction underflowed: a panic in a debug build and an
  absurd count in a release one. It saturates at 0.
- Calibration's mean_luma checked only that the frame's data covers stride x
  height. A stride narrower than its rows (width x 4) passed that check and was
  indexed past the end of the frame. Such a frame now reads as nothing. The
  flash/beep pairing sorted with partial_cmp().unwrap(), which a NaN time
  panicked; it uses total_cmp.

Test: a counter that restarted reports no negative drops; a frame narrower than
its rows reads nothing (both watched failing first, with the panics Gemini
named). freally-capture 240 of 240; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Audio filters: every control finite before it reaches the mixer (Gemini's review, B-16)

`e3fa872`, 2026-12-02

A NaN or infinite audio-filter control (a hand-edited scene file, or the webview)
went to the mixer thread as it came. The filters clamp each control into range,
but NaN passes through clamp. A NaN limiter threshold then made a NaN ceiling,
used as clamp's bounds per sample, which panics on the mixer thread. NaN release
or attack times made NaN coefficients that poisoned the filter's state for good.

AudioFilterKind::make_finite turns any non-finite control into 0 (and the build's
existing clamps then put 0 on the nearest legal value). It runs on every way a
filter comes in: AudioFilter::new (add and set), update_audio_filter, and
AudioSettings::clamp, the load-time repair.

Test: a filter never holds a number that is not finite (a NaN/inf limiter through
new, a NaN/-inf parametric band through the load repair; watched failing first).
fcap-scene and fcap-audio 185 of 185; clippy -D warnings clean; rustfmt clean.
Reviewed by Claude (simplify, code review, security review) before this push.

### Scene: a source only a downstream keyer uses is kept (Gemini's review, B-15)

`bae11ab`, 2026-12-02

Collection::gc_sources kept the sources scene items reference and dropped the
rest. A downstream keyer's source counts as in use everywhere else
(is_source_referenced), and sanitize's own comment says a live layer keeps its
source alive through the gc, but the gc counted scene items only. Removing a
source's last scene item therefore deleted a source a keyer still showed, and the
next sanitize dropped the keyer with it: the operator's logo bug was gone. The gc
now counts keyers too.

Test: a source only a keyer uses outlives its scene item, and the keyer survives
sanitize (watched failing first). fcap-scene 99 of 99; clippy -D warnings clean;
rustfmt clean. Reviewed by Claude (simplify, code review, security review) before
this push.

### Capture: three of Gemini's critical bugs (2026-12-02)

`c89f214`, 2026-12-02

- B-1: arming the replay buffer deadlocked its status thread. In
  `state.lock_inner().is_some() && app.emit(.., &state.status())`, the guard from
  the left side lived until the whole condition ended, and status() takes the same
  mutex. The answer is now taken and the guard dropped first. (No red test: an armed
  state needs a live ffmpeg session.)
- B-2: every Save As (a backup, a scene pack, a filter chain, a workspace) opens the
  dialog plugin's save dialog, and the main window's capability allowed only `open`,
  so each was refused. dialog:allow-save is granted.
- B-7: the CEF browser host wrote CEF's BGRA paints as they came, while the protocol
  and the app read RGBA: every browser source had red and blue swapped. bgra_to_rgba
  converts each paint (into a reused buffer). The CEF path itself builds only with the
  CEF SDK, absent here; the conversion is tested in the skeleton build.

Disagreed, in the handoff: B-3 (the teleprompter projector and the other auxiliary
windows already have their capabilities, teleprompter-projector.json and
aux-window-close.json); B-8 (-DWIN32 on other OSes: the CEF workflow's last macOS
build and smoke passed with it).

(the rest: `git show c89f214`)

### Every form of a stream key is scrubbed from ffmpeg's output (Gemini's review, S-15)

`4324aef`, 2026-12-02

The stream sink scrubbed each publish URL from ffmpeg's stderr (which reaches the
visible error and bug reports) only as configured. ffmpeg can also print the stream
key alone (its playpath) or the URL with the default port written in
(rtmp://host:1935/...). secret_forms now gives the scrubber all three; a last path
segment shorter than 8 characters (`live`) is not taken for a key.

Test: a line with the key alone and the port-written URL leaks nothing (watched failing
first); fcap-encode 116 green; clippy -D warnings clean; rustfmt clean. Reviewed by
Claude (simplify, code review, security review) before this push.

### Security fixes from Gemini's review: network paths, runaway scripts, pack shaders (2026-12-02)

`caf574e`, 2026-12-02

- S-11 (partly): an Image or Slideshow path is never read from the network. Their
  shared loader read any path it was given, and a collection (an imported pack's
  included) can name \host\share\x.png: on Windows the read alone authenticates to the
  host. The test reproduced it first (a 21-second SMB attempt to a reserved test
  address). fcap-sources' remote_path also learns what the app's is_remote knew: any
  mix of two leading separators, after any leading whitespace, is UNC. Not changed:
  the other sites Gemini lists take paths the user picks in a file dialog.
- S-24: a Lua script is stopped after 50 million instructions, at load and per event
  (it froze the scripting thread forever; the test hung first), holds at most 64 MiB,
  and has no collectgarbage. The coroutine library was never loaded, so the per-thread
  hook cannot be escaped.
- S-26 (partly): a pack's user shaders arrive switched off, their code kept, for the
  user to turn on knowingly; a `loop {}` shader hung the GPU on import. Disagreed: a
  NaN blur radius cannot arrive, as JSON cannot spell NaN and an overflowing number
  reads as infinity, which clamp handles.

(the rest: `git show caf574e`)

### More security fixes from Gemini's review, each checked in the code first (2026-12-01 night)

`c54077e`, 2026-12-01

- S-22, S-23: a remote guest's frame and a plugin's frame are refused past 16,384 px a
  side. 2^31 by 2^31 wrapped to 0 bytes after `* 4` in a release build, so an empty
  buffer passed the length check (and the guest frame's stride wrapped too).
- S-14: backups and scene packs carry no secret: the Link output's key joins the
  settings' secret list, and every LAN Ingest passphrase and Freally Link key in a
  collection is blanked, wherever the source sits. A restore keeps this machine's own,
  by source id, as it already did for the settings; where this machine has no Link key,
  Link comes back off instead of the whole restore being refused.
- S-10: the LAN Ingest waiting card (program output, possibly live) shows where to send
  and "(passphrase required)", never the SRT passphrase; the settings still give the
  operator the full URL.
- S-12: a name read from workspace.json (which a restored backup writes) is a file name
  or Default, never a path; the autosave writes to it. The merge view's collection name
  is checked the same way, and pruning snapshots acts only on an id that is its own
  file's name.
- S-16: a pack inflates within 4 GiB in all and 64 MiB per JSON entry; a …

(the rest: `git show c54077e`)

### Security fixes from Gemini's review, each checked in the code first (2026-12-01 night)

`8d84b98`, 2026-12-01

Critical:
- S-8: the chat link check refuses a backslash, whitespace or a control character
  anywhere and userinfo or a port in the host, so `https://169.254.169.254\@youtube.com`
  (which the HTTP client reads as the internal address) no longer passes as YouTube.
- S-9: the remote-control socket refuses a handshake that carries a browser's Origin
  (any web page could reach 127.0.0.1), serves at most 16 connections, and slows
  password guessing across every connection (0.5 s doubling to 30 s after each wrong
  answer). Found on the way: an accepted socket inherited the listener's non-blocking
  mode on Windows, so the handshake failed whenever the client's bytes were late; it is
  set blocking now.
- S-1: the virtual camera believes only a real camera size (1..7680 x 1..4320) from the
  shared header, sizes buffers with checked maths, and never copies past the buffer it
  was given inside the Frame Server.
- S-2: the camera DLL's factory, source and stream each hold a count while alive, so it
  cannot be unloaded under any of them; null class and interface ids are refused.
- S-6: writing through the consumer's read-only control mapping is refused, not an
  access violation from …

(the rest: `git show 8d84b98`)

### Oscillate is now Freally Wavelyne: every mention renamed, the shared kits re-synced from Freally Bugs, the docs site rebuilt with its translations re-keyed (owner, 2026-12-01)

`941e717`, 2026-12-01

## 2026-11

### The contact is freallyproducts@gmail.com everywhere: EULA, LICENSE, PRIVACY, README, bug reports

`c874f64`, 2026-11-30

Finishes the owner's rule of 2026-10-06 (131995d did Cargo.toml, SECURITY.md and the e2e mock):
the last six tracked files carried his personal address.

- EULA.md: the Licensor line and the copyright line. EULA_VERSION is not bumped: only the
  contact changed, not the terms, so no one is asked to agree again.
- LICENSE, PRIVACY.md, README.md: the contact lines.
- src-tauri/src/bugreport.rs: REPORT_EMAIL (the mailto: and Gmail-compose reports now go to
  the business inbox) and the three tests that pin it. The URL bounds are computed from the
  head's length, so the two extra characters change no limit.
- src-tauri/src/buildinfo.rs: the doc comment (CARGO_PKG_AUTHORS already says it).

rustfmt --check is clean. The Rust tests were not compiled here (the owner is starting the
installer builds); the next ci:local runs them. [skip ci]

## 2026-08

### fix(ci): stage icudtl.dat for the Linux smoke; widen the SDK inventory (#51)

`f07344e`, 2026-08-19

The loader path worked — libcef.so now loads and the host starts. It then died
one step further on:

    ERROR:base/i18n/icu_util.cc:232] Invalid file descriptor to ICU data received
    cef-smoke: no header (got 0 bytes)

Chromium could not find its ICU data. The inventory shows why: the Linux dist's
Release/ holds libcef.so, the GL/Vulkan libs, chrome-sandbox and
v8_context_snapshot.bin — but NO icudtl.dat. The staging step only copied
`Release/*.so` and `Release/*.bin`, so the file was never placed beside the
binary.

Copy it by NAME from anywhere in the dist rather than assuming a directory,
since which one holds it varies, and stage the `.json` (the swiftshader ICD)
and versioned `.so.1` files that the previous glob also missed. The staged
directory is now listed so a future failure shows what was actually there.

The inventory also now covers Resources/ and locates icudtl.dat explicitly.

(the rest: `git show f07344e`)

### fix(ci): give the Linux smoke a loader path; inventory the staged SDK (#50)

`8aee367`, 2026-08-19

Windows and macOS now build the CEF backend — the first time either has ever
done so. Ubuntu got further still, all the way to the render smoke, and died at
startup:

    error while loading shared libraries: libcef.so: cannot open shared object
    file: No such file or directory
    cef-smoke: no header (got 0 bytes)

The step already copies libcef.so next to the binary, but Linux's loader does
not search the executable's own directory, so the copy alone achieves nothing.
Set LD_LIBRARY_PATH to the SDK's Release dir and that copy.

Also add an inventory step. The Windows build reported `cef_sandbox.lib is not
in …/Release`, and whether the renderer sandbox can be enabled AT ALL hinges on
that one file — so list what the dist actually contains instead of guessing
which distribution carries it. That is a security-relevant answer worth having
on the record either way.

### fix(browser-host): link CEF per platform; make the sandbox optional (#49)

`08d7eb3`, 2026-08-19

The lints cleared, so all three OSes reached the LINKER — and every one failed
there, for two different reasons.

1. The library name is not the same on every platform. Windows ships the import
   library `libcef.lib`, so the link name really is `libcef`. Linux ships
   `libcef.so`, where the name is `cef` — rustc adds the `lib` prefix itself, so
   asking for `libcef` makes it look for `liblibcef.so`. macOS ships no library
   at all, only the "Chromium Embedded Framework" bundle. Passing the Windows
   name everywhere produced:

       rust-lld: error: unable to find library -llibcef        (linux)
       ld: library 'libcef' not found                          (macos)

   Now matched per target, with macOS linking the framework.

(the rest: `git show 08d7eb3`)

### fix(browser-host): clear the three clippy lints in the CEF backend (#48)

`ae1f66a`, 2026-08-19

The `Send + Sync` fix let the backend get all the way through type-checking on
all three OSes, so `-D warnings` now has real lints to report rather than
compile errors:

- `unused_doc_comment` — the `///` block above the generated
  `cef_api_version.rs` `include!`. rustdoc cannot document a macro invocation,
  so it becomes an error under `-D warnings`. Demoted to a plain `//` comment;
  the content is worth keeping, it just is not documentation.
- `unnecessary_mut_passed` ×2 — `cef_execute_process` and `cef_initialize` both
  take the main args by const pointer, so `&mut main_args` was asking for a
  mutable borrow neither needs. Passed by shared reference, and the bindings are
  no longer `let mut`.

None of these change behaviour; they are the first lints this file has ever been
subjected to, because nothing had compiled it until now.

### fix(browser-host): make the POSIX argv storage Send + Sync (#47)

`03aea77`, 2026-08-19

The cross-platform `main_args()` landed, and the CEF workflow got far enough to
compile it on all three OSes for the first time — which immediately found the
next problem:

    error[E0277]: `*mut i8` cannot be shared between threads safely
    error[E0277]: `*mut i8` cannot be sent between threads safely

A `static OnceLock<T>` requires `T: Send + Sync`, and the tuple held a
`Vec<*mut c_char>`. Raw pointers opt out of both, so the whole static was
rejected.

Wrap the pair in an `Argv` newtype with explicit `unsafe impl Send`/`Sync`. The
justification is real, not a rubber stamp: `ptrs` points into `owned`, both live
in the same value inside the `OnceLock`, and both are written exactly once and
only read afterwards — there is no aliasing and nothing to race on.

Also move the `main_args` doc comment back onto `main_args`; extracting the
struct had orphaned it above `Argv`.

(the rest: `git show 03aea77`)

### fix(browser-host): make the CEF backend build off Windows; unbreak the CI legs (#46)

`ab63aad`, 2026-08-19

* fix(browser-host): make the CEF backend build off Windows; unbreak the CI legs

First run where `cef-backend.yml` got far enough to actually compile the `cef`
feature, which surfaced three separate blockers. The libclang fix worked —
ubuntu now reports `libclang found in: /usr/lib/llvm-18/lib`, confirming that
`$LLVM_PATH/lib` (what the previous attempt guessed) simply does not hold it.

1. `_cef_main_args_t` has no `instance` field off Windows — 3 × E0609.
   The struct is genuinely per-OS: `instance` on Windows, `argc`/`argv` on
   POSIX. Both call sites wrote the Windows field unconditionally, so this
   backend could never have compiled on Linux or macOS. It went unnoticed
   because nothing had ever built it: the mac/Linux legs were listed as owed
   for CAP-N77. Both sites now go through one `main_args()` that fills the
   right fields, with the POSIX `argv` owned by a process-lived `OnceLock` so
   it outlives every CEF call that reads it. `GetModuleHandleW` is gated to
   Windows along with it.

(the rest: `git show ab63aad`)

### fix(ci): locate libclang by verifying the directory, not guessing it (#45)

`05b743b`, 2026-08-19

The previous fix stopped exporting LIBCLANG_PATH empty and resolved it to
`$LLVM_PATH/lib`, which the job log confirms it did:

    resolved LIBCLANG_PATH to /home/runner/work/.../llvm/lib

but bindgen still failed with the same error and, tellingly, the same EMPTY
rejected-paths list:

    Unable to find libclang: ... (invalid: [])

clang-sys lists the paths it examined and rejected, so an empty list means it
found no candidate files to reject at all — `$LLVM_PATH/lib` simply does not
hold libclang on these runners. Pointing the variable at a directory is not
the same as pointing it at the library.

Ask `llvm-config --libdir` first (the authoritative answer), fall back through
the usual per-OS locations, and only export a directory that demonstrably
contains a matching file — checked with the right pattern per platform
(libclang.so* / libclang*.dylib / libclang.dll). When nothing matches, leave the
variable genuinely unset and emit a warning listing everywhere it looked, rather
than exporting a path that will fail the same way.

(the rest: `git show 05b743b`)

### fix(ci): stop exporting LIBCLANG_PATH empty, which broke every CEF backend job (#44)

`951f8e6`, 2026-08-19

* fix(ci): stop exporting LIBCLANG_PATH empty, which broke every CEF backend job

The workflow did `export LIBCLANG_PATH="${LIBCLANG_PATH:-}"`, which sets the
variable to an EMPTY STRING when it is unset. bindgen then treats "" as a search
path it was explicitly handed, reports it as invalid, and refuses to fall back to
its normal system lookup — so all three jobs died in build.rs with:

    Unable to find libclang: "couldn't find any valid shared libraries matching:
    ['libclang.so', …], set the `LIBCLANG_PATH` environment variable … (invalid: [])"

An unset-but-exported variable was strictly worse than not setting it at all.
This was the workflow's first ever run — it is new in 1.2.0 — so nothing had
exercised it before.

Resolve it once into $GITHUB_ENV right after the LLVM install instead, so both
the clippy step and the build step inherit it (build.rs runs bindgen in both),
and leave it genuinely unset when there is nothing to point it at.

* chore(gitignore): add V1.2.0-HANDOFF.md alongside the other working docs

---------

## 2026-07

### fix(wix): MSI minor must be ≤ 255 — 0.600.0 uses wix 0.251.0, not 0.260.0

`753cc55`, 2026-07-16

The documented `wix = 200 + app-minor÷10` mapping breaks from 0.600.0 on: it
yields 260 (and 270/280/290 for 0.700–0.900), all over Windows Installer's
255 minor cap, so `light`/the tauri bundler rejects it with "app version
minor number cannot be greater than 255". CI never caught it — the debug
build runs `--no-bundle`, so only the release workflow hits the WiX bundler.

Corrected scheme going forward: increment the wix MINOR by 1 per rung from
0.500.0's 0.250.0 — 0.600.0→0.251.0, 0.700.0→0.252.0, 0.800.0→0.253.0,
0.900.0→0.254.0 — then drop the override at 1.0.0 (major 1 resets the minor).
Monotonic and ≤ 255, so MSI upgrades keep replacing older installs. Only the
MSI's internal version changes; the app/NSIS/updater/About all say 0.600.0.

### fix(wix): drop redundant desktop-shortcut fragment — Tauri already ships it (#33)

`a7b7b81`, 2026-07-15

The v0.500.0 Windows MSI build kept failing at WiX `light`: inspecting Tauri's
generated main.wxs shows it ALREADY declares `<Directory Id="DesktopFolder">`
and installs an `ApplicationShortcutDesktop` component (name "Freally Capture",
removed on uninstall) via ShortcutsFeature. Our custom fragment re-declared
TARGETDIR and DesktopFolder, so light rejected the duplicate symbols.

Remove the fragment and its tauri.conf.json wiring (fragmentPaths /
componentGroupRefs); keep wix.version 0.250.0. The desktop shortcut still ships
via Tauri's built-in, so the CHANGELOG description stays accurate — and the MSI
now bundles cleanly.

### fix(wix): use DirectoryRef for TARGETDIR in the desktop-shortcut fragment (#32)

`b32c0ad`, 2026-07-15

candle compiled desktop-shortcut.wxs fine, but light failed linking the MSI
(the v0.500.0 release build's Windows job): the fragment redeclared
`<Directory Id="TARGETDIR">`, which Tauri's main.wxs already defines, so the
two collide as a duplicate symbol at link time. Extend the existing TARGETDIR
with `<DirectoryRef>` instead. Windows MSI-only; no code or test change.

### 0.310.0 — Compositor & FX depth (Phase 3, part 1) + fixes (#28)

`9c54fec`, 2026-07-14

* 0.310.0 — Compositor & FX depth (Phase 3, part 1) + fixes

Phase 3 subset (CAP-N23/24/25/26/27):
- Blur family — directional, radial (spin), zoom, and pixelate GPU filters
- 3D / perspective transform (Tilt X/Y + Perspective); a 2D transform renders pixel-identically
- Freeze-frame filter — a per-item held snapshot, so a clone of the same source stays live
- Source clone — a one-click (chr) button; per-item filters and transform
- Downstream keyers — persistent program-output overlays (Tools panel: reorder/opacity/position)

Fixes reported against 0.301.0:
- Open Projector no longer freezes the whole desktop (borderless monitor-fill, not OS exclusive fullscreen)
- OBS scene import resolves the imported camera to this machine's device
- Help -> What's New shows the running build's changelog in-app

Also:
- Live disk-space + recording burn-rate readout in the Stats dock
- Real per-OS GitHub download counter on the docs site
- 18-locale i18n for every new string

(the rest: `git show 9c54fec`)

### fix(preview): one-click guide clearing + wider guide grab lane (#26)

`951c2a9`, 2026-07-14

Removing an alignment guide meant dragging a 1-px line off the canvas —
precision work where a miss starts an ITEM drag instead, whose magenta
snap lines read as "a new guide appeared right beside it" (live report
from Mike on 0.300.0). The guide toolbar gains a Clear-all button
(disabled with no guides; an absolute studioSetGuides(scene, []) write,
immune to stale-array resurrection), the grab radius grows 6 -> 10
display px so the guide wins the contention within its lane, and the
new string ships in all 18 locales. CHANGELOG also gains the 0.300.1
Fixed section (this + the desktop shortcut).

### fix(release): the NSIS installer never created a Desktop shortcut

`d9c8643`, 2026-07-14

Tauri's NSIS template creates only the Start-Menu entry and its config
schema has no desktop-shortcut option, so no install of Freally Capture
ever put an icon on the Desktop (found by Mike on the 0.300.0 setup,
Windows 11 x64). The installer-hooks file — already the home of the
.frec icon fix the template also can't express — now creates
"$DESKTOP\Freally Capture.lnk" (the exe's own icon) on every install
and removes it on uninstall.

### fix(release): give the Windows MSI a ProductVersion inside WiX's limits

`1b797e5`, 2026-07-14

Windows Installer caps the MSI minor version at 255; the 0.300.0 rung is
the first to exceed it, so the MSI bundler refused to build ("app version
minor number cannot be greater than 255") and the release run died on
Windows. The MSI now carries an explicit internal version on the mapping
`MSI minor = 200 + app-minor / 10` (0.300.0 -> 0.230.0 ... 0.900.0 ->
0.290.0, then 1.0.0 -> 1.0.0) — strictly increasing above the shipped
0.200.0 MSI so upgrades keep replacing older installs. Everything the
user sees (app, NSIS, updater, About) still says 0.300.0; the rule is
recorded in the CHANGELOG's packaging note.

### fix(test): stop the recorder error test racing its own thread (#19)

`ac5572e`, 2026-07-10

`clippy + test (macos-latest)` failed on #18 — a pull request that changes three
HTML files and no Rust. The failing test used a sleep as a synchronization
primitive:

    handle.push_frame(frame(&spec, 1));
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(handle.error().as_deref(), Some("disk full"));

For the error to be visible the session thread must arm its clock on the first
frame, wait a tick, attempt the write, break out of the loop, and run `finish()`
— which is where `shared.error` is set. The 150 ms assumed all five had been
scheduled. On a loaded runner they had not.

It now polls for the condition with a 5-second deadline. The happy path returns
within a tick or two, so the test got faster, not slower; the deadline is hit
only when the recorder is genuinely broken, where a slow failure beats a flaky
one.

(the rest: `git show ac5572e`)

### 0.95.1 — crash reporting, EULA persistence, trapped modals & updater polish (#15)

`f8f543d`, 2026-07-09

* fix: crash loop, EULA persistence, trapped modals, dropdown dismissal

Six bugs found while drilling the bug-report flow on real hardware, plus the
crash-reporting and updater work those drills demanded.

Fixed:

* A crash left no trace and no way back. The panic hook now spawns this same
  executable as a Tauri-free helper (`--crash-notice <pid>`), which shows a
  native "stopped unexpectedly" dialog, waits for the crashed process to leave
  the process table, then relaunches. The wait is load-bearing: relaunching
  while the corpse still holds the single-instance lock folds the new launch
  into the dying app and leaves no studio at all. Gated on
  `cfg!(panic = "abort")` so a debug worker-thread panic, which is survivable,
  never offers a bogus restart.

(the rest: `git show f8f543d`)

### fix(release): point latest.json at the format users actually install (#13)

`3bfaa6d`, 2026-07-08

`find "$BUNDLE" -name '*.sig' | head -1` picked an arbitrary signed artifact.
The bundler signs every format it built — on Linux the AppImage, .deb AND .rpm;
on Windows the NSIS installer AND the MSI — so the pick was whichever `find`
happened to list first, and it is not stable across runs.

For the v0.95.0 draft it chose the .rpm for Linux and the .msi for Windows,
while the download links serve the AppImage and the NSIS -setup.exe. The
updater derives its install method from the downloaded file's extension, so an
AppImage user would have been handed an .rpm at the next release.

Select the artifact explicitly per platform. An unsigned build (no .sig at all)
still skips cleanly, but a signed build missing its expected format now fails
the job instead of silently publishing the wrong installer.

### fix(release): unblock the macOS release build (empty Apple certificate) (#12)

`c7294c7`, 2026-07-08

* fix(release): don't codesign macOS with an empty Apple certificate

Phase 8 wired APPLE_CERTIFICATE and the notarization secrets straight into
the Tauri build step. None of those secrets are configured, and an
unconfigured secret expands to "" — which still *sets* the environment
variable. The bundler branches on the presence of APPLE_CERTIFICATE rather
than on it holding a value, so every macOS build ran `security import` on an
empty certificate:

    security: SecKeychainItemImport: One or more parameters passed to a
    function were not valid.
    failed to bundle project: failed codesign application

Both macOS arches failed at bundling (the Rust build itself succeeded), the
draft-release job needs them, and so v0.95.0 tagged but published nothing.

Export the Apple variables from a guarded step instead, and only when a
certificate, its password, and a signing identity are all present. Otherwise
fall back to free ad-hoc signing ("-") — the pre-Phase-8 behaviour that
shipped 0.85.0. Adding the secrets later still switches on Developer-ID
signing with no further workflow change.

* fix(release): preserve identity-only signing and pair the cert password

(the rest: `git show c7294c7`)

### fix(studio): dialogs over the native preview, VU meter sweep, no-overlap adds, file-browse pickers, real device names

`d8a6b4d`, 2026-07-06

Live-testing turned up a batch of UI/UX bugs; fixes below. All validated:
UI typecheck/lint/72 vitest, workspace clippy + Rust tests, cargo-deny/audit
clean, production build launches and renders.

- Dialogs behind the native preview: the program preview is a native GPU
  child window layered over the webview, so it painted over any centered
  modal — Properties/Filters/Blend showed a dark backdrop and no content. A
  small ref-counted modal store (ui/src/lib/modal.ts) now suppresses the
  native overlay while any PickerShell modal is open, so every dialog and the
  add-source pickers actually appear.

- VU meter colour: the gradient fill tiled every 10rem, so a wide meter
  repeated green→yellow→red→green→yellow→red. The colour now maps once across
  the whole meter (a clip window reveals a full-width gradient) — one
  green→yellow→red sweep.

- Added sources no longer overlap: a newly added VIDEO source seats into the
  first free corner instead of filling the canvas dead-centre on top of what's
  already there (Collection::add_item_with_existing_source). The first video
  item still fills the canvas; audio-only sources are never seated. Two unit
  tests.

(the rest: `git show d8a6b4d`)

### fix(capture): only draw the window-capture cursor over the topmost window (occlusion)

`32d441e`, 2026-07-06

Found by Mike comparing OBS vs Freally window capture: our owned cursor
was drawn anywhere inside the captured window's bounding rectangle — even
over pixels another window covers (Freally itself on top, or any app over
the captured window) and over parts of the window hidden behind another.
OBS only draws the cursor when the captured window is genuinely the
frontmost window under the pointer.

Add that occlusion hit-test to CursorTracker::sample: WindowFromPoint on
the cursor's screen position, and require its top-level root
(GetAncestor GA_ROOT) to be the captured window's root before treating the
cursor as "over" the capture. So the cursor now appears only where the
captured window is actually visible under the pointer — matching OBS —
while the captured *content* is unchanged (WGC still delivers the whole
window, occluded regions included). Display capture is unaffected (a
display shows everything).

(the rest: `git show 32d441e`)
