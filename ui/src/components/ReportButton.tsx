import { useEffect, useState } from "react";

import { getLocale, useT } from "../i18n/t";
import { findReport, openReport } from "../lib/report";

/**
 * "Report" (owner, 2026-10-01): a small button beside an error the app made
 * itself — and nothing at all beside a refusal of what the person asked for (no
 * camera connected, a stream key the service rejected, a full disk).
 *
 * It goes inside an error line, given the exact words that line shows. It asks
 * the app whether those words were its own failure (`bug_report_find`); only
 * then does it draw, and pressing it asks the app to open the signed report
 * page in the browser (`bug_report_open`). ⛔ The page holds the id, never the
 * facts: where the app failed stays in the app, and nothing is sent until the
 * person presses Send on the report page.
 *
 * ⚠ **Renders nothing until the app says yes**, so a line whose error is a
 * refusal — the common case, and every case in a build without a report key —
 * reads exactly as it did before this existed.
 */
export function ReportButton({ message }: { message: string | null | undefined }) {
  const t = useT();
  // ⚠ Kept WITH the words it was found for: an id that arrives after the line
  // moved on to another error must never be drawn beside the new one.
  const [found, setFound] = useState<{ message: string; report: number } | null>(null);
  const [unavailable, setUnavailable] = useState<number | null>(null);

  useEffect(() => {
    if (!message) return;
    let live = true;
    void findReport(message).then((report) => {
      if (live && report !== null) setFound({ message, report });
    });
    return () => {
      live = false;
    };
  }, [message]);

  if (!message || found === null || found.message !== message) return null;
  const { report } = found;

  return (
    <>
      <button
        type="button"
        data-testid="report"
        onClick={() => {
          openReport(report, getLocale()).then(
            () => setUnavailable(null),
            () => setUnavailable(report),
          );
        }}
        className="ms-2 inline-flex items-center rounded border border-havoc-accent/60 px-1.5 py-px align-middle text-[10px] font-semibold text-havoc-text hover:bg-havoc-accent/25"
      >
        {t("report-button")}
      </button>
      {unavailable === report && <span className="ms-2">{t("report-unavailable")}</span>}
    </>
  );
}
