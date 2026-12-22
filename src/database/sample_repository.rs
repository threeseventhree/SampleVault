use std::path::Path;

use rusqlite::{Connection, params};
use uuid::Uuid;

use crate::{models::{audio_metadata::AudioMetadata, sample::Sample}, services::scanner::scan_directory};

pub fn insert_samples(connection: &mut Connection, samples: &[Sample]) -> anyhow::Result<()> {
    let transaction = connection.transaction()?;

    for sample in samples {
        insert_sample_into(&transaction, sample)?;
    }

    transaction.commit()?;
    Ok(())
}

pub fn get_all_samples(connection: &Connection) -> anyhow::Result<Vec<Sample>> {
    let mut statement = connection.prepare("SELECT * FROM samples")?;
    let samples = statement.query_map([], row_to_sample)?;
    Ok(samples.collect::<Result<Vec<_>, _>>()?)
}

fn row_to_sample(row: &rusqlite::Row) -> rusqlite::Result<Sample> {
    let uuid_string: String = row.get(0)?;
    let id = Uuid::parse_str(&uuid_string)
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })?;

    let name: String = row.get(1)?;
    let path: String = row.get(2)?;
    let extension: String = row.get(3)?;
    let file_size: i64 = row.get(4)?;

    let duration: Option<f64> = row.get(5)?;
    let sample_rate: Option<i64> = row.get(6)?;
    let channels: Option<i64> = row.get(7)?;
    let bitrate: Option<i64> = row.get(8)?;

    let bpm: Option<f64> = row.get(9)?;
    let bpm_confidence: Option<f64> = row.get(10)?;
    let key: Option<String> = row.get(11)?;
    let key_confidence: Option<f64> = row.get(12)?;

    let metadata = if duration.is_none()
        && sample_rate.is_none()
        && channels.is_none()
        && bitrate.is_none()
        && bpm.is_none()
        && bpm_confidence.is_none()
        && key.is_none()
        && key_confidence.is_none()
    {
        None
    } else {
        Some(AudioMetadata {
            duration,
            sample_rate: sample_rate.and_then(|v| u32::try_from(v).ok()),
            channels: channels.and_then(|v| u16::try_from(v).ok()),
            bitrate: bitrate.and_then(|v| u32::try_from(v).ok()),
            bpm,
            bpm_confidence,
            key,
            key_confidence,
        })
    };

    let sample = Sample {
        id,
        name,
        path,
        extension,
        file_size: u64::try_from(file_size).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Integer,
                Box::new(e),
            )
        })?,
        metadata,
    };

    Ok(sample)
}

fn insert_sample_into(connection: &Connection, sample: &Sample) -> anyhow::Result<()> {
    let metadata = sample.metadata.as_ref();
    connection.execute(
        "
        INSERT INTO samples (
            id, name, path, extension, file_size,
            duration, sample_rate, channels, bitrate,
            bpm, bpm_confidence, key, key_confidence
        )
        VALUES (
            ?1, ?2, ?3, ?4, ?5,
            ?6, ?7, ?8, ?9,
            ?10, ?11, ?12, ?13
        )

        ON CONFLICT(path) DO UPDATE SET
            name = excluded.name,
            extension = excluded.extension,
            file_size = excluded.file_size,
            duration = excluded.duration,
            sample_rate = excluded.sample_rate,
            channels = excluded.channels,
            bitrate = excluded.bitrate,
            bpm = excluded.bpm,
            bpm_confidence = excluded.bpm_confidence,
            key = excluded.key,
            key_confidence = excluded.key_confidence
        ",
        params![
            sample.id.to_string(),
            sample.name,
            sample.path,
            sample.extension,
            sample.file_size as i64,
            metadata.and_then(|m| m.duration),
            metadata.and_then(|m| m.sample_rate),
            metadata.and_then(|m| m.channels),
            metadata.and_then(|m| m.bitrate),
            metadata.and_then(|m| m.bpm),
            metadata.and_then(|m| m.bpm_confidence),
            metadata.and_then(|m| m.key.as_deref()),
            metadata.and_then(|m| m.key_confidence),
        ],
    )?;

    Ok(())
}

pub fn delete_samples_by_folder(connection: &mut Connection, folder_path: &Path) -> anyhow::Result<usize> {
    let transaction = connection.transaction()?;
    let paths: Vec<String> = {
        let mut statement = transaction.prepare(
            "SELECT path FROM samples"
        )?;
        let rows = statement.query_map([], |row| {
            row.get::<_, String>(0)
        })?;
        rows.collect::<Result<Vec<_>, _>>()?
    };
    let matching_paths: Vec<String> = paths
        .into_iter()
        .filter(|path| {
            Path::new(path)
                .parent()
                .is_some_and(|parent| parent == folder_path)
        }).collect();

    let count = matching_paths.len();
    for path in matching_paths {
        transaction.execute(
            "DELETE FROM samples WHERE path = ?1",
            [&path],
        )?;
    }
    transaction.commit()?;
    Ok(count)
}

pub fn rescan_directory(connection: &mut Connection, directory: &Path) -> anyhow::Result<usize> {
    use std::collections::HashSet;
    let samples = scan_directory(directory)?;

    let current_paths: HashSet<String> = samples
        .iter()
        .map(|sample| sample.path.clone())
        .collect();

    let transaction = connection.transaction()?;

    for sample in &samples {
        insert_sample_into(&transaction, sample)?;
    }

    let existing_paths: Vec<String> = {
        let mut statement = transaction.prepare(
            "SELECT path FROM samples"
        )?;

        let rows = statement.query_map([], |row| {
            row.get::<_, String>(0)
        })?;

        rows.collect::<Result<Vec<_>, _>>()?
    };

    let stale_paths: Vec<String> = existing_paths
        .into_iter()
        .filter(|path| {
            Path::new(path).starts_with(directory)
                && !current_paths.contains(path)
        })
        .collect();

    for path in stale_paths {
        transaction.execute(
            "DELETE FROM samples WHERE path = ?1",
            [&path],
        )?;
    }

    let count = samples.len();
    transaction.commit()?;
    Ok(count)
}