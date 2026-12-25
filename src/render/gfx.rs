//! Общие примитивы отрисовки: шрифты, текст, скруглённые прямоугольники, пиктограммы.

use crate::data::{metro_color, Side};
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum W {
    /// Medium 500
    M,
    /// SemiBold 600
    S,
    /// ExtraBold 800
    B,
}

/// Текст рисуется своим движком: строка растеризуется fontdue в отдельную текстуру и кэшируется.
/// Атлас глифов macroquad не используется — при его росте у macroquad «ломаются» уже выведенные
/// глифы (чёрные прямоугольники вместо кириллицы).
pub struct Fonts {
    fonts: [fontdue::Font; 3],
    cache: RefCell<HashMap<(String, u16, W), Cached>>,
    adv: RefCell<HashMap<(char, u16, W), f32>>,
    frame: Cell<u64>,
}

struct Cached {
    tex: Texture2D,
    ascent: f32,
    used: u64,
}

impl Fonts {
    pub fn load() -> Fonts {
        let ld = |bytes: &[u8]| fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).expect("шрифт");
        Fonts {
            fonts: [
                ld(include_bytes!("../../assets/Inter-Medium.ttf")),
                ld(include_bytes!("../../assets/Inter-SemiBold.ttf")),
                ld(include_bytes!("../../assets/Inter-ExtraBold.ttf")),
            ],
            cache: RefCell::new(HashMap::new()),
            adv: RefCell::new(HashMap::new()),
            frame: Cell::new(0),
        }
    }

    fn font(&self, w: W) -> &fontdue::Font {
        &self.fonts[w as usize]
    }

    /// Вызывать раз в кадр: вытесняет давно не использованные строки.
    pub fn end_frame(&self) {
        let f = self.frame.get() + 1;
        self.frame.set(f);
        if f % 120 == 0 {
            self.cache.borrow_mut().retain(|_, c| f - c.used < 240);
        }
    }

    fn advance(&self, ch: char, px: u16, w: W) -> f32 {
        *self.adv.borrow_mut().entry((ch, px, w)).or_insert_with(|| self.font(w).metrics(ch, px as f32).advance_width)
    }

    fn width(&self, s: &str, px: u16, w: W) -> f32 {
        let font = self.font(w);
        let mut x = 0.0;
        let mut prev: Option<char> = None;
        for ch in s.chars() {
            if let Some(p) = prev {
                x += font.horizontal_kern(p, ch, px as f32).unwrap_or(0.0);
            }
            x += self.advance(ch, px, w);
            prev = Some(ch);
        }
        x
    }

    /// Текстура строки (белая, альфа = покрытие) и её ascent.
    fn get(&self, s: &str, px: u16, w: W) -> (Texture2D, f32) {
        let key = (s.to_string(), px, w);
        let frame = self.frame.get();
        if let Some(c) = self.cache.borrow_mut().get_mut(&key) {
            c.used = frame;
            return (c.tex.clone(), c.ascent);
        }
        let font = self.font(w);
        let lm = font.horizontal_line_metrics(px as f32).expect("метрики");
        let (asc, desc) = (lm.ascent.ceil(), lm.descent.floor());
        let width = (self.width(s, px, w).ceil() as usize + 4).max(1);
        let height = (asc - desc) as usize + 2;
        let mut buf = vec![0u8; width * height * 4];
        let mut pen = 1.0f32;
        let mut prev: Option<char> = None;
        for ch in s.chars() {
            if let Some(p) = prev {
                pen += font.horizontal_kern(p, ch, px as f32).unwrap_or(0.0);
            }
            let (m, bmp) = font.rasterize(ch, px as f32);
            let gx = (pen + m.xmin as f32).round() as i32;
            let gy = (asc as i32) - (m.height as i32 + m.ymin);
            for yy in 0..m.height {
                for xx in 0..m.width {
                    let (tx, ty) = (gx + xx as i32, gy + yy as i32);
                    if tx < 0 || ty < 0 || tx as usize >= width || ty as usize >= height {
                        continue;
                    }
                    let i = (ty as usize * width + tx as usize) * 4;
                    let a = bmp[yy * m.width + xx];
                    buf[i] = 255;
                    buf[i + 1] = 255;
                    buf[i + 2] = 255;
                    buf[i + 3] = buf[i + 3].max(a);
                }
            }
            pen += m.advance_width;
            prev = Some(ch);
        }
        let tex = Texture2D::from_rgba8(width as u16, height as u16, &buf);
        tex.set_filter(FilterMode::Linear);
        self.cache.borrow_mut().insert(key, Cached { tex: tex.clone(), ascent: asc, used: frame });
        (tex, asc)
    }
}

pub fn hex(c: u32) -> Color {
    Color::from_hex(c)
}

/// Кегль в целых пикселях (кэш строк по размеру).
pub fn q(size: f32) -> u16 {
    size.max(6.0).round() as u16
}

pub fn measure(f: &Fonts, s: &str, size: f32, w: W) -> f32 {
    f.width(s, q(size), w)
}

/// Текст: x — левый край, y — базовая линия.
pub fn text(f: &Fonts, s: &str, x: f32, y: f32, size: f32, w: W, c: Color) {
    if s.is_empty() {
        return;
    }
    let (tex, asc) = f.get(s, q(size), w);
    draw_texture(&tex, (x - 1.0).round(), (y - asc).round(), c);
}
pub fn text_c(f: &Fonts, s: &str, cx: f32, y: f32, size: f32, w: W, c: Color) {
    text(f, s, cx - measure(f, s, size, w) / 2.0, y, size, w, c);
}
pub fn text_r(f: &Fonts, s: &str, rx: f32, y: f32, size: f32, w: W, c: Color) {
    text(f, s, rx - measure(f, s, size, w), y, size, w, c);
}
/// Текст, повёрнутый вокруг точки (x, y) на базовой линии.
pub fn text_rot(f: &Fonts, s: &str, x: f32, y: f32, size: f32, w: W, c: Color, rot: f32) {
    if s.is_empty() {
        return;
    }
    let (tex, asc) = f.get(s, q(size), w);
    draw_texture_ex(&tex, x - 1.0, y - asc, c, DrawTextureParams { rotation: rot, pivot: Some(vec2(x, y)), ..Default::default() });
}
/// Подбирает размер, чтобы текст влез в max_w.
pub fn fit(f: &Fonts, s: &str, max_w: f32, size: f32, w: W) -> f32 {
    let mw = measure(f, s, size, w);
    if mw <= max_w {
        return size;
    }
    (size * max_w / mw).floor().max(8.0)
}

pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    // без перекрытий — чтобы полупрозрачные прямоугольники не темнели в углах
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    if r <= 0.0 {
        return;
    }
    let seg = 8;
    for (cx, cy, a0) in [(x + r, y + r, 180.0f32), (x + w - r, y + r, 270.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0)] {
        for i in 0..seg {
            let t0 = (a0 + 90.0 * i as f32 / seg as f32).to_radians();
            let t1 = (a0 + 90.0 * (i + 1) as f32 / seg as f32).to_radians();
            draw_triangle(vec2(cx, cy), vec2(cx + r * t0.cos(), cy + r * t0.sin()), vec2(cx + r * t1.cos(), cy + r * t1.sin()), c);
        }
    }
}

pub fn ring(x: f32, y: f32, r: f32, th: f32, c: Color) {
    draw_poly_lines(x, y, 48, r - th / 2.0, 0.0, th, c);
}

pub fn arrow(x: f32, y: f32, len: f32, dir: Side, c: Color, lw: f32) {
    let d = if dir == Side::L { -1.0 } else { 1.0 };
    let tip = x + d * len;
    let back = x + d * (len - len * 0.4);
    draw_line(x, y, tip, y, lw, c);
    draw_line(back, y - len * 0.4, tip + d * lw * 0.3, y + lw * 0.3, lw, c);
    draw_line(back, y + len * 0.4, tip + d * lw * 0.3, y - lw * 0.3, lw, c);
}

pub fn train_icon(x: f32, y: f32, s: f32, c: Color, bg: Color) {
    rrect(x + s * 0.18, y, s * 0.64, s * 0.78, s * 0.14, c);
    draw_rectangle(x + s * 0.27, y + s * 0.12, s * 0.46, s * 0.26, bg);
    draw_circle(x + s * 0.33, y + s * 0.6, s * 0.06, bg);
    draw_circle(x + s * 0.67, y + s * 0.6, s * 0.06, bg);
    draw_line(x + s * 0.3, y + s * 0.8, x + s * 0.18, y + s, s * 0.08, c);
    draw_line(x + s * 0.7, y + s * 0.8, x + s * 0.82, y + s, s * 0.08, c);
}

pub fn bus_icon(x: f32, y: f32, s: f32, c: Color, bg: Color) {
    rrect(x + s * 0.1, y, s * 0.8, s * 0.85, s * 0.12, c);
    draw_rectangle(x + s * 0.2, y + s * 0.12, s * 0.6, s * 0.32, bg);
    draw_rectangle(x + s * 0.18, y + s * 0.82, s * 0.16, s * 0.18, c);
    draw_rectangle(x + s * 0.66, y + s * 0.82, s * 0.16, s * 0.18, c);
}

/// Кружок линии метро с номером.
pub fn metro_dot(f: &Fonts, cx: f32, cy: f32, r: f32, line: &str) {
    draw_circle(cx, cy, r, hex(metro_color(line)));
    if line == "14" {
        ring(cx, cy, r, r * 0.3, hex(0xe42313));
    }
    let dark = matches!(line, "8" | "9" | "10" | "11" | "12" | "14");
    let fg = if dark { hex(0x222222) } else { WHITE };
    let size = r * 1.2;
    text_c(f, line, cx, cy + size * 0.36, size, W::B, fg);
}

pub fn fmt_temp(t: i32) -> String {
    let sign = if t > 0 { "+" } else if t < 0 { "−" } else { "" };
    format!("{sign}{}°", t.abs())
}

// ---------- стиль МЦД: темы, иконки строки статуса ----------

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color,
    pub text: Color,
    /// английские названия, второстепенное
    pub dim: Color,
    /// «N мин», подписи
    pub sub: Color,
    pub bar: Color,
    pub bar_text: Color,
    pub pill_bg: Color,
    pub pill_text: Color,
    pub panel: Color,
    pub landmark: Color,
}

impl Theme {
    pub fn light() -> Theme {
        Theme {
            dark: false, bg: hex(0xffffff), text: hex(0x111316), dim: hex(0xa6abb1), sub: hex(0x6d737a),
            bar: hex(0xe8eaed), bar_text: hex(0x666d75), pill_bg: hex(0xf1ecdc), pill_text: hex(0xab9d70),
            panel: hex(0xeef0f2), landmark: hex(0xb3a370),
        }
    }
    pub fn dark() -> Theme {
        Theme {
            dark: true, bg: hex(0x15171b), text: hex(0xf1f2f4), dim: hex(0x6b7179), sub: hex(0x9aa0a8),
            bar: hex(0x23262b), bar_text: hex(0x9aa0a8), pill_bg: hex(0x36322a), pill_text: hex(0xb9a978),
            panel: hex(0x1e2125), landmark: hex(0xb9a978),
        }
    }
}

pub fn with_alpha(mut c: Color, a: f32) -> Color {
    c.a = a;
    c
}

pub fn mix(a: Color, b: Color, k: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k)
}

/// Текст с разрядкой (для плашек районов). Возвращает ширину.
pub fn text_spaced(f: &Fonts, s: &str, x: f32, y: f32, size: f32, w: W, c: Color, sp: f32) -> f32 {
    let mut cx = x;
    let mut buf = [0u8; 4];
    for ch in s.chars() {
        let g = ch.encode_utf8(&mut buf);
        text(f, g, cx, y, size, w, c);
        cx += measure(f, g, size, w) + sp;
    }
    cx - x - sp
}
pub fn measure_spaced(f: &Fonts, s: &str, size: f32, w: W, sp: f32) -> f32 {
    let mut buf = [0u8; 4];
    s.chars().map(|ch| measure(f, ch.encode_utf8(&mut buf), size, w) + sp).sum::<f32>() - sp
}

/// Перенос по словам.
pub fn wrap(f: &Fonts, s: &str, max_w: f32, size: f32, w: W) -> Vec<String> {
    let mut lines = vec![];
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if measure(f, &cand, size, w) > max_w && !cur.is_empty() {
            lines.push(std::mem::replace(&mut cur, word.to_string()));
        } else {
            cur = cand;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Четырёхугольник по 4 точкам.
pub fn quad(a: Vec2, b: Vec2, c: Vec2, d: Vec2, col: Color) {
    draw_triangle(a, b, c, col);
    draw_triangle(a, c, d, col);
}

pub fn speed_icon(x: f32, cy: f32, s: f32, c: Color) {
    // полукруг спидометра со стрелкой
    let r = s * 0.5;
    let (cx, cyy) = (x + r, cy + r * 0.35);
    for i in 0..=12 {
        let a0 = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
        draw_line(cx + a0.cos() * r, cyy + a0.sin() * r, cx + a0.cos() * r * 0.55, cyy + a0.sin() * r * 0.55, s * 0.09, c);
    }
    draw_rectangle(cx - r, cyy - r * 0.05, 2.0 * r, r * 0.12, c);
    let a = std::f32::consts::PI * 1.7;
    draw_line(cx, cyy, cx + a.cos() * r * 0.8, cyy + a.sin() * r * 0.8, s * 0.1, c);
}

pub fn wagon_icon(x: f32, cy: f32, s: f32, c: Color, bg: Color) {
    rrect(x, cy - s * 0.3, s * 1.2, s * 0.5, s * 0.08, c);
    for i in 0..3 {
        draw_rectangle(x + s * (0.12 + i as f32 * 0.34), cy - s * 0.22, s * 0.24, s * 0.16, bg);
    }
    draw_circle(x + s * 0.25, cy + s * 0.25, s * 0.08, c);
    draw_circle(x + s * 0.95, cy + s * 0.25, s * 0.08, c);
}

pub fn cloud_icon(x: f32, cy: f32, s: f32, c: Color) {
    draw_circle(x + s * 0.35, cy + s * 0.05, s * 0.25, c);
    draw_circle(x + s * 0.7, cy - s * 0.05, s * 0.33, c);
    draw_circle(x + s * 1.0, cy + s * 0.08, s * 0.22, c);
    rrect(x + s * 0.12, cy + s * 0.02, s * 1.1, s * 0.3, s * 0.15, c);
}

pub fn info_icon(f: &Fonts, cx: f32, cy: f32, r: f32, c: Color, fg: Color) {
    draw_circle(cx, cy, r, c);
    text_c(f, "i", cx, cy + r * 0.45, r * 1.4, W::B, fg);
}

pub fn landmark_icon(x: f32, cy: f32, s: f32, c: Color) {
    draw_rectangle(x + s * 0.4, cy - s * 0.5, s * 0.2, s * 0.8, c);
    draw_circle(x + s * 0.5, cy - s * 0.55, s * 0.14, c);
    draw_rectangle(x + s * 0.15, cy + s * 0.3, s * 0.7, s * 0.15, c);
}

pub const MONTHS_GEN: [&str; 12] = [
    "января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря",
];

pub fn date_ru(d: &chrono::DateTime<chrono::Local>) -> String {
    use chrono::Datelike;
    format!("{} {}", d.day(), MONTHS_GEN[d.month0() as usize])
}

/// 1 станция, 2 станции, 5 станций
pub fn plural_st(n: usize) -> String {
    let w = match (n % 10, n % 100) {
        (1, x) if x != 11 => "станция",
        (2..=4, x) if !(12..=14).contains(&x) => "станции",
        _ => "станций",
    };
    format!("{n} {w}")
}
