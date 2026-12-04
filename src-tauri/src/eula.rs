//! First-run EULA acceptance gate (Phase 8).
//!
//! The full agreement lives in `EULA.md` (embedded here at build time so the
//! text the user accepts is exactly the text this build ships). The app cannot
//! be used until the user accepts the current [`EULA_VERSION`]; acceptance is
//! persisted in settings. Bump [`EULA_VERSION`] whenever `EULA.md` changes in a
//! way that requires re-acceptance — a stale accepted version re-shows the gate.

use serde::Serialize;
use tauri::State;

use crate::settings::SettingsStore;

/// The agreement text, embedded from the repo-root `EULA.md`.
pub const EULA_TEXT: &str = include_str!("../../EULA.md");

/// The current EULA version. Bump on any material `EULA.md` change so users are
/// asked to accept the new terms. (Date-stamped for a human-readable audit.)
pub const EULA_VERSION: &str = "2026-12-04";

/// What the UI needs to render + gate on the EULA.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EulaStatus {
    /// The current EULA version.
    pub version: String,
    /// The full agreement text (markdown).
    pub text: String,
    /// Whether the user has already accepted this exact version.
    pub accepted: bool,
}

/// The EULA status: the text + whether the current version is already accepted.
#[tauri::command]
pub fn eula_status(store: State<'_, SettingsStore>) -> EulaStatus {
    let accepted = store.get().accepted_eula_version.as_deref() == Some(EULA_VERSION);
    EulaStatus {
        version: EULA_VERSION.to_string(),
        text: EULA_TEXT.to_string(),
        accepted,
    }
}

/// Record acceptance of the current EULA version (persisted). Idempotent.
///
/// Goes through [`SettingsStore::accept_eula`] rather than a read-modify-write
/// of the whole [`crate::settings::Settings`]: acceptance must survive every
/// later `settings_set` and profile switch, which replace the rest of the
/// struct wholesale.
#[tauri::command]
pub fn eula_accept(store: State<'_, SettingsStore>) -> Result<(), String> {
    store
        .accept_eula(EULA_VERSION)
        .map_err(|err| format!("could not record EULA acceptance: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eula_text_is_embedded_and_versioned() {
        assert!(EULA_TEXT.contains("End User License Agreement"));
        // A material clause the acceptance is meant to bind the user to.
        assert!(EULA_TEXT.contains("solely responsible"));
        assert_eq!(EULA_VERSION.split('-').count(), 3, "date-stamped version");
    }

    #[test]
    fn eula_is_the_agpl_notice() {
        // AGPL-3.0-only since 2026-12-04 (GPL-3.0-only from 2026-12-01; owner,
        // 2026-11-30 and 2026-12-04): the agreement grants
        // nothing narrower than the licence and adds no restriction to it (§ 10).
        assert!(EULA_TEXT.contains("GNU Affero General Public License, version 3 only"));
        // The commercial licence is offered, never required (owner, 2026-12-04).
        assert!(EULA_TEXT.contains("commercial licence"));
        for gone in [
            "All Rights Reserved",
            "proprietary",
            "reverse",
            "Indemnification",
            "Termination",
        ] {
            assert!(
                !EULA_TEXT.contains(gone),
                "the agreement still says {gone:?}"
            );
        }
        assert!(
            EULA_VERSION >= "2026-12-04",
            "re-asked after the licence change"
        );
        // The licence beside it is the AGPL's own text.
        let licence = include_str!("../../LICENSE");
        assert!(
            licence.contains("GNU AFFERO GENERAL PUBLIC LICENSE")
                && licence.contains("Version 3, 19 November 2007")
        );
    }
}
