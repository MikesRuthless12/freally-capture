// Gemini's review, S-40 (2026-12-01): PeerJS control messages were cast to
// their type as they arrived (`raw as ControlMsg`). A peer could send a cue
// whose text was an object (React threw rendering it), a countdown of
// Infinity (it never ended), or a mute gate that was not a boolean.

import { describe, expect, it } from "vitest";

import { CUE_MAX_CHARS, CUE_MAX_SECONDS, parseControl } from "../remote/control";

describe("parseControl", () => {
  it("passes every well-formed message", () => {
    expect(parseControl({ t: "host", muted: true })).toEqual({ t: "host", muted: true });
    expect(parseControl({ t: "self", muted: false })).toEqual({ t: "self", muted: false });
    expect(parseControl({ t: "allowCenter", allowed: true })).toEqual({
      t: "allowCenter",
      allowed: true,
    });
    expect(parseControl({ t: "centerReq", view: "guestScreen" })).toEqual({
      t: "centerReq",
      view: "guestScreen",
    });
    expect(parseControl({ t: "cue", text: "wrap up", seconds: 30 })).toEqual({
      t: "cue",
      text: "wrap up",
      seconds: 30,
    });
    expect(parseControl({ t: "cue", text: "go", seconds: null })).toEqual({
      t: "cue",
      text: "go",
      seconds: null,
    });
    expect(parseControl({ t: "greenRoom", staged: true })).toEqual({
      t: "greenRoom",
      staged: true,
    });
    expect(parseControl({ t: "bye", reason: "ended" })).toEqual({ t: "bye", reason: "ended" });
  });

  it("drops what is malformed", () => {
    for (const raw of [
      null,
      "self",
      42,
      { t: "self", muted: "yes" },
      { t: "host" },
      { t: "allowCenter", allowed: 1 },
      { t: "centerReq", view: "elsewhere" },
      { t: "cue", text: { bad: 1 }, seconds: 3 },
      { t: "cue", text: "x", seconds: "3" },
      { t: "greenRoom", staged: null },
      { t: "bye", reason: "because" },
      { t: "unknown" },
    ]) {
      expect(parseControl(raw), JSON.stringify(raw)).toBeNull();
    }
  });

  it("keeps a cue's text and countdown within bounds", () => {
    const long = parseControl({ t: "cue", text: "x".repeat(5000), seconds: 1e9 });
    expect(long).toEqual({ t: "cue", text: "x".repeat(CUE_MAX_CHARS), seconds: CUE_MAX_SECONDS });
    expect(parseControl({ t: "cue", text: "a", seconds: Infinity })).toBeNull();
    expect(parseControl({ t: "cue", text: "a", seconds: Number.NaN })).toBeNull();
    expect(parseControl({ t: "cue", text: "a", seconds: -5 })).toEqual({
      t: "cue",
      text: "a",
      seconds: 0,
    });
  });
});
