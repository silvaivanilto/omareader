use crate::reader::{PreparedOpen, Reader, Startup};
use futures::{StreamExt, channel::mpsc};
use gpui::{prelude::*, *};
use omareader::{config::Config, ipc::Request, state::Library};
use std::path::PathBuf;

pub const TAB_BAR_HEIGHT: f32 = 32.;

pub struct Workspace {
    tabs: Vec<Entity<Reader>>,
    active: usize,
    library: PathBuf,
    config: PathBuf,
    opens: mpsc::UnboundedSender<Request>,
}

pub fn open_window(
    library: PathBuf,
    config: PathBuf,
    requests: Vec<Request>,
    cx: &mut App,
) -> WindowHandle<Workspace> {
    open_window_prepared(library, config, requests, None, cx)
}

pub fn open_window_prepared(
    library: PathBuf,
    config: PathBuf,
    requests: Vec<Request>,
    mut prepared: Option<PreparedOpen>,
    cx: &mut App,
) -> WindowHandle<Workspace> {
    let client_blur = omareader::appearance::Appearance::load().uses_client_blur();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1200.), px(900.)),
                cx,
            ))),
            window_background: if client_blur {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Opaque
            },
            titlebar: Some(TitlebarOptions {
                title: Some("Omareader".into()),
                ..Default::default()
            }),
            app_id: Some("omareader".into()),
            ..Default::default()
        },
        |window, cx| {
            cx.new(|cx| {
                let (opens, mut pending) = mpsc::unbounded();
                let mut workspace = Workspace {
                    tabs: vec![],
                    active: 0,
                    library,
                    config,
                    opens,
                };
                for request in requests {
                    if workspace.tabs.is_empty() {
                        workspace.add_prepared(request, prepared.take(), window, cx);
                    } else {
                        workspace.receive(request, window, cx);
                    }
                }
                if workspace.tabs.is_empty() {
                    workspace.add(Request::default(), window, cx);
                }
                // Documents a tab asks to open arrive here; wake only when one does.
                let handle = window.window_handle();
                cx.spawn(async move |this, cx| {
                    while let Some(request) = pending.next().await {
                        if handle
                            .update(cx, |_, window, cx| {
                                this.update(cx, |this, cx| this.receive(request, window, cx))
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .detach();
                workspace
            })
        },
    )
    .expect("Cannot open reader window")
}

impl Workspace {
    fn add(&mut self, request: Request, window: &mut Window, cx: &mut Context<Self>) {
        self.add_prepared(request, None, window, cx);
    }

    fn add_prepared(
        &mut self,
        request: Request,
        prepared: Option<PreparedOpen>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let config = Config::load(&self.config).unwrap_or_default();
        let reader = cx.new(|cx| {
            Reader::new(
                Startup {
                    library: Library::load(&self.library).unwrap_or_default(),
                    library_path: self.library.clone(),
                    config,
                    file: request.file,
                    page: request.page,
                    commands: request.commands,
                    prepared,
                },
                window,
                cx,
            )
        });
        reader.update(cx, |reader, _| reader.opens = Some(self.opens.clone()));
        cx.observe(&reader, |_, _, cx| cx.notify()).detach();
        self.tabs.push(reader);
        self.active = self.tabs.len() - 1;
        cx.notify();
    }

    pub fn receive(&mut self, request: Request, window: &mut Window, cx: &mut Context<Self>) {
        if request.file.is_none() {
            // Deliver directly to the active tab so IPC commands execute without timer latency.
            self.tabs[self.active]
                .update(cx, |reader, cx| reader.receive_request(request, window, cx));
        } else {
            let new_windows =
                Config::load(&self.config).is_ok_and(|c| c.value("open_in_new_windows") == "1");
            let empty = self.tabs.len() == 1 && self.tabs[0].read(cx).is_empty();
            if empty {
                self.tabs[0].update(cx, |reader, cx| reader.receive_request(request, window, cx));
            } else if new_windows {
                open_window(self.library.clone(), self.config.clone(), vec![request], cx);
                return;
            } else {
                self.add(request, window, cx);
            }
            window.activate_window();
        }
        cx.notify();
    }

    fn close_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            window.remove_window();
        } else {
            if index < self.active {
                self.active -= 1;
            } else if self.active >= self.tabs.len() {
                self.active = self.tabs.len() - 1;
            }
            self.tabs[self.active].read(cx).focus_tab(window);
        }
        cx.notify();
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.tabs.is_empty() {
            return div().into_any_element();
        }
        let show_tabs = self.tabs.len() > 1 && !self.tabs[self.active].read(cx).presenting();
        let tab_bar_height = if show_tabs { TAB_BAR_HEIGHT } else { 0. };
        self.tabs[self.active].update(cx, |reader, _| reader.set_tab_bar_height(tab_bar_height));
        let active_reader = self.tabs[self.active].read(cx);
        let (theme, font_size) = active_reader.ui_appearance();
        let theme = theme.clone();
        let strings = active_reader.ui_strings();
        let new_tab_tooltip = strings.new_tab_tooltip;
        let close_tab_tooltip = strings.close_tab_tooltip;

        let tab_strip = if show_tabs {
            let viewport_width = f32::from(window.viewport_size().width).max(240.);
            let titles: Vec<String> = self
                .tabs
                .iter()
                .map(|reader| reader.read(cx).tab_title())
                .collect();
            let widths =
                omareader::layout::tab_widths(&titles, (viewport_width - 36.).max(200.), font_size);
            let close_radius = theme.corner_radius(4.);
            let surface_bg = rgba(theme.chrome_rgba(theme.panel));
            let divider = rgba(theme.divider_rgba());
            let hover_bg = rgba(theme.menu_hover_rgba());
            let close_hover_bg = rgba(theme.control_active_rgba());
            let mut bar = div()
                .id("document-tabs")
                .w_full()
                .overflow_x_scroll()
                .flex()
                .items_center()
                .h(px(TAB_BAR_HEIGHT))
                .bg(surface_bg)
                .border_b_1()
                .border_color(divider)
                .text_color(rgb(theme.foreground));
            for (index, (title, tab_width)) in titles.into_iter().zip(widths).enumerate() {
                let active = index == self.active;
                let foreground = theme.foreground;
                let bright_foreground = theme.bright_foreground;
                let muted = theme.muted;
                let accent = theme.accent;
                let tooltip_title = title.clone();
                bar = bar.child(
                    div()
                        .id(("tab", index))
                        .relative()
                        .w(px(tab_width))
                        .h_full()
                        .flex_shrink_0()
                        .min_w_0()
                        .flex()
                        .gap_2()
                        .pl_3()
                        .pr_2()
                        .items_center()
                        .cursor_pointer()
                        .border_r_1()
                        .border_color(divider)
                        .when(active, |tab| {
                            tab.font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(bright_foreground))
                        })
                        .when(!active, |tab| {
                            tab.text_color(rgb(muted))
                                .hover(move |style| style.bg(hover_bg).text_color(rgb(foreground)))
                        })
                        .tooltip(crate::helper::tooltip_hint(tooltip_title, theme.clone()))
                        .child(div().flex_1().min_w_0().truncate().text_xs().child(title))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.active = index;
                            this.tabs[index].read(cx).focus_tab(window);
                            cx.notify();
                        }))
                        .on_mouse_down(
                            MouseButton::Middle,
                            cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.close_tab(index, window, cx);
                            }),
                        )
                        .child(
                            div()
                                .id(("close-tab", index))
                                .flex_shrink_0()
                                .size(px(18.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(close_radius))
                                .text_color(rgb(muted))
                                .hover(move |style| {
                                    style.bg(close_hover_bg).text_color(rgb(bright_foreground))
                                })
                                .tooltip(crate::helper::tooltip_hint(
                                    close_tab_tooltip,
                                    theme.clone(),
                                ))
                                .child(
                                    svg()
                                        .path("icons/x.svg")
                                        .size(px(11.))
                                        .text_color(rgb(if active { foreground } else { muted })),
                                )
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.close_tab(index, window, cx);
                                })),
                        )
                        .when(active, |tab| {
                            tab.child(
                                div()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .bottom_0()
                                    .h(px(2.))
                                    .bg(rgb(accent)),
                            )
                        }),
                );
            }
            let muted = theme.muted;
            let bright_foreground = theme.bright_foreground;
            bar = bar
                .child(
                    div()
                        .id("new-tab")
                        .flex_shrink_0()
                        .size(px(TAB_BAR_HEIGHT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(rgb(muted))
                        .hover(move |style| style.bg(hover_bg).text_color(rgb(bright_foreground)))
                        .tooltip(crate::helper::tooltip_hint(new_tab_tooltip, theme.clone()))
                        .child(
                            svg()
                                .path("icons/plus.svg")
                                .size(px(13.))
                                .text_color(rgb(muted)),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.add(Request::default(), window, cx);
                        })),
                )
                .child(div().flex_1().h_full());
            Some(bar)
        } else {
            None
        };

        div()
            .size_full()
            .bg(rgba(theme.chrome_rgba(theme.panel)))
            .font_family(theme.font.clone())
            .text_size(px(font_size))
            .flex()
            .flex_col()
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.control && event.keystroke.key == "tab" {
                    let step = if event.keystroke.modifiers.shift {
                        this.tabs.len() - 1
                    } else {
                        1
                    };
                    this.active = (this.active + step) % this.tabs.len();
                    this.tabs[this.active].read(cx).focus_tab(window);
                    cx.stop_propagation();
                    cx.notify();
                } else if event.keystroke.modifiers.control && event.keystroke.key == "t" {
                    this.add(Request::default(), window, cx);
                    cx.stop_propagation();
                } else if event.keystroke.modifiers.control && event.keystroke.key == "w" {
                    let active = this.active;
                    this.close_tab(active, window, cx);
                    cx.stop_propagation();
                } else if event.keystroke.modifiers.alt
                    && !event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.shift
                    && event.keystroke.key.len() == 1
                    && let Some(digit) = event.keystroke.key.chars().next()
                    && ('1'..='9').contains(&digit)
                {
                    let index = if digit == '9' {
                        this.tabs.len() - 1
                    } else {
                        ((digit as usize) - ('1' as usize)).min(this.tabs.len() - 1)
                    };
                    this.active = index;
                    this.tabs[this.active].read(cx).focus_tab(window);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .when_some(tab_strip, |view, bar| view.child(bar))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(self.tabs[self.active].clone()),
            )
            .into_any_element()
    }
}
