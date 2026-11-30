use crate::infos::VersionRecord;
use chrono::{DateTime, TimeZone, Utc};
use itertools::Itertools;
use postgres::binary_copy::BinaryCopyInWriter;
use postgres::types::{ToSql, Type};
use postgres::Client;

/// Write one row per element into a PostgreSQL table, from the versions sorted by id then file order
pub fn load(client: &mut Client, schema: &str, table: &str, records: Vec<VersionRecord>) {
    let mut transaction = client
        .transaction()
        .expect("Failed to begin a new transaction");
    let copy_in_writer = transaction
        .copy_in(&format!("COPY {}.{} FROM STDIN BINARY", schema, table))
        .expect("Failed to create COPY IN writer");

    let types = vec![
        Type::INT8,
        Type::TIMESTAMPTZ_ARRAY,
        Type::INT8_ARRAY,
        Type::TIMESTAMPTZ,
        Type::TIMESTAMPTZ,
        Type::INT8,
        Type::INT8,
    ];
    let mut writer = BinaryCopyInWriter::new(copy_in_writer, &types);

    let mut timestamps: Vec<DateTime<Utc>> = Vec::new();
    let mut changesets: Vec<i64> = Vec::new();
    let mut rows_number: usize = 0;
    for versions in records.chunk_by(|a, b| a.id == b.id) {
        timestamps.clear();
        changesets.clear();
        for version in versions {
            timestamps.push(Utc.timestamp_millis_opt(version.timestamp).unwrap());
            changesets.push(version.changeset);
        }
        let id = versions[0].id;
        let first_update = timestamps.iter().min().unwrap();
        let last_update = timestamps.iter().max().unwrap();
        let users_number = versions.iter().map(|version| version.uid).unique().count() as i64;
        let versions_number = versions.len() as i64;
        let row: [&(dyn ToSql + Sync); 7] = [
            &id,
            &timestamps,
            &changesets,
            first_update,
            last_update,
            &users_number,
            &versions_number,
        ];
        writer.write(&row).unwrap();
        rows_number += 1;
    }
    writer.finish().unwrap();

    transaction.commit().unwrap();

    println!("\n{} rows copied in", rows_number);
}
