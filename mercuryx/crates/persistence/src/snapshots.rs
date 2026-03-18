use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;
use matching_engine::engine::MatchingEngine;
use anyhow::{Context, Result};
use log::{info, error}; // Add logging

#[derive(Clone)]
pub struct SnapshotManager {
    dir: PathBuf,
}

impl SnapshotManager {
    pub fn new(path: &str) -> Self {
        let dir = PathBuf::from(path);
        if let Err(e) = fs::create_dir_all(&dir) {
            error!("Failed to create snapshot directory: {}", e);
            panic!("SnapshotManager initialization failed");
        }
        info!("Snapshot directory initialized at {:?}", dir);
        Self { dir }
    }

    /// Saves a full binary image of the engine. 
    /// Uses a temp-file then rename (atomic) to prevent corruption.
    pub fn save_snapshot(&self, engine: &MatchingEngine, event_id: i64) -> Result<()> {
        let final_path = self.dir.join(format!("snapshot_{}.bin", event_id));
        let temp_path = final_path.with_extension("tmp");

        {
            let file = File::create(&temp_path)
                .context("Failed to create temporary snapshot file")?;
            let writer = BufWriter::new(file);
            bincode::serialize_into(writer, engine)
                .context("Bincode serialization failed")?;
        }

        fs::rename(&temp_path, &final_path)
            .context("Failed to rename temporary snapshot file")?;
        info!("Snapshot saved at {:?}", final_path);

        // Update a 'latest.bin' symlink for easy discovery
        let latest = self.dir.join("latest.bin");
        if latest.exists() {
            fs::remove_file(&latest)
                .context("Failed to remove existing 'latest.bin' symlink")?;
        }

        #[cfg(unix)]
        std::os::unix::fs::symlink(&final_path, &latest)
            .context("Failed to create symlink for 'latest.bin'")?;
        #[cfg(not(unix))]
        fs::copy(&final_path, &latest)
            .context("Failed to copy file for 'latest.bin' on non-Unix platforms")?;

        info!("Updated 'latest.bin' symlink to {:?}", final_path);
        Ok(())
    }

    /// Finds the latest successful snapshot by reading the symlink.
    pub fn load_latest(&self) -> Result<Option<(MatchingEngine, i64)>> {
        let latest_link = self.dir.join("latest.bin");
        if !latest_link.exists() {
            info!("No 'latest.bin' symlink found");
            return Ok(None);
        }

        let actual_path = fs::read_link(&latest_link)
            .context("Failed to read 'latest.bin' symlink")?;
        let file_name = actual_path.file_name()
            .and_then(|name: &std::ffi::OsStr| name.to_str())
            .context("Invalid file name in 'latest.bin' symlink")?;

        // Parse the event ID from "snapshot_12345.bin"
        let last_id = file_name
            .trim_start_matches("snapshot_")
            .trim_end_matches(".bin")
            .parse::<i64>()
            .context("Failed to parse event ID from snapshot file name")?;

        let file = File::open(&latest_link)
            .context("Failed to open 'latest.bin' symlink")?;
        let reader = BufReader::new(file);
        let engine: MatchingEngine = bincode::deserialize_from(reader)
            .context("Failed to deserialize MatchingEngine from snapshot")?;

        info!("Loaded latest snapshot with event ID {}", last_id);
        Ok(Some((engine, last_id)))
    }
}