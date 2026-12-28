//! Videos: one item per base stem, with variants and sidecars.
//!
//! - Variants: videos with the same stem (`movie.mkv`, `movie.mp4`) or the same stem
//!   once a quality tag is removed (`movie - 720p.mp4`). Stems compare case-insensitively.
//! - Sidecars, only these, `<stem>` being the base stem or any variant's stem:
//!   subtitles `<stem>[.<tags>].srt` (`movie.en.srt`; the longest matching stem wins)
//!   and covers `<stem>.cover.<image ext>`. Same-stem photos (`IMG_1.HEIC` next to
//!   `IMG_1.MOV`) stay gallery images.

use std::collections::HashMap;

use super::MediaItemDraft;
use super::claims::{Claims, FileRef};
use super::names::{cover_owner, stem, strip_quality_tag};
use crate::media::{FileType, MediaKind};

struct Item {
    name: String,
    /// whether `name` comes from an untagged video (preferred as name)
    untagged: bool,
    variants: Vec<FileRef>,
    sidecars: Vec<FileRef>,
}

pub fn group(claims: &mut Claims<'_>, out: &mut Vec<MediaItemDraft>) {
    let mut items: Vec<Item> = Vec::new();
    // lowercase base stems and tagged stems → item index
    let mut by_stem: HashMap<String, usize> = HashMap::new();

    let videos: Vec<_> = claims
        .unclaimed()
        .filter(|(_, _, ty)| *ty == FileType::Video)
        .map(|(file, name, _)| (file, name))
        .collect();
    for (file, name) in videos {
        let stem = stem(name);
        let tagged_base = strip_quality_tag(stem);
        let base = tagged_base.unwrap_or(stem);
        let index = *by_stem.entry(base.to_lowercase()).or_insert_with(|| {
            items.push(Item {
                name: base.to_string(),
                untagged: false,
                variants: Vec::new(),
                sidecars: Vec::new(),
            });
            items.len() - 1
        });
        let item = &mut items[index];
        item.variants.push(file);
        if tagged_base.is_some() {
            by_stem.insert(stem.to_lowercase(), index);
        } else if !item.untagged {
            item.name = stem.to_string();
            item.untagged = true;
        }
    }
    if items.is_empty() {
        return;
    }

    let candidates: Vec<_> = claims
        .unclaimed()
        .filter(|(_, _, ty)| matches!(ty, FileType::Subtitle | FileType::Image))
        .collect();
    for (file, name, ty) in candidates {
        let owner = match ty {
            FileType::Subtitle => owner_by_dot_prefix(name, &by_stem),
            _ => cover_owner(name).and_then(|owner| by_stem.get(&owner.to_lowercase()).copied()),
        };
        if let Some(index) = owner {
            items[index].sidecars.push(file);
        }
    }

    for item in items {
        out.push(claims.draft(MediaKind::Video, item.name, &item.variants, &item.sidecars));
    }
}

// item whose stem is the longest prefix of `name` followed by a dot
fn owner_by_dot_prefix(name: &str, by_stem: &HashMap<String, usize>) -> Option<usize> {
    name.rmatch_indices('.')
        .filter(|(i, _)| *i > 0)
        .find_map(|(i, _)| by_stem.get(&name[..i].to_lowercase()).copied())
}

#[cfg(test)]
mod tests {
    use crate::grouping::testing::*;
    use crate::media::MediaKind::*;

    #[test]
    fn variants_by_extension_and_case() {
        let items = group(&["Movie.mkv", "movie.mp4", "Other.webm"]);
        assert_eq!(
            summarize(&items),
            [
                item(Video, "Movie", &["Movie.mkv", "movie.mp4"], &[]),
                item(Video, "Other", &["Other.webm"], &[]),
            ]
        );
    }

    #[test]
    fn quality_tagged_variants_without_plain_file() {
        let items = group(&["Movie - 2160p.mp4", "Movie - 720p.mp4"]);
        assert_eq!(
            summarize(&items),
            [item(
                Video,
                "Movie",
                &["Movie - 2160p.mp4", "Movie - 720p.mp4"],
                &[]
            )]
        );
    }

    #[test]
    fn untagged_variant_names_the_item() {
        let items = group(&["MOVIE [1080p].mkv", "movie.720p.mp4", "Movie.mp4"]);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].name, "Movie");
        assert_eq!(items[0].assets.len(), 3);
    }

    #[test]
    fn extended_stem_without_tag_is_its_own_item() {
        let items = group(&[
            "Trip.mp4",
            "Trip.Day2.mp4",
            "Trip.Day2.en.srt",
            "Trip.en.srt",
        ]);
        assert_eq!(
            summarize(&items),
            [
                item(Video, "Trip", &["Trip.mp4"], &["Trip.en.srt"]),
                item(
                    Video,
                    "Trip.Day2",
                    &["Trip.Day2.mp4"],
                    &["Trip.Day2.en.srt"]
                ),
            ]
        );
    }

    #[test]
    fn only_subtitles_and_covers_are_sidecars() {
        let items = group(&[
            "Clip.MP4",
            "clip.en.srt",
            "clip.de.forced.vtt",
            "clip.cover.png",
            "Clip.png",
            "clip.poster.jpg",
            "clip - cover.jpg",
            "clip.nfo",
            "clipx.srt",
        ]);
        assert_eq!(
            summarize(&items),
            [
                item(
                    Gallery,
                    "",
                    &["Clip.png", "clip - cover.jpg", "clip.poster.jpg"],
                    &[]
                ),
                item(
                    Video,
                    "Clip",
                    &["Clip.MP4"],
                    &["clip.cover.png", "clip.de.forced.vtt", "clip.en.srt"]
                ),
            ]
        );
    }

    #[test]
    fn live_photo_stays_in_gallery() {
        let items = group(&["IMG_1.HEIC", "IMG_1.MOV"]);
        assert_eq!(
            summarize(&items),
            [
                item(Gallery, "", &["IMG_1.HEIC"], &[]),
                item(Video, "IMG_1", &["IMG_1.MOV"], &[]),
            ]
        );
    }

    #[test]
    fn tagged_variants_share_base_subtitles() {
        let items = group(&["Movie - 480p.mp4", "Movie - 720p.mp4", "Movie.en.srt"]);
        assert_eq!(
            summarize(&items),
            [item(
                Video,
                "Movie",
                &["Movie - 480p.mp4", "Movie - 720p.mp4"],
                &["Movie.en.srt"]
            )]
        );
    }

    #[test]
    fn sidecars_of_tagged_stems_join_the_item() {
        let items = group(&["Movie - 720p.mp4", "Movie - 720p.en.srt", "Movie.de.srt"]);
        assert_eq!(
            summarize(&items),
            [item(
                Video,
                "Movie",
                &["Movie - 720p.mp4"],
                &["Movie - 720p.en.srt", "Movie.de.srt"]
            )]
        );
    }

    #[test]
    fn covers_via_tagged_stem() {
        let items = group(&["Trip - 720p.mp4", "Trip - 720p.cover.jpg"]);
        assert_eq!(
            summarize(&items),
            [item(
                Video,
                "Trip",
                &["Trip - 720p.mp4"],
                &["Trip - 720p.cover.jpg"]
            )]
        );
    }

    #[test]
    fn comic_archives_are_not_sidecars() {
        let items = group(&["vol1.mp4", "vol1.cbz"]);
        assert_eq!(
            summarize(&items),
            [
                item(Video, "vol1", &["vol1.mp4"], &[]),
                item(ComicArchive, "vol1.cbz", &["vol1.cbz"], &[]),
            ]
        );
    }
}
