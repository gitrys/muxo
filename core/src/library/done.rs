//! Marking files as remuxed or edited in place (D27, D28).

use super::*;

impl Library {
    /// Records that `path` was remuxed to `outcome.output`. Returns false if the file is not
    /// listed (e.g. removed while it was remuxed); the new file stays all the same.
    pub fn mark_remuxed(&mut self, path: &str, outcome: &RemuxOutcome) -> bool {
        self.mark_done(
            path,
            Remuxed {
                output: outcome.output.to_string_lossy().into_owned(),
                at_ms: now_ms(),
                warnings: outcome.warnings.clone(),
                differences: outcome.differences.clone(),
                in_place: false,
            },
        )
    }

    /// Records that Quick-Edit wrote the proposal into `path` itself (D28): "Done · edited in
    /// place". Call it after the new analysis, which drops an older record.
    pub fn mark_edited_in_place(&mut self, path: &str, warnings: Option<String>) -> bool {
        self.mark_done(
            path,
            Remuxed {
                output: path.to_owned(),
                at_ms: now_ms(),
                warnings,
                differences: Vec::new(),
                in_place: true,
            },
        )
    }

    fn mark_done(&mut self, path: &str, remuxed: Remuxed) -> bool {
        let Some(file) = self.files.iter_mut().find(|f| f.path == path) else {
            return false;
        };
        let json = serde_json::to_string(&remuxed).ok();
        file.remuxed = Some(remuxed);
        let path = path.to_owned();
        self.save(move |t| {
            t.execute(
                "UPDATE library_files SET remuxed = ?2 WHERE path = ?1",
                params![path, json],
            )
        });
        true
    }
}
