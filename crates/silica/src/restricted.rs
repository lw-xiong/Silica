//! Restricted mode: whether a vault's community plugins may run on this
//! machine.
//!
//! A vault that came from elsewhere can carry plugins and the list that
//! enables them, so the answer is kept outside the vault, in Silica's own
//! configuration folder: `restricted-mode.json`, a map from the canonical
//! vault folder to whether the person at this machine has allowed plugins
//! there. **No answer** for a vault means restricted — plugins do not run
//! until the user exits Restricted mode for that vault in Settings.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn store_path() -> Option<PathBuf> {
    silica_vault::registry::config_dir().map(|d| d.join("restricted-mode.json"))
}

/// The key a vault is remembered by: its canonical folder path.
fn key(root: &Path) -> String {
    std::fs::canonicalize(root)
        .unwrap_or_else(|_| root.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn read_map(path: Option<&Path>) -> BTreeMap<String, bool> {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Whether plugins may run at `root`, read from the store at `path`.
fn get_at(path: Option<&Path>, root: &Path) -> bool {
    read_map(path).get(&key(root)).copied().unwrap_or(false)
}

/// Records the answer for `root` in the store at `path`.
fn set_at(path: &Path, root: &Path, allowed: bool) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut map = read_map(Some(path));
    map.insert(key(root), allowed);
    let text = serde_json::to_string_pretty(&map).map_err(std::io::Error::other)?;
    std::fs::write(path, text)
}

/// Whether community plugins may run for the vault at `root`. Absent
/// answer is restricted.
pub fn allows_plugins(root: &Path) -> bool {
    get_at(store_path().as_deref(), root)
}

/// Records whether community plugins may run for the vault at `root`.
pub fn set_allows_plugins(root: &Path, allowed: bool) -> std::io::Result<()> {
    let Some(path) = store_path() else {
        return Err(std::io::Error::other("no configuration folder"));
    };
    set_at(&path, root, allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vault_with_no_answer_is_restricted_and_the_answer_is_per_vault() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("store/restricted-mode.json");
        let a = dir.path().join("a");
        let b = dir.path().join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();

        // No file yet: restricted.
        assert!(!get_at(Some(&store), &a));
        set_at(&store, &a, true).unwrap();
        assert!(get_at(Some(&store), &a));
        assert!(
            !get_at(Some(&store), &b),
            "another vault has its own answer"
        );
        // Turning it back on is remembered.
        set_at(&store, &a, false).unwrap();
        assert!(!get_at(Some(&store), &a));
        // Words in a broken store read as restricted.
        std::fs::write(&store, "{not json").unwrap();
        assert!(!get_at(Some(&store), &a));
    }
}
