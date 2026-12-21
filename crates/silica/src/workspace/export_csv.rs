use crate::Workspace;

impl Workspace {
    /// **Export CSV...**: the file dialog picks where the resolved view's
    /// CSV lands, and the write reports what it did.
    pub(crate) fn export_base_csv(
        &mut self,
        name: String,
        csv: String,
        cx: &mut gpui::Context<Self>,
    ) {
        let dir = self
            .state
            .as_ref()
            .map(|s| s.root.clone())
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        let picked = cx.prompt_for_new_path(&dir, Some(&name));
        cx.spawn(async move |this, cx| {
            let path = match picked.await {
                Ok(Ok(Some(path))) => path,
                Ok(Ok(None)) => return,
                Ok(Err(err)) => {
                    this.update(cx, |this, cx| {
                        this.report(format!("Could not open the dialog: {err}"), cx)
                    })
                    .ok();
                    return;
                }
                Err(_) => return,
            };
            let written = std::fs::write(&path, csv.as_bytes());
            this.update(cx, |this, cx| match written {
                Ok(()) => this.report(format!("Exported {}", path.display()), cx),
                Err(err) => this.report(format!("Could not write {}: {err}", path.display()), cx),
            })
            .ok();
        })
        .detach();
    }
}
