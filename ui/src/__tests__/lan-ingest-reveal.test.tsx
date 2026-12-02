// Gemini's review, S-41 (2026-12-01): the SRT passphrase field is masked so a
// live Display Capture never shows it, yet the connect link and its QR code
// right underneath carried it in the clear.

import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { LanIngestFields } from "../components/LanIngestFields";

vi.mock("../lib/useLocalLanIp", () => ({ useLocalLanIp: () => "192.168.1.5" }));

const SECRET = "s3cret-passphrase";

describe("LanIngestFields — the passphrase in the link and QR", () => {
  it("is hidden until Show, then the link and QR carry it", () => {
    const view = render(
      <LanIngestFields
        value={{ protocol: "srt", port: 9000, passphrase: SECRET }}
        onChange={() => {}}
      />,
    );
    expect(view.container.textContent).not.toContain(SECRET);
    expect(view.container.querySelector("svg")).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Show" }));
    expect(view.container.textContent).toContain(`passphrase=${SECRET}`);
    expect(view.container.querySelector("svg")).not.toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Hide" }));
    expect(view.container.textContent).not.toContain(SECRET);
  });

  it("shows an open listener's link and QR at once: there is nothing to hide", () => {
    const view = render(
      <LanIngestFields
        value={{ protocol: "srt", port: 9000, passphrase: "" }}
        onChange={() => {}}
      />,
    );
    expect(view.container.textContent).toContain("srt://192.168.1.5:9000");
    expect(view.container.querySelector("svg")).not.toBeNull();
  });
});
