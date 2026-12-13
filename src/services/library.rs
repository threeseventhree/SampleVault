use std::path::{Path, PathBuf};
use rfd::FileDialog;
use rusqlite::Connection;
use crate::{database::sample_repository::{get_all_samples, insert_samples}, models::sample::Sample, services::scanner::scan_directory};

pub fn import_directory(connection: &mut Connection, directory: &Path) -> anyhow::Result<usize> {
    let samples = scan_directory(directory)?;
    let count = samples.len();
    insert_samples(connection, &samples)?;
    Ok(count)
}

pub fn get_library(connection: &Connection) -> anyhow::Result<Vec<Sample>> {
    get_all_samples(connection)
}

pub fn select_directory() -> Option<PathBuf> {
    FileDialog::new().set_title("Select your sample library").pick_folder()
}