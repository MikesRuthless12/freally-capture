# Freally Capture — handoff

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-04 night (from the Havoc Software session)

### ⛔ NOTHING MOVES WHILE IDLE — this app's next task, before any other

The fleet's rule (owner, 2026-11-22; global CLAUDE.md *Nothing moves while idle*) is in neither this handoff nor a roadmap: only `product-roadmap.md.before-guided-pass.bak` is tracked (the roadmap itself was lost in the November recovery). Gemini's review (2026-12-01) found what moves while the studio is idle: the 30 fps GPU readback and JPEG encode with the native preview on (O-1), the preview's pollers running hidden or minimized (O-3), the browser source polling CEF at 500 Hz when static (O-9), 14+ background polling threads (O-11), the visualizer and title overlays repainting while silent or static (O-15). The way: draw and poll only while something changes; the proof on the release app over CDP (File Manager's `scripts/idle-probe.mjs`, `e2e/app/69-still-while-copying.spec.ts`; Freally Unloop's `e5d7b35b` is a worked example). Its 23 speed findings are in `freally-private-docs\Havoc Software\reviews\gemini-2026-12-01\verdicts.json`, each with a status, none yet checked against the code; O-4 (locks and allocations in the cpal audio callbacks) is the audio-thread rule's and comes first after the idle task.

---

## ▶▶▶ NEXT SESSION, FIRST — 2026-12-01 (from the Havoc Software session)

Read **`Havoc Software\HANDOFF.md` › *HANDOFF 2026-12-01*** first: the fleet-wide part (the intros, free forever, what was published and pushed). This app's part:

- **Free forever on this app's pages:** its own pages still say *free today* / *future versions may be sold* (23 lines over 18 languages). Change them to free forever, with the licence facts kept true, then rebuild (site kit `c614a57bcfa3` is already synced and published).

---

