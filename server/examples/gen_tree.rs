//! Generate a large synthetic library of empty files, for timing and manual checks.
//!
//! Usage: `gen_tree <out dir> [file count]` (default 500000). The out dir must not exist.
//! Mixes video dirs (variants, subtitles, covers), comic dirs, galleries and noise.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(out), count) = (args.next(), args.next()) else {
        eprintln!("usage: gen_tree <out dir> [file count]");
        return ExitCode::FAILURE;
    };
    let target: usize = match count.map(|c| c.parse()).transpose() {
        Ok(count) => count.unwrap_or(500_000),
        Err(err) => {
            eprintln!("invalid file count: {err}");
            return ExitCode::FAILURE;
        }
    };
    let out = Path::new(&out);
    if out.exists() {
        eprintln!("{} exists; delete it first", out.display());
        return ExitCode::FAILURE;
    }
    match generate(out, target) {
        Ok((files, dirs)) => {
            println!("{files} files in {dirs} dirs under {}", out.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

// three levels: 20 top dirs × 10 sub dirs × leaf dirs until `target` files exist
fn generate(out: &Path, target: usize) -> std::io::Result<(usize, usize)> {
    fs::create_dir_all(out.join(".rummarium"))?;
    let (mut files, mut dirs, mut leaf) = (0, 0, 0);
    while files < target {
        let dir = out.join(format!(
            "Top {:02}/Sub {:02}/Leaf {leaf:05}",
            leaf % 20,
            (leaf / 20) % 10
        ));
        fs::create_dir_all(&dir)?;
        let names = leaf_files(leaf);
        for name in &names {
            fs::File::create(dir.join(name))?;
        }
        files += names.len();
        dirs += 1;
        leaf += 1;
    }
    Ok((files, dirs))
}

// files of one leaf dir, ~30 on average, by a fixed pattern
fn leaf_files(leaf: usize) -> Vec<String> {
    let mut names = Vec::new();
    match leaf % 4 {
        0 => {
            for i in 0..8 {
                let stem = format!("Clip {i:02}");
                names.push(format!("{stem}.mp4"));
                if i % 3 == 0 {
                    names.push(format!("{stem} - 720p.mp4"));
                }
                names.push(format!("{stem}.en.srt"));
                names.push(format!("{stem}.cover.jpg"));
            }
        }
        1 => {
            for i in 0..15 {
                names.push(format!("Volume {i:03}.cbz"));
                names.push(format!("Volume {i:03}.cover.jpg"));
            }
        }
        2 => names.extend((0..40).map(|i| format!("IMG_{i:04}.jpg"))),
        _ => {
            names.extend((0..10).map(|i| format!("photo {i}.png")));
            names
                .extend(["Holiday.mkv", "Holiday.mp4", "notes.txt", ".DS_Store"].map(String::from));
        }
    }
    names
}
