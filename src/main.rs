mod helper;
mod reader;
mod workspace;

use clap::Parser;
use gpui::*;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "Omareader", bin_name = "omareader", version, about)]
struct Arguments {
    /// PDF or EPUB to open
    files: Vec<PathBuf>,
    /// Initial page (one based)
    #[arg(long)]
    page: Option<usize>,
    /// Inspect a PDF or EPUB without starting the GUI
    #[arg(long)]
    inspect: bool,
    /// Use a separate library file
    #[arg(long)]
    library: Option<PathBuf>,
    /// Directory containing keys_user.config and prefs_user.config
    #[arg(long)]
    config: Option<PathBuf>,
    /// Execute a command after the document loads (repeatable)
    #[arg(long = "execute-command")]
    commands: Vec<String>,
}

/// Omareader was called Omapdf. Copy the old configuration and library on first
/// launch so nothing the user had is lost; the old directories stay untouched.
fn migrate_from_omapdf() {
    type Wanted = fn(&str) -> bool;
    let pairs: [(Option<PathBuf>, Wanted); 2] = [
        (dirs::config_dir(), |name| name.ends_with(".config")),
        (dirs::data_local_dir(), |name| name == "library.json"),
    ];
    for (base, wanted) in pairs {
        let Some(base) = base else { continue };
        let (old, new) = (base.join("omapdf"), base.join("omareader"));
        if new.exists() || !old.is_dir() {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&old) else {
            continue;
        };
        if std::fs::create_dir_all(&new).is_err() {
            continue;
        }
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_text = name.to_string_lossy();
            // Leave runtime files and old installer backups behind.
            if !wanted(&name_text) || !entry.file_type().is_ok_and(|kind| kind.is_file()) {
                continue;
            }
            let _ = std::fs::copy(entry.path(), new.join(&name));
        }
    }
}

fn main() -> anyhow::Result<()> {
    let arguments = Arguments::parse();
    if arguments.library.is_none() && arguments.config.is_none() {
        migrate_from_omapdf();
    }
    if arguments.inspect {
        let epub = arguments
            .config
            .as_ref()
            .map(|directory| omareader::config::Config::load(directory).map(|config| config.epub))
            .transpose()?
            .unwrap_or_default();
        let document = omareader::document::Document::open_with_options(
            arguments
                .files
                .first()
                .map(|p| p.as_path())
                .ok_or_else(|| anyhow::anyhow!("--inspect requires a file"))?,
            epub,
        )?;
        println!(
            "{}\n{} pages\nSHA256 {}",
            document.title,
            document.pages.len(),
            document.id
        );
        return Ok(());
    }
    let library = arguments.library.unwrap_or_else(|| {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("omareader/library.json")
    });
    let request = omareader::ipc::Request {
        file: arguments
            .files
            .first()
            .map(|p| p.canonicalize())
            .transpose()?,
        page: arguments.page.map(|p| p.saturating_sub(1)),
        commands: arguments.commands.clone(),
    };
    let mut server = match omareader::ipc::Server::start(&library, &request)? {
        omareader::ipc::Instance::Forwarded => {
            for file in arguments.files.iter().skip(1) {
                omareader::ipc::Server::start(
                    &library,
                    &omareader::ipc::Request {
                        file: Some(file.canonicalize()?),
                        ..Default::default()
                    },
                )?;
            }
            return Ok(());
        }
        omareader::ipc::Instance::Primary(server) => server,
    };
    let requests = server.take_receiver();

    let config_path = arguments.config.unwrap_or_else(|| {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("omareader")
    });
    let config = omareader::config::Config::load(&config_path)?;
    std::thread::spawn(omareader::appearance::Appearance::load);
    let prepared = request
        .file
        .clone()
        .map(|path| reader::PreparedOpen::new(path, config.epub));
    Application::new()
        .with_assets(omareader::appearance::Icons)
        .run(move |cx: &mut App| {
            cx.text_system()
                .add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!(
                    "../assets/fonts/ReaderMono.ttf"
                ))])
                .expect("Cannot load bundled UI font");
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            let mut initial = vec![request];
            for path in arguments.files.into_iter().skip(1) {
                initial.push(omareader::ipc::Request {
                    file: Some(path),
                    ..Default::default()
                });
            }
            let handle =
                workspace::open_window_prepared(library, config_path, initial, prepared, cx);
            let mut requests = requests;
            cx.spawn(async move |cx| {
                use futures::StreamExt;
                // Requests from later launches; this wakes only when one arrives.
                while let Some(request) = requests.next().await {
                    let target = cx.update(|cx| {
                        cx.active_window()
                            .and_then(|w| w.downcast::<workspace::Workspace>())
                            .or_else(|| {
                                cx.windows()
                                    .into_iter()
                                    .find_map(|w| w.downcast::<workspace::Workspace>())
                            })
                            .unwrap_or(handle)
                    });
                    if let Ok(target) = target {
                        let _ = target.update(cx, |workspace, window, cx| {
                            workspace.receive(request, window, cx)
                        });
                    }
                }
            })
            .detach();
            cx.activate(true);
        });
    Ok(())
}
