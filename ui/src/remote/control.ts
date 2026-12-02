// The control messages host and guest send each other over PeerJS, and the
// one place they are read.
//
// They were cast to their type as they arrived (`raw as ControlMsg`). A peer
// could send a cue whose text was an object (React threw rendering it), a
// countdown of Infinity (it never ended), or a mute gate that was not a
// boolean (Gemini's review, S-40). parseControl() checks every field and
// drops anything else.

export type ControlMsg =
  | { t: "host"; muted: boolean }
  | { t: "self"; muted: boolean }
  | { t: "allowCenter"; allowed: boolean }
  | { t: "centerReq"; view: "guestCam" | "guestScreen" | "hostView" }
  | { t: "cue"; text: string; seconds: number | null }
  | { t: "greenRoom"; staged: boolean }
  | { t: "bye"; reason: "removed" | "banned" | "ended" };

/** The longest cue shown, in characters. */
export const CUE_MAX_CHARS = 200;
/** The longest cue countdown, in seconds: an hour. */
export const CUE_MAX_SECONDS = 3600;

const VIEWS = new Set(["guestCam", "guestScreen", "hostView"]);
const REASONS = new Set(["removed", "banned", "ended"]);

/** A well-formed control message, or null for anything else. */
export function parseControl(raw: unknown): ControlMsg | null {
  if (typeof raw !== "object" || raw === null) return null;
  const msg = raw as Record<string, unknown>;
  switch (msg.t) {
    case "host":
    case "self":
      return typeof msg.muted === "boolean" ? { t: msg.t, muted: msg.muted } : null;
    case "allowCenter":
      return typeof msg.allowed === "boolean" ? { t: "allowCenter", allowed: msg.allowed } : null;
    case "centerReq":
      return typeof msg.view === "string" && VIEWS.has(msg.view)
        ? { t: "centerReq", view: msg.view as "guestCam" | "guestScreen" | "hostView" }
        : null;
    case "cue": {
      if (typeof msg.text !== "string") return null;
      let seconds: number | null = null;
      if (msg.seconds !== null && msg.seconds !== undefined) {
        if (typeof msg.seconds !== "number" || !Number.isFinite(msg.seconds)) return null;
        seconds = Math.min(Math.max(msg.seconds, 0), CUE_MAX_SECONDS);
      }
      return { t: "cue", text: Array.from(msg.text).slice(0, CUE_MAX_CHARS).join(""), seconds };
    }
    case "greenRoom":
      return typeof msg.staged === "boolean" ? { t: "greenRoom", staged: msg.staged } : null;
    case "bye":
      return typeof msg.reason === "string" && REASONS.has(msg.reason)
        ? { t: "bye", reason: msg.reason as "removed" | "banned" | "ended" }
        : null;
    default:
      return null;
  }
}
