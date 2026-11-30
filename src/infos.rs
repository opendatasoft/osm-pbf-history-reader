use chrono::{TimeZone, Utc};
use std::fmt;
use std::fmt::Formatter;

/// Represents infos about one version of an OSM element
pub struct Info {
    pub version: i32,
    pub changeset: i64,
    pub uid: i32,
    pub timestamp: i64,
}

impl fmt::Display for Info {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(
            f,
            "\t{} changeset :{} - uid: {} - time: {}",
            self.version,
            self.changeset,
            self.uid,
            Utc.timestamp_millis_opt(self.timestamp).unwrap(),
        )?;
        Ok(())
    }
}

/// One tagged version of an OSM element, as read from the history file.
///
/// Every version is stored in a single flat vector (32 bytes each) instead of a map of per-element vectors, which
/// cost about 250 bytes per element in allocations and hash table slots. `seq` is the position of the version in
/// the file: sorting on (id, seq) groups the versions of an element while keeping their file order.
pub struct VersionRecord {
    pub id: i64,
    pub timestamp: i64,
    pub changeset: i64,
    pub uid: i32,
    pub seq: u32,
}
