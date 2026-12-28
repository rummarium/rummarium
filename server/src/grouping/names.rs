//! File name parsing for grouping: extensions, quality tags, cover names.
//! Only ASCII is compared case-insensitively here; callers lowercase lookup keys.

/// Characters separating a stem from a quality tag.
const SEPARATORS: &[char] = &[' ', '.', '-', '_', ','];

/// Marks a cover image: `<stem>.cover.<image ext>`, or `cover.<image ext>` for a gallery.
const COVER: &str = "cover";

/// Name without its last extension; names without one stay whole.
pub fn stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// Stem without a trailing quality tag (`Movie - 720p` → `Movie`), `None` if there is none.
///
/// Tag: 3–4 digits + `p`/`i`, or `4k`/`8k`, at the very end. Preceded by separators,
/// or in brackets (`Movie [720p]`, `Movie (720p)`). The rest must not be empty.
pub fn strip_quality_tag(stem: &str) -> Option<&str> {
    let bracketed = [('[', ']'), ('(', ')')]
        .into_iter()
        .find_map(|(open, close)| {
            let inner = stem.strip_suffix(close)?;
            let start = inner.rfind(open)?;
            Some((&inner[start + 1..], &inner[..start]))
        });
    let base = match bracketed {
        Some((tag, before)) => {
            if !is_quality_tag(tag) {
                return None;
            }
            before
        }
        None => {
            // ASCII-only run at the end, so the split is on a char boundary
            let len = stem
                .bytes()
                .rev()
                .take_while(u8::is_ascii_alphanumeric)
                .count();
            let (before, tag) = stem.split_at(stem.len() - len);
            if !is_quality_tag(tag) || !before.ends_with(SEPARATORS) {
                return None;
            }
            before
        }
    };
    let base = base.trim_end_matches(SEPARATORS);
    (!base.is_empty()).then_some(base)
}

/// Owner stem of a cover image name (`Trip.cover.png` → `Trip`), `None` if not one.
pub fn cover_owner(name: &str) -> Option<&str> {
    let stem = stem(name);
    let (rest, suffix) = stem.split_at_checked(stem.len().checked_sub(COVER.len())?)?;
    if !suffix.eq_ignore_ascii_case(COVER) {
        return None;
    }
    let owner = rest.strip_suffix('.')?;
    (!owner.is_empty()).then_some(owner)
}

/// Whether the name is a gallery cover: `cover.<ext>`.
pub fn is_gallery_cover(name: &str) -> bool {
    stem(name).eq_ignore_ascii_case(COVER)
}

// 3–4 digits + p/i, or 4k/8k
fn is_quality_tag(tag: &str) -> bool {
    let tag = tag.to_ascii_lowercase();
    if tag == "4k" || tag == "8k" {
        return true;
    }
    let Some(digits) = tag.strip_suffix(['p', 'i']) else {
        return false;
    };
    (3..=4).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stem_drops_last_extension() {
        assert_eq!(stem("a.b.mp4"), "a.b");
        assert_eq!(stem("noext"), "noext");
        assert_eq!(stem(".hidden"), ".hidden");
    }

    #[test]
    fn quality_tags_with_separators() {
        for stem in [
            "Movie 720p",
            "Movie.720p",
            "Movie - 720p",
            "Movie_720p",
            "Movie, 720p",
            "Movie [720p]",
            "Movie(720p)",
            "Movie - [2160P]",
            "Movie.712p",
            "Movie 1080i",
            "Movie 4K",
            "Movie.8k",
        ] {
            assert_eq!(strip_quality_tag(stem), Some("Movie"), "{stem}");
        }
    }

    #[test]
    fn not_quality_tags() {
        for stem in [
            "Movie",
            "Movie720p",
            "720p",
            "- 720p",
            "Movie 72p",
            "Movie 12345p",
            "Movie x265",
            "Movie 720p extra",
            "Movie [720p",
            "Movie [extended]",
            "Movie 16k",
        ] {
            assert_eq!(strip_quality_tag(stem), None, "{stem}");
        }
    }

    #[test]
    fn quality_tag_after_non_ascii() {
        assert_eq!(strip_quality_tag("Café 720p"), Some("Café"));
        assert_eq!(strip_quality_tag("Café720p"), None);
    }

    #[test]
    fn covers() {
        assert_eq!(cover_owner("Trip.cover.png"), Some("Trip"));
        assert_eq!(cover_owner("Trip - 720p.COVER.jpg"), Some("Trip - 720p"));
        assert_eq!(cover_owner("Trip - cover.jpg"), None);
        assert_eq!(cover_owner("Trip.poster.jpg"), None);
        assert_eq!(cover_owner("cover.jpg"), None);
        assert_eq!(cover_owner(".cover.jpg"), None);
        assert!(is_gallery_cover("Cover.JPG"));
        assert!(!is_gallery_cover("cover2.jpg"));
    }
}
