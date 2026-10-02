import { useEffect, useState } from "react";

import { getLocale, useT } from "../i18n/t";
import { keptCrash, reportKeptCrash, type KeptCrash } from "../lib/report";

/**
 * The crash kept from the last run (owner, 2026-10-01): a dying studio is no
 * place to open a browser, so the panic hook only kept it
 * (`freally_report::crash`), and the next launch says so — inside the studio,
 * after the EULA gate, never over it — with **Report** (`bug_report_crash` with
 * `send`: the app opens the signed report page in the browser, where the person
 * decides) and **Dismiss** (forgotten). Nothing is shown in a build that cannot
 * report (`bug_report_pending` answers `null`).
 */
export function CrashBanner() {
  const t = useT();
  const [crash, setCrash] = useState<KeptCrash | null>(null);
  const [unavailable, setUnavailable] = useState(false);

  useEffect(() => {
    let live = true;
    void keptCrash().then((kept) => {
      if (live && kept) setCrash(kept);
    });
    return () => {
      live = false;
    };
  }, []);

  if (!crash) return null;

  const report = () =>
    reportKeptCrash(true, getLocale()).then(
      () => setCrash(null),
      () => setUnavailable(true),
    );
  // dismissed is dismissed, whether or not the app heard
  const dismiss = () => {
    setCrash(null);
    reportKeptCrash(false, getLocale()).catch(() => undefined);
  };

  return (
    <div
      role="alert"
      data-testid="crash-banner"
      className="pointer-events-auto fixed right-4 bottom-4 z-50 flex max-w-md items-center gap-2 rounded-md border border-amber-400/50 bg-black/85 px-3 py-2 text-xs text-amber-200"
    >
      <span>{t(unavailable ? "report-unavailable" : "report-crashed")}</span>
      <button
        type="button"
        data-testid="crash-report"
        onClick={() => void report()}
        className="rounded-md border border-amber-300/60 px-2.5 py-1 font-semibold transition-colors hover:bg-amber-400/20"
      >
        {t("report-button")}
      </button>
      <button
        type="button"
        data-testid="crash-dismiss"
        onClick={dismiss}
        className="rounded-md border border-amber-300/30 px-2.5 py-1 transition-colors hover:border-amber-300/60"
      >
        {t("report-dismiss")}
      </button>
    </div>
  );
}
