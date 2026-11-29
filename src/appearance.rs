//! Read Omarchy's active palette, shell tokens, Hyprland decorations and font
//! without changing desktop configuration.
use gpui::{AssetSource, SharedString};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::SystemTime,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Appearance {
    pub darker_background: u32,
    pub background: u32,
    pub panel: u32,
    pub foreground: u32,
    pub bright_foreground: u32,
    pub muted: u32,
    pub accent: u32,
    pub urgent: u32,
    pub success: u32,
    pub warning: u32,
    pub selection: u32,
    pub border: u32,
    pub light: bool,
    pub rounding: f32,
    pub blur: bool,
    pub window_glassy: bool,
    pub reduce_motion: bool,
    pub translucency: u8,
    pub base_font_size: f32,
    pub font: String,
    font_stamp: Option<FileStamp>,
    refresh_stamp: Option<RefreshStamp>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FileStamp {
    modified: Option<SystemTime>,
    length: u64,
    #[cfg(unix)]
    inode: (u64, u64, i64, i64),
}

impl FileStamp {
    fn read(path: &Path) -> Option<Self> {
        let meta = std::fs::metadata(path).ok()?;
        Some(Self {
            modified: meta.modified().ok(),
            length: meta.len(),
            #[cfg(unix)]
            inode: {
                use std::os::unix::fs::MetadataExt;
                (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec())
            },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RefreshStamp {
    theme_dir: Option<PathBuf>,
    colors: Option<FileStamp>,
    theme_name: Option<FileStamp>,
    user_shell: Option<FileStamp>,
    theme_shell: Option<FileStamp>,
    language: Option<FileStamp>,
    fonts: Option<FileStamp>,
    rounded_toggle: Option<FileStamp>,
    sharp_toggle: Option<FileStamp>,
    glassy_toggle: Option<FileStamp>,
    env_rounding: Option<String>,
    env_reduce_motion: Option<String>,
    env_font: Option<String>,
    hypr_generation: u64,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            darker_background: 0x16161e,
            background: 0x1a1b26,
            panel: 0x1a1b26,
            foreground: 0xa9b1d6,
            bright_foreground: 0xc0caf5,
            muted: 0x737aa2,
            accent: 0x7aa2f7,
            urgent: 0xf7768e,
            success: 0x9ece6a,
            warning: 0xe0af68,
            selection: 0x292e42,
            border: 0x292e42,
            light: false,
            rounding: 0.,
            blur: false,
            window_glassy: false,
            reduce_motion: false,
            translucency: 0xff,
            base_font_size: 12.,
            font: "JetBrainsMono NF".into(),
            font_stamp: None,
            refresh_stamp: None,
        }
    }
}

impl Appearance {
    pub fn load() -> Self {
        // Resolve the host font and start the shared Hyprland event listener once per process.
        ensure_hyprland_event_watcher();
        static INITIAL: OnceLock<Appearance> = OnceLock::new();
        INITIAL
            .get_or_init(|| Self::default().refresh(true))
            .refresh(false)
    }

    pub fn refresh(&self, force_font: bool) -> Self {
        ensure_hyprland_event_watcher();
        let home = dirs::home_dir().unwrap_or_default();
        let state_dir = dirs::state_dir().unwrap_or_else(|| home.join(".local/state"));
        let config_dir = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
        let pinned_dir = std::env::var_os("OMARCHY_UI_THEME_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);
        let colors_path = if let Some(pinned) = &pinned_dir {
            pinned.join("colors.toml")
        } else {
            let state_colors = state_dir.join("omarchy/current/theme/colors.toml");
            if state_colors.exists() {
                state_colors
            } else {
                config_dir.join("omarchy/current/theme/colors.toml")
            }
        };
        let theme_shell_path = if let Some(pinned) = &pinned_dir {
            pinned.join("shell.toml")
        } else {
            state_dir.join("omarchy/current/theme/shell.toml")
        };
        let user_shell_path = config_dir.join("omarchy/shell.toml");
        let language_path = config_dir.join("omarchy/language");
        let fonts_path = config_dir.join("fontconfig/fonts.conf");
        let toggles_dir = state_dir.join("omarchy/toggles/hypr");
        let rounded_toggle = toggles_dir.join("corners-rounded.lua");
        let sharp_toggle = toggles_dir.join("corners-sharp.lua");
        let glassy_toggle = toggles_dir.join("window-glassy.lua");

        let stamp = RefreshStamp {
            theme_dir: pinned_dir.clone(),
            colors: FileStamp::read(&colors_path),
            theme_name: FileStamp::read(&state_dir.join("omarchy/current/theme.name")),
            user_shell: if pinned_dir.is_some() {
                None
            } else {
                FileStamp::read(&user_shell_path)
            },
            theme_shell: FileStamp::read(&theme_shell_path),
            language: FileStamp::read(&language_path),
            fonts: FileStamp::read(&fonts_path),
            rounded_toggle: FileStamp::read(&rounded_toggle),
            sharp_toggle: FileStamp::read(&sharp_toggle),
            glassy_toggle: FileStamp::read(&glassy_toggle),
            env_rounding: std::env::var("OMARCHY_UI_ROUNDING").ok(),
            env_reduce_motion: std::env::var("OMARCHY_UI_REDUCE_MOTION").ok(),
            env_font: std::env::var("OMARCHY_UI_FONT_FAMILY").ok(),
            hypr_generation: HYPR_CONFIG_GEN.load(Ordering::Relaxed),
        };

        if !force_font && self.refresh_stamp.as_ref() == Some(&stamp) {
            return self.clone();
        }

        crate::i18n::refresh_system_locale();
        let mut next = self.clone();
        next.refresh_stamp = Some(stamp.clone());

        if let Ok(text) = std::fs::read_to_string(&colors_path) {
            next.apply_colors(&text);
        }

        let (rounding, blur, reduce_motion) = read_omarchy_decorations(&home, force_font);
        next.rounding = rounding.unwrap_or(next.rounding);
        next.blur = blur.unwrap_or(next.blur);
        next.reduce_motion = reduce_motion.unwrap_or(next.reduce_motion);
        next.window_glassy = glassy_toggle.exists();

        let (translucency, base_font_size) =
            read_omarchy_shell_tokens(&user_shell_path, &theme_shell_path, pinned_dir.is_some());
        next.translucency = translucency;
        next.base_font_size = base_font_size;

        if let Some(font) = &stamp.env_font
            && !font.trim().is_empty()
        {
            next.font = font.trim().to_string();
            return next;
        }
        if force_font || stamp.fonts != self.font_stamp {
            // Omarchy sets the desktop font as fontconfig's monospace family.
            if let Ok(output) = std::process::Command::new("fc-match")
                .args(["monospace", "-f", "%{family[0]}"])
                .output()
                && output.status.success()
            {
                let font = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !font.is_empty() {
                    next.font = font;
                }
            }
            next.font_stamp = stamp.fonts;
        }
        next
    }

    pub fn apply_colors(&mut self, text: &str) {
        let mut colors = BTreeMap::new();
        let mut mode: Option<&str> = None;
        for line in text.lines() {
            let Some((raw_key, raw_value)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim();
            let trimmed = raw_value.trim();
            if key == "mode" {
                let value = trimmed
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches(['"', '\'']);
                if matches!(value, "light" | "dark") {
                    mode = Some(value);
                }
                continue;
            }
            let value = trimmed.trim_start_matches(['"', '\'']);
            let Some(hex) = value
                .strip_prefix('#')
                .and_then(|s| s.split(['"', '\'', '#', ' ', '\t']).next())
            else {
                continue;
            };
            if hex.len() != 6 {
                continue;
            }
            if let Ok(parsed) = u32::from_str_radix(hex, 16) {
                colors.insert(key, parsed);
            }
        }
        let defaults = Self::default();
        let color = |key, fallback| colors.get(key).copied().unwrap_or(fallback);
        let fallback_bg = color("background", color("color0", defaults.background));
        let fallback_fg = color("foreground", color("color7", defaults.foreground));
        self.panel = fallback_bg;
        self.background = color("dark_background", fallback_bg);
        self.darker_background = color("darker_background", color("dark_background", self.panel));
        self.foreground = fallback_fg;
        self.bright_foreground = color("bright_foreground", fallback_fg);
        self.muted = color(
            "dark_foreground",
            color("muted", color("color8", defaults.muted)),
        );
        self.accent = color("accent", color("color4", defaults.accent));
        self.urgent = color("red", color("color1", defaults.urgent));
        self.success = color("green", color("color2", defaults.success));
        self.warning = color("yellow", color("color3", defaults.warning));
        self.selection = color(
            "selection",
            color("lighter_background", color("color8", defaults.selection)),
        );
        self.border = color("lighter_background", defaults.border);
        self.light = match mode {
            Some("light") => true,
            Some("dark") => false,
            _ => relative_luminance(self.panel) > 0.5,
        };
    }

    pub fn tint(hex: u32, alpha: u8) -> u32 {
        (hex << 8) | alpha as u32
    }

    /// True only when client-side translucency is explicitly requested by shell.toml
    /// and Hyprland is not already applying whole-window glassiness (`window-glassy.lua`).
    pub fn uses_client_blur(&self) -> bool {
        self.blur && !self.window_glassy && self.translucency < 0xff
    }

    pub fn chrome_rgba(&self, hex: u32) -> u32 {
        let alpha = if self.uses_client_blur() {
            self.translucency
        } else {
            0xff
        };
        Self::tint(hex, alpha)
    }

    pub fn track_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x1f)
    }

    pub fn divider_rgba(&self) -> u32 {
        Self::tint(self.foreground, if self.light { 0x24 } else { 0x30 })
    }

    pub fn scrim_rgba(&self) -> u32 {
        Self::tint(self.darker_background, if self.light { 0x55 } else { 0x80 })
    }

    pub fn popup_border_rgba(&self) -> u32 {
        Self::tint(self.accent, 0xb3)
    }

    pub fn menu_border_rgba(&self) -> u32 {
        Self::tint(self.foreground, if self.light { 0x33 } else { 0x38 })
    }

    pub fn accent_fill_rgba(&self) -> u32 {
        Self::tint(self.accent, if self.light { 0x20 } else { 0x29 })
    }

    pub fn accent_border_rgba(&self) -> u32 {
        Self::tint(self.accent, 0xd8)
    }

    pub fn tile_fill_rgba(&self) -> u32 {
        Self::tint(self.foreground, if self.light { 0x0b } else { 0x0e })
    }

    pub fn link_hover_rgba(&self) -> u32 {
        Self::tint(self.accent, 0x40)
    }

    pub fn control_fill_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x0a)
    }

    pub fn control_hover_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x14)
    }

    pub fn control_active_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x24)
    }

    pub fn control_border_rgba(&self) -> u32 {
        Self::tint(self.foreground, if self.light { 0x38 } else { 0x44 })
    }

    pub fn control_focus_border_rgba(&self) -> u32 {
        Self::tint(self.accent, 0xcc)
    }

    pub fn menu_hover_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x12)
    }

    pub fn menu_selected_rgba(&self) -> u32 {
        Self::tint(self.foreground, 0x18)
    }

    pub fn corner_radius(&self, pixels: f32) -> f32 {
        let rounding = self.rounding.max(0.);
        if rounding <= 0. {
            0.
        } else {
            rounding.min(pixels)
        }
    }

    pub fn surface_radius(&self) -> f32 {
        self.rounding.max(0.)
    }

    pub fn switch_radius(&self, height: f32) -> f32 {
        if self.rounding > 0. { height / 2. } else { 0. }
    }

    /// Pick readable dark or light ink on an arbitrary swatch color (`0xRRGGBB`).
    pub fn contrast_ink(rgb_hex: u32) -> u32 {
        if relative_luminance(rgb_hex) > 0.45 {
            0x101018
        } else {
            0xf5f5f7
        }
    }
}

fn relative_luminance(rgb: u32) -> f32 {
    let r = ((rgb >> 16) & 0xff) as f32 / 255.;
    let g = ((rgb >> 8) & 0xff) as f32 / 255.;
    let b = (rgb & 0xff) as f32 / 255.;
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

static HYPR_CONFIG_GEN: AtomicU64 = AtomicU64::new(0);

fn ensure_hyprland_event_watcher() {
    #[cfg(unix)]
    {
        static STARTED: OnceLock<()> = OnceLock::new();
        STARTED.get_or_init(|| {
            let _ = std::thread::Builder::new()
                .name("hypr-events".into())
                .spawn(hyprland_event_loop);
        });
    }
}

#[cfg(unix)]
fn hyprland_event_loop() {
    use std::{
        io::{BufRead, BufReader},
        os::unix::net::UnixStream,
        time::Duration,
    };
    let mut failures = 0u32;
    loop {
        let Some(dir) = hyprland_instance_dir() else {
            // No Hyprland session (e.g. headless CI or another compositor); stop quietly.
            return;
        };
        let socket_path = dir.join(".socket2.sock");
        match UnixStream::connect(&socket_path) {
            Ok(stream) => {
                failures = 0;
                let mut reader = BufReader::new(stream);
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            if line.starts_with("configreloaded>>") {
                                HYPR_CONFIG_GEN.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                    }
                }
                // Reconnect after a brief pause in case Hyprland restarted its socket.
                std::thread::sleep(Duration::from_secs(1));
                HYPR_CONFIG_GEN.fetch_add(1, Ordering::Relaxed);
            }
            // Hyprland may still be recreating its socket after a restart: back
            // off and try again rather than stop following its configuration.
            Err(_) => {
                failures = failures.saturating_add(1);
                std::thread::sleep(Duration::from_secs(u64::from(failures.min(30))));
            }
        }
    }
}

fn read_omarchy_decorations(home: &Path, force: bool) -> (Option<f32>, Option<bool>, Option<bool>) {
    use std::{
        sync::Mutex,
        time::{Duration, Instant},
    };
    type CachedDecorations = Option<(Instant, u64, Option<f32>, Option<bool>, Option<bool>)>;
    static CACHE: Mutex<CachedDecorations> = Mutex::new(None);
    let hypr_gen = HYPR_CONFIG_GEN.load(Ordering::Relaxed);
    if !force
        && let Ok(guard) = CACHE.lock()
        && let Some((at, cached_gen, rounding, blur, reduce_motion)) = *guard
        && cached_gen == hypr_gen
        && at.elapsed() < Duration::from_millis(300)
    {
        return (rounding, blur, reduce_motion);
    }
    let rounding = std::env::var("OMARCHY_UI_ROUNDING")
        .ok()
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .map(|v| v.max(0.))
        .or_else(|| read_omarchy_rounding(home));
    let blur = read_omarchy_blur();
    let reduce_motion = match std::env::var("OMARCHY_UI_REDUCE_MOTION") {
        Ok(v) if !v.trim().is_empty() => Some(v.trim() == "1"),
        _ => read_omarchy_reduce_motion(),
    };
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((Instant::now(), hypr_gen, rounding, blur, reduce_motion));
    }
    (rounding, blur, reduce_motion)
}

fn read_omarchy_shell_tokens(
    user_shell: &Path,
    theme_shell: &Path,
    pinned_theme: bool,
) -> (u8, f32) {
    let mut alpha: Option<f32> = None;
    let mut base_size: Option<f32> = None;
    let paths: &[&Path] = if pinned_theme {
        &[theme_shell]
    } else {
        &[user_shell, theme_shell]
    };
    for path in paths {
        if let Ok(text) = std::fs::read_to_string(path) {
            if alpha.is_none() {
                alpha = parse_shell_background_alpha(&text);
            }
            if base_size.is_none() {
                base_size = parse_shell_font_base_size(&text);
            }
        }
    }
    let translucency = match alpha {
        Some(a) if a < 0.99 => (a.clamp(0.45, 0.98) * 255.).round() as u8,
        _ => 0xff,
    };
    (translucency, base_size.unwrap_or(12.).clamp(8., 28.))
}

pub fn parse_shell_background_alpha(text: &str) -> Option<f32> {
    parse_shell_section_float(text, "[bar]", "background-alpha")
}

pub fn parse_shell_font_base_size(text: &str) -> Option<f32> {
    parse_shell_section_float(text, "[font]", "base-size")
}

fn parse_shell_section_float(text: &str, section: &str, wanted_key: &str) -> Option<f32> {
    let mut in_section = false;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_section = line == section;
            continue;
        }
        if in_section
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == wanted_key
            && let Ok(parsed) = value.trim().parse::<f32>()
            && parsed.is_finite()
        {
            return Some(parsed);
        }
    }
    None
}

#[cfg(unix)]
fn hyprland_instance_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)?
        .join("hypr");
    if let Some(sig) = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").filter(|s| !s.is_empty()) {
        let dir = base.join(sig);
        if dir.join(".socket.sock").exists() {
            return Some(dir);
        }
    }
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for entry in std::fs::read_dir(&base).ok()?.flatten() {
        let dir = entry.path();
        if !dir.join(".socket.sock").exists() {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if best
            .as_ref()
            .is_none_or(|(best_time, _)| modified > *best_time)
        {
            best = Some((modified, dir));
        }
    }
    best.map(|(_, dir)| dir)
}

fn query_hyprland_option(option: &str) -> Option<String> {
    #[cfg(unix)]
    {
        use std::{
            io::{Read, Write},
            os::unix::net::UnixStream,
            time::Duration,
        };
        if let Some(dir) = hyprland_instance_dir()
            && let Ok(mut stream) = UnixStream::connect(dir.join(".socket.sock"))
        {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(50)));
            let command = format!("j/getoption {option}");
            if stream.write_all(command.as_bytes()).is_ok() {
                let _ = stream.shutdown(std::net::Shutdown::Write);
                let mut reply = String::new();
                if stream.read_to_string(&mut reply).is_ok() && !reply.is_empty() {
                    return Some(reply);
                }
            }
        }
    }
    None
}

fn read_omarchy_rounding(home: &Path) -> Option<f32> {
    let state_dir = dirs::state_dir().unwrap_or_else(|| home.join(".local/state"));
    let rounded_toggle = state_dir.join("omarchy/toggles/hypr/corners-rounded.lua");
    let sharp_toggle = state_dir.join("omarchy/toggles/hypr/corners-sharp.lua");
    if std::env::var_os("XDG_STATE_HOME").is_some() {
        if let Ok(text) = std::fs::read_to_string(&rounded_toggle) {
            return parse_rounding_from_lua(&text).or(Some(6.));
        }
        if sharp_toggle.exists() {
            return Some(0.);
        }
    }
    if let Some(json) = query_hyprland_option("decoration:rounding")
        && let Some(rounding) = parse_rounding_from_hyprctl(&json)
    {
        return Some(rounding);
    }
    if let Ok(text) = std::fs::read_to_string(&rounded_toggle) {
        return parse_rounding_from_lua(&text).or(Some(6.));
    }
    if sharp_toggle.exists() {
        return Some(0.);
    }
    Some(0.)
}

fn read_omarchy_blur() -> Option<bool> {
    let json = query_hyprland_option("decoration:blur:enabled")?;
    parse_blur_from_hyprctl(&json)
}

fn read_omarchy_reduce_motion() -> Option<bool> {
    let json = query_hyprland_option("animations:enabled")?;
    parse_blur_from_hyprctl(&json).map(|enabled| !enabled)
}

pub fn parse_blur_from_hyprctl(json: &str) -> Option<bool> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    value.get("bool").and_then(|v| v.as_bool())
}

pub fn parse_rounding_from_hyprctl(json: &str) -> Option<f32> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    value
        .get("int")
        .and_then(|v| v.as_f64())
        .or_else(|| value.get("float").and_then(|v| v.as_f64()))
        .map(|v| (v as f32).max(0.))
}

pub fn parse_rounding_from_lua(text: &str) -> Option<f32> {
    for line in text.lines() {
        let line = line.split("--").next().unwrap_or("").trim();
        if let Some((key, value)) = line.split_once('=')
            && key.trim() == "rounding"
            && let Ok(parsed) = value.trim().trim_end_matches(',').trim().parse::<f32>()
            && parsed.is_finite()
        {
            return Some(parsed.max(0.));
        }
    }
    None
}

pub struct Icons;
impl AssetSource for Icons {
    fn load(&self, path: &str) -> anyhow::Result<Option<std::borrow::Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/arrow-up-down.svg" => Some(include_bytes!("../assets/icons/arrow-up-down.svg")),
            "icons/bookmark.svg" => Some(include_bytes!("../assets/icons/bookmark.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/icons/check.svg")),
            "icons/chevron-left.svg" => Some(include_bytes!("../assets/icons/chevron-left.svg")),
            "icons/chevron-right.svg" => Some(include_bytes!("../assets/icons/chevron-right.svg")),
            "icons/command.svg" => Some(include_bytes!("../assets/icons/command.svg")),
            "icons/external-link.svg" => Some(include_bytes!("../assets/icons/external-link.svg")),
            "icons/folder-open.svg" => Some(include_bytes!("../assets/icons/folder-open.svg")),
            "icons/keyboard.svg" => Some(include_bytes!("../assets/icons/keyboard.svg")),
            "icons/layout-grid.svg" => Some(include_bytes!("../assets/icons/layout-grid.svg")),
            "icons/list.svg" => Some(include_bytes!("../assets/icons/list.svg")),
            "icons/minus.svg" => Some(include_bytes!("../assets/icons/minus.svg")),
            "icons/moon.svg" => Some(include_bytes!("../assets/icons/moon.svg")),
            "icons/panel-left.svg" => Some(include_bytes!("../assets/icons/panel-left.svg")),
            "icons/plus.svg" => Some(include_bytes!("../assets/icons/plus.svg")),
            "icons/refresh-cw.svg" => Some(include_bytes!("../assets/icons/refresh-cw.svg")),
            "icons/rotate-ccw.svg" => Some(include_bytes!("../assets/icons/rotate-ccw.svg")),
            "icons/scan.svg" => Some(include_bytes!("../assets/icons/scan.svg")),
            "icons/chevron-down.svg" => Some(include_bytes!("../assets/icons/chevron-down.svg")),
            "icons/case-sensitive.svg" => {
                Some(include_bytes!("../assets/icons/case-sensitive.svg"))
            }
            "icons/whole-word.svg" => Some(include_bytes!("../assets/icons/whole-word.svg")),
            "icons/regex.svg" => Some(include_bytes!("../assets/icons/regex.svg")),
            "icons/book-open.svg" => Some(include_bytes!("../assets/icons/book-open.svg")),
            "icons/chevrons-up.svg" => Some(include_bytes!("../assets/icons/chevrons-up.svg")),
            "icons/chevrons-down.svg" => Some(include_bytes!("../assets/icons/chevrons-down.svg")),
            "icons/search.svg" => Some(include_bytes!("../assets/icons/search.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
            "icons/printer.svg" => Some(include_bytes!("../assets/icons/printer.svg")),
            "icons/presentation.svg" => Some(include_bytes!("../assets/icons/presentation.svg")),
            "icons/sliders-horizontal.svg" => {
                Some(include_bytes!("../assets/icons/sliders-horizontal.svg"))
            }
            "icons/sun.svg" => Some(include_bytes!("../assets/icons/sun.svg")),
            "icons/x.svg" => Some(include_bytes!("../assets/icons/x.svg")),
            "icons/file.svg" => Some(include_bytes!("../assets/icons/file.svg")),
            "icons/columns-2.svg" => Some(include_bytes!("../assets/icons/columns-2.svg")),
            "icons/gallery-horizontal.svg" => {
                Some(include_bytes!("../assets/icons/gallery-horizontal.svg"))
            }
            "icons/gallery-vertical.svg" => {
                Some(include_bytes!("../assets/icons/gallery-vertical.svg"))
            }
            "icons/copy.svg" => Some(include_bytes!("../assets/icons/copy.svg")),
            "icons/highlighter.svg" => Some(include_bytes!("../assets/icons/highlighter.svg")),
            "icons/link.svg" => Some(include_bytes!("../assets/icons/link.svg")),
            "icons/corner-down-right.svg" => {
                Some(include_bytes!("../assets/icons/corner-down-right.svg"))
            }
            "icons/trash-2.svg" => Some(include_bytes!("../assets/icons/trash-2.svg")),
            _ => None,
        };
        Ok(bytes.map(std::borrow::Cow::Borrowed))
    }
    fn list(&self, _: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_omarchy_rounding_from_hyprctl_and_lua() {
        assert_eq!(
            parse_rounding_from_hyprctl(
                r#"{"option": "decoration:rounding", "int": 6, "set": true }"#
            ),
            Some(6.)
        );
        assert_eq!(
            parse_rounding_from_hyprctl(
                r#"{"option": "decoration:rounding", "int": 0, "set": false }"#
            ),
            Some(0.)
        );
        assert_eq!(
            parse_rounding_from_lua(
                "decoration = {\n    rounding = 8,\n    rounding_power = 3,\n}"
            ),
            Some(8.)
        );
        assert_eq!(
            parse_blur_from_hyprctl(
                r#"{"option": "decoration:blur:enabled", "bool": true, "set": true }"#
            ),
            Some(true)
        );
        assert_eq!(
            parse_blur_from_hyprctl(
                r#"{"option": "decoration:blur:enabled", "bool": false, "set": true }"#
            ),
            Some(false)
        );
        let mut appearance = Appearance::default();
        appearance.apply_colors(
            "mode = \"dark\"\ndarker_background = \"#090e18\"\nbackground = \"#101c2c\" # comment\nforeground = '#e0c0a0'\nbright_foreground = '#f4e8d8'\naccent = #a090f0 # bare\nred = \"#ff5f4a\"\n",
        );
        assert!(!appearance.light);
        assert_eq!(appearance.darker_background, 0x090e18);
        assert_eq!(appearance.panel, 0x101c2c);
        assert_eq!(appearance.foreground, 0xe0c0a0);
        assert_eq!(appearance.bright_foreground, 0xf4e8d8);
        assert_eq!(appearance.accent, 0xa090f0);
        assert_eq!(appearance.urgent, 0xff5f4a);

        // Switching to a light theme resets optional fields instead of leaking prior dark colors.
        appearance.apply_colors(
            "mode = \"light\"\nbackground = \"#eff1f5\"\nforeground = \"#4c4f69\"\naccent = \"#1e66f5\"\n",
        );
        assert!(appearance.light);
        assert_eq!(appearance.panel, 0xeff1f5);
        assert_eq!(appearance.background, 0xeff1f5);
        assert_eq!(appearance.darker_background, 0xeff1f5);
        assert_eq!(appearance.bright_foreground, 0x4c4f69);
        assert_eq!(appearance.urgent, Appearance::default().urgent);

        assert_eq!(
            parse_shell_background_alpha(
                "[bar]\nbackground-alpha = 0.82\n[other]\nbackground-alpha = 0.5\n"
            ),
            Some(0.82)
        );
        assert_eq!(
            parse_shell_font_base_size("[bar]\nbase-size = 9\n[font]\nbase-size = 14\n"),
            Some(14.)
        );
        assert_eq!(Appearance::contrast_ink(0xffffff), 0x101018);
        assert_eq!(Appearance::contrast_ink(0x101018), 0xf5f5f7);
        appearance.rounding = 0.;
        assert_eq!(appearance.corner_radius(4.), 0.);
        assert_eq!(appearance.surface_radius(), 0.);
        assert_eq!(appearance.switch_radius(20.), 0.);
        appearance.rounding = 8.;
        assert_eq!(appearance.corner_radius(4.), 4.);
        assert_eq!(appearance.surface_radius(), 8.);
        assert_eq!(appearance.switch_radius(20.), 10.);
    }
}
