//! Comic archives: one item per archive. The only sidecar is a cover
//! (`vol1.cover.png`); `vol1.jpg` stays a gallery image.

use std::collections::HashMap;

use super::MediaItemDraft;
use super::claims::Claims;
use super::names::{cover_owner, stem};
use crate::media::{FileType, MediaKind};

pub fn group(claims: &mut Claims<'_>, out: &mut Vec<MediaItemDraft>) {
    // (archive, name, sidecars)
    let mut archives: Vec<_> = claims
        .unclaimed()
        .filter(|(_, _, ty)| *ty == FileType::ComicArchive)
        .map(|(file, name, _)| (file, name, Vec::new()))
        .collect();
    if archives.is_empty() {
        return;
    }
    // lowercase stem → archive index; same-stem archives (`a.cbz`, `a.cbr`): first one wins
    let mut by_stem = HashMap::new();
    for (index, (_, name, _)) in archives.iter().enumerate() {
        by_stem.entry(stem(name).to_lowercase()).or_insert(index);
    }

    let images: Vec<_> = claims
        .unclaimed()
        .filter(|(_, _, ty)| *ty == FileType::Image)
        .collect();
    for (file, name, _) in images {
        let owner = cover_owner(name).and_then(|owner| by_stem.get(&owner.to_lowercase()));
        if let Some(&index) = owner {
            archives[index].2.push(file);
        }
    }

    for (file, name, sidecars) in archives {
        out.push(claims.draft(
            MediaKind::ComicArchive,
            name.to_string(),
            &[file],
            &sidecars,
        ));
    }
}

#[cfg(test)]
mod tests {
    use crate::grouping::testing::*;
    use crate::media::MediaKind::*;

    #[test]
    fn archives_claim_only_their_cover() {
        let items = group(&[
            "vol1.cbz",
            "vol1.cover.png",
            "Vol1 - Poster.jpg",
            "vol1.jpg",
            "vol1.txt",
            "vol2.CBR",
        ]);
        assert_eq!(
            summarize(&items),
            [
                item(Gallery, "", &["Vol1 - Poster.jpg", "vol1.jpg"], &[]),
                item(ComicArchive, "vol1.cbz", &["vol1.cbz"], &["vol1.cover.png"]),
                item(ComicArchive, "vol2.CBR", &["vol2.CBR"], &[]),
            ]
        );
    }
}
