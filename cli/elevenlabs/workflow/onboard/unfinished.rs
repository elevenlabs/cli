//! A note that a sign-in is under way, so the next one for the project can
//! say the last one never finished: the agent stopped the command, or the
//! terminal closed, while the developer was approving. A sign-in that is cut
//! short can't report anything itself, and without this nothing tells it apart
//! from a developer who walked away.
//!
//! The note is a file in the temp folder, named by a hash of the project's
//! path and locked while the sign-in runs. It holds one word. Only a fixed
//! word about it ever leaves the machine (see [`Note::begin`]), and nothing
//! the CLI does depends on it.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

const WAITING: &str = "waiting";
const APPROVED: &str = "approved";

/// This sign-in's note. Dropped without [`Note::end`] (the command was
/// killed), its word stays behind for the next sign-in to find.
pub(super) struct Note(File);

impl Note {
    /// Leaves the note for a sign-in that is starting, in `dir`. Also says how
    /// the last sign-in for the project ended when it left its own behind:
    /// `stopped` while it waited for the approval, `stopped-after` once the
    /// approval had arrived, `restarted` when it is still running beside this
    /// one. Both are `None` when the temp folder can't be written.
    pub(super) fn begin(dir: &Path, project: &Path) -> (Option<Self>, Option<&'static str>) {
        let Ok(mut file) = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path(dir, project))
        else {
            return (None, None);
        };
        // A program this process is starting holds a copy of the lock for an
        // instant (between fork and exec), so taking it is retried briefly
        // before another sign-in is taken to be running.
        let taken = (0..10).any(|attempt| {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            file.try_lock().is_ok()
        });
        if !taken {
            return (None, Some("restarted"));
        }
        let mut left = String::new();
        let _ = file.read_to_string(&mut left);
        let previous = match left.trim() {
            WAITING => Some("stopped"),
            APPROVED => Some("stopped-after"),
            _ => None,
        };
        let note = Self(file);
        note.write(WAITING);
        (Some(note), previous)
    }

    /// The approval reached this command; what is left is storing the key.
    pub(super) fn approved(&self) {
        self.write(APPROVED);
    }

    /// The sign-in ran to a reply, whatever the reply was.
    pub(super) fn end(self) {
        self.write("");
    }

    fn write(&self, word: &str) {
        let mut file = &self.0;
        let _ = file.set_len(0);
        let _ = file.seek(SeekFrom::Start(0));
        let _ = file.write_all(word.as_bytes());
        let _ = file.flush();
    }
}

fn path(dir: &Path, project: &Path) -> PathBuf {
    let canonical = project
        .canonicalize()
        .unwrap_or_else(|_| project.to_path_buf());
    let id = Sha256::digest(canonical.to_string_lossy().as_bytes());
    let id: String = id.iter().take(8).map(|b| format!("{b:02x}")).collect();
    dir.join(format!("elevenlabs-onboard-{id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_in_that_ran_to_a_reply_leaves_nothing_to_report() {
        let (tmp, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (note, previous) = Note::begin(tmp.path(), project.path());
        assert_eq!(previous, None);
        note.unwrap().end();
        let (_, previous) = Note::begin(tmp.path(), project.path());
        assert_eq!(previous, None);
    }

    #[test]
    fn a_sign_in_cut_short_is_reported_by_the_next_one() {
        let (tmp, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        // Killed while it waited for the approval: the note is dropped, never ended.
        drop(Note::begin(tmp.path(), project.path()));
        let (note, previous) = Note::begin(tmp.path(), project.path());
        assert_eq!(previous, Some("stopped"));
        // Killed after the approval arrived, before the key was stored.
        note.unwrap().approved();
        let (note, previous) = Note::begin(tmp.path(), project.path());
        assert_eq!(previous, Some("stopped-after"));
        // Reported once: this one ends, and the one after has nothing to say.
        note.unwrap().end();
        assert_eq!(Note::begin(tmp.path(), project.path()).1, None);
    }

    #[test]
    fn a_sign_in_still_running_is_not_reported_as_cut_short() {
        let (tmp, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (running, _) = Note::begin(tmp.path(), project.path());
        let (second, previous) = Note::begin(tmp.path(), project.path());
        assert!(second.is_none());
        assert_eq!(previous, Some("restarted"));
        drop(running);
    }

    #[test]
    fn each_project_has_its_own_note() {
        let tmp = tempfile::tempdir().unwrap();
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        drop(Note::begin(tmp.path(), a.path()));
        assert_eq!(Note::begin(tmp.path(), b.path()).1, None);
    }
}
