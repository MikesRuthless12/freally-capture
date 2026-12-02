//! Folders for work files and caches that only this user can open.
//!
//! The reversed-video copies, their work folders and the playlist's concat
//! script lived in the shared temp folder under guessable names, and an
//! existing file was trusted as the cache. On Linux and macOS another user
//! could plant a file or a link there first; the playlist's script is read
//! with `-safe 0`, so a planted one could make ffmpeg read any file the user
//! can (Gemini's review, S-38). They now live in the app's own per-user
//! cache, in folders that are owner-only on Unix.

use std::path::PathBuf;

/// `<the app's per-user cache>/<name>`, created if need be, owner-only (0700)
/// on Unix; Windows keeps the profile folder's ACL. The same cache the
/// ffmpeg component is installed in.
pub(crate) fn private_cache(name: &str) -> Result<PathBuf, String> {
    let root = directories::ProjectDirs::from("com", "Freally", "Freally Capture")
        .map(|dirs| dirs.cache_dir().to_path_buf())
        .ok_or_else(|| "no per-user cache folder on this system".to_string())?;
    let dir = root.join(name);
    std::fs::create_dir_all(&dir)
        .map_err(|err| format!("could not create {}: {err}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|err| format!("could not make {} private: {err}", dir.display()))?;
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S-38 (Gemini, 2026-12-01): the reversed copies, their work folders
    /// and the playlist's concat script lived in the shared temp folder
    /// under guessable names, and an existing file was trusted as the
    /// cache. On Linux and macOS another user could plant a file or a link
    /// there first; the playlist's script is read with `-safe 0`.
    #[test]
    fn work_files_live_outside_the_shared_temp_folder() {
        let dir = private_cache("test-private").expect("a folder");
        assert!(dir.is_dir());
        assert!(
            !dir.starts_with(std::env::temp_dir()),
            "{} is in the shared temp folder",
            dir.display()
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_folder_is_the_owners_alone() {
        use std::os::unix::fs::PermissionsExt;
        let dir = private_cache("test-private-mode").expect("a folder");
        let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700, "mode {mode:o}");
    }
}
