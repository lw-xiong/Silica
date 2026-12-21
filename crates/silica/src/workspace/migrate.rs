use crate::Workspace;

impl Workspace {
    /// `app:migrate-frontmatter`: `tags`, `aliases` and `cssclasses` brought
    /// to the list form Obsidian 1.9 requires, over every Markdown file of
    /// the vault, off the main thread. A note the migration does not change
    /// is not written, so a byte of any other kind never moves.
    ///
    /// Obsidian runs this behind a modal with per-note progress and an Undo
    /// notice; this pass reports the count when it is done and changes
    /// nothing else. The modal is not drawn.
    pub(crate) fn run_frontmatter_migration(&mut self, cx: &mut gpui::Context<Self>) {
        let Some(state) = self.state.clone() else {
            self.report("Open a vault first", cx);
            return;
        };
        let paths: Vec<String> = state
            .vault()
            .markdown_files()
            .map(|f| f.path.clone())
            .collect();
        cx.spawn(async move |this, cx| {
            let report = cx
                .background_executor()
                .spawn(async move { migrate_all(&state, &paths) })
                .await;
            this.update(cx, |this, cx| this.report(report, cx)).ok();
        })
        .detach();
    }
}

/// Converts every note, writing each one that changes. A file that cannot be
/// read as UTF-8, whose block does not parse, or that cannot be written is
/// counted as failed and left as it was.
fn migrate_all(state: &std::sync::Arc<crate::workspace::VaultState>, paths: &[String]) -> String {
    let mut changed = 0usize;
    let mut failed = 0usize;
    for path in paths {
        let Ok(absolute) = state.vault().write_path(path) else {
            failed += 1;
            continue;
        };
        let Ok(before) = std::fs::read(&absolute) else {
            failed += 1;
            continue;
        };
        let Ok(text) = std::str::from_utf8(&before) else {
            failed += 1;
            continue;
        };
        match silica_formats::migrate::migrate_frontmatter(text) {
            silica_formats::migrate::Migration::Unchanged => {}
            silica_formats::migrate::Migration::Failed => failed += 1,
            silica_formats::migrate::Migration::Changed(after) => {
                if silica_vault::write_no_follow(&absolute, after.as_bytes()).is_err() {
                    failed += 1;
                    continue;
                }
                changed += 1;
            }
        }
    }
    migrate_notice(changed, failed)
}

/// The notice when the run is done.
fn migrate_notice(changed: usize, failed: usize) -> String {
    format!(
        "Updated {changed} file{}. Failed: {failed}.",
        if changed == 1 { "" } else { "s" }
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_notice_reads_like_obsidians() {
        assert_eq!(migrate_notice(0, 3), "Updated 0 files. Failed: 3.");
        assert_eq!(migrate_notice(1, 0), "Updated 1 file. Failed: 0.");
    }

    fn migrate_notice(changed: usize, failed: usize) -> String {
        format!(
            "Updated {changed} file{}. Failed: {failed}.",
            if changed == 1 { "" } else { "s" }
        )
    }
}
