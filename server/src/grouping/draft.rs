//! Grouping output: item drafts and their assets.

use crate::media::MediaKind;

/// Role of a file within its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetRole {
    /// The media itself: a video variant, the comic archive, a gallery image.
    Main,
    /// Belongs to the item without being the media (subtitles, cover).
    Sidecar,
}

/// A file of an item, by name within the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftAsset {
    pub name: String,
    pub role: AssetRole,
}

/// A media item found by grouping, before any processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaItemDraft {
    pub kind: MediaKind,
    /// Unique per kind within the directory: video base stem, archive file name,
    /// empty for the gallery (one per directory).
    pub name: String,
    /// Main files first, then sidecars; each part sorted by name.
    pub assets: Vec<DraftAsset>,
}

impl MediaItemDraft {
    /// Number of assets with `role`.
    pub fn count(&self, role: AssetRole) -> usize {
        self.assets.iter().filter(|a| a.role == role).count()
    }
}
