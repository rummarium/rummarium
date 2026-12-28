//! Bookkeeping of which files rules have taken.

use super::{AssetRole, DraftAsset, MediaItemDraft};
use crate::media::{FileType, MediaKind};

/// Which files of the directory are already taken by an item.
pub struct Claims<'a> {
    files: &'a [String],
    types: Vec<FileType>,
    claimed: Vec<bool>,
}

/// Index of a file in the snapshot.
#[derive(Debug, Clone, Copy)]
pub struct FileRef(usize);

impl<'a> Claims<'a> {
    pub fn new(files: &'a [String]) -> Self {
        Self {
            files,
            types: files.iter().map(|name| FileType::of(name)).collect(),
            claimed: vec![false; files.len()],
        }
    }

    /// Unclaimed files with their type, in snapshot order (sorted by name).
    pub fn unclaimed(&self) -> impl Iterator<Item = (FileRef, &'a str, FileType)> + '_ {
        let files = self.files;
        (0..files.len())
            .filter(|&i| !self.claimed[i])
            .map(move |i| (FileRef(i), files[i].as_str(), self.types[i]))
    }

    /// Take a file for an item.
    fn claim(&mut self, file: FileRef, role: AssetRole) -> DraftAsset {
        debug_assert!(!self.claimed[file.0], "file claimed twice");
        self.claimed[file.0] = true;
        DraftAsset {
            name: self.files[file.0].clone(),
            role,
        }
    }

    /// Claim main files, then sidecars, each sorted by name, and build a draft.
    pub fn draft(
        &mut self,
        kind: MediaKind,
        name: String,
        main: &[FileRef],
        sidecars: &[FileRef],
    ) -> MediaItemDraft {
        // refs come from `unclaimed()`, so index order = name order
        let mut sorted = |refs: &[FileRef], role| {
            let mut refs = refs.to_vec();
            refs.sort_by_key(|r| r.0);
            refs.into_iter()
                .map(|r| self.claim(r, role))
                .collect::<Vec<_>>()
        };
        let mut assets = sorted(main, AssetRole::Main);
        assets.extend(sorted(sidecars, AssetRole::Sidecar));
        MediaItemDraft { kind, name, assets }
    }
}
