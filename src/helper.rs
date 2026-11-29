use gpui::{prelude::*, *};
use std::sync::Arc;

pub struct Helper {
    pub image: Option<Arc<RenderImage>>,
    pub title: String,
    pub appearance: omareader::appearance::Appearance,
}

impl Render for Helper {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        window.set_window_title(&self.title);
        window.set_background_appearance(if self.appearance.uses_client_blur() {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Opaque
        });
        div()
            .id("portal-helper")
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgba(self.appearance.chrome_rgba(self.appearance.panel)))
            .text_color(rgb(self.appearance.foreground))
            .font_family(self.appearance.font.clone())
            .text_size(px(self.appearance.base_font_size))
            .child(
                div()
                    .h(px(40.))
                    .px(px(16.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(rgba(self.appearance.divider_rgba()))
                    .text_color(rgb(self.appearance.bright_foreground))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title.clone()),
            )
            .when_some(self.image.clone(), |view, image| {
                let image_size = image.size(0);
                let scale = ((f32::from(window.viewport_size().width) - 32.).max(1.)
                    / image_size.width.0.max(1) as f32)
                    .min(
                        (f32::from(window.viewport_size().height) - 72.).max(1.)
                            / image_size.height.0.max(1) as f32,
                    );
                view.child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p_4()
                        .child(
                            img(image)
                                .flex_shrink_0()
                                .w(px(image_size.width.0 as f32 * scale))
                                .h(px(image_size.height.0 as f32 * scale)),
                        ),
                )
            })
    }
}

pub struct Hint {
    pub label: SharedString,
    pub appearance: omareader::appearance::Appearance,
}

pub fn tooltip_hint(
    label: impl Into<SharedString>,
    appearance: omareader::appearance::Appearance,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    let label: SharedString = label.into();
    move |_, cx| {
        cx.new(|_| Hint {
            label: label.clone(),
            appearance: appearance.clone(),
        })
        .into()
    }
}

impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(10.))
            .py(px(6.))
            .rounded(px(self.appearance.surface_radius()))
            .border_1()
            .border_color(rgba(self.appearance.menu_border_rgba()))
            .bg(rgb(self.appearance.panel))
            .text_color(rgb(self.appearance.foreground))
            .font_family(self.appearance.font.clone())
            .text_size(px(11.))
            .child(self.label.clone())
    }
}
