# Freally Capture — handoff

## ⛔⛔ NEXT SESSION, FIRST TASK — 2026-12-05 night: the whole codebase and every branch, checked for patents, copyright and trademarks (the owner's word)

The owner, 2026-12-05 (in Freally Wavelyne's chat): *"i also need to do it for "Takelight and Capture" in their handoff as the first task and for any future tasks to ensure that i am not copying anyone's exact work"*, *"or getting copyright claims/patent claims against me"*. The same night, through Freally OS's session: run a full patent, trademark and copyright check across the **entire codebase and its repository (every branch, public or private)**, and its website pages, under his global rule *Nothing of anyone else's*. Do it **before any other task**, *NOTHING MOVES WHILE IDLE* included.

1. **Patents: every feature and every technique,** not a sample.
   - List the app's features from its code, then search each one on Google Patents: granted and pending applications, US, EP and the other offices.
   - Read every near hit's independent claims, word for word, and by equivalent.
   - A live patent whose claim reads is never a question for him: change the feature until no claim reads, or take it out. Each change gets a test watched failing on the old code first, and he is told.
   - A reading that turns on how far a claim reaches (a construction question) goes to him in chat, with your recommendation.
   - Expired or lapsed patents are free: record the expiry.
2. **Copyright: every file that is not his own,** in every branch's history as well as the tip.
   - That means code, fonts, images, icons, audio, presets, data sets, word lists, test vectors and fixtures, documentation text, and any score or edition.
   - Each must carry a licence that allows the project's licence, and be credited in `THIRD-PARTY-NOTICES.md`; or it comes out.
   - Nothing copied from another product: code, text, art, names or sounds.
3. **Trademarks:** another's name only as a plain, factual mention ("loads VST3 plugins", "ASIO driver"). That rules out product, device, preset or style names built on a brand: no *"… -style"*, no model numbers used as names. Each of his own product names is checked on the USPTO's free search.
4. **The register:** every item goes into `docs/legal-review.md` as **cleared / changed / flagged**, with the patent numbers and their status (active to YYYY-MM-DD, expired, lapsed, pending), the licence of every outside file, and the date. Then tell him what was found, in plain words.

**⛔ The plan is checked too, before anything is built** (the owner, the same night: *"it needs to check the roadmap and the build-prompts-guide, and ensure that all 6 of those repos have them"*, for the six products on freallyproducts.com, *"including the OS"*). This project's roadmap and build-prompts-guide are part of this first task. Every task and prompt in them not yet done is checked the same way: what it will build, against patents, copyright and trademarks. An item that would read on a live patent, copy someone's work, or use a brand as a name is changed in the plan before any of it is built, and the register says so. ⚠ If this project's roadmap or its build-prompts-guide is missing or only a backup, tell the owner first: the check needs both.

**⛔⛔ How the check is run, before any task list is worked on** (the owner, later the same night, now his global rule *Nothing of anyone else's*): *"ensure you check all patents/copyrights/trademarks before you even start the first task on the task list"*; *"no, before you start the entire task list whatsoever, you do a check on the entire task list/build-prompts guide/roadmap etc., then start doing the task list"*; *"and if it's a feature update, even if it's in memory from the session before, then that needs checked"*; *"start checking the patents/etc. before you start any coding/tasks on the task list altogether"*; *"it can use a background agent to check the docs/code/repo, and then another background agent to check the patents that are in place, then once i okay everything and make my choices, then that goes in the roadmap as my choice and the build-prompts guides if they need to change whatsoever and in the changelog, to ensure nothing is ever infringed upon"*; *"that includes all repos"*.
1. **Before any task of a task list is coded,** the whole task list, the build-prompts-guide and the roadmap (every item not yet done) are checked. Every feature update counts, from chat, the session before (memory, handoff, uncommitted work) or the plan. What the register already shows clean passes, said so.
2. **How:** one background agent lists what is built and what the plan will build; a second checks the patents in force against it, each near hit's own page read (status, claims).
3. **The findings go to the owner with recommendations; nothing is built until he okays them and chooses.** Each choice goes into the roadmap (his choice, dated, his words), the build-prompts-guide where it changes the plan, and the changelog; every verdict into `docs/legal-review.md`.
4. **"Allowed if free to all":** a patent licensed royalty-free, irrevocably, to every implementer (AV1, VP8/VP9, Opus, WebP, AVIF, W3C royalty-free standards, Microsoft's Open Specification Promise, Adobe's PDF licence) may be used, its licence in the register; a paid or negotiated one (H.264, HEVC, AAC, HEIC, RAR …) never.
6. **The two checks run at the same time, never one after the other**: the docs/code/repo agent and the patent agent start together, and every patent question goes to the owner together once both are back.
7. **A new project is checked before it exists** (the owner: *"this should be the standing rule for the entire codebase check for the first check for before a project even starts, and even before the repo is made, to ensure that you have the very first decisions before you even create the project because that could be the whole reason why you cannot even start a project"*): its idea and plan get the same two checks, and his decisions are recorded, before its repository is created.
8. **Every finding comes with several workarounds** (the owner: *"you need to also ensure that there are workarounds and offer your recommendation, plus multiple work arounds if they want to choose one of them, in case they only have one good one that is free/cheap (including mysself, but right now i don't have the money, but i might later in life)"*): the recommended one first, then the others, each with what it changes and what it costs (free; a one-time or yearly fee; a licence to negotiate). Free ones first; a paid one is still listed, marked *for later, if money allows*. Where only one is good, say so and why.
9. **The workaround record, once he has decided** (the owner: *"ensure that the last new fix patent item is in my documents as task as the recorded decision and why we are holding it in case i ever get a subpoena or something"*; *"i need recorded reasons for my workarounds, what my code will do, does do and how it is different …"*): `docs/legal/decisions-YYYY-MM-DD.md`, linked from `docs/legal-review.md`. **Theirs** first (type, name, number, owner, dates and expiry, status when read, the claim that came near), then **ours** on its own lines (the app and brand, what the code does and will do, what it uses, the code behind it, how it differs, his decision in his words with its date). Every held item is also a roadmap task saying why it is held.
5. **Names a user sees are plain words, never another company's model number or brand** (Wavelyne that night: *"808"* → *Sub*, *Leslie* → *Rotary*; a list of other companies' names taken out of the app).

**How (what worked in Freally Wavelyne and Freally OS that night):**
- Search in his Chrome on patents.google.com. A same-origin `fetch('/xhr/query?url=…&exp=')` returns the results as JSON.
- Each patent's own page, `https://patents.google.com/patent/<NUMBER>/en`, is plain HTML. It holds the status line and the claims (`div.claim`; the independent ones carry no `claim-ref`).
- Freally Wavelyne's `docs/legal-review.md` *Patents* row is a worked example. Four reads were changed there that night: Landr US 9,304,988, Ubisoft US 9,132,348, Sunhouse US 10,283,101 and Apple US 8,759,658.
- ⚠ **Sunhouse's US 10,283,101 B2** (in force to 2035-09-25) claims an audio event classified by comparing its features with stored ones. The owner read it strictly: no drum piece, chord or key is named from audio. Check every classifier against it.
- ⚠ **Microsoft's US 9,171,386** (to 2034) matters if the app renders sub-pixel text on the GPU itself; a browser engine's own text rendering is the engine's.

**⛔ Before any new task list is started, every item on it is checked first** (the owner, the same night: *"i want to do the checks before it starts the entire task list when you first create a task-list of new items because code is done by roadmap tasks, which are built by my build-prompts-guide tasks"*). When a session first makes a task list of new items (from the roadmap, whose tasks come from the build-prompts-guide), it checks every item before beginning any:
- what the item will add copies no one's exact work (code, text, art, sounds, data, names);
- its technique practises no live patent: searched and read, the result in the register;
- another's trademark appears only as a factual mention.

An item a live patent reads on is redesigned in the plan, or dropped, before code. Each task's *Verify* still names its check (the global rule *Nothing of anyone else's › Checked before every task list*).

## ⛔ NO INSTALLER FOR ANYONE BUT THE OWNER — 2026-12-05 (from the Havoc Software session, his word)

The owner, 2026-12-05: *"i don't want downloads for any of the installers anywhere (not even in the github), if you are a developer and want to build it yourself for all my projects for right now, then that is fine, but no installers for me for right now to download or application .exe files anywhere for anyone but me"*. Checked that day: no published release (the 28 drafts are visible only to him), no installer in any live Actions artifact (only `ui-panel-gallery` PNGs).
- ⚠ **`.github/workflows/release.yml` would break this:** on a `v*.*.*` tag it uploads the installers as Actions artifacts (`bundles-*`, `updater-*`) to pass them between jobs, and on a public repository **anyone signed in to GitHub can download an artifact** (how the 16 v1.2.1 installers were exposed on 2026-12-02). So no release tag is pushed and `release.yml` is not run until it keeps nothing (no artifact, no release upload, not even a draft: the fleet's rule *No installer on GitHub, ever*, global CLAUDE.md). Installers are built on his PC only and stay there, kept through every clean, so he and Claude test what a user would get.
- **Never on GitHub, ever** (his word, later the same day): no installer goes to GitHub in any form; people build it from the source on their own machine. If he ever wants downloads, he says where.

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-05, overnight (from the Havoc Software session)

Read `Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-05, overnight* first. This app's part:

- **Done:** still while idle in the interface (`visibleInterval`, every poll paused while hidden; `@app.still-while-idle` on the release app); **THE RELEASE APP, END TO END** started (`1d70000`, `1cb73de`: `npm run test:e2e:app`, 10/10 on the release app, 11 specs and 15 holes each with its reason); **Settings ▸ Accessibility** (`105a6d7`: the kit's four choices beside the meter colours; `ui/src/styles/a11y.css` repaints red, green and amber at their Tailwind source per mode; high contrast over the theme's inline colours); fixed: dropped letters in the teleprompter editor (`56ae975`), a scene's Move/Backdrop/Remove unreachable by keyboard (`5a4eea3`, and a test that nothing is shown to the mouse only). Hosted CI 11/11.
- **Next:** the Rust idle items below (O-15, O-1, O-9, O-11) with their CDP proofs; the leg's holes; the cursor kit (none here yet); the accessibility sweep (axe, keyboard-only runs, Narrator/NVDA rows); `ci:local` was not run tonight if no slot freed (the fleet handoff says).

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-04, toward midnight (from the Havoc Software session): three new fleet rules

The owner set three fleet rules tonight; each is in the global CLAUDE.md with his words. Each is a task here, in this order, after the work in hand:

1. **THE NAME IN THE TITLE BAR.** The title bar follows the theme and carries the app's name as plain text, in the app's font and the theme's colours, like any desktop app (*"keep the titlebar that changes color with the app and keep the name inside the titlebar"*, *"Plain text"*, *"like Desktop apps"*). No wordmark anywhere: the family's 3D name is retired. A test pins it (File Manager's `apps/freally-ui/tests/unit/title-bar-name.test.ts`, `b2e971e`, is the reference). **Here:** the system's bar shows "Freally Capture" but is never told the app's theme: tell it on every change, as File Manager's `caption.rs` does (the Havoc Software session is on it tonight), and add the test.
2. **THE FREALLY INTRO, changed.** Silent: the app's own logo, still and at one size, with freallyproducts.com's scanner bar sweeping down over it four times (about 1.5 s each, about 6 s), then straight into the app (*"less "flashy" and more commercial looking"*; *"a Desktop app global rule for all future app intro's"*, *"no music, nothing else"*). It takes no mouse; the intro comes first, then the app; *Skip the splash screen* stays in Settings; reduced motion shows the still logo. It is cut once in `Freally Bugs/intro-kit` by the Havoc Software session; this app syncs it when the kit has it. **Here:** replaces Capture's current intro.
3. **ACCESSIBILITY, REALLY GOOD.** WCAG 2.2 AA, and **Settings ▸ Accessibility** following the OS by default:
   - screen readers: every control named, changes announced, keyboard-only throughout, canvas values exposed as text;
   - colour vision: red-green, blue-yellow and monochrome-safe modes (Okabe–Ito), and no meaning by colour alone;
   - low vision: text size 100–200 % for the whole UI, a high-contrast theme, `forced-colors` respected, 4.5:1 / 3:1 contrast in both themes;
   - nothing flashing; every sound with a visible counterpart, captions for speech; 24 px targets, no timed actions, a keyboard way for every drag.

   The palettes, high contrast and text scale come from `Freally Bugs/ui-kit` (cut there first); the tests follow Freally Wavelyne's TASK-143 (`e2e/a11y.spec.ts`, `src/test/axe.ts`). **Here:** the colour-blind meter preset (Okabe–Ito, `ui/src/lib/meters.ts`) is the fleet's seed palette; no panel yet; captions for the speech it records.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-04 night (from the Havoc Software session)

### ⛔ NOTHING MOVES WHILE IDLE — this app's next task, before any other

**Progress 2026-12-05 (the Havoc Software session):** the UI half is done (`3f35245`): every always-mounted panel polls through `ui/src/lib/visibleInterval.ts` (stopped while the window is hidden, one read at once when shown), the preview's region follows layout by a ResizeObserver instead of a 150 ms timer, the virtual camera stops being polled once unavailable; `ui/src/lib/__tests__/still.test.ts` pins it. ⚠ WebView2 may not report `document.hidden` on a plain minimize (only when the window is hidden): the CDP proof on the release app should check both. **Left, in Rust, with their designs:**
- **O-15** `crates/sources/src/title.rs`: the title loop sends frames only on change but still wakes at 30 Hz; give `TitleSession` a `Condvar` the setters notify, and wait on it (bounded by the bound-file poll and the animation's next tick) while steady. The visualizer: stop repainting once decayed to silence, allocate only the active style's buffers.
- **O-1** `src-tauri/src/studio.rs`: skip the GPU readback and JPEG encode while the native preview is on and no JPEG subscriber (projector, multiview, web panel, studio preview) has polled recently.
- **O-9** `crates/browser-host/src/cef_backend.rs`: drive `cef_do_message_loop_work` from `on_schedule_message_pump_work` (needs the CEF SDK, free, BSD) instead of a 2 ms sleep loop.
- **O-11**: the 14 always-on polling threads (main, audio, scripting, hotkeys, midi, forensic, events, rundown, webpanel, remote_api, osc, link) onto state-change channels; pause monitors while their feature is off.
- Then the CDP proof (`document.getAnimations()`, `requestAnimationFrame` callers over two idle seconds) in the app leg.

The fleet's rule (owner, 2026-11-22; global CLAUDE.md *Nothing moves while idle*) is in neither this handoff nor a roadmap: only `product-roadmap.md.before-guided-pass.bak` is tracked (the roadmap itself was lost in the November recovery). Gemini's review (2026-12-01) found what moves while the studio is idle: the 30 fps GPU readback and JPEG encode with the native preview on (O-1), the preview's pollers running hidden or minimized (O-3), the browser source polling CEF at 500 Hz when static (O-9), 14+ background polling threads (O-11), the visualizer and title overlays repainting while silent or static (O-15). The way: draw and poll only while something changes; the proof on the release app over CDP (File Manager's `scripts/idle-probe.mjs`, `e2e/app/69-still-while-copying.spec.ts`; Freally Unloop's `e5d7b35b` is a worked example). Its 23 speed findings are in `freally-private-docs\Havoc Software\reviews\gemini-2026-12-01\verdicts.json`, each with a status, none yet checked against the code; O-4 (locks and allocations in the cpal audio callbacks) is the audio-thread rule's and comes first after the idle task.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-01 (from the Havoc Software session)

Read **`Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-01*** first: the fleet-wide part (the intros, free forever, what was published and pushed). This app's part:

- **Free forever on this app's pages:** its own pages still say *free today* / *future versions may be sold* (23 lines over 18 languages). Change them to free forever, with the licence facts kept true, then rebuild (site kit `c614a57bcfa3` is already synced and published).

---

