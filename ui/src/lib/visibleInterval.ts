/**
 * A poll that runs only while the window can be seen (NOTHING MOVES WHILE IDLE, the fleet's
 * rule; Gemini's review, O-3: the preview, the virtual camera, the recorder and the pickers
 * polled the backend for ever, hidden or minimized). While the page is hidden it stops; when it
 * is shown again it reads once at once and resumes, so nothing shown is stale.
 *
 * It replaces `setInterval(fn, ms)` + `clearInterval` in an effect. The effect still makes its
 * own first read (as before); this only owns the repeating part. Returns the cleanup.
 */
export function visibleInterval(fn: () => void, ms: number): () => void {
  let timer: number | undefined;
  const start = () => {
    if (timer === undefined) timer = window.setInterval(fn, ms);
  };
  const stop = () => {
    if (timer !== undefined) {
      window.clearInterval(timer);
      timer = undefined;
    }
  };
  const sync = () => {
    if (document.visibilityState === "hidden") {
      stop();
    } else if (timer === undefined) {
      fn();
      start();
    }
  };
  if (document.visibilityState !== "hidden") start();
  document.addEventListener("visibilitychange", sync);
  return () => {
    document.removeEventListener("visibilitychange", sync);
    stop();
  };
}
