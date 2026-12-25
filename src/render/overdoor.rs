//! Наддверный экран в стиле МЦД (растянутый LCD ~1,5 м), нативно 1920×336.
//!
//! Режимы и порядок, как на макете: «Станция» (стоянка) → «Следующая» с цветной полосой
//! (после отправления, с панелью загрузки вагонов) → «Следующая» ↔ «Вся линия».
//! Переходы: «сплющивание» вправо (→ вся линия), складывание к линии (→ следующая),
//! шторка слева (→ станция), шторка справа (станция →), растворение.

use super::bird::{self, Pose};
use super::gfx::*;
use super::mcd::*;
use crate::data::{Line, Side, Station};
use crate::informer::{Info, Phase, Status};
use macroquad::prelude::*;
use std::f32::consts::PI;

pub const W_: f32 = 1920.0;
pub const H_: f32 = 336.0;
const LINE_Y: f32 = 157.0;
const BAR_Y: f32 = 290.0;
const BAR_H: f32 = H_ - BAR_Y;
const BAND: f32 = 130.0;
const LOAD_X: f32 = 1605.0;
const TRANS: f64 = 0.65;

const NEXT_DUR: f64 = 18.0;
const WHOLE_DUR: f64 = 8.0;
const DEPART_DUR: f64 = 20.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Next,
    Whole,
    Station,
    Depart,
}

#[derive(Clone, Copy, PartialEq)]
enum Trans {
    Fade,
    SquashRight,
    SquashDown(f32),
    WipeFromLeft,
    WipeFromRight,
}

/// Состояние экрана между кадрами (текущий режим, переход, снимок прошлого кадра).
pub struct Overdoor {
    mode: Mode,
    since: f64,
    trans: Option<(Trans, f64)>,
    snap: RenderTarget,
    /// куда идёт больше свободных мест (для панели загрузки)
    load_dir: Side,
    last_depart: f64,
}

impl Overdoor {
    pub fn new() -> Self {
        let snap = render_target(W_ as u32, H_ as u32);
        snap.texture.set_filter(FilterMode::Linear);
        Overdoor { mode: Mode::Next, since: 0.0, trans: None, snap, load_dir: Side::R, last_depart: -1.0 }
    }

    fn desired(&self, s: &Info, t: f64) -> Mode {
        match s.force_mode {
            Some("line") => return Mode::Whole,
            Some("station") => return Mode::Station,
            Some("next") => return Mode::Next,
            Some("depart") => return Mode::Depart,
            _ => {}
        }
        let tm = t - self.since;
        match s.phase {
            Phase::Dwell | Phase::Terminal => Mode::Station,
            Phase::Closing => Mode::Depart,
            Phase::Approach => Mode::Next,
            Phase::Running if s.since_depart < DEPART_DUR => Mode::Depart,
            Phase::Running => match self.mode {
                Mode::Next if tm > NEXT_DUR => Mode::Whole,
                Mode::Whole if tm > WHOLE_DUR => Mode::Next,
                Mode::Whole => Mode::Whole,
                _ => Mode::Next,
            },
        }
    }

    /// Рисует экран в `rt`.
    pub fn draw(&mut self, rt: &RenderTarget, f: &Fonts, line: &Line, s: &Info, t: f64, th: &Theme) {
        let want = self.desired(s, t);
        if self.since == 0.0 {
            // первый кадр: без перехода от «пустого» снимка
            self.mode = want;
            self.since = t;
        }
        if want != self.mode {
            // снимок уходящего кадра
            set_camera(&super::rt_camera(&self.snap, W_, H_));
            clear_background(th.bg);
            draw_texture_ex(&rt.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(W_, H_)), ..Default::default() });
            let kind = match (self.mode, want) {
                (Mode::Next, Mode::Whole) => Trans::SquashRight,
                (Mode::Whole, _) => Trans::SquashDown(232.0),
                (_, Mode::Station) => Trans::WipeFromLeft,
                (Mode::Station, _) => Trans::WipeFromRight,
                _ => Trans::Fade,
            };
            self.trans = Some((kind, t));
            self.mode = want;
            self.since = t;
        }
        // направление «свободнее» выбираем заново на каждом отправлении
        if s.since_depart < self.last_depart {
            self.load_dir = if (t * 1000.0) as i64 % 2 == 0 { Side::L } else { Side::R };
        }
        self.last_depart = s.since_depart;

        set_camera(&super::rt_camera(rt, W_, H_));
        clear_background(th.bg);
        let tm = (t - self.since) as f32;
        let prog = match self.mode {
            Mode::Next => tm / NEXT_DUR as f32,
            Mode::Whole => tm / WHOLE_DUR as f32,
            Mode::Station => tm / 25.0,
            Mode::Depart => (s.since_depart / DEPART_DUR) as f32,
        }
        .clamp(0.0, 1.0);
        match self.mode {
            Mode::Next => {
                next_mode(f, line, s, t, tm, th);
                bottom_bar(f, s, 0.0, W_, BAR_Y, BAR_H, 1.0, th, t, false);
            }
            Mode::Whole => {
                whole_mode(f, line, s, t, tm, th);
                bottom_bar(f, s, 0.0, W_, BAR_Y, BAR_H, 1.0, th, t, false);
            }
            Mode::Station => station_mode(f, line, s, t, tm, th),
            Mode::Depart => {
                depart_mode(f, line, s, t, tm, th, self.load_dir);
                bottom_bar(f, s, BAND, LOAD_X, BAR_Y, BAR_H, 1.0, th, t, false);
            }
        }
        // полоска прогресса показа
        let lc = hex(s.line_color);
        let on_band = matches!(self.mode, Mode::Station | Mode::Depart);
        draw_rectangle(0.0, 0.0, W_ * prog, 6.0, if on_band { mix(lc, WHITE, 0.35) } else { lc });

        // поверх — уходящий кадр
        if let Some((kind, t0)) = self.trans {
            let p = ((t - t0) / TRANS) as f32;
            if p >= 1.0 {
                self.trans = None;
            } else {
                draw_snapshot(&self.snap, kind, p);
            }
        }
        set_default_camera();
    }
}

fn draw_snapshot(snap: &RenderTarget, kind: Trans, p: f32) {
    let tex = &snap.texture;
    let e = ease_in_out(p);
    let full = |x: f32, y: f32, w: f32, h: f32, a: f32| {
        draw_texture_ex(tex, x, y, Color::new(1.0, 1.0, 1.0, a), DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
    };
    match kind {
        Trans::Fade => full(0.0, 0.0, W_, H_, 1.0 - e),
        Trans::SquashRight => {
            let w = W_ * (1.0 - e * 0.85);
            full(W_ - w, 0.0, w, H_, 1.0 - e);
        }
        Trans::SquashDown(ay) => {
            let h = H_ * (1.0 - e);
            full(0.0, ay * e, W_, h, 1.0 - e);
        }
        Trans::WipeFromLeft => {
            let x = W_ * e;
            draw_texture_ex(tex, x, 0.0, WHITE, DrawTextureParams {
                dest_size: Some(vec2(W_ - x, H_)),
                source: Some(Rect::new(x, 0.0, W_ - x, H_)),
                ..Default::default()
            });
        }
        Trans::WipeFromRight => {
            let x = W_ * (1.0 - e);
            draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams {
                dest_size: Some(vec2(x, H_)),
                source: Some(Rect::new(0.0, 0.0, x, H_)),
                ..Default::default()
            });
        }
    }
}

fn header(f: &Fonts, s: &Info, label: &str, th: &Theme) {
    text(f, s.badge, 20.0, 40.0, 22.0, W::S, hex(s.line_color));
    text(f, label, 121.0, 40.0, 20.0, W::S, th.text);
}

/// Остановочные пункты (без проследования) начиная с `from`.
fn stops_from(s: &Info, from: usize) -> Vec<usize> {
    (from..s.items.len()).filter(|&j| s.items[j].stop).collect()
}

fn col_width(f: &Fonts, st: &Station, big: bool, en: bool) -> f32 {
    let (ru, enz) = if big { (46.0, 30.0) } else { (27.0, 19.0) };
    let mut w = measure(f, st.ru, ru, W::B).max(measure(f, &st.en, enz, W::M));
    w = w.max(rows_width(f, &transfer_rows(st, false), 1.0));
    if let (Some(d), false) = (st.district, big) {
        w = w.max(pill_width(f, &district_label(d, en), 1.0));
    }
    w
}

/// Столбец станции: «N мин», плашка района, EN/RU, отметка на линии, пересадки.
fn draw_col(f: &Fonts, line: &Line, s: &Info, j: usize, x: f32, big: bool, th: &Theme, en: bool, show_eta: bool) {
    let item = &s.items[j];
    let st = &line.stations[item.st];
    if show_eta {
        text(f, &eta_label(item.eta_min, en), x, 40.0, 17.0, W::M, th.sub);
    }
    if let (Some(d), false) = (st.district, big) {
        pill(f, &district_label(d, en), x, 54.0, 1.0, th);
    }
    if big {
        text(f, &st.en, x, 90.0, 30.0, W::M, th.dim);
        let z = fit(f, st.ru, 620.0, 46.0, W::B);
        text(f, st.ru, x, 134.0, z, W::B, th.text);
    } else {
        text(f, &st.en, x, 102.0, 19.0, W::M, th.dim);
        text(f, st.ru, x, 130.0, 27.0, W::B, th.text);
    }
    stop_mark(st, x + 11.0, LINE_Y, 1.0, hex(s.line_color), th);
    draw_rows(f, &transfer_rows(st, false), x, LINE_Y + 22.0, 1.0, th, 3);
}

fn next_mode(f: &Fonts, line: &Line, s: &Info, t: f64, tm: f32, th: &Theme) {
    let lc = hex(s.line_color);
    let en = lang_en(t);
    let k = s.focus;
    let last = s.last();
    let is_term_next = k == last;
    header(f, s, if is_term_next { "Следующая — конечная" } else { "Следующая" }, th);

    let right = W_ - 30.0;
    let term = &line.stations[s.items[last].st];
    let term_w = measure(f, term.ru, 27.0, W::B).max(measure(f, &term.en, 19.0, W::M));
    let reserve = term_w + 210.0;
    let mut cols = vec![];
    let mut x = 121.0;
    if !is_term_next {
        for j in stops_from(s, k) {
            if j == last {
                break;
            }
            let w = col_width(f, &line.stations[s.items[j].st], j == k, en);
            if j != k && x + w > right - reserve {
                break;
            }
            cols.push((j, x, w));
            x += w + 46.0;
        }
    }
    let shown_last = cols.last().map_or(k, |c| c.0);
    let hidden = ((shown_last + 1)..last).filter(|&j| s.items[j].stop).count();

    route_line(0.0, right, LINE_Y, 1.0, lc, th);
    if hidden > 0 && !is_term_next {
        let g1 = right - term_w - 40.0;
        let g0 = (g1 - 110.0).max(x - 20.0);
        dotted_gap(g0, g1, LINE_Y, 1.0, lc, th);
        text_c(f, &plural_st(hidden), (g0 + g1) / 2.0, LINE_Y + 34.0, 16.0, W::S, th.sub);
    }
    end_cap(right, LINE_Y, 1.0, lc);

    for (i, &(j, x, w)) in cols.iter().enumerate() {
        draw_col(f, line, s, j, x, j == k, th, en, j != k);
        // столбцы проявляются по очереди слева направо
        veil(x - 6.0, 22.0, w + 30.0, BAR_Y - 22.0, appear(tm, 0.1 + i as f32 * 0.08, 0.35), th.bg);
    }
    if is_term_next {
        text(f, &term.en, 121.0, 90.0, 30.0, W::M, th.dim);
        text(f, term.ru, 121.0, 134.0, 46.0, W::B, th.text);
        stop_mark(term, 132.0, LINE_Y, 1.0, lc, th);
        draw_rows(f, &transfer_rows(term, false), 121.0, LINE_Y + 22.0, 1.0, th, 3);
    } else {
        let a = appear(tm, 0.1 + cols.len() as f32 * 0.08, 0.35);
        text_r(f, &eta_label(s.items[last].eta_min, en), right, 40.0, 17.0, W::M, th.sub);
        text_r(f, &term.en, right, 102.0, 19.0, W::M, th.dim);
        text_r(f, term.ru, right, 130.0, 27.0, W::B, th.text);
        text_r(f, if en { "Terminal" } else { "Конечная" }, right, LINE_Y + 34.0, 16.0, W::S, th.sub);
        veil(right - term_w - 10.0, 22.0, term_w + 12.0, LINE_Y - 30.0, a, th.bg);
    }
    train_marker(60.0, LINE_Y, 1.0, th, t);
}

/// Плашка, повёрнутая вместе с подписью.
fn rot_pill(f: &Fonts, label: &str, o: Vec2, rot: f32, k: f32, th: &Theme) {
    let u = vec2(rot.cos(), rot.sin());
    let n = vec2(-rot.sin(), rot.cos());
    let w = measure(f, label, 11.0 * k, W::S) + 14.0 * k;
    let p0 = o + n * 5.0 * k;
    let p1 = p0 + u * w;
    let p2 = p1 - n * 18.0 * k;
    let p3 = p0 - n * 18.0 * k;
    quad(p0, p1, p2, p3, th.pill_bg);
    let tp = o + u * 7.0 * k;
    text_rot(f, label, tp.x, tp.y, 11.0 * k, W::S, th.pill_text, rot);
}

fn whole_mode(f: &Fonts, line: &Line, s: &Info, t: f64, tm: f32, th: &Theme) {
    let lc = hex(s.line_color);
    let en = lang_en(t);
    let (a, b) = (&line.stations[s.items[0].st], &line.stations[s.terminal_st()]);
    let title = format!("{}—{}", a.ru, b.ru);
    header(f, s, &title, th);
    let tw = measure(f, &title, 20.0, W::S);
    text(f, &format!("{} — {}", a.en, b.en), 121.0 + tw + 24.0, 40.0, 20.0, W::M, th.dim);

    let n = s.items.len();
    let (x0, x1) = (60.0, W_ - 150.0);
    let y = 232.0;
    let xs: Vec<f32> = (0..n).map(|i| x0 + (x1 - x0) * i as f32 / (n - 1).max(1) as f32).collect();
    route_line(25.0, x1 + 20.0, y, 0.85, lc, th);
    end_cap(x1 + 20.0, y, 0.85, lc);

    let rot = -PI / 3.0;
    let (ru_size, en_size) = if n > 26 { (19.0, 13.0) } else { (22.0, 15.0) };
    for (i, item) in s.items.iter().enumerate() {
        let st = &line.stations[item.st];
        let x = xs[i];
        if !item.stop {
            draw_rectangle(x - 1.5, y - 12.0, 3.0, 10.0, th.dim);
            continue;
        }
        stop_mark(st, x, y, 0.8, lc, th);
        let passed = matches!(item.status, Status::Passed | Status::Missed);
        let cur = item.status == Status::Current;
        let ru_c = if passed { th.dim } else { th.text };
        let (ox, oy) = (x + 4.0, y - 22.0);
        let max_len = (oy - 56.0) / (-rot).sin();
        let rz = fit(f, st.ru, max_len, if cur { ru_size + 3.0 } else { ru_size }, W::B).max(15.0);
        text_rot(f, st.ru, ox, oy, rz, W::B, ru_c, rot);
        let off = ru_size * 0.95;
        let ez = fit(f, &st.en, max_len - off * 0.6, en_size, W::M).max(11.0);
        text_rot(f, &st.en, ox + off * rot.sin(), oy - off * rot.cos(), ez, W::M, th.dim, rot);
        if let Some(d) = st.district {
            let len = measure(f, st.ru, rz, W::B);
            let label = district_label(d, en);
            let pw = measure(f, &label, 11.0, W::S) + 14.0;
            if len + 10.0 + pw < max_len + 30.0 {
                let o = vec2(ox, oy) + vec2(rot.cos(), rot.sin()) * (len + 10.0);
                rot_pill(f, &label, o, rot, 1.0, th);
            }
        }
        let mut ty = y + 26.0;
        for (lines, _) in &st.metro {
            for l in lines {
                metro_dot(f, x, ty, 10.0, l);
                ty += 21.0;
            }
        }
        if !st.rail.is_empty() {
            train_icon(x - 9.0, ty - 9.0, 18.0, hex(RAIL_RED), th.bg);
        }
    }
    let i = s.train_idx.floor() as usize;
    let fr = (s.train_idx - i as f64) as f32;
    let mx = if i + 1 < n { xs[i] + (xs[i + 1] - xs[i]) * fr } else { xs[n - 1] };
    train_marker(mx, y, 0.75, th, t);

    // подписи проявляются волной слева направо
    let e = (W_ + 100.0) * appear(tm, 0.15, 0.9);
    veil(e, 50.0, W_ - e, BAR_Y - 50.0, 0.0, th.bg);
    for q in 0..8 {
        let xx = e - 80.0 + q as f32 * 10.0;
        veil(xx, 50.0, 10.0, BAR_Y - 50.0, 1.0 - (q as f32 + 1.0) / 9.0, th.bg);
    }
}

/// Поезд у платформы (вид сверху, по диагонали): въезжает по рельсам, затем «вытягивается» стрелка выхода.
fn train_at_platform(cx: f32, exit: Side, th: &Theme, tm: f32) {
    let d = vec2(0.42, 1.0).normalize();
    let p = vec2(d.y, -d.x);
    let c0 = vec2(cx, H_ / 2.0);
    let rail = if th.dark { hex(0x3a3f46) } else { hex(0xd8dce1) };
    let side = if exit == Side::R { 1.0 } else { -1.0 };
    // платформа со стороны выхода
    let (pa, pb) = (c0 + p * (side * 66.0) - d * 300.0, c0 + p * (side * 66.0) + d * 300.0);
    let (pc, pd) = (c0 + p * (side * 150.0) + d * 300.0, c0 + p * (side * 150.0) - d * 300.0);
    quad(pa, pb, pc, pd, if th.dark { hex(0x24282e) } else { hex(0xf2f3f5) });
    for off in [-48.0, -36.0, 36.0, 48.0] {
        let (a, b) = (c0 + p * off - d * 300.0, c0 + p * off + d * 300.0);
        draw_line(a.x, a.y, b.x, b.y, 2.0, rail);
    }
    // въезд: из-за верхнего края до остановки
    let arrive = ease_out((tm - 0.25) / 1.4);
    let shift = (1.0 - arrive) * -420.0;
    let half = 25.0;
    let (s0, s1) = (-520.0 + shift, 110.0 + shift);
    let body = if th.dark { hex(0xc9ced4) } else { hex(0xfbfbfc) };
    let outline = if th.dark { hex(0x8a9099) } else { hex(0xc3c8ce) };
    let q = |a: f32, b: f32, w0: f32, w1: f32| (c0 + d * a + p * w0, c0 + d * b + p * w0, c0 + d * b + p * w1, c0 + d * a + p * w1);
    let (a, b, c, e) = q(s0, s1, -half - 2.0, half + 2.0);
    quad(a, b, c, e, outline);
    let (a, b, c, e) = q(s0, s1, -half, half);
    quad(a, b, c, e, body);
    // красная кромка вдоль борта со стороны платформы
    let (a, b, c, e) = q(s0, s1 - 10.0, side * (half - 6.0), side * (half - 1.5));
    quad(a, b, c, e, hex(0xe0393e));
    // морда: красная, лобовое стекло
    let (a, b, c, e) = q(s1 - 24.0, s1, -half, half);
    quad(a, b, c, e, hex(0xe53935));
    let (a, b, c, e) = q(s1 - 16.0, s1 - 5.0, -half + 6.0, half - 6.0);
    quad(a, b, c, e, hex(0x22262c));
    for sk in [-330.0, -150.0] {
        let (a, b, c, e) = q(sk + shift, sk + shift + 3.0, -half, half);
        quad(a, b, c, e, outline);
    }
    // стрелка выхода от двери к платформе
    let grow = ease_out((tm - 1.5) / 0.5);
    if grow > 0.0 {
        let col = th.sub;
        let start = c0 + p * (side * 34.0) - d * 30.0;
        let len = 110.0 * grow;
        let dir = vec2(side, 0.0);
        let end = start + dir * len;
        draw_line(start.x, start.y, end.x, end.y, 2.5, col);
        draw_line(start.x, start.y + 12.0, end.x - dir.x * 10.0, end.y + 12.0, 2.5, col);
        draw_line(end.x, end.y, end.x - dir.x * 12.0, end.y - 10.0, 2.5, col);
        draw_line(end.x - dir.x * 10.0, end.y + 12.0, end.x - dir.x * 22.0, end.y + 22.0, 2.5, col);
    }
}

fn station_mode(f: &Fonts, line: &Line, s: &Info, t: f64, tm: f32, th: &Theme) {
    let lc = hex(s.line_color);
    let en = lang_en(t);
    let st = &line.stations[s.cur_st()];
    let x = 156.0;

    // поезд — под текстом
    train_at_platform(780.0, s.exit_side, th, tm);

    let label = if s.phase == Phase::Terminal { "Конечная" } else { "Станция" };
    text(f, label, x, 40.0, 20.0, W::S, th.text);
    if s.phase == Phase::Dwell {
        let lw = measure(f, label, 20.0, W::S);
        let sec = s.dwell_left.ceil() as u32;
        text(f, &format!("{:02}:{:02}", sec / 60, sec % 60), x + lw + 14.0, 40.0, 18.0, W::M, th.sub);
    }
    text(f, &st.en, x, 90.0, 30.0, W::M, th.dim);
    let z = fit(f, st.ru, 520.0, 46.0, W::B);
    text(f, st.ru, x, 134.0, z, W::B, th.text);
    veil(x - 4.0, 50.0, 540.0, 100.0, appear(tm, 0.2, 0.4), th.bg);

    // 1: метро по линиям; 2: автобусы, улица, достопримечательность
    let rows1: Vec<TRow> = transfer_rows(st, true).into_iter().filter(|r| matches!(r.icons[0], Icon::Metro(_))).collect();
    draw_rows(f, &rows1, x, 160.0, 1.1, th, 4);
    let col2 = x + rows_width(f, &rows1, 1.1).max(150.0) + 30.0;
    let mut y2 = 172.0;
    if let Some(b) = st.bus.first() {
        bus_icon(col2, y2 - 10.0, 22.0, hex(BUS_BLUE), th.bg);
        text(f, b, col2 + 30.0, y2 + 7.0, 19.0, W::B, th.text);
        y2 += 32.0;
    }
    if let Some(sx) = st.streets.first() {
        text(f, sx, col2, y2 + 7.0, 19.0, W::B, th.text);
        y2 += 32.0;
    }
    if let Some(l) = st.landmark {
        landmark_icon(col2, y2 + 1.0, 18.0, th.landmark);
        for (i, ln) in wrap(f, l, 230.0, 18.0, W::S).iter().enumerate() {
            text(f, ln, col2 + 22.0, y2 + 7.0 + i as f32 * 22.0, 18.0, W::S, th.landmark);
        }
    }
    veil(x - 4.0, 150.0, 540.0, H_ - 150.0, appear(tm, 0.5, 0.4), th.bg);

    // 3: вокзалы, аэроэкспресс; 4: остальные автобусы, улицы, удобства
    let c3 = 930.0;
    let rr = rail_rows(st);
    if s.phase == Phase::Terminal {
        for (i, l) in wrap(f, "Поезд дальше не идёт, просьба освободить вагоны", 300.0, 22.0, W::B).iter().enumerate() {
            text(f, l, c3, 90.0 + i as f32 * 28.0, 22.0, W::B, th.text);
        }
        for (i, l) in wrap(f, "This is the last stop. All passengers must leave the train", 300.0, 17.0, W::M).iter().enumerate() {
            text(f, l, c3, 186.0 + i as f32 * 22.0, 17.0, W::M, th.dim);
        }
    } else if !rr.is_empty() {
        draw_rows(f, &rr, c3, 100.0, 1.15, th, 3);
    } else {
        let (ru, enw) = exit_words(s.exit_side);
        for (i, l) in wrap(f, ru, 280.0, 24.0, W::B).iter().enumerate() {
            text(f, l, c3, 110.0 + i as f32 * 30.0, 24.0, W::B, th.text);
        }
        text(f, enw, c3, 186.0, 17.0, W::M, th.dim);
    }
    let c4 = 1275.0;
    let mut y4 = 112.0;
    if st.bus.len() > 1 {
        bus_icon(c4, y4 - 10.0, 22.0, hex(BUS_BLUE), th.bg);
        for b in &st.bus[1..] {
            text(f, b, c4 + 30.0, y4 + 7.0, 19.0, W::B, th.text);
            y4 += 26.0;
        }
        y4 += 8.0;
    }
    for sx in st.streets.iter().skip(1) {
        text(f, sx, c4, y4 + 7.0, 19.0, W::B, th.text);
        y4 += 26.0;
    }
    if !st.facilities.is_empty() {
        let mut fx = c4;
        for fac in &st.facilities {
            text(f, fac, fx, y4 + 14.0, 16.0, W::S, th.sub);
            fx += measure(f, fac, 16.0, W::S) + 22.0;
        }
    }
    veil(c3 - 10.0, 60.0, 1468.0 - c3, H_ - 60.0, appear(tm, 0.8, 0.5), th.bg);

    // серая панель: две следующие станции
    let px = 1468.0;
    draw_rectangle(px, 0.0, W_ - px, H_, th.panel);
    let nexts = s.stops_after(s.focus, 2);
    let mut thp = *th;
    thp.bg = th.panel;
    if !nexts.is_empty() {
        route_line(px, W_, LINE_Y, 1.0, lc, &thp);
        let mut cx = px + 28.0;
        for &j in &nexts {
            let item = &s.items[j];
            let n = &line.stations[item.st];
            text(f, &eta_label(item.eta_min, en), cx, 40.0, 17.0, W::M, th.sub);
            if let Some(d) = n.district {
                pill(f, &district_label(d, en), cx, 54.0, 0.9, th);
            }
            let zz = fit(f, n.ru, 200.0, 27.0, W::B);
            text(f, &n.en, cx, 102.0, 19.0, W::M, th.dim);
            text(f, n.ru, cx, 130.0, zz, W::B, th.text);
            stop_mark(n, cx + 11.0, LINE_Y, 1.0, lc, &thp);
            draw_rows(f, &transfer_rows(n, false), cx, LINE_Y + 22.0, 0.9, &thp, 3);
            cx += 215.0;
        }
    }
    let mut th2 = *th;
    th2.bar = th.panel;
    bottom_bar(f, s, px, W_, BAR_Y, BAR_H, 1.0, &th2, t, true);

    // цветная полоса выезжает слева
    let bw = BAND * appear(tm, 0.0, 0.35);
    draw_rectangle(0.0, 0.0, bw, H_, lc);
    if bw > 60.0 {
        text(f, s.badge, 20.0 - (BAND - bw), 40.0, 22.0, W::S, WHITE);
    }
}

/// «Следующая» после отправления: цветная полоса, подробно о следующей станции, далее — столбцы,
/// справа — панель загрузки вагонов с птичкой.
fn depart_mode(f: &Fonts, line: &Line, s: &Info, t: f64, tm: f32, th: &Theme, load_dir: Side) {
    let lc = hex(s.line_color);
    let en = lang_en(t);
    let k = s.focus;
    let st = &line.stations[s.items[k].st];
    draw_rectangle(0.0, 0.0, BAND, H_, lc);
    text(f, s.badge, 20.0, 40.0, 22.0, W::S, WHITE);

    let x = 156.0;
    text(f, "Следующая", x, 40.0, 20.0, W::S, th.text);
    let lw = measure(f, "Следующая", 20.0, W::S);
    text(f, &eta_label(s.items[k].eta_min, en), x + lw + 12.0, 40.0, 17.0, W::M, th.sub);
    text(f, &st.en, x, 90.0, 30.0, W::M, th.dim);
    let z = fit(f, st.ru, 400.0, 46.0, W::B);
    text(f, st.ru, x, 134.0, z, W::B, th.text);
    let rows1: Vec<TRow> = transfer_rows(st, true);
    draw_rows(f, &rows1, x, 160.0, 1.0, th, 4);
    let col2 = x + rows_width(f, &rows1, 1.0).max(120.0) + 26.0;
    let mut y2 = 170.0;
    if !st.bus.is_empty() {
        bus_icon(col2, y2 - 10.0, 20.0, hex(BUS_BLUE), th.bg);
        for b in &st.bus {
            text(f, b, col2 + 28.0, y2 + 6.0, 17.0, W::B, th.text);
            y2 += 22.0;
        }
        y2 += 6.0;
    }
    for sx in &st.streets {
        text(f, sx, col2, y2 + 6.0, 17.0, W::B, th.text);
        y2 += 22.0;
    }
    if let Some(l) = st.landmark {
        for (i, ln) in wrap(f, &format!("† {l}"), 220.0, 16.0, W::S).iter().enumerate() {
            let yy = y2 + 8.0 + i as f32 * 19.0;
            if yy < BAR_Y - 4.0 {
                text(f, ln, col2, yy, 16.0, W::S, th.landmark);
            }
        }
    }
    let left_w = 560.0;

    // столбцы следующих после неё
    let x0 = left_w + 20.0;
    route_line(left_w - 10.0, LOAD_X, LINE_Y, 1.0, lc, th);
    let mut cx = x0;
    for (i, j) in stops_from(s, k + 1).into_iter().enumerate() {
        if cx > LOAD_X {
            break;
        }
        let w = col_width(f, &line.stations[s.items[j].st], false, en);
        draw_col(f, line, s, j, cx, false, th, en, true);
        veil(cx - 6.0, 22.0, w + 30.0, BAR_Y - 22.0, appear(tm, 0.15 + i as f32 * 0.08, 0.35), th.bg);
        cx += w + 46.0;
    }

    // панель загрузки вагонов
    draw_rectangle(LOAD_X, 0.0, W_ - LOAD_X, H_, hex(0x6f7880));
    let px = LOAD_X + 22.0;
    let (ru, enw) = ("В следующем вагоне больше свободных мест", "Next car has more free seats");
    let mut yy = 42.0;
    for l in wrap(f, ru, W_ - px - 50.0, 22.0, W::B) {
        text(f, &l, px, yy, 22.0, W::B, WHITE);
        yy += 26.0;
    }
    for l in wrap(f, enw, W_ - px - 50.0, 20.0, W::M) {
        text(f, &l, px, yy + 2.0, 20.0, W::M, hex(0xc9d0d6));
        yy += 24.0;
    }
    arrow(W_ - 34.0 - if load_dir == Side::L { 18.0 } else { 0.0 }, 34.0, 18.0, load_dir, WHITE, 3.0);
    // контуры дверей и птичка, выглядывающая снизу
    let dc = hex(0x8c959c);
    for dx in [px, px + 75.0] {
        draw_rectangle_lines(dx, 240.0, 66.0, 110.0, 3.0, dc);
    }
    let pop = appear(tm, 0.9, 0.5);
    let bob = ((t * 2.0).sin() * 3.0) as f32;
    bird::draw(W_ - 95.0, H_ + 10.0 + (1.0 - pop) * 110.0 + bob, 120.0, Pose::Point(load_dir), t);
}
