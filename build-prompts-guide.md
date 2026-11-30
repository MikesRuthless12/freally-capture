
⟦RECOVERY: 53248 bytes of this file could not be recovered here⟧
 there, and the manual says why.
Definition of done for this phase:
- The v4l2loopback camera works on a real machine, and Capture removes nothing it did not create.
- The browser source is verified on Linux and sandboxed as the owner decided.
- X11 and Wayland runs are recorded with dates, distributions and desktops; anything unproven stays marked unproven.
Gates: every gate in npm run ci:local and npm run ci:linux green; both Playwright legs pass where they can run; sabotage-prove any new gate before trusting it.
Closeout: run THE PHASE CLOSEOUT, all ten steps, exactly as written in the guide; commit message `Phase 7: Linux Reach [skip ci]`; then git tag v1.8.0, push the tag, and publish the docs site. No release unless the owner says so. Fill the Done block. Never claim a step you did not run.
Stop at the end of the phase and report: tasks done, tests added (and which you watched fail), what was proven on real machines, anything unproven, anything that needs the owner.
```

---

## Future ladder prompt (after Phase 7)

Each version in the roadmap's PART 3, THE FUTURE LADDER, is its own phase with Must-Have and Nice-To-Have lists (`FUT-nnn`):

```text
You are working on Freally Capture version vX.Y.0 from product-roadmap.md, PART 3 — THE FUTURE LADDER. Read only that rung and the Part 1 sections its items cite. First expand each FUT item into a TASK line with Files and Notes, like the phases in Part 2, and write them into the roadmap under the rung. Work every Must-Have item in order, then the Nice-To-Have items as time allows; items you do not finish roll to the next rung, and you say so. Each item obeys the charter: no AI; MIT, Apache-2.0 or CC-BY-4.0 components only (anything else needs a written owner exception first: stop and ask); any new network action off by default and listed in PRIVACY.md and SECURITY.md. Rungs that wait on an Open decision (NDI's terms, the LLC, the legal review) stop at that decision. Mark an item [x] only when it meets 'What done means for a task'. Translate the changelog into all 17 other site languages and film each new feature. Finish with THE PHASE CLOSEOUT, all ten steps, then tag vX.Y.0 and publish the docs site; no release unless the owner says so. Never claim a step you did not run.
```

---

## Prompt for the closeout

Use this on its own when the tasks are finished but the phase is not yet closed:

```text
All tasks in Phase N of product-roadmap.md are ticked. Run THE PHASE CLOSEOUT from build-prompts-guide.md: /simplify (fix everything); /code-review and /security-review together (fix all bugs, each with a test watched failing first); CARGO_BUILD_JOBS=4 npm run ci:local, then npm run ci:linux (never both at once); npm run test:e2e and npm run test:e2e:app; update every document and all 18 locales, the site's changelog in all 17 other languages, and (from Phase 4 on) a real-app video of each new feature; commit `Phase N: <title> [skip ci]` and push; confirm the repo is still PRIVATE; tag and push the tag (only if release.yml is manual-only); publish the docs site with Freally Bugs' publish.py (--dry first); no release unless the owner says so. Report each step as run or not run. Never claim a step you did not run.
```

---

## Session hygiene

- **Context budgeting.** Read only the phase's Reference sections. `CHANGELOG.md` (137 KB) and `docs/manual.md` (49 KB) are long: read the sections a task cites, not the whole file.
- **One phase, one commit.** Work in order and commit only at closeout step 7; the hook demands `[skip ci]`. Each phase has one commit and one push.
- **Resuming mid-phase.** Find the first unchecked task and run `git status`. For a fast check of where the tree stands, run `npm run ci:local -- --no-e2e --no-tauri-build`. Read the last task's Notes before continuing. If a task is half done, finish it or revert it; never leave a ticked task without its test.
- **Worktrees.** Keep them in `C:\Users\miken\freally-worktrees`, never in `%TEMP%` or a scratchpad. Never junction `node_modules` or `target` into one. *Incident, 2026-10-02:* a wipe reached through such a junction. Stage as you go.
- **Hardware sessions.** Tasks that need a real video call, a protected game, a Mac or a Linux desktop are run by the owner. The agent prepares the scripts and steps and records his dated result.
- **Long runs.** `ci:linux`, the Tauri release build and the CEF SDK download are slow: start one, then work on docs or locales while it runs. Never run `ci:linux` beside `ci:local`.
- **Profiles and keys.** Every e2e run and every video uses a scratch data directory. Never open the owner's real profile, scene collections or stream keys.
- **Context reset.** At a reset, the roadmap's ticks and Done blocks and `Live-To-Do-List.md` are the memory. Keep them current after every task.

---

## Troubleshooting

1. **A tag push started a GitHub run.** `release.yml` still has its `push: tags` trigger. TASK-001 is the fix, and until it lands no tag is pushed. If a run did start, cancel it (`gh run list`, then `gh run cancel <id>`) and say so in the Done block.
2. **The second branch will not squash in.** Git aborts a merge while the index holds staged changes, so after `git merge --squash site/kit` a second squash refuses. Bring the second branch in as a patch: `git diff --binary main...report/bug-reports | git apply --3way`. Resolve the conflicts, then regenerate the site with `npm run site:build` rather than hand-merging `docs/changelog.html` and `docs/i18n/changelog/*`.
3. **`ci:local` dies with `LNK1123`, or the machine runs out of memory.** Run `CARGO_BUILD_JOBS=4 npm run ci:local`, and never beside `ci:linux`. A killed run can leave `node scripts/ci-local.mjs` children running: stop that process tree (only your own processes) before retrying.
4. **A report test fails on an email address.** This is the stale expectation in `bugreport.rs` (the Gmail compose link), which still expects the old personal address. Change the expectation to `freallyproducts%40gmail.com` (TASK-007), and never put the old address back.
5. **"Check for updates" fails.** That is expected until Open decision 2 is answered: the endpoint is the private repo's releases. Make sure the failure is quiet (TASK-011), and never point the check anywhere the owner has not chosen.
6. **The preview is blank in a CDP screenshot or a screencast.** The native GPU preview is drawn on its own surface above the webview (DirectComposition on Windows), outside what CDP captures. In tests, assert the program through a compositor readback. For videos, record with the JPEG preview (the universal fallback) in use.
7. **The browser source is missing or will not start.** The runtime is an on-demand component: install it from Tools → Components. The host refuses a runtime from another CEF major version (1.2.0 pins the line). For local builds of the `cef` feature, stage the SDK with `scripts/fetch-cef-sdk.mjs` (TASK-044).
8. **Game capture falls back to Window Capture.** This is expected for Direct3D 12 and HDR titles, and for a game that refuses the hook. Loading a scene collection always clears the consent, so re-accept it in the picker. Never move the consent into the collection.
9. **The virtual camera does not appear in a call app.** On Windows, check that it is started (Controls → Start Virtual Camera). A hardened app may refuse an unsigned camera until TASK-045 lands. Record what happened in `Live-To-Do-List.md`.
10. **The site build fails, naming a block.** A changed `CHANGELOG.md` block is a new key, which every other language lacks until it is translated. Translate it into all 17 other languages in `docs/i18n/changelog/`; never copy the English in.
11. **`publish.py` refuses to publish.** Its `check_no_downloads` door found one of: an installer or archive link, a link into GitHub releases, an `<a download>`, a download page or anchor, or a link or button labelled Download. Remove it from the site; never weaken the door.
12. **`check-scrubbed-names` flags a word.** Delete the entry. Never add an exception, and never write the word anywhere to explain it.
13. **A strip plays at a different level after Phase 3.** The stored gain in dB must not change; only the on-screen position law is Flipcopy's. Compare against the 1.2.1 scene-collection test (TASK-028).
14. **The WebSocket API or the LAN panel answers from another machine when it should not.** The API binds to `127.0.0.1` unless the user opted into LAN in Settings → Remote Control. A test pins that default; a change that loosens it is a security bug.
