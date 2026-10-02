import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { act } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { KeptCrash } from "../lib/report";

/**
 * The app's half answers as a build WITH a report key, behind an accepted EULA:
 * `bug_report_find` knows only the words in `faults`; `bug_report_open` and
 * `bug_report_crash` are recorded, and fail while `opening` is false.
 */
const host = vi.hoisted(() => ({
  faults: new Map<string, number>(),
  crash: null as KeptCrash | null,
  opening: true,
  calls: [] as Array<{ cmd: string; args: Record<string, unknown> }>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown> = {}) => {
    host.calls.push({ cmd, args });
    switch (cmd) {
      case "bug_report_find":
        return Promise.resolve(host.faults.get(String(args.message)) ?? null);
      case "bug_report_open":
        return host.opening ? Promise.resolve(null) : Promise.reject("could not open");
      case "bug_report_pending":
        return Promise.resolve(host.crash);
      case "bug_report_crash":
        if (args.send === true && !host.opening) return Promise.reject("could not open");
        host.crash = null;
        return Promise.resolve(null);
      default:
        return Promise.reject(new Error(`unexpected command ${cmd}`));
    }
  },
}));

import { CrashBanner } from "../components/CrashBanner";
import { ReportButton } from "../components/ReportButton";
import { setLocale } from "../i18n/t";
import { findReport } from "../lib/report";

const sent = (cmd: string) => host.calls.filter((call) => call.cmd === cmd);

beforeEach(() => {
  host.faults.clear();
  host.crash = null;
  host.opening = true;
  host.calls.length = 0;
  act(() => setLocale("en"));
});

/**
 * ⛔ Owner, 2026-10-01: a report is offered beside an error that is the app's
 * own failure — one the app made a fault of — and never beside a refusal.
 */
describe("Report beside an error", () => {
  it("offers nothing beside a refusal: the app knows no fault by those words", async () => {
    render(<ReportButton message="no camera connected" />);
    await waitFor(() => expect(sent("bug_report_find")).toHaveLength(1));
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("offers nothing beside no error, and asks nothing", () => {
    render(<ReportButton message={null} />);
    expect(screen.queryByRole("button")).toBeNull();
    expect(host.calls).toEqual([]);
  });

  it("opens the fault the app kept, by its id, in the person's language", async () => {
    host.faults.set("the encoder would not start", 7);
    act(() => setLocale("de"));
    render(<ReportButton message="the encoder would not start" />);
    fireEvent.click(await screen.findByRole("button", { name: "Melden" }));
    await waitFor(() =>
      expect(sent("bug_report_open").map((call) => call.args)).toEqual([
        { report: 7, lang: "de" },
      ]),
    );
  });

  it("says so when the report page could not be opened", async () => {
    host.faults.set("the encoder would not start", 7);
    host.opening = false;
    render(<ReportButton message="the encoder would not start" />);
    fireEvent.click(await screen.findByRole("button", { name: "Report" }));
    expect(await screen.findByText("The report page could not be opened.")).toBeTruthy();
  });

  it("never draws an id beside words it was not found for", async () => {
    host.faults.set("first failure", 3);
    const { rerender } = render(<ReportButton message="first failure" />);
    await screen.findByRole("button", { name: "Report" });
    rerender(<ReportButton message="a refusal after it" />);
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("asks again without the `Error: ` prefix a page adds, and only that one", async () => {
    host.faults.set("the export failed", 9);
    expect(await findReport("Error: the export failed")).toBe(9);
    expect(await findReport("Export: the export failed")).toBeNull();
    expect(await findReport("")).toBeNull();
  });
});

describe("the crash kept from the last run", () => {
  const crash: KeptCrash = {
    message: "the len is 3 but the index is 7",
    location: "src-tauri/src/studio.rs:212:17",
    time: 1_759_300_000,
  };

  it("is offered, and Report opens it (`bug_report_crash` with send)", async () => {
    host.crash = crash;
    render(<CrashBanner />);
    const banner = await screen.findByTestId("crash-banner");
    expect(banner.getAttribute("role")).toBe("alert");
    expect(banner.textContent).toContain("Freally Capture stopped unexpectedly last time.");
    fireEvent.click(screen.getByRole("button", { name: "Report" }));
    await waitFor(() => expect(screen.queryByTestId("crash-banner")).toBeNull());
    expect(sent("bug_report_crash").map((call) => call.args)).toEqual([{ send: true, lang: "en" }]);
  });

  it("is dismissed without a report (`bug_report_crash` without send)", async () => {
    host.crash = crash;
    render(<CrashBanner />);
    fireEvent.click(await screen.findByRole("button", { name: "Dismiss" }));
    expect(screen.queryByTestId("crash-banner")).toBeNull();
    await waitFor(() =>
      expect(sent("bug_report_crash").map((call) => call.args)).toEqual([
        { send: false, lang: "en" },
      ]),
    );
    expect(host.crash).toBeNull();
  });

  it("says so, and stays, when the report page could not be opened", async () => {
    host.crash = crash;
    host.opening = false;
    render(<CrashBanner />);
    fireEvent.click(await screen.findByRole("button", { name: "Report" }));
    expect(await screen.findByText("The report page could not be opened.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Dismiss" })).toBeTruthy();
  });

  it("is not offered when nothing was kept — a keyless build, or no crash", async () => {
    render(<CrashBanner />);
    await waitFor(() => expect(sent("bug_report_pending")).toHaveLength(1));
    await act(async () => undefined);
    expect(screen.queryByTestId("crash-banner")).toBeNull();
  });
});
