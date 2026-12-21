use silica_git::{auto_sync_interval, Operation, Outcome};

use super::Workspace;

impl Workspace {
    /// Starts the automatic sync loop when the vault is itself the root of a
    /// Git worktree and its config asks for one (`silica.autoSyncMinutes`).
    pub(super) fn start_git_timer(
        &mut self,
        root: std::path::PathBuf,
        cx: &mut gpui::Context<Self>,
    ) {
        self.git_timer = Some(cx.spawn(async move |this, cx| {
            let Some(interval) = cx
                .background_executor()
                .spawn(async move { auto_sync_interval(&root) })
                .await
            else {
                return;
            };
            loop {
                cx.background_executor().timer(interval).await;
                if this
                    .update(cx, |ws, cx| {
                        if !ws.git_busy {
                            ws.run_vault_git(Operation::Sync, cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    /// Runs one vault Git operation off the main thread and reports what it
    /// did. Status and diff land on the clipboard, where a paste shows them.
    pub(super) fn run_vault_git(&mut self, operation: Operation, cx: &mut gpui::Context<Self>) {
        let Some(root) = self.state.as_ref().map(|state| state.root.clone()) else {
            self.report("Open a Git vault first", cx);
            return;
        };
        if self.git_busy {
            self.report("Another vault Git operation is running", cx);
            return;
        }
        if matches!(
            operation,
            Operation::Commit | Operation::Pull | Operation::Sync
        ) {
            self.flush_save(cx);
            // * flush_save writes the current note and the canvas and bases
            //   views; a note in a background tab keeps its buffer, and Git
            //   must not commit around text the user has not saved.
            let dirty_tab = self
                .groups
                .iter()
                .any(|group| group.editor.read(cx).is_dirty());
            if dirty_tab {
                self.report("Save all open files before running Git", cx);
                return;
            }
        }
        self.git_busy = true;
        cx.spawn(async move |this, cx| {
            let operation_root = root.clone();
            let result = cx
                .background_executor()
                .spawn(async move { operation.run(&operation_root) })
                .await;
            this.update(cx, |ws, cx| {
                ws.git_busy = false;
                if ws.state.as_ref().map(|state| state.root.clone()).as_ref() != Some(&root) {
                    return;
                }
                match result {
                    Ok(Outcome::Status(text)) => {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                        ws.report("Git status copied", cx);
                    }
                    Ok(Outcome::Diff { staged, unstaged }) => {
                        let diff = [("Staged", staged), ("Unstaged", unstaged)]
                            .into_iter()
                            .filter(|(_, text)| !text.is_empty())
                            .map(|(label, text)| format!("{label}\n{text}"))
                            .collect::<Vec<_>>()
                            .join("\n");
                        if diff.is_empty() {
                            ws.report("No staged or unstaged diff", cx);
                        } else {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(diff));
                            ws.report("Git diff copied", cx);
                        }
                    }
                    Ok(Outcome::Committed(true)) => ws.report("Vault committed", cx),
                    Ok(Outcome::Committed(false)) => ws.report("No Git changes to commit", cx),
                    Ok(Outcome::Pulled) => ws.report("Git pull complete", cx),
                    Ok(Outcome::Pushed) => ws.report("Git push complete", cx),
                    Ok(Outcome::Synced) => ws.report("Vault synchronized", cx),
                    Err(message) => ws.report(message, cx),
                }
            })
            .ok();
        })
        .detach();
    }
}
