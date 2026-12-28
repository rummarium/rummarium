//! Grouping: turn the files of ONE directory into media item drafts.
//!
//! Rules run in order over a shared [`Claims`] set. Each rule takes the files it
//! recognizes and leaves the rest, so a file belongs to at most one item. The
//! gallery rule runs last and collects the images nobody else claimed.
//!
//! Adding a media kind = a `MediaKind` variant, a rule module, one entry in [`RULES`].

mod claims;
mod comic;
mod draft;
mod gallery;
mod names;
#[cfg(test)]
mod testing;
mod video;

pub use draft::{AssetRole, DraftAsset, MediaItemDraft};

use claims::Claims;

use crate::discovery::DirectorySnapshot;
use crate::library::display_relative;

type Rule = fn(&mut Claims<'_>, &mut Vec<MediaItemDraft>);

/// Order matters: earlier rules claim first. Gallery must stay last.
const RULES: &[Rule] = &[video::group, comic::group, gallery::group];

/// Group one directory's files into item drafts, sorted by name, then kind.
pub fn group_directory(snapshot: &DirectorySnapshot) -> Vec<MediaItemDraft> {
    let mut claims = Claims::new(&snapshot.files);
    let mut items = Vec::new();
    for rule in RULES {
        rule(&mut claims, &mut items);
    }
    let unclaimed = claims.unclaimed().count();
    if unclaimed > 0 {
        tracing::debug!(dir = %display_relative(&snapshot.dir), unclaimed, "unrecognized files");
    }
    items.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(&b.kind)));
    items
}

#[cfg(test)]
mod tests {
    use super::testing::*;
    use crate::media::MediaKind::*;

    #[test]
    fn mixed_directory() {
        let items = group(&[
            "Movie.mkv",
            "Movie.en.srt",
            "vol1.cbz",
            "vol1.cover.png",
            "photo.jpg",
            "notes.txt",
        ]);
        assert_eq!(
            summarize(&items),
            [
                item(Gallery, "", &["photo.jpg"], &[]),
                item(Video, "Movie", &["Movie.mkv"], &["Movie.en.srt"]),
                item(ComicArchive, "vol1.cbz", &["vol1.cbz"], &["vol1.cover.png"]),
            ]
        );
    }

    #[test]
    fn empty_and_unrecognized_only() {
        assert!(group(&[]).is_empty());
        assert!(group(&["a.txt", "b.pdf", "c"]).is_empty());
    }

    // guards against quadratic matching; would take minutes if sidecar lookup scanned all files
    #[test]
    fn large_directory() {
        let mut names = Vec::new();
        for i in 0..20_000 {
            names.push(format!("clip {i:05}.mp4"));
            names.push(format!("clip {i:05} - 720p.mp4"));
            names.push(format!("clip {i:05}.en.srt"));
            names.push(format!("clip {i:05}.de.srt"));
            names.push(format!("photo {i:05}.jpg"));
        }
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let items = group(&refs);
        assert_eq!(items.len(), 20_001);
        assert!(
            items
                .iter()
                .all(|i| i.assets.len() == 4 || i.kind == Gallery)
        );
    }
}
