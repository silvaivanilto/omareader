//! Persistent index of the host font database.
//!
//! `fontdb::Database::load_system_fonts` opens and parses the header of every
//! font file fontconfig knows about. With a few thousand fonts that is fast
//! when the files are in the page cache, but takes seconds on a cold start.
//!
//! The parsed face list is saved next to the application's cache together with
//! the modification times of every font directory and fontconfig file. When
//! none of those changed, the database is rebuilt from the index without
//! touching a single font file; faces load lazily when text first uses them.
//! Installing, removing or replacing a font (which changes its directory) or
//! editing the fontconfig setup triggers one full rescan.
use cosmic_text::{FontSystem, fontdb};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Index {
    version: u32,
    stamps: Vec<(PathBuf, Option<(u64, u32)>)>,
    faces: Vec<Face>,
}

#[derive(Serialize, Deserialize)]
struct Face {
    path: PathBuf,
    index: u32,
    families: Vec<String>,
    post_script_name: String,
    style: u8,
    weight: u16,
    stretch: u16,
    monospaced: bool,
}

pub(crate) fn load_font_system() -> FontSystem {
    let mut db = fontdb::Database::new();
    let index_path = index_path();
    let cached = index_path.as_deref().and_then(read_valid_index);
    match cached {
        Some(index) => {
            for face in index.faces {
                db.push_face_info(face.into_info());
            }
        }
        None => {
            let watched = watched_paths(&BTreeSet::new());
            let before = stamp(&watched);
            db.load_system_fonts();
            if let Some(path) = index_path {
                let face_dirs = db
                    .faces()
                    .filter_map(|face| match &face.source {
                        fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => {
                            path.parent().map(Path::to_path_buf)
                        }
                        fontdb::Source::Binary(_) => None,
                    })
                    .collect::<BTreeSet<_>>();
                let mut stamps = before;
                // Directories outside the standard roots (custom fontconfig <dir>s)
                // are watched too, stamped after the scan.
                let known = stamps.iter().map(|(p, _)| p.clone()).collect::<BTreeSet<_>>();
                let extra = face_dirs
                    .into_iter()
                    .filter(|dir| !known.contains(dir))
                    .collect::<Vec<_>>();
                stamps.extend(stamp(&extra));
                write_index(&path, &db, stamps);
            }
        }
    }
    // Same defaults as `FontSystem::new`.
    db.set_monospace_family("Noto Sans Mono");
    db.set_sans_serif_family("Open Sans");
    db.set_serif_family("DejaVu Serif");
    let locale = sys_locale::get_locale().unwrap_or_else(|| "en-US".into());
    FontSystem::new_with_locale_and_db(locale, db)
}

fn index_path() -> Option<PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| Path::new(&home).join(".cache")))?;
    let app = std::env::current_exe()
        .ok()?
        .file_stem()?
        .to_string_lossy()
        .into_owned();
    Some(cache.join(app).join(format!("font-index-v{VERSION}.json")))
}

fn read_valid_index(path: &Path) -> Option<Index> {
    let index: Index = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    if index.version != VERSION || index.faces.is_empty() {
        return None;
    }
    let paths = index.stamps.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
    (stamp(&paths) == index.stamps).then_some(index)
}

/// Font roots and fontconfig files whose changes invalidate the index, plus every
/// subdirectory of the roots (adding a font to one changes only that directory).
fn watched_paths(extra: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|home| home.join(".config")));
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
    let mut files = vec![
        PathBuf::from("/etc/fonts/fonts.conf"),
        PathBuf::from("/etc/fonts/local.conf"),
        PathBuf::from("/etc/fonts/conf.d"),
    ];
    if let Some(file) = std::env::var_os("FONTCONFIG_FILE") {
        files.push(PathBuf::from(file));
    }
    if let Some(config) = &config {
        files.push(config.join("fontconfig/fonts.conf"));
        files.push(config.join("fontconfig/conf.d"));
    }
    let mut roots = vec![
        PathBuf::from("/usr/share/fonts"),
        PathBuf::from("/usr/local/share/fonts"),
    ];
    if let Some(data) = &data {
        roots.push(data.join("fonts"));
    }
    if let Some(home) = &home {
        roots.push(home.join(".fonts"));
    }
    let mut dirs = BTreeSet::new();
    for root in roots {
        collect_dirs(&root, &mut dirs, 0);
    }
    dirs.extend(extra.iter().cloned());
    files.extend(dirs);
    files
}

fn collect_dirs(dir: &Path, out: &mut BTreeSet<PathBuf>, depth: usize) {
    // A missing root is still watched, so creating it triggers a rescan.
    out.insert(dir.to_path_buf());
    if depth > 16 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            collect_dirs(&entry.path(), out, depth + 1);
        }
    }
}

fn stamp(paths: &[PathBuf]) -> Vec<(PathBuf, Option<(u64, u32)>)> {
    paths
        .iter()
        .map(|path| {
            let modified = fs::metadata(path)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|time| (time.as_secs(), time.subsec_nanos()));
            (path.clone(), modified)
        })
        .collect()
}

fn write_index(path: &Path, db: &fontdb::Database, stamps: Vec<(PathBuf, Option<(u64, u32)>)>) {
    let faces = db
        .faces()
        .filter_map(|info| {
            let path = match &info.source {
                fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => path.clone(),
                fontdb::Source::Binary(_) => return None,
            };
            Some(Face {
                path,
                index: info.index,
                families: info.families.iter().map(|(name, _)| name.clone()).collect(),
                post_script_name: info.post_script_name.clone(),
                style: match info.style {
                    fontdb::Style::Normal => 0,
                    fontdb::Style::Italic => 1,
                    fontdb::Style::Oblique => 2,
                },
                weight: info.weight.0,
                stretch: info.stretch.to_number(),
                monospaced: info.monospaced,
            })
        })
        .collect::<Vec<_>>();
    if faces.is_empty() {
        return;
    }
    let index = Index {
        version: VERSION,
        stamps,
        faces,
    };
    // The index is an optimization; failing to write it must never matter.
    let _ = (|| -> std::io::Result<()> {
        let parent = path.parent().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(parent)?;
        let staging = parent.join(format!(".font-index-{}.tmp", std::process::id()));
        let mut file = fs::File::create(&staging)?;
        file.write_all(&serde_json::to_vec(&index).map_err(std::io::Error::other)?)?;
        file.sync_all()?;
        fs::rename(&staging, path)
    })();
}

impl Face {
    fn into_info(self) -> fontdb::FaceInfo {
        fontdb::FaceInfo {
            id: fontdb::ID::dummy(),
            source: fontdb::Source::File(self.path),
            index: self.index,
            // Only the names are consumed (GPUI and Cosmic Text match on them).
            families: self
                .families
                .into_iter()
                .map(|name| (name, fontdb::Language::English_UnitedStates))
                .collect(),
            post_script_name: self.post_script_name,
            style: match self.style {
                1 => fontdb::Style::Italic,
                2 => fontdb::Style::Oblique,
                _ => fontdb::Style::Normal,
            },
            weight: fontdb::Weight(self.weight),
            stretch: match self.stretch {
                1 => fontdb::Stretch::UltraCondensed,
                2 => fontdb::Stretch::ExtraCondensed,
                3 => fontdb::Stretch::Condensed,
                4 => fontdb::Stretch::SemiCondensed,
                6 => fontdb::Stretch::SemiExpanded,
                7 => fontdb::Stretch::Expanded,
                8 => fontdb::Stretch::ExtraExpanded,
                9 => fontdb::Stretch::UltraExpanded,
                _ => fontdb::Stretch::Normal,
            },
            monospaced: self.monospaced,
        }
    }
}
