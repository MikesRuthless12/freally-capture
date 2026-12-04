import { describe, expect, it } from "vitest";

import {
  INVITE_SCHEME,
  inviteKeyAdmits,
  inviteLink,
  joinTargetFromInput,
  mintInvite as mintWithKey,
  newInviteKey,
  parseInviteInput,
  resolveInvite,
  WEB_JOIN_BASE,
  webJoinLink,
} from "../remote/invite";

const NOW = 1_700_000_000_000;
const PEER = "24cfeff4-d7fa-454d-ab12-d57d47a6aa09";
const KEY = "Q2FwdHVyZS1pbnZpdGUta2V5";
const mintInvite = (peerId: string, ttlMinutes: number, now: number) =>
  mintWithKey(peerId, ttlMinutes, now, KEY);
const base64Url = (json: unknown) =>
  btoa(JSON.stringify(json)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");

describe("invite tokens", () => {
  it("round-trips a peer id and the invite's key through mint → resolve", () => {
    const token = mintInvite(PEER, 30, NOW);
    const result = resolveInvite(token, NOW + 60_000);
    expect(result).toEqual({ ok: true, peerId: PEER, exp: NOW + 30 * 60_000, key: KEY });
  });

  // Gemini's review, S-28: a version-1 invite carried only the host's id, and
  // the host admitted anyone who called that id. It is refused as no longer
  // valid, the same words as an expired one.
  it("refuses a version-1 invite, which carried no key", () => {
    const old = base64Url({ v: 1, p: PEER, exp: NOW + 60_000 });
    expect(resolveInvite(old, NOW)).toEqual({ ok: false, reason: "expired" });
  });

  it("refuses an invite whose key is missing or too short", () => {
    expect(resolveInvite(base64Url({ v: 2, p: PEER, exp: NOW + 60_000 }), NOW).ok).toBe(false);
    expect(resolveInvite(base64Url({ v: 2, p: PEER, exp: NOW + 60_000, k: "short" }), NOW).ok).toBe(
      false,
    );
  });

  it("rejects an expired token", () => {
    const token = mintInvite(PEER, 10, NOW);
    const result = resolveInvite(token, NOW + 11 * 60_000);
    expect(result).toEqual({ ok: false, reason: "expired" });
  });

  it("accepts a token exactly at its expiry boundary", () => {
    const token = mintInvite(PEER, 10, NOW);
    expect(resolveInvite(token, NOW + 10 * 60_000).ok).toBe(true);
    expect(resolveInvite(token, NOW + 10 * 60_000 + 1).ok).toBe(false);
  });

  it("rejects garbage and tampered tokens as malformed", () => {
    expect(resolveInvite("not-a-token", NOW)).toEqual({ ok: false, reason: "malformed" });
    expect(resolveInvite("", NOW)).toEqual({ ok: false, reason: "malformed" });
    const token = mintInvite(PEER, 30, NOW);
    // Flip a character — the base64url no longer decodes to our JSON shape.
    const tampered = `X${token.slice(1)}`;
    expect(resolveInvite(tampered, NOW).ok).toBe(false);
  });

  it("builds a freally:// deep link", () => {
    const token = mintInvite(PEER, 30, NOW);
    expect(inviteLink(token)).toBe(`${INVITE_SCHEME}?token=${token}`);
  });

  it("builds a web-join link the join flow can round-trip", () => {
    const token = mintInvite(PEER, 30, NOW);
    const link = webJoinLink(token);
    // A FRAGMENT, not a query: holding the token is the capability to join, and
    // a query string reaches the server's access log, browser history and any
    // cross-origin Referer. `docs/join.html` reads either form.
    expect(link).toBe(`${WEB_JOIN_BASE}#token=${token}`);
    expect(link).not.toContain("?token=");
    // A scanned QR pastes back into the app too — same token, same peer.
    expect(parseInviteInput(link)).toBe(token);
    expect(joinTargetFromInput(link, NOW + 1000)).toEqual({ peerId: PEER, key: KEY });
  });
});

describe("parseInviteInput", () => {
  it("extracts the token from a deep link", () => {
    const token = mintInvite(PEER, 30, NOW);
    expect(parseInviteInput(inviteLink(token))).toBe(token);
  });

  it("extracts the token from a web-join URL", () => {
    const token = mintInvite(PEER, 30, NOW);
    expect(parseInviteInput(`https://freally.example/join?token=${token}&x=1`)).toBe(token);
  });

  it("accepts a bare token and rejects noise", () => {
    const token = mintInvite(PEER, 30, NOW);
    expect(parseInviteInput(`  ${token}  `)).toBe(token);
    expect(parseInviteInput("hi")).toBeNull();
    // B-42 (Gemini, 2026-12-01): a malformed escape threw a URIError.
    expect(parseInviteInput("https://freally.example/join#token=%ZZ")).toBeNull();
    expect(parseInviteInput("")).toBeNull();
  });
});

describe("joinTargetFromInput", () => {
  it("resolves a valid invite link to its peer", () => {
    const link = inviteLink(mintInvite(PEER, 30, NOW));
    expect(joinTargetFromInput(link, NOW + 1000)).toEqual({ peerId: PEER, key: KEY });
  });

  it("surfaces an expired invite as an error", () => {
    const link = inviteLink(mintInvite(PEER, 5, NOW));
    const target = joinTargetFromInput(link, NOW + 6 * 60_000);
    expect("error" in target && target.error).toContain("expired");
  });

  // S-28: a raw session id was a direct join target, and the host admitted
  // it. Only an invite carries the key the host checks.
  it("refuses a raw session id", () => {
    const target = joinTargetFromInput(PEER, NOW);
    expect("error" in target && target.error).toContain("invite");
  });

  it("errors on empty input", () => {
    expect("error" in joinTargetFromInput("   ", NOW)).toBe(true);
  });
});

// Gemini's review, S-28: the host admitted any PeerJS caller. A guest now
// sends the invite's key with its connection and its calls, and the host
// checks it against the invite it minted, and its expiry.
describe("the host's invite check", () => {
  const invite = { key: KEY, exp: NOW + 60_000 };

  it("admits the invite's own key before its expiry", () => {
    expect(inviteKeyAdmits({ inv: KEY }, invite, NOW)).toBe(true);
    expect(inviteKeyAdmits({ kind: "cam", inv: KEY }, invite, NOW + 60_000)).toBe(true);
  });

  it("refuses a caller with no key, another key, or an expired invite", () => {
    expect(inviteKeyAdmits(null, invite, NOW)).toBe(false);
    expect(inviteKeyAdmits(undefined, invite, NOW)).toBe(false);
    expect(inviteKeyAdmits({ kind: "cam" }, invite, NOW)).toBe(false);
    expect(inviteKeyAdmits({ inv: `${KEY}x` }, invite, NOW)).toBe(false);
    expect(inviteKeyAdmits({ inv: 42 }, invite, NOW)).toBe(false);
    expect(inviteKeyAdmits("inv", invite, NOW)).toBe(false);
    expect(inviteKeyAdmits({ inv: KEY }, invite, NOW + 60_001)).toBe(false);
  });

  it("mints a fresh, unguessable key each time", () => {
    const one = newInviteKey();
    const two = newInviteKey();
    expect(one).toMatch(/^[A-Za-z0-9_-]{22}$/);
    expect(two).not.toBe(one);
  });
});
