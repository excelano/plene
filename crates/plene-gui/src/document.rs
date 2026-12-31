//! An open source file and its transcription, and where its lines go when the file
//! changes on disk.
//!
//! Author: David M. Anderson
//! Built with AI assistance (Claude, Anthropic)

use std::mem;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use plene_core::{Edition, Fold, Glossary, Line, folds, transcribe};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};

/// How long ago a file was last written before it is read again, so that a save still
/// under way is not read half done.
const SETTLED: Duration = Duration::from_millis(100);
/// How long the search for the smallest difference may take. Past it the difference
/// found is coarser, and lines are followed less closely.
const DIFF_LIMIT: Duration = Duration::from_millis(200);

/// What tells one state of a file from another without reading it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    len: u64,
}

impl Stamp {
    /// None where there is nothing to read again: no file, or a pipe, which gives its
    /// text once.
    fn of(path: &Path) -> Option<Stamp> {
        let metadata = std::fs::metadata(path)
            .ok()
            .filter(std::fs::Metadata::is_file)?;
        Some(Stamp {
            modified: metadata.modified().ok()?,
            len: metadata.len(),
        })
    }
}

pub struct Document {
    path: PathBuf,
    /// The file as it was just before it was read.
    stamp: Option<Stamp>,
    /// The file's name, for the window title and the toolbar.
    pub name: String,
    source: String,
    pub lines: Vec<Line>,
    /// The bodies that can be folded away, which do not depend on the glossary.
    pub folds: Vec<Fold>,
}

impl Document {
    pub fn open(path: &Path, edition: Edition, glossary: &Glossary) -> Result<Document, String> {
        let stamp = Stamp::of(path);
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned();
        let lines = transcribe(&source, edition, glossary);
        let folds = folds(&source, edition);
        Ok(Document {
            path: path.to_path_buf(),
            stamp,
            name,
            source,
            lines,
            folds,
        })
    }

    /// Transcribes the source again, with a glossary that now expands something else.
    pub fn transcribe(&mut self, edition: Edition, glossary: &Glossary) {
        self.lines = transcribe(&self.source, edition, glossary);
    }

    /// Whether the file has been written since it was read, and has settled by `now`. A
    /// time still to come, as from a clock set wrong, counts as settled.
    pub fn changed_on_disk(&self, now: SystemTime) -> bool {
        Stamp::of(&self.path).is_some_and(|stamp| {
            self.stamp != Some(stamp)
                && now
                    .duration_since(stamp.modified)
                    .map_or(true, |age| age >= SETTLED)
        })
    }

    /// Reads the file again, and returns the document it replaces if the text differs.
    pub fn reload(
        &mut self,
        edition: Edition,
        glossary: &Glossary,
    ) -> Result<Option<Document>, String> {
        let read = Document::open(&self.path, edition, glossary)?;
        let before = mem::replace(self, read);
        Ok((before.source != self.source).then_some(before))
    }
}

/// Where each row of one text is in another.
pub struct Moves(Vec<DiffOp>);

impl Moves {
    pub fn between(before: &Document, after: &Document) -> Moves {
        let [old, new] =
            [before, after].map(|document| document.source.lines().collect::<Vec<_>>());
        Moves(capture_diff_slices_deadline(
            Algorithm::Myers,
            &old,
            &new,
            Some(Instant::now() + DIFF_LIMIT),
        ))
    }

    /// The row that `row` is now, whether its line is the same or was edited. None when
    /// it was deleted.
    pub fn row(&self, row: usize) -> Option<usize> {
        let op = self.0.iter().find(|op| op.old_range().contains(&row))?;
        let new = op.new_range();
        let last = new.end.checked_sub(1).filter(|_| !new.is_empty())?;
        Some((new.start + row - op.old_range().start).min(last))
    }

    /// The row that `row` is now, or for a deleted one the row that took its place.
    pub fn nearest(&self, row: usize) -> usize {
        self.row(row).unwrap_or_else(|| {
            self.0
                .iter()
                .find(|op| op.old_range().contains(&row))
                .map_or(0, |op| op.new_range().start)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(source: &str) -> Document {
        Document {
            path: PathBuf::new(),
            stamp: None,
            name: String::new(),
            source: source.to_string(),
            lines: Vec::new(),
            folds: Vec::new(),
        }
    }

    fn moves(before: &str, after: &str) -> Moves {
        Moves::between(&document(before), &document(after))
    }

    #[test]
    fn rows_follow_what_is_inserted_and_deleted_around_them() {
        let moves = moves("a\nb\nc\nd\n", "new\na\nc\nd\n");
        assert_eq!(
            [0, 1, 2, 3].map(|row| moves.row(row)),
            [Some(1), None, Some(2), Some(3)]
        );
        assert_eq!(moves.nearest(1), 2, "the row that took its place");
        assert_eq!(moves.nearest(3), 3);
        assert_eq!(moves.row(9), None);
        assert_eq!(moves.nearest(9), 0);
    }

    #[test]
    fn an_edited_row_stays_and_one_edited_away_goes_to_the_last_of_the_edit() {
        let moves = moves("a\nb\nc\nd\n", "a\nx\nd\n");
        assert_eq!(moves.row(1), Some(1));
        assert_eq!(moves.row(2), Some(1));
        assert_eq!(moves.row(3), Some(2));
    }

    #[test]
    fn a_file_is_read_again_once_a_write_has_settled() {
        let path = std::env::temp_dir().join(format!("plene-gui-settle-{}.rs", std::process::id()));
        std::fs::write(&path, "fn f() {}\n").unwrap();
        let mut document = Document::open(&path, Edition::default(), &Glossary::default()).unwrap();
        let read = document.stamp.unwrap().modified;
        assert!(
            !document.changed_on_disk(read + SETTLED),
            "not written since"
        );
        document.stamp = None;
        assert!(!document.changed_on_disk(read + SETTLED / 2));
        assert!(document.changed_on_disk(read + SETTLED));
        assert!(document.changed_on_disk(read - SETTLED), "a time to come");
        std::fs::remove_file(&path).unwrap();
        assert!(!document.changed_on_disk(read + SETTLED), "gone");
    }

    #[test]
    fn only_a_file_can_be_read_again() {
        assert_eq!(Stamp::of(&std::env::temp_dir()), None);
    }
}
