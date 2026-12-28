//! Media kinds and file types. File types come from the extension only, case-insensitive.
//!
//! Adding a media kind: a `MediaKind` variant, its extensions here (if it has its own
//! file type), and a grouping rule in `grouping`.

/// Kind of a media item. Closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MediaKind {
    Video,
    ComicArchive,
    Gallery,
}

impl MediaKind {
    /// Short lowercase label for output.
    pub fn label(self) -> &'static str {
        match self {
            Self::Video => "video",
            Self::ComicArchive => "comic",
            Self::Gallery => "gallery",
        }
    }
}

const VIDEO_EXTENSIONS: &[&str] = &[
    "mp4", "m4v", "mkv", "webm", "mov", "avi", "wmv", "mpg", "mpeg", "ts", "m2ts", "flv", "ogv",
    "3gp",
];
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "avif", "bmp", "tif", "tiff", "jxl", "heic", "heif",
];
const SUBTITLE_EXTENSIONS: &[&str] = &["srt", "vtt", "ass", "ssa"];
// formats the build can't open still show up as items (marked unsupported later)
const COMIC_EXTENSIONS: &[&str] = &["cbz", "cbr", "cb7"];

/// What a single file is, judged by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    Video,
    Image,
    ComicArchive,
    /// Never an item on its own, only a video's sidecar.
    Subtitle,
    /// Unrecognized; ignored.
    Other,
}

impl FileType {
    /// Type of a file name, by its extension.
    pub fn of(name: &str) -> Self {
        let Some((_, ext)) = name.rsplit_once('.') else {
            return Self::Other;
        };
        let is = |list: &[&str]| list.iter().any(|e| e.eq_ignore_ascii_case(ext));
        if is(VIDEO_EXTENSIONS) {
            Self::Video
        } else if is(IMAGE_EXTENSIONS) {
            Self::Image
        } else if is(COMIC_EXTENSIONS) {
            Self::ComicArchive
        } else if is(SUBTITLE_EXTENSIONS) {
            Self::Subtitle
        } else {
            Self::Other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FileType;

    #[test]
    fn by_extension_ignoring_case() {
        assert_eq!(FileType::of("a.MKV"), FileType::Video);
        assert_eq!(FileType::of("a.b.Jpeg"), FileType::Image);
        assert_eq!(FileType::of("vol.cbz"), FileType::ComicArchive);
        assert_eq!(FileType::of("a.en.SRT"), FileType::Subtitle);
        assert_eq!(FileType::of("a.zip"), FileType::Other);
        assert_eq!(FileType::of("mp4"), FileType::Other);
    }
}
