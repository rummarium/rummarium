//! Gallery: all images of the directory no other item claimed. At most one per directory.
//! `cover.<image ext>` is the gallery's cover, unless it is the only image.

use super::MediaItemDraft;
use super::claims::Claims;
use super::names::is_gallery_cover;
use crate::media::{FileType, MediaKind};

pub fn group(claims: &mut Claims<'_>, out: &mut Vec<MediaItemDraft>) {
    let (covers, images): (Vec<_>, Vec<_>) = claims
        .unclaimed()
        .filter(|(_, _, ty)| *ty == FileType::Image)
        .partition(|(_, name, _)| is_gallery_cover(name));
    let refs = |files: Vec<_>| {
        files
            .into_iter()
            .map(|(file, _, _)| file)
            .collect::<Vec<_>>()
    };
    // only cover images: they are the gallery
    let (images, covers) = if images.is_empty() {
        (refs(covers), Vec::new())
    } else {
        (refs(images), refs(covers))
    };
    if !images.is_empty() {
        out.push(claims.draft(MediaKind::Gallery, String::new(), &images, &covers));
    }
}

#[cfg(test)]
mod tests {
    use crate::grouping::testing::*;
    use crate::media::MediaKind::*;

    #[test]
    fn leftover_images_form_one_gallery() {
        let items = group(&["b.png", "a.JPG", "c.txt"]);
        assert_eq!(
            summarize(&items),
            [item(Gallery, "", &["a.JPG", "b.png"], &[])]
        );
    }

    #[test]
    fn cover_image_is_gallery_sidecar() {
        let items = group(&["Cover.jpg", "a.jpg", "cover2.jpg"]);
        assert_eq!(
            summarize(&items),
            [item(Gallery, "", &["a.jpg", "cover2.jpg"], &["Cover.jpg"])]
        );
        let alone = group(&["cover.jpg", "Trip.mp4"]);
        assert_eq!(alone[0].count(crate::grouping::AssetRole::Main), 1);
    }

    #[test]
    fn single_image_is_a_gallery() {
        assert_eq!(group(&["only.webp"]).len(), 1);
    }
}
