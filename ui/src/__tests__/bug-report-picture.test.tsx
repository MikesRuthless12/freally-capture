import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

/**
 * ⛔ The owner, 2026-12-03: the same picture in the GitHub issue and the email.
 * When the person opens Report a bug, the app puts a picture of its own window on
 * the clipboard first (the dialog stays out of it), and the dialog says it is
 * waiting to be pasted. A dialog opened by itself, for a crash at start-up, takes
 * none: the clipboard is never replaced unasked.
 */
const calls: string[] = [];
const state = vi.hoisted(() => ({ pictured: true }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    calls.push(cmd);
    switch (cmd) {
      case "bug_report_context":
        return Promise.resolve({
          appVersion: "9.9.9",
          os: "windows",
          arch: "x86_64",
          diagnostics: "Freally Capture 9.9.9 · windows x86_64",
          pendingCrash: null,
        });
      case "bug_report_picture":
        return Promise.resolve(state.pictured);
      default:
        return Promise.resolve(null);
    }
  },
}));

import { BugReportDialog } from "../panels/BugReport";

const WAITING = /A picture of this window is on your clipboard/;

describe("Report a bug: a picture of the window", () => {
  beforeEach(() => {
    calls.length = 0;
    state.pictured = true;
  });

  it("takes one before the dialog shows, when the person opened it, and says it is waiting", async () => {
    render(<BugReportDialog picture onClose={() => undefined} />);
    expect(await screen.findByText(WAITING)).toBeTruthy();
    expect(calls.indexOf("bug_report_picture")).toBeGreaterThanOrEqual(0);
  });

  it("says nothing of a picture when the window could not be taken", async () => {
    state.pictured = false;
    render(<BugReportDialog picture onClose={() => undefined} />);
    await waitFor(() => expect(calls).toContain("bug_report_picture"));
    await screen.findByText(/Reports are anonymous/);
    expect(screen.queryByText(WAITING)).toBeNull();
  });

  it("takes none when it opened by itself for a crash", async () => {
    render(<BugReportDialog onClose={() => undefined} />);
    await screen.findByText(/Reports are anonymous/);
    expect(calls).not.toContain("bug_report_picture");
    expect(screen.queryByText(WAITING)).toBeNull();
  });
});
