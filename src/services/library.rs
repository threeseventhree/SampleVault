use std::path::{Path, PathBuf};
use rfd::FileDialog;
use rusqlite::Connection;
use crate::{database::{connection::establish_connection, sample_repository::{delete_samples_by_folder, get_all_samples, insert_samples, rescan_directory}, schema::initialize_schema}, models::sample::Sample, services::scanner::scan_directory};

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

pub fn import_directory_background(directory: std::path::PathBuf) -> anyhow::Result<usize> {
    let mut connection = establish_connection()?;
    initialize_schema(&connection)?;
    import_directory(&mut connection, &directory)
}

pub fn load_library() -> anyhow::Result<Vec<Sample>> {
    let connection = establish_connection()?;
    initialize_schema(&connection)?;
    get_library(&connection)
}

pub fn remove_folder_from_library(folder_path: &str) -> anyhow::Result<usize> {
    let mut connection = establish_connection()?;
    let deleted = delete_samples_by_folder(
        &mut connection,
        Path::new(folder_path),
    )?;

    Ok(deleted)
}

pub fn rescan_directory_background(directory: PathBuf) -> anyhow::Result<usize> {
    let mut connection = establish_connection()?;
    initialize_schema(&connection)?;

    rescan_directory(&mut connection, &directory)
}