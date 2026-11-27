use std::collections::HashSet;

use osmpbf::{DenseNodeInfo, DenseTagIter, Element, ElementReader, Info, TagIter};

use crate::infos;
use crate::infos::VersionRecord;

/// Reads every tagged version of the history file, sorted by id then file order.
///
/// Relations get negative ids. Nodes and ways sharing an id end up in the same group, as they did when the versions
/// were gathered in a map keyed by id.
pub fn process_history(history_file_path: &str, tag_list: HashSet<&str>) -> Vec<VersionRecord> {
    let mut records: Vec<VersionRecord> = Vec::new();

    let reader_result = ElementReader::from_path(history_file_path);

    let reader = match reader_result {
        Ok(reader) => reader,
        Err(e) => panic!("Problem with Reader creation: {:?}", e),
    };

    match reader.for_each(|element| match element {
        Element::DenseNode(node) => {
            if filter_dense_tags(&tag_list, node.tags()) {
                let info = create_dense_info(&node.info().unwrap());
                push_record(&mut records, node.id(), info);
            }
        }
        Element::Node(node) => {
            if filter_tags(&tag_list, node.tags()) {
                let info = create_element_info(&node.info());
                push_record(&mut records, node.id(), info);
            }
        }
        Element::Way(way) => {
            if filter_tags(&tag_list, way.tags()) {
                let info = create_element_info(&way.info());
                push_record(&mut records, way.id(), info);
            }
        }
        Element::Relation(relation) => {
            if filter_tags(&tag_list, relation.tags()) {
                let info = create_element_info(&relation.info());
                push_record(&mut records, -relation.id(), info);
            }
        }
    }) {
        Ok(_) => {}
        Err(e) => {
            panic!("Failed to process history : {}", e);
        }
    }

    records.sort_unstable_by_key(|record| (record.id, record.seq));
    println!(
        "History processing finished : {} elements processed ({} versions)",
        records.chunk_by(|a, b| a.id == b.id).count(),
        records.len()
    );
    records
}

fn push_record(records: &mut Vec<VersionRecord>, id: i64, info: infos::Info) {
    let seq = u32::try_from(records.len()).expect("Too many versions in the history file");
    records.push(VersionRecord {
        id,
        timestamp: info.timestamp,
        changeset: info.changeset,
        uid: info.uid,
        seq,
    });
}

fn create_element_info(info: &Info) -> infos::Info {
    infos::Info {
        version: info.version().unwrap_or(-1),
        changeset: info.changeset().unwrap_or(-1),
        uid: info.uid().unwrap_or(-1),
        timestamp: info.milli_timestamp().unwrap_or(-1),
    }
}

fn create_dense_info(info: &DenseNodeInfo) -> infos::Info {
    infos::Info {
        version: info.version(),
        changeset: info.changeset(),
        uid: info.uid(),
        timestamp: info.milli_timestamp(),
    }
}

fn filter_dense_tags(tag_list: &HashSet<&str>, mut tags: DenseTagIter) -> bool {
    tags.any(|t| tag_list.contains(&t.0))
}

fn filter_tags(tag_list: &HashSet<&str>, mut tags: TagIter) -> bool {
    tags.any(|t| tag_list.contains(&t.0))
}
