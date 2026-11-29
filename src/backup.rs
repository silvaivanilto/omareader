//! Library backups: a plain JSON copy of the reader library that can be merged
//! back into another library without losing annotations on either side.
use crate::state::{AnnotationMeta, Library, Location};
use anyhow::{Context, Result, ensure};
use std::path::Path;

#[derive(Default, Debug, PartialEq)]
pub struct Counts {
    pub documents: usize,
    pub bookmarks: usize,
    pub highlights: usize,
    pub portals: usize,
    pub marks: usize,
    pub updated: usize,
}

fn validate_location(location: &Location) -> Result<()> {
    ensure!(
        location.page < 100_000
            && location.zoom.is_finite()
            && (0.0..=100.).contains(&location.zoom)
            && location
                .offset
                .iter()
                .all(|value| value.is_finite() && value.abs() <= 1_000_000.),
        "Invalid saved location"
    );
    Ok(())
}
pub fn validate(library: &Library) -> Result<()> {
    for state in library.documents.values() {
        validate_location(&Location {
            page: state.page,
            zoom: state.zoom,
            offset: state.offset,
            ..Default::default()
        })?;
        for at in state.marks.values() {
            validate_location(at)?;
        }
        for highlight in &state.highlights {
            ensure!(
                highlight.page < 100_000
                    && (highlight.kind.is_ascii_alphabetic() || highlight.kind == '_'),
                "Invalid highlight page/type"
            );
            ensure!(
                !highlight.rects.is_empty()
                    && highlight
                        .rects
                        .iter()
                        .all(|rect| [rect.x, rect.y, rect.width, rect.height]
                            .iter()
                            .all(|value| value.is_finite() && value.abs() <= 1e9)
                            && rect.width > 0.
                            && rect.height > 0.),
                "Invalid highlight geometry"
            );
        }
        for portal in &state.portals {
            ensure!(portal.source_page < 100_000, "Invalid portal source page");
            if let Some(offset) = portal.source_offset {
                ensure!(
                    offset
                        .iter()
                        .all(|value| value.is_finite() && value.abs() <= 1_000_000.),
                    "Invalid portal source offset"
                );
            }
            validate_location(&portal.destination)?;
        }
    }
    for (id, meta) in &library.deleted_annotations {
        ensure!(
            !id.is_empty() && meta.uuid == *id,
            "Invalid annotation deletion identity"
        );
    }
    for bookmark in &library.bookmarks {
        validate_location(&bookmark.location)?;
    }
    for at in library.global_marks.values() {
        validate_location(at)?;
    }
    Ok(())
}

/// Add annotations by stable identity, updating newer imported revisions without
/// deleting local entries absent from a snapshot. Importing positions is explicit.
pub fn merge(library: &mut Library, mut incoming: Library) -> Result<Counts> {
    incoming.normalize_ids();
    library.normalize_ids();
    validate(&incoming)?;
    for (id, meta) in &incoming.deleted_annotations {
        if library
            .deleted_annotations
            .get(id)
            .is_none_or(|old| meta.newer_than(old))
        {
            library.deleted_annotations.insert(id.clone(), meta.clone());
        }
    }
    incoming.deleted_annotations = library.deleted_annotations.clone();
    incoming.prune_deleted();
    library.prune_deleted();
    let mut counts = Counts::default();
    fn merge_items<T: Clone + serde::Serialize + PartialEq>(
        target: &mut Vec<T>,
        incoming: Vec<T>,
        identity: impl Fn(&T) -> &AnnotationMeta,
        identity_mut: impl Fn(&mut T) -> &mut AnnotationMeta,
    ) -> (usize, usize) {
        let mut added = 0;
        let mut updated = 0;
        for mut item in incoming {
            let meta = identity(&item).clone();
            if let Some(existing) = target
                .iter_mut()
                .find(|existing| identity(existing).same_identity(&meta))
            {
                let old = identity(existing).clone();
                if item != *existing
                    && (meta.newer_than(&old)
                        || (meta.revision == 0
                            && old.revision == 0
                            && meta.modification_time == old.modification_time))
                {
                    let incoming_meta = identity(&item).clone();
                    let combined = identity_mut(&mut item);
                    let pdf_name = combined.pdf_name.clone();
                    combined.uuid = old.uuid.clone();
                    combined.absorb_identity(&incoming_meta);
                    combined.absorb_identity(&old);
                    if pdf_name.is_some() {
                        combined.pdf_name = pdf_name;
                    }
                    if !old.creation_time.is_empty()
                        && (combined.creation_time.is_empty()
                            || old.creation_time < combined.creation_time)
                    {
                        combined.creation_time = old.creation_time.clone();
                    }
                    *existing = item;
                    updated += 1;
                } else {
                    identity_mut(existing).absorb_identity(&meta);
                    if identity(existing) != &old {
                        updated += 1;
                    }
                }
            } else if !target.contains(&item) {
                target.push(item);
                added += 1;
            }
        }
        (added, updated)
    }
    for (id, state) in incoming.documents {
        if let Some(existing) = library.documents.get_mut(&id) {
            existing.page = state.page;
            existing.offset = state.offset;
            existing.zoom = state.zoom;
            existing.fit = state.fit;
            if state.path.is_file() || !existing.path.is_file() {
                existing.path = state.path;
            }
            let (added, updated) = merge_items(
                &mut existing.highlights,
                state.highlights,
                |highlight| &highlight.meta,
                |highlight| &mut highlight.meta,
            );
            counts.highlights += added;
            counts.updated += updated;
            let (added, updated) = merge_items(
                &mut existing.portals,
                state.portals,
                |portal| &portal.meta,
                |portal| &mut portal.meta,
            );
            counts.portals += added;
            counts.updated += updated;
            for (symbol, at) in state.marks {
                if !existing.marks.contains_key(&symbol) {
                    counts.marks += 1;
                }
                let incoming_meta = state.mark_metadata.get(&symbol);
                let current_meta = existing.mark_metadata.get(&symbol);
                let newer = match (incoming_meta, current_meta) {
                    (Some(a), Some(b)) => {
                        a.newer_than(b)
                            || (a.revision == 0
                                && b.revision == 0
                                && a.modification_time == b.modification_time)
                    }
                    (Some(_), None) => true,
                    _ => false,
                };
                if !existing.marks.contains_key(&symbol) || newer {
                    if existing.marks.get(&symbol).is_some_and(|old| old != &at) {
                        counts.updated += 1;
                    }
                    existing.marks.insert(symbol, at);
                    if let Some(meta) = incoming_meta {
                        existing.mark_metadata.insert(symbol, meta.clone());
                    }
                }
            }
        } else {
            counts.documents += 1;
            counts.highlights += state.highlights.len();
            counts.portals += state.portals.len();
            counts.marks += state.marks.len();
            library.documents.insert(id, state);
        }
    }
    let (added, updated) = merge_items(
        &mut library.bookmarks,
        incoming.bookmarks,
        |bookmark| &bookmark.meta,
        |bookmark| &mut bookmark.meta,
    );
    counts.bookmarks = added;
    counts.updated += updated;
    for (symbol, at) in incoming.global_marks {
        if !library.global_marks.contains_key(&symbol) {
            counts.marks += 1;
        }
        let incoming_meta = incoming.global_mark_metadata.get(&symbol);
        let current_meta = library.global_mark_metadata.get(&symbol);
        let newer = match (incoming_meta, current_meta) {
            (Some(a), Some(b)) => {
                a.newer_than(b)
                    || (a.revision == 0
                        && b.revision == 0
                        && a.modification_time == b.modification_time)
            }
            (Some(_), None) => true,
            _ => false,
        };
        if !library.global_marks.contains_key(&symbol) || newer {
            if library
                .global_marks
                .get(&symbol)
                .is_some_and(|old| old != &at)
            {
                counts.updated += 1;
            }
            library.global_marks.insert(symbol, at);
            if let Some(meta) = incoming_meta {
                library.global_mark_metadata.insert(symbol, meta.clone());
            }
        }
    }
    for id in incoming.recent.into_iter().rev() {
        library.recent.retain(|existing| *existing != id);
        library.recent.insert(0, id);
    }
    Ok(counts)
}

fn same_file(a: &Path, b: &Path) -> bool {
    let resolved = |path: &Path| {
        path.parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .canonicalize()
            .ok()
            .and_then(|parent| path.file_name().map(|name| parent.join(name)))
    };
    if let (Some(a), Some(b)) = (resolved(a), resolved(b))
        && a == b
    {
        return true;
    }
    #[cfg(unix)]
    if let (Ok(a), Ok(b)) = (std::fs::metadata(a), std::fs::metadata(b)) {
        use std::os::unix::fs::MetadataExt;
        return a.dev() == b.dev() && a.ino() == b.ino();
    }
    false
}

/// Read and validate a library backup.
pub fn read(path: &Path) -> Result<Library> {
    let bytes = std::fs::read(path).with_context(|| format!("Cannot read {}", path.display()))?;
    let not_a_backup = || format!("Not an Omareader library backup: {}", path.display());
    let value: serde_json::Value = serde_json::from_slice(&bytes).with_context(not_a_backup)?;
    ensure!(
        value
            .get("documents")
            .is_some_and(serde_json::Value::is_object),
        not_a_backup()
    );
    let mut library: Library = serde_json::from_value(value).with_context(not_a_backup)?;
    library.normalize_ids();
    library.prune_deleted();
    validate(&library)?;
    Ok(library)
}

/// Atomically write a backup. The active library and files that are not
/// library backups (a PDF, an unrelated JSON file) are never overwritten.
pub fn write(path: &Path, library: &Library, active_library: &Path) -> Result<()> {
    ensure!(
        !same_file(path, active_library),
        "A backup cannot replace the active reader library"
    );
    if path.try_exists()? {
        let previous = std::fs::read(path)?;
        let old: serde_json::Value =
            serde_json::from_slice(&previous).context("Refusing to overwrite a non-JSON file")?;
        ensure!(
            old.get("documents").is_some(),
            "Refusing to overwrite an unrelated JSON file"
        );
    }
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer_pretty(&mut temporary, library)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    Ok(())
}
