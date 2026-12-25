//! Внутрисалонный экран (под потолком, поперёк вагона), нативно 1440×480.
//! Крупно станция, справа — далее/сообщение, внизу — сторона выхода или статус.

use super::bird::{self, Pose};
use super::gfx::*;
use super::mcd::*;
use crate::data::{Line, Side};
use crate::informer::{Info, Phase};
use macroquad::prelude::*;

pub const W_: f32 = 1440.0;
pub const H_: f32 = 480.0;
const BAND: f32 = 110.0;
const PANEL_X: f32 = 930.0;
const BAR_Y: f32 = 410.0;

pub fn render(f: &Fonts, line: &Line, s: &Info, t: f64, th: &Theme) {
    clear_background(th.bg);
    let lc = hex(s.line_color);
    let st = &line.stations[s.cur_st()];

    draw_rectangle(0.0, 0.0, BAND, BAR_Y, lc);
    text(f, s.badge, 22.0, 48.0, 26.0, W::S, WHITE);

    let x = 140.0;
    let label = match s.phase {
        Phase::Terminal => "Конечная",
        Phase::Dwell | Phase::Approach => "Станция",
        _ => "Следующая",
    };
    text(f, label, x, 50.0, 24.0, W::S, th.text);
    if s.phase == Phase::Dwell {
        let sec = s.dwell_left.ceil() as u32;
        let lw = measure(f, label, 24.0, W::S);
        text(f, &format!("{:02}:{:02}", sec / 60, sec % 60), x + lw + 14.0, 50.0, 21.0, W::M, th.sub);
    }
    text(f, &st.en, x, 112.0, 36.0, W::M, th.dim);
    let z = fit(f, st.ru, PANEL_X - x - 30.0, 66.0, W::B);
    text(f, st.ru, x, 176.0, z, W::B, th.text);

    let mut rows = transfer_rows(st, false);
    if !st.bus.is_empty() {
        rows.push(TRow { icons: vec![Icon::Bus], ru: st.bus.join(", "), en: String::new(), beige: false });
    }
    if let Some(l) = st.landmark {
        rows.push(TRow { icons: vec![Icon::Landmark], ru: l.to_string(), en: String::new(), beige: true });
    }
    draw_rows(f, &rows, x, 210.0, 1.3, th, 5);

    // правая панель
    draw_rectangle(PANEL_X, 0.0, W_ - PANEL_X, BAR_Y, th.panel);
    let px = PANEL_X + 34.0;
    let pw = W_ - px - 30.0;
    match s.phase {
        Phase::Terminal => {
            let mut y = 70.0;
            for l in wrap(f, "Конечная станция. Поезд дальше не идёт, просьба освободить вагоны", pw, 28.0, W::B) {
                text(f, &l, px, y, 28.0, W::B, th.sub);
                y += 36.0;
            }
            y += 10.0;
            for l in wrap(f, "This is the last stop. All passengers must leave the train", pw, 24.0, W::M) {
                text(f, &l, px, y, 24.0, W::M, th.dim);
                y += 30.0;
            }
        }
        _ => {
            // «Далее»: три следующие остановки вертикальной линией
            let nexts = s.stops_after(s.focus, 3);
            text(f, "Далее", px, 52.0, 22.0, W::S, th.sub);
            let lx = px + 10.0;
            if !nexts.is_empty() {
                let y0 = 92.0;
                let step = 100.0;
                draw_rectangle(lx - 4.0, y0, 8.0, step * (nexts.len() as f32 - 0.6), lc);
                for (i, &j) in nexts.iter().enumerate() {
                    let item = &s.items[j];
                    let n = &line.stations[item.st];
                    let y = y0 + i as f32 * step;
                    ring_stop(lx, y + 4.0, 1.0, lc, th);
                    let zz = fit(f, n.ru, pw - 120.0, 32.0, W::B);
                    text(f, n.ru, lx + 30.0, y + 14.0, zz, W::B, th.text);
                    text(f, &n.en, lx + 30.0, y + 40.0, 19.0, W::M, th.dim);
                    text_r(f, &format!("{} мин", item.eta_min), W_ - 30.0, y + 14.0, 22.0, W::M, th.sub);
                }
            } else {
                text(f, "Конечная", px, 110.0, 30.0, W::B, th.text);
            }
        }
    }

    // нижняя строка
    match s.phase {
        Phase::Closing | Phase::Running => bottom_bar(f, s, 0.0, W_, BAR_Y, H_ - BAR_Y, 1.2, th, t, false),
        Phase::Terminal => bottom_bar(f, s, 0.0, W_, BAR_Y, H_ - BAR_Y, 1.2, th, t, true),
        Phase::Dwell | Phase::Approach => exit_bar(f, s, th, t),
    }
}

/// «Doors open on the right | Выход на правую сторону →» с птичкой у нужного края.
fn exit_bar(f: &Fonts, s: &Info, th: &Theme, t: f64) {
    let (y, h) = (BAR_Y, H_ - BAR_Y);
    draw_rectangle(0.0, y, W_, h, th.bar);
    let (ru, en) = exit_words(s.exit_side);
    let base = y + h / 2.0 + 11.0;
    let size = 32.0;
    let rw = measure(f, ru, size, W::B);
    let ew = measure(f, en, 28.0, W::M);
    let total = ew + 40.0 + rw + 70.0;
    let x0 = (W_ - total) / 2.0;
    text(f, en, x0, base, 28.0, W::M, th.dim);
    text(f, ru, x0 + ew + 40.0, base, size, W::B, th.text);
    let ax = x0 + ew + 40.0 + rw + 16.0;
    arrow(if s.exit_side == Side::R { ax } else { ax + 44.0 }, y + h / 2.0, 44.0, s.exit_side, th.text, 5.0);
    let bx = if s.exit_side == Side::R { W_ - 70.0 } else { 70.0 };
    bird::draw(bx, y + h - 4.0, 86.0, Pose::Point(s.exit_side), t);
}
