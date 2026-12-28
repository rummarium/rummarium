//! Test helpers for grouping rules.

use super::*;
use crate::media::MediaKind;

/// Group `names` as one directory (sorted like the walker does).
pub fn group(names: &[&str]) -> Vec<MediaItemDraft> {
    let mut files: Vec<String> = names.iter().map(|n| n.to_string()).collect();
    files.sort();
    group_directory(&DirectorySnapshot {
        dir: "dir".into(),
        files,
    })
}

/// `(kind, name, main files, sidecars)` for compact assertions.
pub type Summary = (MediaKind, String, Vec<String>, Vec<String>);

pub fn summarize(items: &[MediaItemDraft]) -> Vec<Summary> {
    items
        .iter()
        .map(|item| {
            let names = |role| {
                item.assets
                    .iter()
                    .filter(|a| a.role == role)
                    .map(|a| a.name.clone())
                    .collect()
            };
            (
                item.kind,
                item.name.clone(),
                names(AssetRole::Main),
                names(AssetRole::Sidecar),
            )
        })
        .collect()
}

/// Shorthand to build an expected [`Summary`].
pub fn item(kind: MediaKind, name: &str, main: &[&str], sidecars: &[&str]) -> Summary {
    let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
    (kind, name.into(), owned(main), owned(sidecars))
}
