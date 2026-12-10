use rusqlite::Connection;
use anyhow::Result;

pub fn initialize_schema(connection: &Connection) -> Result<()> {
    connection.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS samples (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL UNIQUE,
            extension TEXT NOT NULL,
            file_size INTEGER NOT NULL,

            duration REAL,
            sample_rate INTEGER,
            channels INTEGER,
            bitrate INTEGER
        );

        CREATE INDEX IF NOT EXISTS idx_samples_name
        ON samples(name);

        CREATE INDEX IF NOT EXISTS idx_samples_extension
        ON samples(extension);
        "
    )?;

    Ok(())
}
