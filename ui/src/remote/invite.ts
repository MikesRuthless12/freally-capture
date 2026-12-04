/**
 * Remote Guests — invite tokens & links (TASK-R2/R3, the codec half).
 *
 * An invite is an opaque, URL-safe token that carries the host's live PeerJS
 * session id, a host-chosen expiry and **the invite's key**: a random secret
 * the host minted. The guest decodes it, checks the expiry, and calls that
 * peer with the key in its connection's and its calls' metadata; the host
 * admits a caller only with the key of the invite it is showing, before that
 * invite expires (`inviteKeyAdmits`, used by `spike.ts`).
 *
 * ⛔ Version 2 (Gemini's review, S-28, 2026-12-04). Version 1 carried only
 * the peer id and the expiry, and the host checked neither: anyone who had
 * ever held an invite, or learned the host's id, could call in for good, and
 * a banned guest came back with a fresh peer id from the web join page. A
 * version-1 invite now reads as expired. Still server-free: the key is the
 * capability, and the host retires it on a ban or a new expiry.
 */
export const INVITE_SCHEME = "freally://join";
export const INVITE_VERSION = 2;

type InvitePayload = { v: number; p: string; exp: number; k: string };

/** An invite's key: 16 random bytes, base64url (22 characters). */
const KEY_SHAPE = /^[A-Za-z0-9_-]{22,64}$/;

/** A fresh invite key from the platform's cryptographic random source. */
export function newInviteKey(): string {
  const bytes = new Uint8Array(16);
  crypto.getRandomValues(bytes);
  return base64UrlEncode(String.fromCharCode(...bytes));
}

/** The invite the host is showing: its key and when it stops admitting. */
export type HostInvite = { key: string; exp: number };

/**
 * Whether a caller's connection or call `metadata` carries the key of the
 * host's current `invite`, at `now` (ms), on or before its expiry. Anything
 * else (no metadata, no key, another key, an expired invite) is refused.
 */
export function inviteKeyAdmits(metadata: unknown, invite: HostInvite, now: number): boolean {
  if (typeof metadata !== "object" || metadata === null) return false;
  const key = (metadata as { inv?: unknown }).inv;
  return typeof key === "string" && key === invite.key && now <= invite.exp;
}

// The token is base64url of ASCII JSON (peer ids + our fields are ASCII).
function base64UrlEncode(ascii: string): string {
  return btoa(ascii).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
function base64UrlDecode(token: string): string {
  const b64 = token.replace(/-/g, "+").replace(/_/g, "/");
  return atob(b64);
}

/** Build an invite token for `peerId` valid for `ttlMinutes` from `now`
 * (ms), carrying the invite's `key`. */
export function mintInvite(peerId: string, ttlMinutes: number, now: number, key: string): string {
  return inviteToken(peerId, { key, exp: now + ttlMinutes * 60_000 });
}

/** The token for the host's `invite` on `peerId`: the same link again for an
 * invite kept across a relaunch (TASK-R11). */
export function inviteToken(peerId: string, invite: HostInvite): string {
  const payload: InvitePayload = { v: INVITE_VERSION, p: peerId, exp: invite.exp, k: invite.key };
  return base64UrlEncode(JSON.stringify(payload));
}

export type InviteResult =
  | { ok: true; peerId: string; exp: number; key: string }
  | { ok: false; reason: "expired" | "malformed" };

/** Decode + validate a token against `now` (ms). */
export function resolveInvite(token: string, now: number): InviteResult {
  let payload: unknown;
  try {
    payload = JSON.parse(base64UrlDecode(token.trim()));
  } catch {
    return { ok: false, reason: "malformed" };
  }
  if (typeof payload !== "object" || payload === null) {
    return { ok: false, reason: "malformed" };
  }
  // A version-1 invite carried no key, and no host admits it now: it is no
  // longer valid, in the same words as an expired one (S-28).
  if ((payload as InvitePayload).v === 1) {
    return { ok: false, reason: "expired" };
  }
  if (
    (payload as InvitePayload).v !== INVITE_VERSION ||
    typeof (payload as InvitePayload).p !== "string" ||
    !(payload as InvitePayload).p ||
    typeof (payload as InvitePayload).exp !== "number" ||
    typeof (payload as InvitePayload).k !== "string" ||
    !KEY_SHAPE.test((payload as InvitePayload).k)
  ) {
    return { ok: false, reason: "malformed" };
  }
  const { p: peerId, exp, k: key } = payload as InvitePayload;
  if (now > exp) {
    return { ok: false, reason: "expired" };
  }
  return { ok: true, peerId, exp, key };
}

/** The deep-link form of an invite. */
export function inviteLink(token: string): string {
  return `${INVITE_SCHEME}?token=${token}`;
}

/** The hosted web-join page (TASK-R3): the guest end running in a plain
 * browser — what phone guests reach from the scanned QR, no install. The
 * page (`docs/join.html`) mirrors this module's token format by hand — bump
 * both together. */
export const WEB_JOIN_BASE = "https://mikesruthless12.github.io/freally-capture/join.html";

/** The browser form of an invite — what the QR encodes.
 *
 * The token rides in the **fragment**, not the query. Holding it is the
 * capability to call the host and be admitted, and a query string is sent to
 * the server — so `?token=` would land in GitHub Pages' access logs, in browser
 * history, and in any cross-origin `Referer` the page emits. A fragment is
 * never transmitted. `docs/join.html` already reads either form, so this
 * needs no change on the page. */
export function webJoinLink(token: string): string {
  return `${WEB_JOIN_BASE}#token=${token}`;
}

/**
 * Pull a token out of whatever the guest pasted — a full `freally://join?token=…`
 * link, an `https://…/join?token=…` web-join URL, or a bare token. Returns
 * `null` when there's nothing token-shaped.
 */
export function parseInviteInput(input: string): string | null {
  const trimmed = input.trim();
  // `#` as well as `?`/`&`: the web-join link puts the token in the fragment so
  // it never reaches a server log, and a scanned QR still gets pasted back in
  // here. The deep link (`freally://join?token=…`) keeps the query form.
  const match = trimmed.match(/[?&#]token=([^&\s]+)/);
  if (match) {
    // A malformed escape (`%ZZ`) threw a URIError (Gemini's review, B-42).
    try {
      return decodeURIComponent(match[1]);
    } catch {
      return null;
    }
  }
  // A bare token is base64url only.
  return /^[A-Za-z0-9_-]+$/.test(trimmed) && trimmed.length >= 8 ? trimmed : null;
}

export type JoinTarget = { peerId: string; key: string } | { error: string };

/**
 * Resolve whatever the guest pasted to the peer to call and the key to call
 * it with: a valid invite (link or token) → its peer and key; an *expired*
 * invite → an honest error; anything else → an error.
 *
 * ⛔ A raw session id is no longer a join target (S-28): it carries no key,
 * and the host admits no caller without one.
 */
export function joinTargetFromInput(input: string, now: number): JoinTarget {
  const token = parseInviteInput(input);
  if (token) {
    const result = resolveInvite(token, now);
    if (result.ok) {
      return { peerId: result.peerId, key: result.key };
    }
    if (result.reason === "expired") {
      return { error: "This invite has expired — ask the host for a new one." };
    }
  }
  return { error: "Paste the invite link the host shared." };
}
