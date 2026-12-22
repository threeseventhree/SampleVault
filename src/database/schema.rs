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
            bitrate INTEGER,

            bpm REAL,
            bpm_confidence REAL,
            key TEXT,
            key_confidence REAL
        );

        CREATE INDEX IF NOT EXISTS idx_samples_name
        ON samples(name);

        CREATE INDEX IF NOT EXISTS idx_samples_extension
        ON samples(extension);
        "
    )?;

    let migrations = [
        ("bpm", "ALTER TABLE samples ADD COLUMN bpm REAL"),
        ("bpm_confidence", "ALTER TABLE samples ADD COLUMN bpm_confidence REAL"),
        ("key", "ALTER TABLE samples ADD COLUMN key TEXT"),
        ("key_confidence", "ALTER TABLE samples ADD COLUMN key_confidence REAL"),
    ];

    for (column, sql) in migrations {
        let exists: bool = {
            let mut statement = connection.prepare("PRAGMA table_info(samples)")?;
            let columns = statement.query_map([], |row| {
                row.get::<_, String>(1)
            })?;

            columns.collect::<rusqlite::Result<Vec<_>>>()?
                .iter()
                .any(|name| name == column)
        };

        if !exists {
            connection.execute(sql, [])?;
        }
    }

    Ok(())
}
