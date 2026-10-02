import { useState } from "react";

import { diagnosticsExport, diagnosticsPreview } from "../api/commands";
import { PickerShell } from "../components/PickerShell";
import { ReportButton } from "../components/ReportButton";
import { useT } from "../i18n/t";

/**
 * Export diagnostics (CAP-M24) — the redacted, allowlist-built bundle, strictly
 * local: the person reads the EXACT content first, and the zip lands in
 * Downloads for them to keep or share by hand. Nothing is sent anywhere.
 *
 * ⛔ This used to be "Report a bug", which sent a pre-filled GitHub issue or an
 * email. Bug reports now start only from an error the app made or a crash (the
 * owner, 2026-10-01): the Report button beside such an error, or the crash
 * banner, opens the signed report page in the browser (`bugreport.rs`).
 */
export function DiagnosticsDialog({ onClose }: { onClose: () => void }) {
  const t = useT();
  const [error, setError] = useState<string | null>(null);
  const [bundlePreview, setBundlePreview] = useState<string | null>(null);
  const [exportedPath, setExportedPath] = useState<string | null>(null);

  return (
    <PickerShell title={t("diag-title")} onClose={onClose} wide>
      <div className="flex flex-col gap-2 text-xs text-havoc-text">
        <p className="m-0 text-[11px] leading-snug text-havoc-muted">{t("diag-intro")}</p>
        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() =>
              bundlePreview !== null
                ? setBundlePreview(null)
                : diagnosticsPreview()
                    .then(setBundlePreview)
                    .catch((err) => setError(String(err)))
            }
            className="rounded-md border border-white/10 px-3 py-1.5 text-xs text-havoc-muted hover:border-havoc-accent/50 hover:text-havoc-text"
          >
            {bundlePreview !== null ? t("diag-hide-preview") : t("diag-preview")}
          </button>
          <button
            type="button"
            onClick={() => {
              setError(null);
              diagnosticsExport()
                .then(setExportedPath)
                .catch((err) => setError(String(err)));
            }}
            className="rounded-md border border-havoc-accent/60 bg-havoc-accent/15 px-3 py-1.5 text-xs font-semibold text-havoc-text hover:bg-havoc-accent/25"
          >
            {t("diag-export")}
          </button>
        </div>
        {bundlePreview !== null && (
          <pre className="m-0 max-h-48 overflow-auto rounded-md border border-white/10 bg-black/30 px-2 py-1.5 font-mono text-[10px] leading-snug break-words whitespace-pre-wrap text-havoc-muted">
            {bundlePreview}
          </pre>
        )}
        {exportedPath && (
          <p className="m-0 text-[11px] text-emerald-300">
            {t("diag-exported", { path: exportedPath })}
          </p>
        )}
        {error && (
          <p role="alert" className="m-0 text-[11px] text-red-300">
            {error}
            <ReportButton message={error} />
          </p>
        )}
      </div>
    </PickerShell>
  );
}
