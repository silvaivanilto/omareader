//! Native MuPDF page-1 thumbnail rendering and on-disk PNG cache for the Library view.
use crate::document::{EpubOptions, native_access};
use anyhow::{Context, Result};
use gpui::RenderImage;
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::UNIX_EPOCH,
};

const MAX_CACHE_BYTES: u64 = 64 * 1024 * 1024;

pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("omareader/thumbs")
}

fn cache_key(path: &Path, max_dim: u32) -> Result<String> {
    let meta = std::fs::metadata(path)?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| (d.as_secs(), d.subsec_nanos()))
        .unwrap_or((0, 0));
    let mut hash = Sha256::new();
    hash.update(path.to_string_lossy().as_bytes());
    hash.update(meta.len().to_le_bytes());
    hash.update(modified.0.to_le_bytes());
    hash.update(modified.1.to_le_bytes());
    hash.update(max_dim.to_le_bytes());
    let digest = hash.finalize();
    Ok(digest[..12].iter().map(|b| format!("{b:02x}")).collect())
}

fn bgra_image_from_rgba(mut rgba: image::RgbaImage) -> Arc<RenderImage> {
    let bytes: &mut [u8] = rgba.as_mut();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(rgba)]))
}

fn load_cached(cache_path: &Path) -> Option<Arc<RenderImage>> {
    let rgba = image::open(cache_path).ok()?.to_rgba8();
    if rgba.width() == 0 || rgba.height() == 0 {
        return None;
    }
    Some(bgra_image_from_rgba(rgba))
}

fn save_cached(cache_dir: &Path, cache_path: &Path, bgra: &image::RgbaImage) {
    if std::fs::create_dir_all(cache_dir).is_err() {
        return;
    }
    let mut rgba = bgra.clone();
    let bytes: &mut [u8] = rgba.as_mut();
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    if let Ok(temp) = tempfile::NamedTempFile::new_in(cache_dir) {
        let temp_path = temp.into_temp_path();
        if rgba
            .save_with_format(&temp_path, image::ImageFormat::Png)
            .is_ok()
        {
            let _ = temp_path.persist(cache_path);
            prune_cache(cache_dir, cache_path);
        }
    }
}

fn prune_cache(directory: &Path, keep: &Path) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };
    let mut files: Vec<_> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.extension()? != "png" {
                return None;
            }
            let meta = entry.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), path))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, len, _)| *len).sum();
    if total <= MAX_CACHE_BYTES {
        return;
    }
    files.sort_unstable();
    for (_, len, path) in files {
        if total <= MAX_CACHE_BYTES {
            break;
        }
        if path != keep && std::fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

/// Render page 1 of a PDF or EPUB off the GUI thread, reusing an on-disk PNG cache.
pub fn render(path: &Path, epub: EpubOptions, max_dim: u32) -> Result<Arc<RenderImage>> {
    render_in_cache(path, epub, max_dim, &cache_dir())
}

pub fn render_in_cache(
    path: &Path,
    epub: EpubOptions,
    max_dim: u32,
    cache_dir: &Path,
) -> Result<Arc<RenderImage>> {
    let max_dim = max_dim.clamp(64, 512);
    let key = cache_key(path, max_dim)?;
    let cache_path = cache_dir.join(format!("{key}.png"));
    if let Some(cached) = load_cached(&cache_path) {
        return Ok(cached);
    }

    let bgra = {
        let _access = native_access(epub)?;
        let mut doc = mupdf::Document::open(path)?;
        if doc.needs_password()? && !doc.authenticate("")? {
            anyhow::bail!("Encrypted document");
        }
        if doc.is_reflowable()? {
            doc.layout(epub.width, epub.height, epub.font_size)?;
        }
        anyhow::ensure!(doc.page_count()? > 0, "Empty document");
        let page = doc.load_page(0)?;
        let list = page.to_display_list(true)?;
        let bounds = list.bounds();
        let page_w = (bounds.x1 - bounds.x0).max(1.);
        let page_h = (bounds.y1 - bounds.y0).max(1.);
        let scale = max_dim as f32 / page_w.max(page_h);
        let matrix =
            mupdf::Matrix::new(scale, 0., 0., scale, -bounds.x0 * scale, -bounds.y0 * scale);
        let pixmap = list.to_pixmap(&matrix, &mupdf::Colorspace::device_bgr(), false)?;
        anyhow::ensure!(
            pixmap.n() == 3 && pixmap.width() > 0 && pixmap.height() > 0,
            "Unexpected MuPDF pixel format"
        );
        let mut bytes = Vec::with_capacity(pixmap.width() as usize * pixmap.height() as usize * 4);
        for row in pixmap
            .samples()
            .chunks(pixmap.stride() as usize)
            .take(pixmap.height() as usize)
        {
            for pixel in row[..pixmap.width() as usize * 3].as_chunks::<3>().0 {
                bytes.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
        }
        image::RgbaImage::from_raw(pixmap.width(), pixmap.height(), bytes)
            .context("Invalid thumbnail raster dimensions")?
    };

    save_cached(cache_dir, &cache_path, &bgra);
    Ok(Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_page_one_thumbnail_and_preserves_bgra_channels_across_disk_cache() {
        let dir = tempfile::tempdir().unwrap();
        let pdf = dir.path().join("blue.pdf");
        // Solid blue rectangle (R=0, G=0, B=1) on a 200x300 page.
        let stream = "0 0 1 rg 0 0 200 300 re f";
        let objects = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Contents 4 0 R >>".to_string(),
            format!(
                "<< /Length {} >>\nstream\n{stream}\nendstream",
                stream.len()
            ),
        ];
        let mut data = String::from("%PDF-1.4\n");
        let mut offsets = Vec::new();
        for (i, obj) in objects.iter().enumerate() {
            offsets.push(data.len());
            data.push_str(&format!("{} 0 obj\n{obj}\nendobj\n", i + 1));
        }
        let xref = data.len();
        data.push_str(&format!(
            "xref\n0 {}\n0000000000 65535 f \n",
            objects.len() + 1
        ));
        for offset in offsets {
            data.push_str(&format!("{offset:010} 00000 n \n"));
        }
        data.push_str(&format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        ));
        std::fs::write(&pdf, data).unwrap();

        let cache = dir.path().join("thumbs");
        let first = render_in_cache(&pdf, EpubOptions::default(), 180, &cache).unwrap();
        let size = first.size(0);
        assert_eq!(size.height.0, 180);
        assert_eq!(size.width.0, 120);
        let bytes_first = first.as_bytes(0).unwrap();
        // Center pixel in GPUI BGRA format: B=255, G=0, R=0, A=255.
        let center = ((size.height.0 / 2) * size.width.0 + size.width.0 / 2) as usize * 4;
        assert_eq!(&bytes_first[center..center + 4], &[255, 0, 0, 255]);

        // Reloading from disk cache must produce identical BGRA pixels (no R/B swap).
        let second = render_in_cache(&pdf, EpubOptions::default(), 180, &cache).unwrap();
        assert_eq!(second.size(0), size);
        assert_eq!(second.as_bytes(0).unwrap(), bytes_first);
    }
}
