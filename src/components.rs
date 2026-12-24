//! Small themed components built on the same safe cell grid as application views.
use crate::text::Line;
use crate::widgets::paragraph::{Paragraph, Wrap};
use crate::{Canvas, Frame, Rect, Role, Viewport, center, plain};
use unicode_width::UnicodeWidthStr;

impl Canvas {
    /// Draw one line within a region.
    pub fn label(&mut self, area: Rect, text: &str, role: Role) {
        if area.height > 0 {
            self.text(area.x.into(), area.y.into(), area.width.into(), text, role);
        }
    }

    /// Render a value on the right of a property label.
    pub fn property(&mut self, area: Rect, label: &str, value: &str) {
        let w = area.width as usize;
        let n = plain(value).width().min(w);
        if area.height == 0 {
            return;
        }
        self.text(
            area.x.into(),
            area.y.into(),
            w.saturating_sub(n + 1),
            label,
            Role::Muted,
        );
        self.text(
            usize::from(area.x) + w - n,
            area.y.into(),
            n,
            value,
            Role::Body,
        );
    }

    /// Title strip for tabs, breadcrumbs or a toolbar. Returns hit regions.
    pub fn tabs(&mut self, area: Rect, labels: &[&str], selected: usize) -> Vec<Rect> {
        let area = area.intersection(self.area());
        let mut x = area.x;
        let mut regions = Vec::new();
        for (i, label) in labels.iter().enumerate() {
            if x >= area.right() || area.is_empty() {
                break;
            }
            let title = format!(" {} ", plain(label));
            let len = title.width().min((area.right() - x) as usize) as u16;
            let tab = Rect::new(x, area.y, len, 1);
            self.label(
                tab,
                &title,
                if i == selected {
                    Role::Focus
                } else {
                    Role::Muted
                },
            );
            regions.push(tab);
            x = x.saturating_add(len).saturating_add(1);
        }
        regions
    }

    /// Boolean setting with a textual indicator.
    pub fn toggle(&mut self, area: Rect, name: &str, enabled: bool, focused: bool) {
        self.label(
            area,
            &format!("[{}] {name}", if enabled { "x" } else { " " }),
            if focused { Role::Focus } else { Role::Body },
        );
    }

    /// Wrapped text with a safe Markdown subset for headings, bullets and fenced code.
    pub fn document(&mut self, area: Rect, text: &str, scroll: u16) {
        let mut code = false;
        let lines = text
            .lines()
            .filter_map(|raw| {
                if raw.starts_with("```") {
                    code = !code;
                    return None;
                }
                let (text, role) = if code {
                    (plain(raw), Role::Code)
                } else if raw.starts_with("# ") || raw.starts_with("## ") {
                    (
                        plain(raw.trim_start_matches('#').trim_start()),
                        Role::Accent,
                    )
                } else if let Some(rest) = raw.strip_prefix("- ") {
                    (format!("• {}", plain(rest)), Role::Body)
                } else {
                    (plain(raw), Role::Body)
                };
                Some(Line::styled(text, self.style(role)))
            })
            .collect::<Vec<_>>();
        self.widget(
            area,
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((scroll, 0)),
        );
    }

    /// Last samples, scaled to the largest visible sample.
    pub fn sparkline(&mut self, area: Rect, values: &[u64], role: Role) {
        let area = area.intersection(self.area());
        let values = &values[values.len().saturating_sub(area.width.into())..];
        let max = values.iter().copied().max().unwrap_or(1).max(1);
        let symbols = if self.design.ascii {
            " .:-=+*#@"
        } else {
            " ▁▂▃▄▅▆▇█"
        };
        // Scale in eighths of a cell before slicing into horizontal bands.
        // Widen first so even a counter at u64::MAX remains representable.
        let scale = u128::from(area.height) * 8;
        for y in 0..area.height {
            let base = u128::from(area.height - 1 - y) * 8;
            let text: String = values
                .iter()
                .map(|&v| {
                    let level = u128::from(v) * scale / u128::from(max);
                    let i = level.saturating_sub(base).min(8) as usize;
                    symbols.chars().nth(i).unwrap_or(' ')
                })
                .collect();
            self.label(Rect::new(area.x, area.y + y, area.width, 1), &text, role);
        }
    }

    /// A bounded centered overlay. The host owns focus and confirmation.
    pub fn dialog(&mut self, title: &str, body: &str, hint: &str) -> Rect {
        let area = center(self.area(), 60, 9);
        self.region(area, |modal| {
            let inner = modal.frame(
                modal.area(),
                Frame {
                    active: true,
                    footer: hint,
                    ..Frame::new(title)
                },
            );
            modal.document(inner, body, 0);
        });
        area
    }

    /// A proportional scrollbar for a viewport.
    pub fn scroll_track(&mut self, area: Rect, view: Viewport, len: usize) {
        let a = area.intersection(self.area());
        if a.is_empty() || len <= a.height.into() {
            return;
        }
        let h = usize::from(a.height);
        let count = (h * h / len).max(1);
        let start =
            (view.range(len, h).start as u128 * (h - count) as u128 / (len - h) as u128) as usize;
        for y in 0..h {
            let thumb = (start..start + count).contains(&y);
            let symbol = match (thumb, self.design.ascii) {
                (true, true) => "#",
                (false, true) => "|",
                (true, false) => "█",
                (false, false) => "│",
            };
            self.text(
                usize::from(a.right() - 1),
                usize::from(a.y) + y,
                1,
                symbol,
                if thumb { Role::Active } else { Role::Grid },
            );
        }
    }
}
