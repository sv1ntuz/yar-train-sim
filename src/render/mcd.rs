//! Общие элементы стиля МЦД: пересадки, кольца станций, маркер поезда, нижние строки, анимации.

use super::bird::{self, Pose};
use super::gfx::*;
use crate::data::{translit, Side, Station};
use crate::informer::{Info, Phase};
use macroquad::prelude::*;

pub const MARKER: u32 = 0x3c8dfa;
pub const RAIL_RED: u32 = 0xc8323c;
pub const BUS_BLUE: u32 = 0x2b7fe0;
pub const YELLOW_BAR: u32 = 0xfdd536;

pub const TIPS: &[(&str, &str)] = &[
    ("Разрешен провоз велосипедов", "Bicycles are allowed in the train"),
    ("Не забывайте свои вещи", "Do not leave your belongings"),
    ("Связь с машинистом — кнопка у дверей", "Emergency call button is near the doors"),
    ("Курение в поезде запрещено", "Smoking is prohibited"),
];

// ---------- анимации ----------

pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 }
}
/// Прогресс появления элемента с задержкой: 0..1.
pub fn appear(tm: f32, delay: f32, dur: f32) -> f32 {
    ease_out((tm - delay) / dur)
}
/// «Проявление» на сплошном фоне: накрываем область цветом фона с прозрачностью 1-a.
pub fn veil(x: f32, y: f32, w: f32, h: f32, a: f32, bg: Color) {
    if a < 0.999 {
        draw_rectangle(x, y, w, h, with_alpha(bg, 1.0 - a.clamp(0.0, 1.0)));
    }
}

/// Язык второстепенных подписей (плашки, «мин», дата) переключается RU ↔ EN.
pub fn lang_en(t: f64) -> bool {
    (t / 6.0) as i64 % 3 == 2
}

pub fn eta_label(min: u32, en: bool) -> String {
    if en { format!("{min} min") } else { format!("{min} мин") }
}

pub fn district_label(d: &str, en: bool) -> String {
    if en {
        translit(&d.replace("р-н", "район").replace("г. ", "")).to_uppercase()
    } else {
        d.to_uppercase()
    }
}

// ---------- пересадки ----------

pub enum Icon {
    Metro(&'static str),
    Rail,
    Aero,
    Bus,
    Landmark,
}

pub struct TRow {
    pub icons: Vec<Icon>,
    pub ru: String,
    pub en: String,
    pub beige: bool,
}

/// Строки пересадок. `split` — каждая линия метро отдельной строкой (экран «Станция»).
pub fn transfer_rows(st: &Station, split: bool) -> Vec<TRow> {
    let mut rows = vec![];
    for (lines, name) in &st.metro {
        if split {
            for l in lines {
                rows.push(TRow { icons: vec![Icon::Metro(l)], ru: name.to_string(), en: translit(name), beige: false });
            }
        } else {
            rows.push(TRow { icons: lines.iter().map(|l| Icon::Metro(l)).collect(), ru: name.to_string(), en: translit(name), beige: false });
        }
    }
    for (ru, en) in &st.rail {
        rows.push(TRow { icons: vec![Icon::Rail], ru: ru.to_string(), en: en.to_string(), beige: false });
    }
    rows
}

/// Вокзалы и аэроэкспресс — для правой колонки экрана «Станция».
pub fn rail_rows(st: &Station) -> Vec<TRow> {
    let mut rows: Vec<TRow> = st.rail.iter()
        .map(|(ru, en)| TRow { icons: vec![Icon::Rail], ru: ru.to_string(), en: en.to_string(), beige: false })
        .collect();
    rows.extend(st.aero.iter().map(|(ru, en)| TRow { icons: vec![Icon::Aero], ru: ru.to_string(), en: en.to_string(), beige: false }));
    rows
}

pub fn rows_width(f: &Fonts, rows: &[TRow], k: f32) -> f32 {
    rows.iter()
        .map(|r| r.icons.len() as f32 * 27.0 * k + 6.0 * k + measure(f, &r.ru, 17.0 * k, W::B).max(measure(f, &r.en, 12.0 * k, W::S)))
        .fold(0.0, f32::max)
}

/// Рисует строки от (x, y) — y = верх первой строки. Возвращает высоту.
pub fn draw_rows(f: &Fonts, rows: &[TRow], x: f32, y: f32, k: f32, th: &Theme, max_rows: usize) -> f32 {
    let step = 33.0 * k;
    for (i, r) in rows.iter().take(max_rows).enumerate() {
        let cy = y + i as f32 * step + 12.0 * k;
        let mut ix = x;
        for ic in &r.icons {
            let c = ix + 12.0 * k;
            match ic {
                Icon::Metro(l) => metro_dot(f, c, cy, 12.0 * k, l),
                Icon::Rail => train_icon(ix + 1.0 * k, cy - 11.0 * k, 22.0 * k, hex(RAIL_RED), th.bg),
                Icon::Aero => star_icon(c, cy, 11.0 * k, hex(RAIL_RED)),
                Icon::Bus => bus_icon(ix + 1.0 * k, cy - 10.0 * k, 22.0 * k, hex(BUS_BLUE), th.bg),
                Icon::Landmark => landmark_icon(ix + 2.0 * k, cy, 20.0 * k, th.landmark),
            }
            ix += 27.0 * k;
        }
        let tx = ix + 4.0 * k;
        let col = if r.beige { th.landmark } else { th.text };
        if r.en.is_empty() {
            text(f, &r.ru, tx, cy + 6.0 * k, 17.0 * k, W::B, col);
        } else {
            text(f, &r.ru, tx, cy + 3.0 * k, 17.0 * k, W::B, col);
            text(f, &r.en, tx, cy + 17.0 * k, 12.0 * k, W::S, th.dim);
        }
    }
    rows.len().min(max_rows) as f32 * step
}

pub fn star_icon(cx: f32, cy: f32, r: f32, c: Color) {
    let pts: Vec<Vec2> = (0..10)
        .map(|i| {
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            vec2(cx + a.cos() * rr, cy + a.sin() * rr)
        })
        .collect();
    for i in 0..10 {
        let (a, b) = (pts[i], pts[(i + 1) % 10]);
        draw_line(a.x, a.y, b.x, b.y, r * 0.16, c);
    }
}

// ---------- линия ----------

/// Кружок: станция с пересадками.
pub fn ring_stop(x: f32, y: f32, k: f32, lc: Color, th: &Theme) {
    draw_circle(x, y, 13.0 * k, lc);
    draw_circle(x, y, 8.5 * k, th.bg);
    draw_circle(x, y, 4.5 * k, lc);
}

/// «Ступенька»: станция без пересадок.
pub fn notch(x: f32, y: f32, k: f32, lc: Color, th: &Theme) {
    draw_rectangle(x - 6.0 * k, y - 4.0 * k, 12.0 * k, 8.0 * k, th.bg);
    draw_rectangle(x - 9.0 * k, y - 14.0 * k, 4.0 * k, 12.0 * k, lc);
    draw_rectangle(x + 5.0 * k, y - 14.0 * k, 4.0 * k, 12.0 * k, lc);
    draw_rectangle(x - 9.0 * k, y - 14.0 * k, 18.0 * k, 4.0 * k, lc);
}

/// Маркер пункта: кружок, если есть пересадки, иначе «ступенька».
pub fn stop_mark(st: &Station, x: f32, y: f32, k: f32, lc: Color, th: &Theme) {
    if st.metro.is_empty() && st.rail.is_empty() {
        notch(x, y, k, lc, th);
    } else {
        ring_stop(x, y, k, lc, th);
    }
}

/// Линия-«трубка»: цвет линии по краям, светлая середина.
pub fn route_line(x0: f32, x1: f32, y: f32, k: f32, lc: Color, th: &Theme) {
    if x1 <= x0 {
        return;
    }
    draw_rectangle(x0, y - 6.0 * k, x1 - x0, 12.0 * k, lc);
    let mid = if th.dark { hex(0xfdfdf6) } else { hex(0xfff4ff) };
    draw_rectangle(x0, y - 2.0 * k, x1 - x0, 4.0 * k, mid);
}

pub fn dotted_gap(x0: f32, x1: f32, y: f32, k: f32, lc: Color, th: &Theme) {
    draw_rectangle(x0, y - 7.0 * k, x1 - x0, 14.0 * k, th.bg);
    let mut x = x0 + 3.0 * k;
    while x < x1 - 3.0 * k {
        draw_rectangle(x, y - 5.0 * k, 3.5 * k, 3.5 * k, lc);
        draw_rectangle(x, y + 1.5 * k, 3.5 * k, 3.5 * k, lc);
        x += 8.0 * k;
    }
}

/// Упор конечной: «крючок» вверх.
pub fn end_cap(x: f32, y: f32, k: f32, lc: Color) {
    draw_rectangle(x - 10.0 * k, y - 20.0 * k, 10.0 * k, 26.0 * k, lc);
}

pub fn train_marker(x: f32, y: f32, k: f32, th: &Theme, t: f64) {
    let pulse = 0.5 + 0.5 * (t * 2.2).sin() as f32;
    let a = if th.dark { 0.14 } else { 0.10 };
    draw_circle(x, y, (44.0 + pulse * 8.0) * k, with_alpha(hex(MARKER), a * 0.6));
    draw_circle(x, y, 32.0 * k, with_alpha(hex(MARKER), a));
    let (tip, b, c, m) = (vec2(x + 18.0 * k, y), vec2(x - 15.0 * k, y - 14.0 * k), vec2(x - 15.0 * k, y + 14.0 * k), vec2(x - 6.0 * k, y));
    draw_triangle(tip, b, m, hex(0x5aa2ff));
    draw_triangle(tip, m, c, hex(0x1f63e6));
}

pub fn pill_width(f: &Fonts, label: &str, k: f32) -> f32 {
    measure_spaced(f, label, 13.0 * k, W::S, 1.6 * k) + 22.0 * k
}

/// Плашка района (подпись уже в нужном регистре/языке).
pub fn pill(f: &Fonts, label: &str, x: f32, y: f32, k: f32, th: &Theme) -> f32 {
    let w = pill_width(f, label, k);
    rrect(x, y, w, 24.0 * k, 12.0 * k, th.pill_bg);
    text_spaced(f, label, x + 11.0 * k, y + 17.0 * k, 13.0 * k, W::S, th.pill_text, 1.6 * k);
    w
}

pub fn exit_words(side: Side) -> (&'static str, &'static str) {
    match side {
        Side::L => ("Выход на левую сторону", "Doors open on the left"),
        Side::R => ("Выход на правую сторону", "Doors open on the right"),
    }
}

pub fn date_label(s: &Info, en: bool) -> String {
    use chrono::Datelike;
    if en {
        const M: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        format!("{} {}", M[s.clock.month0() as usize], s.clock.day())
    } else {
        date_ru(&s.clock)
    }
}

/// Нижняя строка: статус / выход / закрытие дверей. `compact` — только дата и время.
pub fn bottom_bar(f: &Fonts, s: &Info, x0: f32, x1: f32, y: f32, h: f32, k: f32, th: &Theme, t: f64, compact: bool) {
    let base = y + h / 2.0 + 8.0 * k;
    let time = s.clock.format("%-H:%M").to_string();
    let en = lang_en(t);

    // обычная строка статуса (под жёлтой строкой тоже — та выезжает поверх)
    draw_rectangle(x0, y, x1 - x0, h, th.bar);
    let tc = th.bar_text;
    if !compact {
        let mut x = x0 + 22.0 * k;
        speed_icon(x, y + h / 2.0 - 4.0 * k, 26.0 * k, tc);
        x += 36.0 * k;
        let v = format!("{:.0} км/ч", s.speed_kmh);
        text(f, &v, x, base, 24.0 * k, W::S, tc);
        x += measure(f, &v, 24.0 * k, W::S) + 34.0 * k;
        wagon_icon(x, y + h / 2.0, 26.0 * k, tc, th.bar);
        x += 40.0 * k;
        let ti = fmt_temp(s.temp_in);
        text(f, &ti, x, base, 24.0 * k, W::S, tc);
        x += measure(f, &ti, 24.0 * k, W::S) + 30.0 * k;
        cloud_icon(x, y + h / 2.0 - 3.0 * k, 26.0 * k, tc);
        x += 40.0 * k;
        text(f, &fmt_temp(s.temp_out), x, base, 24.0 * k, W::S, tc);

        if (x1 - x0) / k > 1500.0 {
            let (ru, en_t) = s.message.as_deref().map(|m| (m, "")).unwrap_or(TIPS[(t / 12.0) as usize % TIPS.len()]);
            let ix = x0 + (x1 - x0) * 0.32;
            info_icon(f, ix, y + h / 2.0, 12.0 * k, tc, th.bar);
            text(f, ru, ix + 22.0 * k, base, 24.0 * k, W::S, if s.message.is_some() { th.text } else { tc });
            let rw = measure(f, ru, 24.0 * k, W::S);
            text(f, en_t, ix + 22.0 * k + rw + 18.0 * k, base, 24.0 * k, W::S, th.dim);
        }
    }
    let tw = measure(f, &time, 26.0 * k, W::S);
    text(f, &time, x1 - 24.0 * k - tw, base, 26.0 * k, W::S, tc);
    text_r(f, &date_label(s, en), x1 - 54.0 * k - tw, base, 26.0 * k, W::S, tc);

    if compact {
        return;
    }
    match s.phase {
        Phase::Closing => {
            // жёлтая строка выезжает снизу
            let slide = ease_out(s.closing_elapsed / 0.35);
            let yy = y + h * (1.0 - slide);
            draw_rectangle(x0, yy, x1 - x0, h, hex(YELLOW_BAR));
            let base = yy + h / 2.0 + 8.0 * k;
            let mid = (x0 + x1) / 2.0;
            text_r(f, "Осторожно, двери закрываются", mid - 120.0 * k, base, 26.0 * k, W::B, hex(0x16130a));
            text(f, "Attention, the doors are closing", mid + 125.0 * k, base, 26.0 * k, W::S, hex(0x9a8730));
            // дверной проём: створки сходятся
            let dw = 150.0 * k;
            let (dx, dy, dh) = (mid - dw / 2.0, yy + 5.0 * k, h - 10.0 * k);
            let p = ease_in_out(s.closing_frac);
            let ink = hex(0x7a6a1a);
            draw_rectangle_lines(dx, dy, dw, dh, 2.0 * k, ink);
            let leaf = dw / 2.0 * (0.25 + 0.75 * p);
            draw_rectangle(dx + dw / 2.0 - leaf, dy, leaf, dh, with_alpha(ink, 0.25));
            draw_rectangle(dx + dw / 2.0, dy, leaf, dh, with_alpha(ink, 0.25));
            draw_rectangle_lines(dx + dw / 2.0 - leaf, dy, leaf, dh, 2.0 * k, ink);
            draw_rectangle_lines(dx + dw / 2.0, dy, leaf, dh, 2.0 * k, ink);
            // птичка впрыгивает справа и машет
            let hop = ease_out(s.closing_elapsed / 0.6);
            bird::draw(mid + 40.0 * k + (1.0 - hop) * 80.0 * k, yy + h - 3.0 * k, 78.0 * k, Pose::Flap, t);
            text_r(f, &time, x1 - 24.0 * k, base, 24.0 * k, W::S, hex(0x16130a));
        }
        Phase::Approach | Phase::Dwell => {
            let c = if th.dark { hex(0x3a3420) } else { hex(0xfff1bd) };
            draw_rectangle(x0, y, x1 - x0, h, c);
            let (ru, en) = exit_words(s.exit_side);
            let mid = (x0 + x1) / 2.0;
            text_r(f, en, mid - 70.0 * k, base, 24.0 * k, W::S, th.sub);
            let tw = measure(f, ru, 26.0 * k, W::B);
            text(f, ru, mid + 70.0 * k, base, 26.0 * k, W::B, th.text);
            arrow(mid + 80.0 * k + tw, y + h / 2.0, 30.0 * k, Side::R, th.text, 4.0 * k);
            bird::draw(mid, y + h - 4.0 * k, 70.0 * k, Pose::Point(s.exit_side), t);
            text_r(f, &time, x1 - 24.0 * k, base, 24.0 * k, W::S, th.bar_text);
        }
        _ => {}
    }
}
