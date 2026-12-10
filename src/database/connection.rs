use std::fs;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use rusqlite::Connection;

pub fn establish_connection() -> Result<Connection> {
    let project_dirs = ProjectDirs::from(
        "com",
        "samplevault",
        "SampleVault",
    ).context("Could not determine application data directory")?;

    let data_dir = project_dirs.data_local_dir();
    fs::create_dir_all(data_dir)?;

    let db_path = data_dir.join("samplevault.db");
    let connection = Connection::open(db_path)?;
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(connection)
}
