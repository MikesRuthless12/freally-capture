/**
 * The bug report (owner, 2026-10-01): the page's half of
 * `src-tauri/src/bugreport.rs`.
 *
 * ⛔ **The page holds an id, never the facts.** An error the page shows is a
 * sentence; only the app knows whether that sentence was its own failure
 * (`bugreport::fault`) or a refusal of what the person asked — a missing
 * camera, a rejected stream key, a full disk — and where in its code it was
 * made. So the page asks for the id of the words it is showing
 * (`bug_report_find`) and opens that id (`bug_report_open`); the app signs what
 * it kept. Nothing the page says can change where the app failed.
 *
 * ⛔ **Nothing is sent from here, or from the app.** `bug_report_open` asks the
 * operating system to open the report page in the person's browser, and only
 * they press Send there.
 *
 * ⚠ **A build without a report key offers nothing** — every development, CI and
 * browser-tab build answers `bug_report_find` with `null`, so no button appears
 * — and neither does any build before the EULA is accepted.
 *
 * These call `invoke` directly rather than through `api/commands.ts`, so a test
 * that stubs that module with only the commands it needs never trips over the
 * report's lookups beside an error line it renders.
 */

import { invoke } from "@tauri-apps/api/core";

/** What `String(new Error(words))` puts before the words. */
const ERROR_PREFIX = "Error: ";

/**
 * The app's failure the page was shown as `message`: its report id, or `null` —
 * a refusal, a build that cannot report, or an app that did not answer.
 * ⚠ Never rejects: a lookup that failed is a button that is not drawn, never a
 * second error beside the first.
 */
export async function findReport(message: string): Promise<number | null> {
  if (message === "") return null;
  const found = await ask(message);
  // ⚠ `String(new Error(words))` puts `Error: ` before the app's words — that
  // prefix is the page's, so the words are asked again without it. Only that
  // prefix: anything else a line adds is a sentence of its own, and offering a
  // report beside it would be a guess.
  if (found === null && message.startsWith(ERROR_PREFIX)) {
    return ask(message.slice(ERROR_PREFIX.length));
  }
  return found;
}

async function ask(message: string): Promise<number | null> {
  try {
    const report = await invoke<number | null>("bug_report_find", { message });
    return typeof report === "number" ? report : null;
  } catch {
    return null;
  }
}

/**
 * Open the report page for `report`, in `lang` (the person's language). Rejects
 * when it could not be opened — the fault was dropped from the app's ledger, or
 * the OS would not open a browser.
 */
export async function openReport(report: number, lang: string): Promise<void> {
  await invoke("bug_report_open", { report, lang });
}

/** A crash kept from the last run (`bugreport::PendingCrash`). */
export type KeptCrash = { message: string; location: string; time: number };

/** The crash kept from the last run, if this build can report it. Never rejects. */
export async function keptCrash(): Promise<KeptCrash | null> {
  try {
    return (await invoke<KeptCrash | null>("bug_report_pending")) ?? null;
  } catch {
    return null;
  }
}

/**
 * Report the kept crash (`send`), or forget it; it is gone either way once this
 * resolves. Rejects when the report page could not be opened — and then the
 * crash is still kept, to try again.
 */
export async function reportKeptCrash(send: boolean, lang: string): Promise<void> {
  await invoke("bug_report_crash", { send, lang });
}
