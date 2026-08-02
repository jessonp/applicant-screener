use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn slugify(input: &str) -> String {
    let cleaned: String = input
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();

    let slug = cleaned
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");

    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug
    }
}

fn round_dir(app: &AppHandle, hiring_round_id: i64, title: &str) -> PathBuf {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("failed to resolve app data dir");

    app_data_dir
        .join("hiring_rounds")
        .join(format!("{hiring_round_id}-{}", slugify(title)))
}

/// Status buckets a candidate resume can land in on disk, mirroring the
/// `candidates.status` column.
pub enum Bucket {
    Qualified,
    Rejected,
    NeedsReview,
}

impl Bucket {
    fn folder_name(&self) -> &'static str {
        match self {
            Bucket::Qualified => "Qualified",
            Bucket::Rejected => "Rejected",
            Bucket::NeedsReview => "Needs Review",
        }
    }
}

/// Recursively removes the on-disk folder for a hiring round (its stored
/// resume copies), if it exists. No-op if nothing was ever scanned for it.
pub fn remove_round_dir(app: &AppHandle, hiring_round_id: i64, title: &str) -> std::io::Result<()> {
    let dir = round_dir(app, hiring_round_id, title);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    Ok(())
}

/// Resolves (and creates) the on-disk folder for a given hiring round + status bucket.
pub fn bucket_dir(
    app: &AppHandle,
    hiring_round_id: i64,
    title: &str,
    bucket: Bucket,
) -> std::io::Result<PathBuf> {
    let dir = round_dir(app, hiring_round_id, title).join(bucket.folder_name());
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Copies `src` into `dest_dir`, appending a numeric suffix to the filename
/// if a file with the same name already exists there. The source file is
/// left untouched — the app only ever adds copies, never removes the
/// applicant's original resume from wherever they had it.
pub fn copy_with_collision_handling(src: &Path, dest_dir: &Path) -> std::io::Result<PathBuf> {
    let filename = src
        .file_name()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "src has no filename"))?;
    let stem = src.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let ext = src.extension().map(|e| e.to_string_lossy().to_string());

    let mut dest = dest_dir.join(filename);
    let mut n = 2;
    while dest.exists() {
        let candidate_name = match &ext {
            Some(ext) => format!("{stem}-{n}.{ext}"),
            None => format!("{stem}-{n}"),
        };
        dest = dest_dir.join(candidate_name);
        n += 1;
    }

    std::fs::copy(src, &dest)?;

    Ok(dest)
}
