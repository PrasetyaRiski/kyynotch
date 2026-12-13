use std::time::{Duration, Instant};

use chrono::{Datelike, Local, Timelike};
use eframe::egui;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind,
    Vec2,
};

use crate::theme::{palette, Palette, Theme};

pub const COLLAPSED_SIZE: Vec2 = vec2(260.0, 34.0);
pub const EXPANDED_SIZE: Vec2 = vec2(620.0, 460.0);

const HOVER_DELAY: Duration = Duration::from_millis(180);
const COLLAPSE_DELAY: Duration = Duration::from_millis(350);

const TABS: [&str; 8] = [
    "System", "Music", "Shelf", "AI", "Weather", "Notes", "Timer", "Settings",
];

pub struct KyynotchApp {
    expanded: bool,
    hover_started: Option<Instant>,
    collapse_started: Option<Instant>,
    positioned: bool,
    was_focused: bool,
    active_tab: usize,
    theme: Theme,
    battery: Option<u8>,
    battery_read: Option<Instant>,
}

impl KyynotchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::TRANSPARENT;
        visuals.window_fill = Color32::TRANSPARENT;
        cc.egui_ctx.set_visuals(visuals);

        Self {
            expanded: std::env::var_os("KYYNOTCH_START_EXPANDED").is_some(),
            hover_started: None,
            collapse_started: None,
            positioned: false,
            was_focused: false,
            active_tab: 0,
            theme: Theme::Apple,
            battery: None,
            battery_read: None,
        }
    }

    fn current_size(&self) -> Vec2 {
        if self.expanded {
            EXPANDED_SIZE
        } else {
            COLLAPSED_SIZE
        }
    }

    fn place(&self, ctx: &egui::Context, monitor: Vec2, size: Vec2) {
        let x = ((monitor.x - size.x) * 0.5).max(0.0);
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2(x, 0.0)));
    }

    fn apply_window(&self, ctx: &egui::Context, size: Vec2) {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        if let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) {
            self.place(ctx, monitor, size);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            egui::WindowLevel::AlwaysOnTop,
        ));
    }

    fn expand(&mut self, ctx: &egui::Context) {
        if self.expanded {
            return;
        }
        self.expanded = true;
        self.hover_started = None;
        self.collapse_started = None;
        self.was_focused = false;
        self.apply_window(ctx, EXPANDED_SIZE);
        ctx.request_repaint();
    }

    fn collapse(&mut self, ctx: &egui::Context) {
        if !self.expanded {
            return;
        }
        self.expanded = false;
        self.hover_started = None;
        self.collapse_started = None;
        self.apply_window(ctx, COLLAPSED_SIZE);
        ctx.request_repaint();
    }

    fn refresh_battery(&mut self, now: Instant) {
        let stale = self
            .battery_read
            .map_or(true, |t| now.duration_since(t) >= Duration::from_secs(60));
        if stale {
            self.battery = read_battery();
            self.battery_read = Some(now);
        }
    }
}

impl eframe::App for KyynotchApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        let now = Instant::now();
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let inside = pointer.is_some_and(|p| rect.contains(p));
        let clicked = ctx.input(|i| i.pointer.primary_clicked());

        if !self.positioned {
            if ctx.input(|i| i.viewport().monitor_size).is_some() {
                // Apply the window size/level once the surface exists. winit
                // sends the EWMH state before the WM has mapped the window,
                // so it has to be repeated after the first frame.
                self.apply_window(&ctx, self.current_size());
                self.positioned = true;
            }
        }

        self.refresh_battery(now);

        if !self.expanded {
            if inside {
                let started = *self.hover_started.get_or_insert(now);
                let elapsed = now.duration_since(started);
                if elapsed >= HOVER_DELAY {
                    self.expand(&ctx);
                } else {
                    ctx.request_repaint_after(HOVER_DELAY - elapsed);
                }
            } else {
                self.hover_started = None;
            }

            if inside && clicked {
                self.expand(&ctx);
            }
        } else {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.collapse(&ctx);
            }

            let focused = ctx.input(|i| i.viewport().focused).unwrap_or(true);
            if self.was_focused && !focused {
                self.collapse_started.get_or_insert(now);
            }
            self.was_focused = focused;

            if inside {
                self.collapse_started = None;
            } else {
                self.collapse_started.get_or_insert(now);
            }
            if let Some(started) = self.collapse_started {
                let elapsed = now.duration_since(started);
                if elapsed >= COLLAPSE_DELAY {
                    self.collapse(&ctx);
                } else {
                    ctx.request_repaint_after(COLLAPSE_DELAY - elapsed);
                }
            }

            if let Some(pt) = pointer {
                if clicked {
                    if close_rect(rect).contains(pt) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    } else if collapse_rect(rect).contains(pt) {
                        self.collapse(&ctx);
                    } else if let Some(idx) = tab_index_at(rect, pt) {
                        self.active_tab = idx;
                    }
                }
            }
        }

        if self.expanded {
            paint_expanded(
                ui.painter(),
                rect,
                self.active_tab,
                self.theme,
                pointer,
                self.battery,
            );
            ctx.request_repaint_after(Duration::from_secs(1));
        } else {
            paint_collapsed(ui.painter(), rect, self.theme, self.battery);
            let second = Local::now().second() as u64;
            let wait = Duration::from_secs(60 - second) + Duration::from_millis(20);
            ctx.request_repaint_after(wait);
        }
    }
}

fn paint_collapsed(painter: &Painter, rect: Rect, theme: Theme, battery: Option<u8>) {
    let p = palette(theme);
    let radius = CornerRadius {
        nw: 0,
        ne: 0,
        sw: 18,
        se: 18,
    };

    painter.rect_filled(rect, radius, p.bg);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );

    let cy = rect.center().y;
    let now = Local::now();

    painter.text(
        pos2(rect.center().x, cy),
        Align2::CENTER_CENTER,
        now.format("%H:%M").to_string(),
        FontId::proportional(17.0),
        p.text,
    );

    painter.text(
        pos2(rect.right() - 12.0, cy),
        Align2::RIGHT_CENTER,
        short_date(&now),
        FontId::proportional(11.5),
        p.muted,
    );

    if let Some(pct) = battery {
        let x = rect.left() + 12.0;
        draw_battery(painter, pos2(x, cy), pct, &p);
        painter.text(
            pos2(x + 27.0, cy),
            Align2::LEFT_CENTER,
            format!("{pct}%"),
            FontId::proportional(11.5),
            p.muted,
        );
    }
}

fn paint_expanded(
    painter: &Painter,
    rect: Rect,
    active_tab: usize,
    theme: Theme,
    pointer: Option<Pos2>,
    battery: Option<u8>,
) {
    let p = palette(theme);
    let radius = CornerRadius {
        nw: 0,
        ne: 0,
        sw: 24,
        se: 24,
    };
    painter.rect_filled(rect, radius, p.bg);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );

    let now = Local::now();
    painter.text(
        pos2(rect.left() + 20.0, rect.top() + 18.0),
        Align2::LEFT_TOP,
        now.format("%H:%M:%S").to_string(),
        FontId::proportional(21.0),
        p.text,
    );
    painter.text(
        pos2(rect.left() + 20.0, rect.top() + 45.0),
        Align2::LEFT_TOP,
        long_date(&now),
        FontId::proportional(11.5),
        p.muted,
    );

    paint_icon_button(
        painter,
        collapse_rect(rect),
        pointer,
        p.muted,
        p.track,
        IconGlyph::Collapse,
    );
    paint_icon_button(
        painter,
        close_rect(rect),
        pointer,
        p.muted,
        p.track,
        IconGlyph::Close,
    );

    let nav = nav_rect(rect);
    let tab_w = nav.width() / TABS.len() as f32;
    for (idx, label) in TABS.iter().enumerate() {
        let tr = Rect::from_min_size(
            pos2(nav.left() + idx as f32 * tab_w, nav.top()),
            vec2(tab_w, nav.height()),
        );
        let hovered = pointer.is_some_and(|pt| tr.contains(pt));
        let active = idx == active_tab;

        if hovered {
            painter.rect_filled(
                tr.shrink2(vec2(4.0, 5.0)),
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(255, 255, 255, 9),
            );
        }

        let color = if active {
            p.text
        } else if hovered {
            p.text.gamma_multiply(0.85)
        } else {
            p.muted
        };
        painter.text(
            tr.center(),
            Align2::CENTER_CENTER,
            *label,
            FontId::proportional(12.5),
            color,
        );

        if active {
            painter.rect_filled(
                Rect::from_min_size(
                    pos2(tr.left() + tab_w * 0.24, tr.bottom() - 2.0),
                    vec2(tab_w * 0.52, 2.0),
                ),
                CornerRadius::same(1),
                p.accent,
            );
        }
    }

    let body = body_rect(rect);
    painter.rect_filled(body, CornerRadius::same(16), p.card);
    painter.rect_stroke(
        body,
        CornerRadius::same(16),
        Stroke::new(1.0, p.card_border),
        StrokeKind::Inside,
    );

    if active_tab == 0 {
        paint_scaffold(painter, body, &p, battery);
    } else {
        painter.text(
            body.center(),
            Align2::CENTER_CENTER,
            format!("{} — fase berikutnya", TABS[active_tab]),
            FontId::proportional(13.0),
            p.muted,
        );
    }
}

fn paint_scaffold(painter: &Painter, body: Rect, p: &Palette, battery: Option<u8>) {
    let left = body.left() + 20.0;
    let mut y = body.top() + 20.0;

    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        "M0 · Native scaffold",
        FontId::proportional(15.0),
        p.text,
    );
    y += 26.0;
    painter.text(
        pos2(left, y),
        Align2::LEFT_TOP,
        "Fondasi native Rust berjalan. Modul fitur menyusul.",
        FontId::proportional(11.5),
        p.muted,
    );
    y += 30.0;

    let rows = [
        ("Renderer", "egui + glow (OpenGL)".to_string()),
        ("Window", "X11 · transparan · always-on-top".to_string()),
        (
            "Baterai",
            battery
                .map(|b| format!("{b}%"))
                .unwrap_or_else(|| "tidak terdeteksi".to_string()),
        ),
        (
            "Memori proses",
            rss_mb()
                .map(|m| format!("{m:.1} MB"))
                .unwrap_or_else(|| "—".to_string()),
        ),
        ("Status", "M0 selesai — lanjut M1".to_string()),
    ];

    for (label, value) in rows {
        painter.text(
            pos2(left, y),
            Align2::LEFT_TOP,
            label,
            FontId::proportional(11.5),
            p.muted,
        );
        painter.text(
            pos2(body.right() - 20.0, y),
            Align2::RIGHT_TOP,
            value,
            FontId::proportional(11.5),
            p.text,
        );
        y += 22.0;
    }
}

#[derive(Clone, Copy)]
enum IconGlyph {
    Close,
    Collapse,
}

fn paint_icon_button(
    painter: &Painter,
    rect: Rect,
    pointer: Option<Pos2>,
    color: Color32,
    hover_bg: Color32,
    glyph: IconGlyph,
) {
    let hovered = pointer.is_some_and(|p| rect.contains(p));
    if hovered {
        painter.rect_filled(rect, CornerRadius::same(8), hover_bg);
    }
    let c = rect.center();
    match glyph {
        IconGlyph::Close => {
            painter.line_segment(
                [pos2(c.x - 4.0, c.y - 4.0), pos2(c.x + 4.0, c.y + 4.0)],
                Stroke::new(1.5, color),
            );
            painter.line_segment(
                [pos2(c.x + 4.0, c.y - 4.0), pos2(c.x - 4.0, c.y + 4.0)],
                Stroke::new(1.5, color),
            );
        }
        IconGlyph::Collapse => {
            painter.line_segment(
                [pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)],
                Stroke::new(1.5, color),
            );
        }
    }
}

fn draw_battery(painter: &Painter, left_center: Pos2, pct: u8, p: &Palette) {
    let body = Rect::from_min_size(
        pos2(left_center.x, left_center.y - 5.0),
        vec2(18.0, 10.0),
    );
    painter.rect_stroke(
        body,
        CornerRadius::same(3),
        Stroke::new(1.0, p.muted),
        StrokeKind::Inside,
    );
    let inner_w = (body.width() - 4.0) * (pct.min(100) as f32 / 100.0);
    if inner_w > 0.5 {
        painter.rect_filled(
            Rect::from_min_size(
                pos2(body.left() + 2.0, body.top() + 2.0),
                vec2(inner_w, body.height() - 4.0),
            ),
            CornerRadius::same(1),
            if pct <= 20 { p.danger } else { p.text },
        );
    }
    painter.rect_filled(
        Rect::from_min_size(
            pos2(body.right() + 1.0, left_center.y - 2.0),
            vec2(2.0, 4.0),
        ),
        CornerRadius::same(1),
        p.muted,
    );
}

fn nav_rect(rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(rect.left() + 14.0, rect.top() + 66.0),
        pos2(rect.right() - 14.0, rect.top() + 98.0),
    )
}

fn tab_index_at(rect: Rect, pt: Pos2) -> Option<usize> {
    let nav = nav_rect(rect);
    if !nav.contains(pt) {
        return None;
    }
    let w = nav.width() / TABS.len() as f32;
    let idx = ((pt.x - nav.left()) / w).floor() as usize;
    (idx < TABS.len()).then_some(idx)
}

fn close_rect(rect: Rect) -> Rect {
    Rect::from_center_size(pos2(rect.right() - 24.0, rect.top() + 26.0), vec2(26.0, 26.0))
}

fn collapse_rect(rect: Rect) -> Rect {
    Rect::from_center_size(pos2(rect.right() - 56.0, rect.top() + 26.0), vec2(26.0, 26.0))
}

fn body_rect(rect: Rect) -> Rect {
    Rect::from_min_max(
        pos2(rect.left() + 14.0, rect.top() + 108.0),
        pos2(rect.right() - 14.0, rect.bottom() - 14.0),
    )
}

fn short_date(now: &chrono::DateTime<Local>) -> String {
    let names = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"];
    format!(
        "{} {}",
        names[now.weekday().num_days_from_sunday() as usize],
        now.day()
    )
}

fn long_date(now: &chrono::DateTime<Local>) -> String {
    let days = [
        "Minggu", "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu",
    ];
    let months = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    format!(
        "{}, {} {} {}",
        days[now.weekday().num_days_from_sunday() as usize],
        now.day(),
        months[(now.month0() as usize).min(11)],
        now.year()
    )
}

#[cfg(target_os = "linux")]
fn rss_mb() -> Option<f64> {
    let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
    let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    Some(pages as f64 * 4096.0 / (1024.0 * 1024.0))
}

#[cfg(not(target_os = "linux"))]
fn rss_mb() -> Option<f64> {
    None
}

#[cfg(target_os = "linux")]
fn read_battery() -> Option<u8> {
    let entries = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !(name.starts_with("BAT") || name.to_lowercase().contains("battery")) {
            continue;
        }
        if let Ok(capacity) = std::fs::read_to_string(entry.path().join("capacity")) {
            if let Ok(value) = capacity.trim().parse::<u8>() {
                return Some(value.min(100));
            }
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn read_battery() -> Option<u8> {
    None
}
