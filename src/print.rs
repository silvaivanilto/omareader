//! Printing through the desktop's own print dialog (the xdg-desktop-portal Print
//! interface), which shows the printers CUPS knows about and sends the job.
use crate::{
    document::{Document, native_access},
    state::Library,
};
use anyhow::{Context, Result};
use std::{
    os::fd::AsFd,
    path::{Path, PathBuf},
};

/// The PDF handed to the print dialog, and the temporary directory that holds
/// it when it had to be generated.
pub struct Printable {
    pub path: PathBuf,
    _directory: Option<tempfile::TempDir>,
}

/// Prepare what gets printed. A plain PDF prints as it is. Library highlights
/// are drawn into a temporary copy, an EPUB is laid out into PDF pages as it is
/// paginated on screen, and a password-protected PDF is printed from an
/// unlocked copy, since the print system cannot open it. The original file is
/// never changed.
pub fn printable(doc: &Document, library: &Library, colors: &[u32; 26]) -> Result<Printable> {
    let highlighted = !doc.reflowable
        && library
            .documents
            .get(&doc.id)
            .is_some_and(|state| !state.highlights.is_empty());
    if !doc.reflowable && !highlighted && !doc.is_encrypted() {
        return Ok(Printable {
            path: doc.path.clone(),
            _directory: None,
        });
    }
    let directory = tempfile::Builder::new()
        .prefix("omareader-print-")
        .tempdir()?;
    let mut source = doc.path.clone();
    if highlighted {
        let annotated = directory.path().join("annotated.pdf");
        // Highlights that cannot be matched to existing PDF annotations only
        // cost their ink on paper; the document itself still prints.
        if crate::annotations::embed(doc, library, colors, &annotated).is_ok() {
            source = annotated;
        }
    }
    if doc.reflowable || doc.is_encrypted() {
        let output = directory.path().join("print.pdf");
        convert(doc, &source, &output)?;
        source = output;
    }
    Ok(Printable {
        path: source,
        _directory: Some(directory),
    })
}

/// Lay every page out into a new PDF through MuPDF's document writer, the path
/// `mutool convert` takes; it handles EPUB pages, fonts and images.
fn convert(doc: &Document, source: &Path, output: &Path) -> Result<()> {
    let access = native_access(doc.epub_options)?;
    let native = if source == doc.path {
        doc.reopen_native(&access)?
    } else {
        let mut native = mupdf::Document::open(source.to_str().context("Path must be UTF-8")?)?;
        doc.authenticate_native(&mut native)?;
        native
    };
    let mut writer = mupdf::DocumentWriter::new(
        output.to_str().context("Path must be UTF-8")?,
        "pdf",
        "compress",
    )?;
    for index in 0..native.page_count()? {
        let page = native.load_page(index)?;
        let device = writer.begin_page(page.bounds()?)?;
        // The writer owns the device: end the page even when drawing fails.
        let drawn = page.run(&device, &mupdf::Matrix::IDENTITY);
        writer.end_page(device)?;
        drawn?;
    }
    drop(writer);
    Ok(())
}

pub enum Outcome {
    Sent,
    Cancelled,
}

/// Show the print dialog and send the file. Returns `Cancelled` when the user
/// closes the dialog without printing.
pub async fn print(title: &str, path: &Path) -> Result<Outcome> {
    use ashpd::{
        Error,
        desktop::{
            ResponseError,
            print::{PageSetup, PrintProxy, Settings},
        },
    };
    let file = std::fs::File::open(path)
        .with_context(|| format!("Cannot open {} for printing", path.display()))?;
    let proxy = PrintProxy::new()
        .await
        .context("The desktop print service (xdg-desktop-portal) is not available")?;
    let prepared = match proxy
        .prepare_print(
            None,
            title,
            Settings::default(),
            PageSetup::default(),
            None,
            true,
        )
        .await?
        .response()
    {
        Ok(prepared) => prepared,
        Err(Error::Response(ResponseError::Cancelled)) => return Ok(Outcome::Cancelled),
        Err(error) => return Err(error.into()),
    };
    match proxy
        .print(None, title, &file.as_fd(), Some(prepared.token), true)
        .await?
        .response()
    {
        Ok(()) => Ok(Outcome::Sent),
        Err(Error::Response(ResponseError::Cancelled)) => Ok(Outcome::Cancelled),
        Err(error) => Err(error.into()),
    }
}
