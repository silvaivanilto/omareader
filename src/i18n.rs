use crate::layout::LayoutMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    En,
    PtBr,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LanguagePreference {
    #[default]
    Auto,
    En,
    PtBr,
}

impl LanguagePreference {
    pub fn parse(value: &str) -> anyhow::Result<Self> {
        let token = value
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        match token.as_str() {
            "auto" => Ok(Self::Auto),
            "en" | "en-us" | "en_us" | "english" => Ok(Self::En),
            "pt" | "pt-br" | "pt_br" | "pt-pt" | "pt_pt" | "portuguese" | "portugues" => {
                Ok(Self::PtBr)
            }
            _ => anyhow::bail!("Expected auto, en, or pt-br"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::PtBr => "pt-br",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Auto => Self::En,
            Self::En => Self::PtBr,
            Self::PtBr => Self::Auto,
        }
    }

    pub fn resolve(self) -> Locale {
        match self {
            Self::Auto => detect_system_locale(),
            Self::En => Locale::En,
            Self::PtBr => Locale::PtBr,
        }
    }

    pub fn label(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Auto, Locale::En) => "Auto",
            (Self::Auto, Locale::PtBr) => "Auto",
            (Self::En, _) => "English",
            (Self::PtBr, _) => "Português (BR)",
        }
    }
}

static SYSTEM_LOCALE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn parse_locale_tag(tag: &str) -> Option<Locale> {
    let trimmed = tag.trim();
    if trimmed.is_empty() || trimmed == "C" || trimmed == "POSIX" {
        return None;
    }
    if trimmed.to_ascii_lowercase().starts_with("pt") {
        Some(Locale::PtBr)
    } else {
        Some(Locale::En)
    }
}

fn probe_system_locale() -> Locale {
    if let Some(config_dir) =
        dirs::config_dir().or_else(|| dirs::home_dir().map(|home| home.join(".config")))
        && let Ok(text) = std::fs::read_to_string(config_dir.join("omarchy/language"))
        && let Some(locale) = parse_locale_tag(&text)
    {
        return locale;
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(var)
            && let Some(locale) = parse_locale_tag(&value)
        {
            return locale;
        }
    }
    Locale::En
}

pub fn refresh_system_locale() -> Locale {
    let locale = probe_system_locale();
    let code = match locale {
        Locale::En => 1,
        Locale::PtBr => 2,
    };
    SYSTEM_LOCALE.store(code, std::sync::atomic::Ordering::Relaxed);
    locale
}

pub fn detect_system_locale() -> Locale {
    match SYSTEM_LOCALE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Locale::En,
        2 => Locale::PtBr,
        _ => refresh_system_locale(),
    }
}

#[derive(Clone, Copy)]
pub struct HelpGroup {
    pub title: &'static str,
    pub rows: &'static [(&'static str, &'static str)],
}

pub struct Strings {
    pub filter_placeholder: &'static str,
    pub find_setting_placeholder: &'static str,
    pub search_placeholder: &'static str,
    pub search_empty_hint: &'static str,
    pub collapse_all: &'static str,
    pub expand_all: &'static str,
    pub close_escape: &'static str,
    pub no_toc: &'static str,
    pub no_bookmarks: &'static str,
    pub no_highlights: &'static str,
    pub no_recent: &'static str,
    pub no_results: &'static str,
    pub no_matches: &'static str,
    pub searching: &'static str,
    pub find_in_document: &'static str,
    pub close_search_escape: &'static str,
    pub match_case: &'static str,
    pub whole_words: &'static str,
    pub regular_expression: &'static str,
    pub prev_match_hint: &'static str,
    pub next_match_hint: &'static str,
    pub settings_title: &'static str,
    pub find_setting_tooltip: &'static str,
    pub close_settings_tooltip: &'static str,
    pub highlight_palette: &'static str,
    pub configuration_section: &'static str,
    pub user_preferences: &'static str,
    pub keybindings: &'static str,
    pub omareader_defaults: &'static str,
    pub reload_settings_tooltip: &'static str,
    pub restore_defaults_tooltip: &'static str,
    pub click_to_cycle: &'static str,
    pub open_pdf_epub: &'static str,
    pub library_title: &'static str,
    pub library_grid_tooltip: &'static str,
    pub library_list_tooltip: &'static str,
    pub library_sort_recent_tooltip: &'static str,
    pub library_sort_name_tooltip: &'static str,
    pub library_no_bookmarks: &'static str,
    pub library_no_highlights: &'static str,
    pub sidebar_section_library: &'static str,
    pub sidebar_section_views: &'static str,
    pub sidebar_open_file: &'static str,
    pub sidebar_recent: &'static str,
    pub sidebar_contents: &'static str,
    pub sidebar_search: &'static str,
    pub sidebar_bookmarks: &'static str,
    pub sidebar_highlights: &'static str,
    pub sidebar_commands: &'static str,
    pub sidebar_shortcuts: &'static str,
    pub sidebar_tooltip: &'static str,
    pub help_tooltip: &'static str,
    pub open_tooltip: &'static str,
    pub previous_page_tooltip: &'static str,
    pub next_page_tooltip: &'static str,
    pub zoom_out_tooltip: &'static str,
    pub zoom_in_tooltip: &'static str,
    pub page_layout_tooltip: &'static str,
    pub toggle_fit_tooltip: &'static str,
    pub search_tooltip: &'static str,
    pub highlights_tooltip: &'static str,
    pub dark_pages_tooltip: &'static str,
    pub settings_tooltip: &'static str,
    pub print_tooltip: &'static str,
    pub presentation_tooltip: &'static str,
    pub presentation_exit_hint: &'static str,
    pub status_print_preparing: &'static str,
    pub status_print_sent: &'static str,
    pub status_print_cancelled: &'static str,
    pub page_chip_tooltip: &'static str,
    pub zoom_chip_tooltip: &'static str,
    pub new_tab_tooltip: &'static str,
    pub close_tab_tooltip: &'static str,
    pub fit_page: &'static str,
    pub fit_width: &'static str,
    pub panel_recent: &'static str,
    pub panel_bookmarks: &'static str,
    pub panel_highlights: &'static str,
    pub panel_search: &'static str,
    pub panel_toc: &'static str,
    pub panel_settings: &'static str,
    pub panel_commands: &'static str,
    pub panel_help: &'static str,
    pub prompt_page: &'static str,
    pub prompt_open: &'static str,
    pub prompt_export_image: &'static str,
    pub prompt_password: &'static str,
    pub prompt_embed_annotations: &'static str,
    pub prompt_highlight_note: &'static str,
    pub prompt_import_library: &'static str,
    pub prompt_export_library: &'static str,
    pub prompt_bookmark: &'static str,
    pub prompt_set_mark: &'static str,
    pub prompt_jump_mark: &'static str,
    pub prompt_highlight: &'static str,
    pub prompt_filter: &'static str,
    pub prompt_preference: &'static str,
    pub status_ready: &'static str,
    pub status_invalid_pattern: &'static str,
    pub status_wait_open: &'static str,
    pub status_open_first: &'static str,
    pub status_drag_area: &'static str,
    pub status_rendering_image: &'static str,
    pub status_copied_image: &'static str,
    pub status_select_text_first: &'static str,
    pub status_highlight_saved: &'static str,
    pub status_copied_selection: &'static str,
    pub status_highlight_type_invalid: &'static str,
    pub status_no_text_lines: &'static str,
    pub status_highlight_note_saved: &'static str,
    pub status_reading_import: &'static str,
    pub status_exporting_library: &'static str,
    pub status_select_inside_highlight: &'static str,
    pub status_usage_goto: &'static str,
    pub status_portal_saved: &'static str,
    pub status_open_overview_first: &'static str,
    pub status_navigate_portal_dest: &'static str,
    pub status_usage_set_pref: &'static str,
    pub status_unlock_cancelled: &'static str,
    pub status_cannot_open_dest: &'static str,
    pub status_unsupported_link: &'static str,
    pub status_link_copied: &'static str,
    pub status_open_hint: &'static str,
    pub status_no_matching_commands: &'static str,
    pub status_area_selected: &'static str,
    pub status_highlight_changed: &'static str,
    pub prompt_import_library_title: &'static str,
    pub status_visual_scroll_on: &'static str,
    pub status_visual_scroll_off: &'static str,
    pub status_config_reloaded: &'static str,
    pub status_defaults_restored: &'static str,
    pub status_saved: &'static str,
    pub completion_recent: &'static str,
    pub command_palette_hint: &'static str,
    pub help_groups: &'static [HelpGroup],
}

const EN: Strings = Strings {
    filter_placeholder: "Filter…",
    find_setting_placeholder: "Find a setting…",
    search_placeholder: "Search…",
    search_empty_hint: "Type to search this document.",
    collapse_all: "Collapse all",
    expand_all: "Expand all",
    close_escape: "Close · Escape",
    no_toc: "This document has no table of contents.",
    no_bookmarks: "No bookmarks in this document.",
    no_highlights: "No highlights in this document.",
    no_recent: "No recent documents yet.",
    no_results: "No results",
    no_matches: "No matches",
    searching: "Searching…",
    find_in_document: "Find in document",
    close_search_escape: "Close search · Escape",
    match_case: "Match case",
    whole_words: "Whole words",
    regular_expression: "Regular expression",
    prev_match_hint: "Previous match · Shift+Enter",
    next_match_hint: "Next match · Enter",
    settings_title: "Settings",
    find_setting_tooltip: "Find a setting",
    close_settings_tooltip: "Close settings",
    highlight_palette: "Highlight palette",
    configuration_section: "Configuration",
    user_preferences: "User preferences",
    keybindings: "Keybindings",
    omareader_defaults: "Omareader defaults",
    reload_settings_tooltip: "Reload settings from disk",
    restore_defaults_tooltip: "Restore default settings",
    click_to_cycle: "click to cycle",
    open_pdf_epub: "Open PDF or EPUB",
    library_title: "Library",
    library_grid_tooltip: "Grid view",
    library_list_tooltip: "List view",
    library_sort_recent_tooltip: "Sorted by recent · click to sort by name",
    library_sort_name_tooltip: "Sorted by name · click to sort by recent",
    library_no_bookmarks: "No bookmarks saved yet.",
    library_no_highlights: "No highlights saved yet.",
    sidebar_section_library: "Library",
    sidebar_section_views: "Views",
    sidebar_open_file: "Open file…",
    sidebar_recent: "Recent",
    sidebar_contents: "Contents",
    sidebar_search: "Search",
    sidebar_bookmarks: "Bookmarks",
    sidebar_highlights: "Highlights",
    sidebar_commands: "Commands",
    sidebar_shortcuts: "Shortcuts",
    sidebar_tooltip: "Sidebar · Ctrl+B",
    help_tooltip: "Keyboard shortcuts · ?",
    open_tooltip: "Open PDF or EPUB · Ctrl+O",
    previous_page_tooltip: "Previous page",
    next_page_tooltip: "Next page",
    zoom_out_tooltip: "Zoom out · −",
    zoom_in_tooltip: "Zoom in · +",
    page_layout_tooltip: "Page layout · L",
    toggle_fit_tooltip: "Toggle fit width / page · w / f",
    search_tooltip: "Search · /",
    highlights_tooltip: "Highlights · H",
    dark_pages_tooltip: "Dark pages · F8",
    settings_tooltip: "Settings · Ctrl+,",
    print_tooltip: "Print · Ctrl+P",
    presentation_tooltip: "Present · F5",
    presentation_exit_hint: "Esc to exit",
    status_print_preparing: "Opening the print dialog…",
    status_print_sent: "Sent to the printer",
    status_print_cancelled: "Printing cancelled",
    page_chip_tooltip: "Go to page · Home",
    zoom_chip_tooltip: "Click to toggle fit width / 100%",
    new_tab_tooltip: "New tab · Ctrl+T",
    close_tab_tooltip: "Close tab · Ctrl+W",
    fit_page: "Fit page",
    fit_width: "Fit width",
    panel_recent: "Recent documents",
    panel_bookmarks: "Bookmarks",
    panel_highlights: "Highlights",
    panel_search: "Search results",
    panel_toc: "Table of contents",
    panel_settings: "Settings",
    panel_commands: "Commands",
    panel_help: "Keyboard reference",
    prompt_page: "Page: ",
    prompt_open: "Open: ",
    prompt_export_image: "New PNG image: ",
    prompt_password: "Password (Enter unlock · Esc cancel): ",
    prompt_embed_annotations: "New annotated PDF: ",
    prompt_highlight_note: "Highlight note: ",
    prompt_import_library: "Import library: ",
    prompt_export_library: "Export library: ",
    prompt_bookmark: "Bookmark: ",
    prompt_set_mark: "Set mark: ",
    prompt_jump_mark: "Jump mark: ",
    prompt_highlight: "Highlight type (a–z / A–Z / _): ",
    prompt_filter: "Filter · ↑↓ select · Enter open: ",
    prompt_preference: "Value: ",
    status_ready: "Ready",
    status_invalid_pattern: "Invalid search pattern",
    status_wait_open: "Wait for the document to open",
    status_open_first: "Open a document first",
    status_drag_area: "Drag an area of the visible pages · Escape cancels",
    status_rendering_image: "Rendering selected image…",
    status_copied_image: "Copied image",
    status_select_text_first: "Select some text first",
    status_highlight_saved: "Highlight saved",
    status_copied_selection: "Copied selection",
    status_highlight_type_invalid: "Highlight type must be a–z, A–Z or _",
    status_no_text_lines: "No text lines in this document",
    status_highlight_note_saved: "Highlight note saved",
    status_reading_import: "Reading library import…",
    status_exporting_library: "Exporting library…",
    status_select_inside_highlight: "Select text inside a highlight first",
    status_usage_goto: "Usage: goto PAGE",
    status_portal_saved: "Portal saved",
    status_open_overview_first: "Open an overview before creating its portal",
    status_navigate_portal_dest: "Navigate to destination, then run portal again",
    status_usage_set_pref: "Usage: set_preference NAME VALUE",
    status_unlock_cancelled: "Unlock cancelled",
    status_cannot_open_dest: "Cannot open the destination reader",
    status_unsupported_link: "Unsupported link target",
    status_link_copied: "Link copied",
    status_open_hint: "Open a PDF or EPUB with Ctrl+O",
    status_no_matching_commands: "No matching commands",
    status_area_selected: "Area selected · Ctrl+C copies an image · Escape clears",
    status_highlight_changed: "The highlight changed; copy your note before closing this prompt",
    prompt_import_library_title: "Import an Omareader library backup (JSON)",
    status_visual_scroll_on: "Visual scroll on",
    status_visual_scroll_off: "Visual scroll off",
    status_config_reloaded: "Configuration reloaded",
    status_defaults_restored: "Defaults restored",
    status_saved: "Saved",
    completion_recent: "Recent",
    command_palette_hint: "↑↓ select · Tab complete · Enter run",
    help_groups: &[
        HelpGroup {
            title: "Files & Windows",
            rows: &[
                ("Ctrl+O", "Open PDF or EPUB"),
                ("o", "Open by file path"),
                ("O", "Recent documents"),
                ("Ctrl+T / Ctrl+W", "New / close tab"),
                ("Ctrl+Tab", "Switch tabs"),
                ("Ctrl+R", "Reload document"),
                ("Ctrl+P", "Print"),
                ("F5", "Present (Esc exits)"),
                ("F11", "Toggle fullscreen"),
                ("q / Ctrl+Q", "Quit Omareader"),
            ],
        },
        HelpGroup {
            title: "Navigation",
            rows: &[
                ("j / k", "Scroll down / up"),
                ("Space / Shift+Space", "Page down / up"),
                ("Ctrl+PgDn / PgUp", "Next / previous page"),
                ("123gg / G", "Go to page / end"),
                ("Home", "Jump to page prompt"),
                ("Alt+← / →", "Back / forward history"),
                ("m<char> / '<char>", "Set / jump to mark"),
            ],
        },
        HelpGroup {
            title: "View & Sidebar",
            rows: &[
                ("Ctrl+B", "Toggle sidebar"),
                ("t", "Table of contents"),
                ("/ / Ctrl+F", "Search in document"),
                ("n / N", "Next / previous match"),
                ("+ / − / Ctrl+0", "Zoom in / out / 100%"),
                ("w / f", "Fit width / fit page"),
                ("L", "Cycle page layout"),
                ("F8", "Toggle dark pages"),
            ],
        },
        HelpGroup {
            title: "Annotations & Tools",
            rows: &[
                ("Ctrl+C", "Copy selection"),
                ("h / H", "Highlight / list highlights"),
                ("b / B", "Bookmark / list bookmarks"),
                ("p / v / Tab", "Create / preview / jump portal"),
                ("F7", "Toggle visual reading ruler"),
                (": / Ctrl+Shift+P", "Command prompt / palette"),
                ("Ctrl+,", "Settings"),
                ("Esc", "Close panel or cancel"),
            ],
        },
    ],
};

const PT_BR: Strings = Strings {
    filter_placeholder: "Filtrar…",
    find_setting_placeholder: "Buscar configuração…",
    search_placeholder: "Buscar…",
    search_empty_hint: "Digite para buscar neste documento.",
    collapse_all: "Recolher tudo",
    expand_all: "Expandir tudo",
    close_escape: "Fechar · Escape",
    no_toc: "Este documento não possui sumário.",
    no_bookmarks: "Nenhum marcador neste documento.",
    no_highlights: "Nenhum destaque neste documento.",
    no_recent: "Nenhum documento recente ainda.",
    no_results: "Nenhum resultado",
    no_matches: "Nenhuma ocorrência",
    searching: "Buscando…",
    find_in_document: "Buscar no documento",
    close_search_escape: "Fechar busca · Escape",
    match_case: "Diferenciar maiúsculas/minúsculas",
    whole_words: "Palavras inteiras",
    regular_expression: "Expressão regular",
    prev_match_hint: "Ocorrência anterior · Shift+Enter",
    next_match_hint: "Próxima ocorrência · Enter",
    settings_title: "Configurações",
    find_setting_tooltip: "Buscar configuração",
    close_settings_tooltip: "Fechar configurações",
    highlight_palette: "Paleta de destaques",
    configuration_section: "Arquivos de configuração",
    user_preferences: "Preferências do usuário",
    keybindings: "Atalhos de teclado",
    omareader_defaults: "Padrões do Omareader",
    reload_settings_tooltip: "Recarregar configurações do disco",
    restore_defaults_tooltip: "Restaurar configurações padrão",
    click_to_cycle: "clique para alternar",
    open_pdf_epub: "Abrir PDF ou EPUB",
    library_title: "Biblioteca",
    library_grid_tooltip: "Visualização em grade",
    library_list_tooltip: "Visualização em lista",
    library_sort_recent_tooltip: "Ordenado por recentes · clique para ordenar por nome",
    library_sort_name_tooltip: "Ordenado por nome · clique para ordenar por recentes",
    library_no_bookmarks: "Nenhum marcador salvo ainda.",
    library_no_highlights: "Nenhum destaque salvo ainda.",
    sidebar_section_library: "Biblioteca",
    sidebar_section_views: "Visualizações",
    sidebar_open_file: "Abrir arquivo…",
    sidebar_recent: "Recentes",
    sidebar_contents: "Sumário",
    sidebar_search: "Buscar",
    sidebar_bookmarks: "Marcadores",
    sidebar_highlights: "Destaques",
    sidebar_commands: "Comandos",
    sidebar_shortcuts: "Atalhos",
    sidebar_tooltip: "Barra lateral · Ctrl+B",
    help_tooltip: "Atalhos de teclado · ?",
    open_tooltip: "Abrir PDF ou EPUB · Ctrl+O",
    previous_page_tooltip: "Página anterior",
    next_page_tooltip: "Próxima página",
    zoom_out_tooltip: "Diminuir zoom · −",
    zoom_in_tooltip: "Aumentar zoom · +",
    page_layout_tooltip: "Layout da página · L",
    toggle_fit_tooltip: "Alternar ajustar à largura / página · w / f",
    search_tooltip: "Buscar · /",
    highlights_tooltip: "Destaques · H",
    dark_pages_tooltip: "Páginas escuras · F8",
    settings_tooltip: "Configurações · Ctrl+,",
    print_tooltip: "Imprimir · Ctrl+P",
    presentation_tooltip: "Apresentar · F5",
    presentation_exit_hint: "Esc para sair",
    status_print_preparing: "Abrindo a janela de impressão…",
    status_print_sent: "Enviado para a impressora",
    status_print_cancelled: "Impressão cancelada",
    page_chip_tooltip: "Ir para página · Home",
    zoom_chip_tooltip: "Clique para alternar largura / 100%",
    new_tab_tooltip: "Nova aba · Ctrl+T",
    close_tab_tooltip: "Fechar aba · Ctrl+W",
    fit_page: "Página",
    fit_width: "Largura",
    panel_recent: "Documentos recentes",
    panel_bookmarks: "Marcadores",
    panel_highlights: "Destaques",
    panel_search: "Resultados da busca",
    panel_toc: "Sumário",
    panel_settings: "Configurações",
    panel_commands: "Comandos",
    panel_help: "Referência de teclado",
    prompt_page: "Página: ",
    prompt_open: "Abrir: ",
    prompt_export_image: "Nova imagem PNG: ",
    prompt_password: "Senha (Enter desbloqueia · Esc cancela): ",
    prompt_embed_annotations: "Novo PDF anotado: ",
    prompt_highlight_note: "Nota do destaque: ",
    prompt_import_library: "Importar biblioteca: ",
    prompt_export_library: "Exportar biblioteca: ",
    prompt_bookmark: "Marcador: ",
    prompt_set_mark: "Definir marca: ",
    prompt_jump_mark: "Ir para marca: ",
    prompt_highlight: "Tipo de destaque (a–z / A–Z / _): ",
    prompt_filter: "Filtrar · ↑↓ selecionar · Enter abrir: ",
    prompt_preference: "Valor: ",
    status_ready: "Pronto",
    status_invalid_pattern: "Padrão de busca inválido",
    status_wait_open: "Aguarde o documento abrir",
    status_open_first: "Abra um documento primeiro",
    status_drag_area: "Arraste uma área nas páginas visíveis · Escape cancela",
    status_rendering_image: "Renderizando imagem selecionada…",
    status_copied_image: "Imagem copiada",
    status_select_text_first: "Selecione algum texto primeiro",
    status_highlight_saved: "Destaque salvo",
    status_copied_selection: "Seleção copiada",
    status_highlight_type_invalid: "Tipo de destaque deve ser a–z, A–Z ou _",
    status_no_text_lines: "Nenhuma linha de texto neste documento",
    status_highlight_note_saved: "Nota do destaque salva",
    status_reading_import: "Lendo importação da biblioteca…",
    status_exporting_library: "Exportando biblioteca…",
    status_select_inside_highlight: "Selecione texto dentro de um destaque primeiro",
    status_usage_goto: "Uso: goto PÁGINA",
    status_portal_saved: "Portal salvo",
    status_open_overview_first: "Abra uma pré-visualização antes de criar o portal",
    status_navigate_portal_dest: "Navegue até o destino e execute portal novamente",
    status_usage_set_pref: "Uso: set_preference NOME VALOR",
    status_unlock_cancelled: "Desbloqueio cancelado",
    status_cannot_open_dest: "Não foi possível abrir o leitor de destino",
    status_unsupported_link: "Destino de link não suportado",
    status_link_copied: "Link copiado",
    status_open_hint: "Abra um PDF ou EPUB com Ctrl+O",
    status_no_matching_commands: "Nenhum comando correspondente",
    status_area_selected: "Área selecionada · Ctrl+C copia a imagem · Escape limpa",
    status_highlight_changed: "O destaque foi alterado; copie sua nota antes de fechar",
    prompt_import_library_title: "Importar um backup da biblioteca do Omareader (JSON)",
    status_visual_scroll_on: "Rolagem visual ativada",
    status_visual_scroll_off: "Rolagem visual desativada",
    status_config_reloaded: "Configurações recarregadas",
    status_defaults_restored: "Padrões restaurados",
    status_saved: "Salvo",
    completion_recent: "Recente",
    command_palette_hint: "↑↓ selecionar · Tab completar · Enter executar",
    help_groups: &[
        HelpGroup {
            title: "Arquivos e janelas",
            rows: &[
                ("Ctrl+O", "Abrir PDF ou EPUB"),
                ("o", "Abrir por caminho"),
                ("O", "Documentos recentes"),
                ("Ctrl+T / Ctrl+W", "Nova / fechar aba"),
                ("Ctrl+Tab", "Alternar abas"),
                ("Ctrl+R", "Recarregar documento"),
                ("Ctrl+P", "Imprimir"),
                ("F5", "Apresentar (Esc sai)"),
                ("F11", "Alternar tela cheia"),
                ("q / Ctrl+Q", "Sair do Omareader"),
            ],
        },
        HelpGroup {
            title: "Navegação",
            rows: &[
                ("j / k", "Rolar para baixo / cima"),
                ("Espaço / S+Espaço", "Avançar / voltar tela"),
                ("Ctrl+PgDn / PgUp", "Próx. / pág. anterior"),
                ("123gg / G", "Ir para página / final"),
                ("Home", "Digitar número da página"),
                ("Alt+← / →", "Voltar / avançar histórico"),
                ("m<x> / '<x>", "Definir / ir para marca"),
            ],
        },
        HelpGroup {
            title: "Visualização e barra lateral",
            rows: &[
                ("Ctrl+B", "Alternar barra lateral"),
                ("t", "Sumário"),
                ("/ / Ctrl+F", "Buscar no documento"),
                ("n / N", "Próx. / ocorrência anterior"),
                ("+ / − / Ctrl+0", "Aumentar / diminuir / 100%"),
                ("w / f", "Ajustar à largura / página"),
                ("L", "Alternar layout de página"),
                ("F8", "Alternar páginas escuras"),
            ],
        },
        HelpGroup {
            title: "Anotações e ferramentas",
            rows: &[
                ("Ctrl+C", "Copiar seleção"),
                ("h / H", "Destacar / listar destaques"),
                ("b / B", "Marcador / listar marcadores"),
                ("p / v / Tab", "Portal: criar / ver / ir"),
                ("F7", "Alternar régua de leitura"),
                (": / Ctrl+Shift+P", "Prompt / paleta de comandos"),
                ("Ctrl+,", "Configurações"),
                ("Esc", "Fechar painel ou cancelar"),
            ],
        },
    ],
};

pub fn strings(locale: Locale) -> &'static Strings {
    match locale {
        Locale::En => &EN,
        Locale::PtBr => &PT_BR,
    }
}

pub fn layout_label(locale: Locale, mode: LayoutMode) -> &'static str {
    match (locale, mode) {
        (Locale::En, _) => mode.label(),
        (Locale::PtBr, LayoutMode::Single) => "Página única",
        (Locale::PtBr, LayoutMode::Spread) => "Duas páginas",
        (Locale::PtBr, LayoutMode::Horizontal) => "Faixa horizontal",
        (Locale::PtBr, LayoutMode::Vertical) => "Faixa vertical",
    }
}

pub fn overview_header(locale: Locale, page: usize) -> String {
    match locale {
        Locale::En => format!("Overview · page {} · Escape to close", page + 1),
        Locale::PtBr => format!(
            "Pré-visualização · página {} · Escape para fechar",
            page + 1
        ),
    }
}

pub fn matches_count(locale: Locale, count: usize) -> String {
    match locale {
        Locale::En => {
            if count == 1 {
                "1 match".to_string()
            } else {
                format!("{count} matches")
            }
        }
        Locale::PtBr => {
            if count == 1 {
                "1 ocorrência".to_string()
            } else {
                format!("{count} ocorrências")
            }
        }
    }
}

pub fn password_required(locale: Locale, rejected: bool) -> String {
    match (locale, rejected) {
        (Locale::En, true) => "Incorrect password; try again".to_string(),
        (Locale::En, false) => "This document requires a password".to_string(),
        (Locale::PtBr, true) => "Senha incorreta; tente novamente".to_string(),
        (Locale::PtBr, false) => "Este documento exige uma senha".to_string(),
    }
}

pub fn annotations_exported(
    locale: Locale,
    highlights: usize,
    bookmarks: usize,
    path: &str,
) -> String {
    match locale {
        Locale::En => {
            format!("Exported {highlights} highlights and {bookmarks} bookmarks to {path}")
        }
        Locale::PtBr => {
            format!("Exportados {highlights} destaques e {bookmarks} marcadores para {path}")
        }
    }
}

pub fn presentation_goto(locale: Locale, page: &str) -> String {
    match locale {
        Locale::En => format!("Go to page {page}"),
        Locale::PtBr => format!("Ir para a página {page}"),
    }
}

pub fn page_short(locale: Locale, page: usize) -> String {
    match locale {
        Locale::En => format!("p. {page}"),
        Locale::PtBr => format!("p. {page}"),
    }
}

pub fn file_size(locale: Locale, bytes: u64) -> String {
    let format_decimal = |value: f64, unit: &str| {
        let formatted = format!("{value:.1} {unit}");
        if locale == Locale::PtBr {
            formatted.replace('.', ",")
        } else {
            formatted
        }
    };
    if bytes < 1000 {
        format!("{bytes} B")
    } else if bytes < 1_000_000 {
        format_decimal(bytes as f64 / 1000., "KB")
    } else if bytes < 1_000_000_000 {
        format_decimal(bytes as f64 / 1_000_000., "MB")
    } else {
        format_decimal(bytes as f64 / 1_000_000_000., "GB")
    }
}

pub fn matches_position(locale: Locale, current: usize, total: usize) -> String {
    match locale {
        Locale::En => format!("{current} / {total} matches"),
        Locale::PtBr => format!("{current} / {total} ocorrências"),
    }
}

pub fn indexing_pages(locale: Locale, indexed: usize, total: usize) -> String {
    match locale {
        Locale::En => format!("Indexing {indexed} / {total} pages…"),
        Locale::PtBr => format!("Indexando {indexed} / {total} páginas…"),
    }
}

pub fn opening_path(locale: Locale, path: &str) -> String {
    match locale {
        Locale::En => format!("Opening {path}…"),
        Locale::PtBr => format!("Abrindo {path}…"),
    }
}

pub fn invalid_expression(locale: Locale, error: &str) -> String {
    match locale {
        Locale::En => format!("Invalid expression: {error}"),
        Locale::PtBr => format!("Expressão inválida: {error}"),
    }
}

pub fn unknown_command(locale: Locale, name: &str) -> String {
    match locale {
        Locale::En => format!("Unknown command: {name}"),
        Locale::PtBr => format!("Comando desconhecido: {name}"),
    }
}

pub fn mark_saved(locale: Locale, mark: char) -> String {
    match locale {
        Locale::En => format!("Mark {mark} saved"),
        Locale::PtBr => format!("Marca {mark} salva"),
    }
}

pub fn image_saved(locale: Locale, path: &str) -> String {
    match locale {
        Locale::En => format!("Image saved to {path}"),
        Locale::PtBr => format!("Imagem salva em {path}"),
    }
}

pub fn library_exported(locale: Locale, path: &str) -> String {
    match locale {
        Locale::En => format!("Library exported to {path}"),
        Locale::PtBr => format!("Biblioteca exportada para {path}"),
    }
}

pub fn portal_page(locale: Locale, page: usize) -> String {
    match locale {
        Locale::En => format!("Portal · page {page}"),
        Locale::PtBr => format!("Portal · página {page}"),
    }
}

pub fn page_label(locale: Locale, page: usize) -> String {
    match locale {
        Locale::En => format!("Page {page}"),
        Locale::PtBr => format!("Página {page}"),
    }
}

pub fn library_merged(locale: Locale, processed: usize, counts: &crate::backup::Counts) -> String {
    let crate::backup::Counts {
        bookmarks,
        highlights,
        portals,
        marks,
        updated,
        ..
    } = *counts;
    match locale {
        Locale::En => format!(
            "Merged {processed} documents: {bookmarks} new bookmarks, {highlights} highlights, {portals} portals, {marks} marks; {updated} updated."
        ),
        Locale::PtBr => format!(
            "Mesclados {processed} documentos: {bookmarks} novos marcadores, {highlights} destaques, {portals} portais, {marks} marcas; {updated} atualizados."
        ),
    }
}

pub fn previous_library_backup(locale: Locale, path: &str) -> String {
    match locale {
        Locale::En => format!("Previous library backup: {path}"),
        Locale::PtBr => format!("Backup anterior da biblioteca: {path}"),
    }
}

pub fn annotations_imported(
    locale: Locale,
    highlights: usize,
    bookmarks: usize,
    unsupported: usize,
) -> String {
    match locale {
        Locale::En => format!(
            "Imported {highlights} highlights and {bookmarks} notes; {unsupported} unsupported annotations retained in PDF"
        ),
        Locale::PtBr => format!(
            "Importados {highlights} destaques e {bookmarks} notas; {unsupported} anotações não suportadas mantidas no PDF"
        ),
    }
}

pub fn color_label(locale: Locale, name: &'static str) -> &'static str {
    if locale == Locale::En {
        return name;
    }
    match name {
        "Yellow" => "Amarelo",
        "Blue" => "Azul",
        "Green" => "Verde",
        "Pink" => "Rosa",
        "Orange" => "Laranja",
        "Cyan" => "Ciano",
        _ => name,
    }
}

pub fn file_chooser_error(locale: Locale, error: &str, hint: &str) -> String {
    match locale {
        Locale::En => format!("File chooser: {error}. {hint}"),
        Locale::PtBr => format!("Seletor de arquivos: {error}. {hint}"),
    }
}

pub fn cannot_save_library(locale: Locale, error: &str) -> String {
    match locale {
        Locale::En => format!("Cannot save library: {error}"),
        Locale::PtBr => format!("Não foi possível salvar a biblioteca: {error}"),
    }
}

pub fn rendering_failed(locale: Locale, error: &str) -> String {
    match locale {
        Locale::En => format!("Rendering failed: {error}"),
        Locale::PtBr => format!("Falha ao renderizar: {error}"),
    }
}

pub fn status_error(locale: Locale, key: &str, detail: &str) -> String {
    match (locale, key) {
        (Locale::En, "index") => format!("Some text could not be indexed: {detail}"),
        (Locale::PtBr, "index") => format!("Alguns textos não puderam ser indexados: {detail}"),
        (Locale::En, "page_text") => format!("Page text unavailable: {detail}"),
        (Locale::PtBr, "page_text") => format!("Texto da página indisponível: {detail}"),
        (Locale::En, "image_capture") => format!("Image capture: {detail}"),
        (Locale::PtBr, "image_capture") => format!("Captura de imagem: {detail}"),
        (Locale::En, "text_selection") => format!("Text selection: {detail}"),
        (Locale::PtBr, "text_selection") => format!("Seleção de texto: {detail}"),
        (Locale::En, "move_ruler") => format!("Cannot move ruler: {detail}"),
        (Locale::PtBr, "move_ruler") => format!("Não foi possível mover a régua: {detail}"),
        (Locale::En, "import_paths") => format!("Import paths: {detail}"),
        (Locale::PtBr, "import_paths") => format!("Caminhos de importação: {detail}"),
        (Locale::En, "open_helper") => format!("Cannot open helper: {detail}"),
        (Locale::PtBr, "open_helper") => {
            format!("Não foi possível abrir a janela auxiliar: {detail}")
        }
        (Locale::En, "config_reload") => format!("Live configuration reload: {detail}"),
        (Locale::PtBr, "config_reload") => {
            format!("Recarregamento de configuração: {detail}")
        }
        (Locale::En, "print") => format!("Cannot print: {detail}"),
        (Locale::PtBr, "print") => format!("Não foi possível imprimir: {detail}"),
        (Locale::En, "library_import") => format!("Library import: {detail}"),
        (Locale::PtBr, "library_import") => format!("Importação da biblioteca: {detail}"),
        (Locale::En, "library_export") => format!("Library export: {detail}"),
        (Locale::PtBr, "library_export") => format!("Exportação da biblioteca: {detail}"),
        (Locale::En, "annotation_export") => format!("Annotation export: {detail}"),
        (Locale::PtBr, "annotation_export") => format!("Exportação de anotações: {detail}"),
        (Locale::En, "annotation_import") => format!("Annotation import: {detail}"),
        (Locale::PtBr, "annotation_import") => format!("Importação de anotações: {detail}"),
        _ => detail.to_string(),
    }
}

pub fn setting_section(locale: Locale, section: &'static str) -> &'static str {
    if locale == Locale::En {
        return section;
    }
    match section {
        "General" => "Geral",
        "Reading" => "Leitura",
        "Books" => "Livros",
        "Annotations" => "Anotações",
        "Advanced" => "Avançado",
        _ => section,
    }
}

pub fn setting_title(locale: Locale, key: &str, default: &'static str) -> &'static str {
    if locale == Locale::En {
        return default;
    }
    match key {
        "language" => "Idioma",
        "open_in_new_windows" => "Abrir em novas janelas",
        "page_separators" => "Separadores de página",
        "scrollbar" => "Barra de rolagem",
        "document_theme" => "Cores de documento Omarchy",
        "ui_animations" => "Animações da interface",
        "epub_font_size" => "Tamanho do texto do livro",
        "epub_line_height" => "Espaçamento entre linhas",
        "epub_page_width" => "Largura da página do livro",
        "epub_page_height" => "Altura da página do livro",
        "render_sharpness" => "Nitidez das bordas",
        "smooth_scroll" => "Rolagem suave",
        "wheel_scroll_glide" => "Deslize clássico do mouse",
        "scroll_response" => "Resposta da rolagem",
        "wheel_scroll_multiplier" => "Velocidade da roda do mouse",
        "vertical_move_amount" => "Passo vertical",
        "horizontal_move_amount" => "Passo horizontal",
        "move_screen_ratio" => "Passo de tela",
        "page_layout" => "Layout de página",
        "zoom_inc_factor" => "Incremento de zoom",
        "restore_last_position" => "Lembrar posição de leitura",
        "default_dark_mode" => "Páginas escuras",
        "dark_mode_contrast" => "Contraste do modo escuro",
        "render_scale" => "Qualidade de renderização",
        "max_page_width" => "Largura máxima da página",
        "page_padding" => "Margem da página",
        "font_size" => "Tamanho da fonte da interface",
        "show_statusbar" => "Notificações",
        "flat_toc" => "Sumário plano",
        "sort_bookmarks_by_location" => "Ordenar marcadores por página",
        "show_highlights" => "Mostrar destaques",
        "text_highlight_color" => "Cor da seleção",
        "search_highlight_color" => "Cor da busca",
        _ => default,
    }
}

pub fn setting_description(locale: Locale, key: &str, default: &'static str) -> &'static str {
    if locale == Locale::En {
        return default;
    }
    match key {
        "language" => "Idioma da interface (Auto detecta o idioma do sistema)",
        "open_in_new_windows" => {
            "Abrir documentos adicionais em janelas separadas; desativado usa abas"
        }
        "page_separators" => "Desenhar linhas finas entre as páginas",
        "scrollbar" => "Mostrar barra de rolagem arrastável do documento",
        "document_theme" => {
            "Usar as cores ativas de papel e texto do Omarchy em PDFs e EPUBs; preserva figuras coloridas"
        }
        "ui_animations" => "Animar diálogos, saltos de página, zoom e menus",
        "epub_font_size" => "Refluir texto EPUB com fonte maior ou menor",
        "epub_line_height" => "Altura da linha como múltiplo do tamanho do texto",
        "epub_page_width" => "Largura da página em pontos; altera a quebra de linha",
        "epub_page_height" => "Altura da página em pontos; altera a paginação",
        "render_sharpness" => "Reforçar detalhes finos após superamostragem; zero desativa",
        "smooth_scroll" => "Animar movimento por teclado e roda do mouse",
        "wheel_scroll_glide" => "Usar a animação longa e suave original da roda do mouse",
        "scroll_response" => "Tempo de acomodação em segundos; menor parece mais ágil",
        "wheel_scroll_multiplier" => "Apenas para roda do mouse; touchpads seguem seus dedos",
        "vertical_move_amount" => "Distância para j, k e setas verticais",
        "horizontal_move_amount" => "Distância para movimento à esquerda e à direita",
        "move_screen_ratio" => "Fração da área visível movida pela tecla Espaço",
        "page_layout" => "Página única, duas páginas ou faixas contínuas",
        "zoom_inc_factor" => "Multiplicador para cada passo de zoom",
        "restore_last_position" => "Restaurar página, zoom e posição de rolagem",
        "default_dark_mode" => "Inverter cores do PDF; também usado na próxima abertura",
        "dark_mode_contrast" => "Atenuar texto claro em páginas escuras de PDF",
        "render_scale" => "Superamostragem com redução de alta qualidade",
        "max_page_width" => "Largura de leitura no modo ajustar à largura (pixels)",
        "page_padding" => "Espaço ao redor da página (pixels)",
        "font_size" => "Usa a fonte monoespaçada ativa do Omarchy",
        "show_statusbar" => "Mostrar notificações breves em uma pílula centralizada",
        "flat_toc" => "Remover recuo de capítulos na lista do sumário",
        "sort_bookmarks_by_location" => "Ordenar marcadores pela posição no documento",
        "show_highlights" => "Exibir destaques salvos sobre o documento",
        "text_highlight_color" => "Cor usada ao selecionar texto",
        "search_highlight_color" => "Cor usada para ocorrências da busca",
        _ => default,
    }
}

pub fn context_menu_label(locale: Locale, default: &'static str) -> &'static str {
    if locale == Locale::En {
        return default;
    }
    match default {
        "Copy selection" => "Copiar seleção",
        "Find selected text" => "Buscar texto selecionado",
        "Highlight selection" => "Destacar seleção",
        "Open link" => "Abrir link",
        "Copy link address" => "Copiar endereço do link",
        "Jump to reference" => "Ir para referência",
        "Preview reference" => "Pré-visualizar referência",
        "Edit highlight note" => "Editar nota do destaque",
        "Remove highlight" => "Remover destaque",
        "Select region" => "Selecionar região",
        "Select image area" => "Selecionar área de imagem",
        "Copy selected region" => "Copiar região selecionada",
        "Copy selected image" => "Copiar imagem selecionada",
        "Export region as PNG" => "Exportar região como PNG",
        "Save selected image…" => "Salvar imagem selecionada…",
        "Bookmark selection" => "Marcar seleção",
        "Bookmark this page" => "Marcar esta página",
        "Previous page" => "Página anterior",
        "Next page" => "Próxima página",
        "Fit to width" => "Ajustar à largura",
        "Fit page" => "Ajustar página",
        "Light pages" => "Páginas claras",
        "Dark pages" => "Páginas escuras",
        "Settings" => "Configurações",
        _ => default,
    }
}

pub fn command_description(locale: Locale, command: &str) -> &'static str {
    if locale == Locale::En {
        return crate::commands::description(command);
    }
    match command {
        "add_annot_to_highlight" => {
            "Adicionar ou editar uma nota no destaque que contém a seleção."
        }
        "add_annot_to_selected_highlight" => {
            "Adicionar ou editar uma nota no destaque selecionado."
        }
        "add_bookmark" => {
            "Adicionar um marcador na posição atual do documento com o texto digitado."
        }
        "add_highlight" => {
            "Adicionar o texto selecionado como destaque com o tipo do símbolo seguinte."
        }
        "add_highlight_with_current_type" => {
            "Adicionar um destaque com o tipo definido por set_select_highlight_type."
        }
        "close" => "Fechar o diálogo, menu ou pré-visualização atual.",
        "close_visual_mark" => "Sair do modo de régua de leitura (marca visual).",
        "close_window" => "Fechar a janela atual.",
        "collapse_toc" => "Recolher todos os ramos do sumário.",
        "command" => "Abrir a lista de todos os comandos do Omareader.",
        "context_menu" => "Abrir ações para o texto selecionado ou página atual.",
        "copy" => "Copiar o texto selecionado para a área de transferência.",
        "copy_image" => {
            "Copiar a área selecionada do documento como imagem PNG, ou arrastar uma área."
        }
        "cycle_layout" => "Alternar entre página única, duas páginas e layouts contínuos.",
        "delete_bookmark" => "Excluir o marcador mais próximo da posição atual.",
        "delete_highlight" => "Excluir o último destaque clicado.",
        "delete_portal" => "Excluir o portal mais próximo da posição atual.",
        "edit_selected_highlight" => "Editar o comentário anexado ao destaque selecionado.",
        "embed_annotations" => "Salvar um novo PDF contendo destaques e marcadores da biblioteca.",
        "enter_visual_mark_mode" => "Posicionar a régua de leitura no centro da tela.",
        "execute_command" => "Buscar e executar um comando do leitor.",
        "expand_toc" => "Expandir todos os ramos do sumário.",
        "export" => {
            "Salvar um backup JSON da biblioteca (posições, marcadores, destaques e portais)."
        }
        "export_image" => "Salvar a área selecionada do documento em um novo arquivo PNG.",
        "filter_settings" => "Buscar nas preferências suportadas do leitor.",
        "fit_to_page" => "Ajustar a página inteira dentro da janela.",
        "fit_to_page_height" => "Ajustar a página atual à altura da janela.",
        "fit_to_page_width" => "Ajustar a página atual à largura da janela.",
        "goto" => "Ir para o número de página informado (base 1).",
        "goto_beginning" => "Ir para o início do documento ou para a página informada no prefixo.",
        "goto_bookmark" => "Abrir a lista de marcadores do documento atual.",
        "goto_bookmark_g" => "Abrir a lista de marcadores de todos os documentos.",
        "goto_bottom_of_page" => "Ir para o fim da página atual.",
        "goto_end" => "Ir para o final do documento ou para a página informada no prefixo.",
        "goto_highlight" => "Abrir a lista de destaques do documento atual.",
        "goto_highlight_g" => "Abrir a lista de destaques de todos os documentos.",
        "goto_left" => "Ir para a borda esquerda da página atual.",
        "goto_mark" => "Ir para uma marca definida anteriormente com set_mark.",
        "goto_next_highlight" => "Ir para o próximo destaque no documento atual.",
        "goto_next_highlight_of_type" => "Ir para o próximo destaque do tipo informado.",
        "goto_overview" => "Ir para / criar um portal para o local exibido na pré-visualização.",
        "goto_page_with_page_number" => "Ir para o número de página digitado.",
        "goto_portal" => "Ir para o destino do portal mais próximo da posição atual.",
        "goto_prev_highlight" => "Ir para o destaque anterior no documento atual.",
        "goto_prev_highlight_of_type" => "Ir para o destaque anterior do tipo informado.",
        "goto_right" => "Ir para a borda direita da página atual.",
        "goto_selected_text" => "Ir para a posição do texto selecionado atual.",
        "goto_toc" => "Abrir o sumário.",
        "goto_top_of_page" => "Ir para o topo da página atual.",
        "help" => "Mostrar atalhos de teclado e comandos de leitura.",
        "import" => "Mesclar um backup JSON do Omareader na biblioteca atual.",
        "print" => "Imprimir o documento pela janela de impressão do sistema, com os destaques.",
        "toggle_presentation_mode" => {
            "Apresentar o documento em tela cheia, uma página por vez; Esc sai."
        }
        "import_annotations" => {
            "Importar destaques e notas do PDF para a biblioteca sem alterar o PDF."
        }
        "keys_user" => "Abrir o arquivo keys_user.config / prefs_user.config.",
        "layout_horizontal" => "Ler em faixa horizontal contínua de páginas.",
        "layout_menu" => "Escolher um layout de página.",
        "layout_single" => "Exibir uma página por vez.",
        "layout_spread" => "Exibir páginas consecutivas em pares.",
        "layout_vertical" => "Ler em faixa vertical contínua de páginas.",
        "move_down" => "Mover o documento para baixo.",
        "move_left" => "Mover o documento para a esquerda.",
        "move_right" => "Mover o documento para a direita.",
        "move_up" => "Mover o documento para cima.",
        "move_visual_mark_down" => "Mover a régua de leitura para baixo.",
        "move_visual_mark_next" => "Mover a régua de leitura para a próxima linha de texto.",
        "move_visual_mark_prev" => "Mover a régua de leitura para a linha de texto anterior.",
        "move_visual_mark_up" => "Mover a régua de leitura para cima.",
        "next_chapter" => "Ir para o próximo capítulo no documento atual.",
        "next_match" => "Ir para a próxima ocorrência da busca.",
        "next_page" => "Ir para a próxima página.",
        "next_state" => "Avançar no histórico de navegação.",
        "open" => "Abrir um PDF ou EPUB em outra aba ou janela.",
        "open_document" => "Abrir o seletor de arquivos para abrir um documento.",
        "open_path" => "Digitar o caminho de um documento para abrir.",
        "open_prev_doc" => "Escolher um documento aberto recentemente.",
        "overview" => "Pré-visualizar uma página sem sair da posição atual.",
        "overview_to_portal" => "Abrir a pré-visualização no portal mais próximo.",
        "portal" => "Definir origem ou destino para criar um portal entre posições.",
        "portal_to_overview" => "Ir para / criar um portal para a página em pré-visualização.",
        "prefs_user" => "Abrir o arquivo keys_user.config / prefs_user.config.",
        "prev_chapter" => "Ir para o capítulo anterior no documento atual.",
        "prev_state" => "Voltar no histórico de navegação.",
        "previous_match" => "Ir para a ocorrência anterior da busca.",
        "previous_page" => "Ir para a página anterior.",
        "quit" => "Sair do Omareader (fecha todas as janelas).",
        "recent" => "Escolher um documento aberto recentemente.",
        "regex_search" => "Buscar por expressão regular no documento.",
        "reload" => "Recarregar o documento atual.",
        "reload_config" => "Recarregar preferências e atalhos dos arquivos de configuração.",
        "reset_preferences" => "Restaurar preferências padrão preservando outras configurações.",
        "reset_zoom" => "Redefinir o zoom para 100%.",
        "screen_down" => "Avançar meia tela para baixo.",
        "screen_up" => "Voltar meia tela para cima.",
        "search" => "Buscar texto no documento.",
        "select_rect" => "Arrastar um retângulo nas páginas visíveis; Escape cancela.",
        "set_mark" => "Marcar a posição atual com o símbolo digitado.",
        "set_preference" => "Definir e salvar uma preferência suportada do leitor.",
        "set_select_highlight_type" => "Definir o tipo de destaque padrão.",
        "set_status_string" => "Definir uma mensagem na barra de status do Omareader.",
        "settings" => "Editar preferências do leitor.",
        "toggle_dark_mode" => "Alternar entre esquema de cores claro e escuro.",
        "toggle_fullscreen" => "Alternar modo de tela cheia.",
        "toggle_highlight" => "Mostrar ou ocultar destaques salvos no leitor.",
        "toggle_sidebar" => "Mostrar ou ocultar a barra lateral do documento.",
        "toggle_smooth_scroll_mode" => "Alternar rolagem suave.",
        "toggle_statusbar" => "Mostrar ou ocultar notificações da barra de status.",
        "toggle_visual_scroll" => "Alternar rolagem visual (roda do mouse move a régua).",
        "toggle_window_configuration" => "Alternar entre abrir documentos em abas ou janelas.",
        "visual_mark_under_cursor" => "Posicionar a régua de leitura sob o cursor do mouse.",
        "zoom_in" => "Aumentar o nível de zoom.",
        "zoom_in_cursor" => "Aumentar zoom na posição do cursor.",
        "zoom_out" => "Diminuir o nível de zoom.",
        "zoom_out_cursor" => "Diminuir zoom na posição do cursor.",
        _ => crate::commands::description(command),
    }
}

pub fn command_usage(locale: Locale, usage: &'static str) -> &'static str {
    if locale == Locale::En {
        return usage;
    }
    match usage {
        "PAGE" => "PÁGINA",
        "PATH" => "CAMINHO",
        "TEXT" => "TEXTO",
        "NAME" => "NOME",
        "COMMENT" => "COMENTÁRIO",
        "NAME VALUE" => "NOME VALOR",
        "LETTER" => "LETRA",
        _ => usage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_preference_parses_and_cycles() {
        assert_eq!(
            LanguagePreference::parse("auto").unwrap(),
            LanguagePreference::Auto
        );
        assert_eq!(
            LanguagePreference::parse("en").unwrap(),
            LanguagePreference::En
        );
        assert_eq!(
            LanguagePreference::parse("pt-br").unwrap(),
            LanguagePreference::PtBr
        );
        assert_eq!(
            LanguagePreference::parse("pt_BR").unwrap(),
            LanguagePreference::PtBr
        );
        assert!(LanguagePreference::parse("fr").is_err());

        assert_eq!(LanguagePreference::Auto.next(), LanguagePreference::En);
        assert_eq!(LanguagePreference::En.next(), LanguagePreference::PtBr);
        assert_eq!(LanguagePreference::PtBr.next(), LanguagePreference::Auto);
    }

    #[test]
    fn pt_br_translations_cover_settings_commands_and_context_menu() {
        assert_eq!(
            setting_title(Locale::PtBr, "language", "Language"),
            "Idioma"
        );
        for (section, _) in crate::settings::SECTIONS {
            assert_ne!(setting_section(Locale::PtBr, section), *section);
        }
        assert_eq!(
            layout_label(Locale::PtBr, LayoutMode::Spread),
            "Duas páginas"
        );
        assert_eq!(
            context_menu_label(Locale::PtBr, "Copy selection"),
            "Copiar seleção"
        );
        assert_ne!(
            command_description(Locale::PtBr, "settings"),
            command_description(Locale::En, "settings")
        );
        for command in crate::commands::COMMANDS {
            assert!(!command_description(Locale::PtBr, command).is_empty());
        }
    }
}
