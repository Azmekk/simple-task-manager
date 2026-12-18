use std::io;
use std::path::PathBuf;

use crate::recording::recording_data::RecordingData;
use crate::recording::recording_report::{RecordingReport, RecordingSummary};

/// Keeps each recording in its own JSON file, named after its start time.
pub struct RecordingStore {
    folder: PathBuf,
}

impl RecordingStore {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    pub fn save(&self, recording: &RecordingData) -> io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let path = self.path(recording.started_at_milliseconds);
        let unfinished_path = path.with_extension("json.part");
        std::fs::write(&unfinished_path, serde_json::to_vec(recording)?)?;
        std::fs::rename(unfinished_path, path)
    }

    /// Newest first. Damaged files are left out.
    pub fn list(&self) -> Vec<RecordingSummary> {
        let Ok(files) = std::fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let mut summaries: Vec<RecordingSummary> = files
            .flatten()
            .filter_map(|file| file.path().file_stem()?.to_str()?.parse().ok())
            .filter_map(|id| self.read(id).ok())
            .map(|recording| RecordingSummary::from(&recording))
            .collect();
        summaries.sort_by_key(|summary| std::cmp::Reverse(summary.id));
        summaries
    }

    pub fn load_report(&self, id: u64) -> io::Result<RecordingReport> {
        Ok(RecordingReport::from(&self.read(id)?))
    }

    pub fn delete(&self, id: u64) -> io::Result<()> {
        std::fs::remove_file(self.path(id))
    }

    fn read(&self, id: u64) -> io::Result<RecordingData> {
        Ok(serde_json::from_slice(&std::fs::read(self.path(id))?)?)
    }

    fn path(&self, id: u64) -> PathBuf {
        self.folder.join(format!("{id}.json"))
    }
}
