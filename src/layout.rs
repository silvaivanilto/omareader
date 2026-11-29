use crate::document::Page;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutMode {
    #[default]
    Single,
    Spread,
    Horizontal,
    Vertical,
}
impl LayoutMode {
    pub const ALL: [Self; 4] = [Self::Single, Self::Spread, Self::Horizontal, Self::Vertical];
    pub fn name(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Spread => "spread",
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Single => "Single page",
            Self::Spread => "Two pages",
            Self::Horizontal => "Horizontal strip",
            Self::Vertical => "Vertical strip",
        }
    }
    pub fn parse(value: &str) -> anyhow::Result<Self> {
        match value.split_whitespace().next().unwrap_or("") {
            "single" | "one_page" => Ok(Self::Single),
            "spread" | "two_page" => Ok(Self::Spread),
            "horizontal" => Ok(Self::Horizontal),
            "vertical" => Ok(Self::Vertical),
            _ => anyhow::bail!("Expected single, spread, horizontal, or vertical"),
        }
    }
    pub fn continuous(self) -> bool {
        matches!(self, Self::Horizontal | Self::Vertical)
    }
    pub fn step(self) -> usize {
        if self == Self::Spread { 2 } else { 1 }
    }
    pub fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|m| *m == self).unwrap() + 1) % 4]
    }
}
#[derive(Clone, Copy, Debug)]
pub struct PageBox {
    pub page: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
#[derive(Clone, Debug)]
pub struct PageLayout {
    pub mode: LayoutMode,
    pub pages: Vec<PageBox>,
    pub width: f32,
    pub height: f32,
}
impl PageLayout {
    pub fn new(pages: &[Page], mode: LayoutMode, current: usize, width: f32, gap: f32) -> Self {
        let mut layout = Self {
            mode,
            pages: vec![],
            width: 0.,
            height: 0.,
        };
        if pages.is_empty() {
            return layout;
        }
        let current = current.min(pages.len() - 1);
        let indices: Box<dyn Iterator<Item = usize>> = match mode {
            LayoutMode::Single => Box::new(std::iter::once(current)),
            LayoutMode::Spread => Box::new(current / 2 * 2..(current / 2 * 2 + 2).min(pages.len())),
            _ => Box::new(0..pages.len()),
        };
        let strip_height = width * pages[0].height / pages[0].width;
        for index in indices {
            let page = &pages[index];
            let (w, h) = if mode == LayoutMode::Horizontal {
                (strip_height * page.width / page.height, strip_height)
            } else {
                (width, width * page.height / page.width)
            };
            let (x, y) = match mode {
                LayoutMode::Vertical => (0., layout.height),
                LayoutMode::Horizontal => (layout.width, 0.),
                LayoutMode::Spread => (
                    if layout.pages.is_empty() {
                        0.
                    } else {
                        width + gap
                    },
                    0.,
                ),
                LayoutMode::Single => (0., 0.),
            };
            layout.width = layout.width.max(x + w);
            layout.height = layout.height.max(y + h);
            layout.pages.push(PageBox {
                page: index,
                x,
                y,
                width: w,
                height: h,
            });
        }
        layout
    }
    pub fn origin(&self, page: usize) -> [f32; 2] {
        if !self.mode.continuous() {
            return [0., 0.];
        }
        self.pages
            .iter()
            .find(|p| p.page == page)
            .map(|p| [p.x, p.y])
            .unwrap_or_default()
    }
    pub fn visible(&self, x: f32, y: f32, width: f32, height: f32) -> Vec<PageBox> {
        let margin = if self.mode == LayoutMode::Horizontal {
            width * 0.5
        } else {
            height * 0.5
        };
        self.pages
            .iter()
            .copied()
            .filter(|p| {
                p.x + p.width >= x - margin
                    && p.x <= x + width + margin
                    && p.y + p.height >= y - margin
                    && p.y <= y + height + margin
            })
            .collect()
    }
    pub fn page_at(&self, position: f32) -> Option<usize> {
        if !self.mode.continuous() {
            return None;
        }
        self.pages
            .iter()
            .find(|p| {
                if self.mode == LayoutMode::Horizontal {
                    position < p.x + p.width
                } else {
                    position < p.y + p.height
                }
            })
            .or(self.pages.last())
            .map(|p| p.page)
    }
}

/// Compute dynamic tab widths that hug short titles, cap very long titles, and
/// compress wider tabs first (water-filling) to fit within `viewport_width`
/// down to a readable minimum before horizontal scrolling engages.
pub fn tab_widths<S: AsRef<str>>(titles: &[S], viewport_width: f32, font_size: f32) -> Vec<f32> {
    if titles.is_empty() {
        return vec![];
    }
    let scale = (font_size.clamp(10., 24.) / 13.).clamp(0.75, 2.0);
    let min_width = (76. * scale).round();
    let max_width = (260. * scale).round().max(min_width);
    let char_width = font_size.clamp(10., 24.) * 0.62;
    let chrome_padding = (46. * scale).round();

    let mut widths: Vec<f32> = titles
        .iter()
        .map(|title| {
            let chars = title.as_ref().chars().count() as f32;
            (chars * char_width + chrome_padding)
                .round()
                .clamp(min_width, max_width)
        })
        .collect();

    let budget = viewport_width.max(min_width);
    let total: f32 = widths.iter().sum();
    if total <= budget {
        return widths;
    }

    let n = widths.len() as f32;
    if n * min_width >= budget {
        widths.fill(min_width);
        return widths;
    }

    // Water-filling compression: find the cap `cap >= min_width` such that
    // `sum(w.min(cap)) == budget`, so short tabs remain untruncated while
    // longer tabs shrink evenly to fit the window.
    let mut low = min_width;
    let mut high = max_width;
    for _ in 0..24 {
        let mid = 0.5 * (low + high);
        let compressed: f32 = widths.iter().map(|w| w.min(mid)).sum();
        if compressed > budget {
            high = mid;
        } else {
            low = mid;
        }
    }
    let cap = low.floor().max(min_width);
    for w in &mut widths {
        *w = w.min(cap);
    }
    let mut remaining = (budget.floor() - widths.iter().sum::<f32>()).max(0.) as usize;
    for w in &mut widths {
        if remaining == 0 {
            break;
        }
        if (*w - cap).abs() < 0.5 && *w < max_width {
            *w += 1.;
            remaining -= 1;
        }
    }
    widths
}

/// Wrap a filename or card title cleanly onto at most two centered lines for a
/// monospace grid tile so long titles never clip from the left or right.
pub fn wrap_tile_title(text: &str, max_chars: usize) -> (String, Option<String>) {
    let max_chars = max_chars.max(4);
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return (text.to_string(), None);
    }
    // Prefer breaking at a word or separator boundary in the second half of line 1.
    let min_break = max_chars / 2;
    let break_pos = (min_break..=max_chars)
        .rev()
        .find(|&i| matches!(chars.get(i.saturating_sub(1)), Some(' ' | '-' | '_' | '.')));
    let split = break_pos.unwrap_or(max_chars);
    let line1: String = chars[..split].iter().collect();
    let line1 = line1.trim_end().to_string();
    let rest: Vec<char> = chars[split..]
        .iter()
        .copied()
        .skip_while(|c| *c == ' ')
        .collect();
    if rest.is_empty() {
        return (line1, None);
    }
    let line2 = if rest.len() <= max_chars {
        rest.into_iter().collect()
    } else {
        let mut s: String = rest[..max_chars.saturating_sub(1)].iter().collect();
        while matches!(s.chars().last(), Some(' ' | '.' | '-' | '_')) {
            s.pop();
        }
        s.push('…');
        s
    };
    (line1, Some(line2))
}

/// Truncate a single-line monospace subtitle on the right with an ellipsis.
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    let max_chars = max_chars.max(2);
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let mut s: String = chars[..max_chars - 1].iter().collect();
    while s.ends_with(' ') {
        s.pop();
    }
    s.push('…');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pages() -> Vec<Page> {
        [(600., 800.), (800., 600.), (600., 1000.)]
            .into_iter()
            .map(|(width, height)| Page {
                width,
                height,
                words: vec![].into(),
                links: vec![].into(),
            })
            .collect()
    }
    #[test]
    fn spread_pairs_and_odd_last_page() {
        let pages = pages();
        let first = PageLayout::new(&pages, LayoutMode::Spread, 1, 300., 16.);
        assert_eq!(
            first.pages.iter().map(|p| p.page).collect::<Vec<_>>(),
            [0, 1]
        );
        assert_eq!(first.width, 616.);
        let last = PageLayout::new(&pages, LayoutMode::Spread, 2, 300., 16.);
        assert_eq!(last.pages.len(), 1);
        assert_eq!(last.pages[0].page, 2);
    }
    #[test]
    fn strips_are_gapless_and_handle_mixed_page_sizes() {
        let p = pages();
        let vertical = PageLayout::new(&p, LayoutMode::Vertical, 0, 600., 16.);
        assert_eq!(vertical.pages[1].y, 800.);
        assert_eq!(vertical.pages[2].y, 1250.);
        assert_eq!(vertical.height, 2250.);
        let horizontal = PageLayout::new(&p, LayoutMode::Horizontal, 0, 600., 16.);
        assert_eq!(horizontal.pages[1].x, 600.);
        assert_eq!(horizontal.pages[1].height, 800.);
        assert!((horizontal.pages[2].x - 1666.6666).abs() < 0.01);
        assert_eq!(horizontal.page_at(700.), Some(1));
        assert_eq!(vertical.page_at(900.), Some(1));
        assert_eq!(vertical.origin(2), [0., 1250.]);
    }
    #[test]
    fn offscreen_pages_are_not_materialized() {
        let page = Page {
            width: 600.,
            height: 800.,
            words: vec![].into(),
            links: vec![].into(),
        };
        let pages = vec![page; 1000];
        let layout = PageLayout::new(&pages, LayoutMode::Vertical, 0, 600., 0.);
        let visible = layout.visible(0., 400000., 700., 900.);
        assert!(visible.len() < 5);
        assert!(visible.iter().any(|p| p.page == 500));
    }
    #[test]
    fn dynamic_tab_widths_adapt_to_titles_and_compress_within_viewport() {
        let few = tab_widths(
            &[
                "a.pdf",
                "reading-lab.pdf",
                "very-long-research-paper-title-2026-edition.pdf",
            ],
            1200.,
            13.,
        );
        assert_eq!(few.len(), 3);
        assert!(few[0] < few[1] && few[1] < few[2]);
        assert!(few[0] >= 76. && few[2] <= 260.);

        // When space is tight, long tabs compress while short tabs keep their natural width.
        let mixed = tab_widths(
            &[
                "a.pdf",
                "very-long-research-paper-1.pdf",
                "very-long-research-paper-2.pdf",
                "very-long-research-paper-3.pdf",
            ],
            500.,
            13.,
        );
        assert_eq!(mixed[0], few[0]);
        assert!(mixed[1] < 260. && (mixed[1] - mixed[2]).abs() <= 1.);
        assert!(mixed.iter().sum::<f32>() <= 500.);

        // Extreme tab counts clamp at the minimum readable width.
        let crowded = tab_widths(&["document.pdf"; 20], 600., 13.);
        assert!(crowded.iter().all(|&w| w == 76.));
    }

    #[test]
    fn tile_titles_wrap_onto_two_lines_without_clipping_edges() {
        assert_eq!(wrap_tile_title("short.pdf", 22), ("short.pdf".into(), None));
        let (l1, l2) = wrap_tile_title("4ª VE - FISICA - 3° I-ITA - IVANILTON.pdf", 24);
        assert!(l1.chars().count() <= 24);
        assert!(l2.as_ref().unwrap().chars().count() <= 24);
        assert!(l1.starts_with("4ª VE"));

        let (h1, h2) = wrap_tile_title("82f702161665c596cd04da854333c693.pdf", 22);
        assert_eq!(h1, "82f702161665c596cd04da");
        assert_eq!(h2.as_deref(), Some("854333c693.pdf"));

        let (long1, long2) = wrap_tile_title(
            "Apostila Preparatória P1 - SEDUC Ceará 2026 - Revisão Completa Final.pdf",
            22,
        );
        assert!(long1.chars().count() <= 22);
        let second = long2.unwrap();
        assert!(second.chars().count() <= 22 && second.ends_with('…'));
        assert_eq!(
            truncate_chars("p. 32 · Material de estudo", 18),
            "p. 32 · Material…"
        );
    }
}
