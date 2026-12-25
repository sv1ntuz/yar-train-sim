//! 2D-сцена: «Иволга» на линии, вид сбоку. Камера следует за поездом, фон с параллаксом,
//! опоры контактной сети, платформы с табличками и пассажирами, день/ночь по часам симуляции.
//! Зритель смотрит на ПРАВЫЙ по ходу борт: двери анимируются, когда выход справа.

use super::gfx::*;
use super::ivolga::{self, Cam, Car, Kind, CAR_LEN, FLOOR, WIRE_H};
use crate::data::{Line, Side};
use crate::informer::Info;
use crate::sim::TrainSim;
use chrono::Timelike;
use macroquad::prelude::*;

pub const W_: f32 = 1920.0;
pub const H_: f32 = 480.0;
pub const CARS: usize = 7;
const PLATFORM_LEN: f32 = 230.0;
const MAST_STEP: f32 = 60.0;

pub struct Scene {
    pub rt: RenderTarget,
    /// пикселей на метр
    pub zoom: f32,
    /// 0 — голова, 1 — середина, 2 — хвост
    pub focus: u8,
    door: [f32; 2],
    cam_x: f32,
    last_sim: f64,
    /// сколько выходит на текущей станции (задаёт приложение)
    pub alight_now: usize,
    /// пассажиров в поезде (для подписи)
    pub onboard: usize,
}

pub fn hash01(i: i64) -> f32 {
    hash(i)
}

/// Сколько людей ждёт на платформе пункта k (детерминированно).
pub fn waiting_count(k: usize) -> usize {
    18 + (hash(k as i64 * 3) * 34.0) as usize
}

fn hash(i: i64) -> f32 {
    let mut x = (i as u64).wrapping_mul(0x9E3779B97F4A7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58476D1CE4E5B9);
    x ^= x >> 29;
    (x % 10_000) as f32 / 10_000.0
}

fn daylight(info: &Info) -> f32 {
    let h = info.clock.hour() as f32 + info.clock.minute() as f32 / 60.0;
    // светло 8–16, сумерки 6–8 и 16–18 (зима)
    if (8.0..16.0).contains(&h) {
        1.0
    } else if (6.0..8.0).contains(&h) {
        (h - 6.0) / 2.0
    } else if (16.0..18.0).contains(&h) {
        1.0 - (h - 16.0) / 2.0
    } else {
        0.0
    }
}

impl Scene {
    pub fn new() -> Self {
        let rt = render_target_msaa(W_ as u32, H_ as u32);
        rt.texture.set_filter(FilterMode::Linear);
        Scene { rt, zoom: 30.0, focus: 0, door: [0.0; 2], cam_x: f32::NAN, last_sim: 0.0, alight_now: 0, onboard: 0 }
    }

    pub fn draw(&mut self, f: &Fonts, sim: &TrainSim, info: &Info, t: f64, night_override: Option<f32>) {
        // анимация дверей идёт во времени симуляции (синхронно с ускорением)
        let first = self.cam_x.is_nan();
        let dts = (sim.sim_time - self.last_sim).clamp(0.0, 0.5) as f32;
        self.last_sim = sim.sim_time;
        for i in 0..2 {
            let open = sim.doors[i] && !(sim.closing > 0.0 && sim.closing < 2.4);
            let target = if open { 1.0 } else { 0.0 };
            let step = if first { 1.0 } else { dts / 1.8 };
            self.door[i] = if self.door[i] < target { (self.door[i] + step).min(target) } else { (self.door[i] - step).max(target) };
        }
        let lamp_blink = sim.closing > 0.0 && ((sim.closing * 3.0) as i64 % 2 == 0);

        let head = sim.pos as f32;
        let train_len = CARS as f32 * CAR_LEN;
        let ppm = self.zoom;
        let view_m = W_ / ppm;
        let target = match self.focus {
            0 => head - view_m * 0.72,
            1 => head - train_len / 2.0 - view_m * 0.5,
            _ => head - train_len - view_m * 0.2,
        };
        if self.cam_x.is_nan() || (target - self.cam_x).abs() > 300.0 {
            self.cam_x = target;
        }
        self.cam_x += (target - self.cam_x) * (dts * 4.0).min(1.0).max(0.08);
        let cam = Cam { x0: self.cam_x, ppm, rail_y: H_ * 0.8, w: W_ };
        let day = night_override.map(|n| 1.0 - n).unwrap_or_else(|| daylight(info));
        let night = 1.0 - day;
        let line = &sim.line;

        set_camera(&super::rt_camera(&self.rt, W_, H_));
        // --- небо ---
        let top = mix(hex(0x0b1424), hex(0x8fb8e0), day);
        let bot = mix(hex(0x1f2a3d), hex(0xdfe9f2), day);
        for i in 0..30 {
            let k = i as f32 / 29.0;
            draw_rectangle(0.0, cam.rail_y * k, W_, cam.rail_y / 29.0 + 1.0, mix(top, bot, k));
        }
        if night > 0.5 {
            for i in 0..80 {
                let sx = hash(i * 7) * W_;
                let sy = hash(i * 13) * cam.rail_y * 0.6;
                draw_circle(sx, sy, 1.2, Color::new(1.0, 1.0, 1.0, (night - 0.5) * 1.6 * hash(i)));
            }
        }

        // --- дальний план: лес и дома (параллакс 0.2) ---
        far_layer(&cam, day, 0.2);
        // --- средний план: деревья (параллакс 0.55) ---
        mid_layer(&cam, day, 0.55);

        // --- земля ---
        let ground = mix(hex(0x1d2419), hex(0x7d9160), day);
        draw_rectangle(0.0, cam.sy(-0.2), W_, H_, ground);
        draw_rectangle(0.0, cam.sy(0.05), W_, 0.5 * ppm, mix(hex(0x2a2826), hex(0x8a8178), day)); // балласт

        // --- платформы на дальней стороне (выход слева) и опоры ---
        for (k, st) in sim.stops.iter().enumerate() {
            if sim.exit_side(k) == Side::L {
                platform(&cam, f, line, st.st, st.pos as f32, false, day, info.line_color);
            }
        }
        let first = (cam.x0 / MAST_STEP).floor() as i64 - 1;
        for i in first..first + (view_m / MAST_STEP) as i64 + 3 {
            let mx = i as f32 * MAST_STEP;
            cam.rect(mx - 0.18, -0.3, mx + 0.18, 7.2, mix(hex(0x2a2e33), hex(0x7f868d), day));
            cam.rect(mx - 0.1, 6.6, mx + 2.6, 6.75, mix(hex(0x2a2e33), hex(0x7f868d), day));
            cam.line(mx + 2.4, 6.7, mx + 1.2, WIRE_H + 0.8, 0.05, mix(hex(0x2a2e33), hex(0x6f767d), day));
        }

        // --- путь: шпалы, рельс ---
        let sleeper = mix(hex(0x26221e), hex(0x6b5e52), day);
        let s0 = (cam.x0 / 0.6).floor() as i64;
        if ppm > 8.0 {
            for i in s0..s0 + (view_m / 0.6) as i64 + 2 {
                let x = i as f32 * 0.6;
                cam.rect(x, -0.05, x + 0.26, 0.08, sleeper);
            }
        }
        cam.rect(cam.x0, 0.06, cam.x0 + view_m, 0.18, mix(hex(0x3d4247), hex(0x9aa1a8), day));

        // --- знаки «Остановка первого вагона» ---
        for st in sim.stops.iter().filter(|s| s.stop) {
            let x = st.pos as f32 + 0.6;
            if cam.visible(x - 1.0, x + 1.0) {
                cam.rect(x - 0.04, 0.0, x + 0.04, 2.6, hex(0x5f666d));
                cam.rect(x - 0.32, 2.2, x + 0.32, 2.95, WHITE);
                cam.rect(x - 0.32, 2.2, x + 0.32, 2.3, hex(0xd62f2f));
                cam.rect(x - 0.32, 2.85, x + 0.32, 2.95, hex(0xd62f2f));
                cam.rect(x - 0.12, 2.42, x + 0.12, 2.72, hex(0x111111));
            }
        }

        // --- поезд ---
        let wheel_angle = -(sim.pos as f32) / 0.45;
        let accent = hex(info.line_color);
        let cars: Vec<Car> = (0..CARS)
            .map(|i| Car {
                x: head - (i + 1) as f32 * CAR_LEN,
                kind: if i == 0 { Kind::Head } else if i == CARS - 1 { Kind::Tail } else { Kind::Mid },
                index: i,
                door: self.door[1],
                door_lamp: lamp_blink,
                pantograph: i == 1 || i == CARS - 2,
                wheel_angle,
                night,
                accent,
            })
            .collect();
        // межвагонные переходы
        for i in 1..CARS {
            let jx = head - i as f32 * CAR_LEN;
            cam.rect(jx - 0.3, 1.0, jx + 0.3, 3.7, hex(0x1d2024));
        }
        // тень
        draw_rectangle(cam.sx(head - train_len), cam.sy(0.2), train_len * ppm, 0.25 * ppm, Color::new(0.0, 0.0, 0.0, 0.25));
        for c in &cars {
            ivolga::draw_car(&cam, f, c, t);
        }

        // --- контактный провод (поверх токоприёмников) ---
        let wire = mix(hex(0x111316), hex(0x3a3f45), day);
        for i in first..first + (view_m / MAST_STEP) as i64 + 3 {
            let a = i as f32 * MAST_STEP + 1.2;
            let b = a + MAST_STEP;
            let n = 8;
            for j in 0..n {
                let u0 = j as f32 / n as f32;
                let u1 = (j + 1) as f32 / n as f32;
                let sag = |u: f32| 0.25 * 4.0 * u * (1.0 - u);
                cam.line(a + (b - a) * u0, WIRE_H + 0.8 - sag(u0), a + (b - a) * u1, WIRE_H + 0.8 - sag(u1), 0.03, wire);
            }
            cam.line(a, WIRE_H, b, WIRE_H, 0.035, wire);
            for j in 1..6 {
                let x = a + (b - a) * j as f32 / 6.0;
                let u = j as f32 / 6.0;
                cam.line(x, WIRE_H, x, WIRE_H + 0.8 - 0.25 * 4.0 * u * (1.0 - u), 0.02, wire);
            }
        }

        // --- платформы на ближней стороне (выход справа) + пассажиры ---
        let at = sim.at_stop_idx();
        for (k, st) in sim.stops.iter().enumerate() {
            if sim.exit_side(k) == Side::R {
                let px = st.pos as f32;
                if !cam.visible(px - PLATFORM_LEN, px + 20.0) {
                    continue;
                }
                let total = if k == 0 { sim.p.dwell_origin } else { sim.p.dwell } as f32;
                let boarding = if at == Some(k) && sim.doors[1] { Some(total - info.dwell_left as f32) } else { None };
                let served = sim.served[k] != crate::sim::Served::No && at != Some(k);
                let alight = if k == 0 { 0 } else { self.alight_now };
                passengers(&cam, k, px, boarding, served, alight, day, &cars);
                platform(&cam, f, line, st.st, px, true, day, info.line_color);
            }
        }

        // --- ночь: затемнение и огни ---
        if night > 0.0 {
            draw_rectangle(0.0, 0.0, W_, H_, Color::new(0.02, 0.04, 0.1, 0.55 * night));
            for c in &cars {
                ivolga::draw_car_emissive(&cam, c);
            }
            for (k, st) in sim.stops.iter().enumerate() {
                let px = st.pos as f32;
                if !cam.visible(px - PLATFORM_LEN, px + 20.0) {
                    continue;
                }
                let near = sim.exit_side(k) == Side::R;
                for i in 0..8 {
                    let lx = px - 10.0 - i as f32 * 28.0;
                    let y = if near { 4.6 } else { 5.0 };
                    cam.circle(lx - 0.35, y - 0.08, 0.16, Color::new(1.0, 0.93, 0.75, night));
                    let o = cam.p(lx - 0.35, y - 0.1);
                    draw_triangle(o, cam.p(lx - 3.4, 1.1), cam.p(lx + 2.6, 1.1), Color::new(1.0, 0.9, 0.6, 0.07 * night));
                }
            }
        }

        driver_hud(f, sim, info, line, t);

        // --- подпись в углу ---
        let lbl = format!("ЭГ2Тв «Иволга» · {} вагонов · в поезде {} чел.", CARS, self.onboard);
        rrect(16.0, 14.0, measure(f, &lbl, 18.0, W::S) + 24.0, 34.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.35));
        text(f, &lbl, 28.0, 37.0, 18.0, W::S, WHITE);
        set_default_camera();
    }
}

fn far_layer(cam: &Cam, day: f32, par: f32) {
    let px0 = cam.x0 * par;
    let step = 4.5;
    let col_house = mix(hex(0x1a1f2a), hex(0xb9bec6), day);
    let win = mix(hex(0xffd27a), hex(0x8f9cab), day);
    let i0 = (px0 / step).floor() as i64 - 4;
    let n = (cam.w / cam.ppm / step) as i64 + 10;
    let k = cam.ppm * 0.55;
    let base = cam.sy(0.0) - 0.4 * cam.ppm;
    // дома — отдельными кварталами
    for i in i0..i0 + n {
        let block = i.div_euclid(14);
        if hash(block * 31) > 0.7 && i.rem_euclid(14) < 5 && i.rem_euclid(14) % 2 == 0 {
            let wx = i as f32 * step;
            let sx = (wx - px0) * cam.ppm;
            let hgt = (16.0 + hash(block * 5) * 22.0) * k;
            let w = step * 1.8 * cam.ppm;
            draw_rectangle(sx, base - hgt, w, hgt, col_house);
            let rows = (hgt / (k * 2.8)) as i32;
            for r in 0..rows {
                for c in 0..5 {
                    if hash(i * 100 + r as i64 * 7 + c) > 0.45 {
                        draw_rectangle(sx + 5.0 + c as f32 * w / 5.2, base - hgt + 6.0 + r as f32 * k * 2.8, w / 9.0, k * 1.1, win);
                    }
                }
            }
        }
    }
    // лес: ели и лиственные вперемешку, в два тона
    for layer in 0..2 {
        let col = if layer == 0 { mix(hex(0x0e160e), hex(0x587049), day) } else { mix(hex(0x121c12), hex(0x4c653f), day) };
        for i in i0..i0 + n {
            let seed = i * 2 + layer;
            let wx = i as f32 * step + hash(seed * 3) * step;
            let sx = (wx - px0) * cam.ppm;
            let hgt = (7.0 + hash(seed * 7) * 9.0 - layer as f32 * 2.0) * k;
            let by = base + layer as f32 * 4.0;
            if hash(seed * 13) > 0.45 {
                // ель: три яруса
                for tier in 0..3 {
                    let tw = hgt * (0.42 - tier as f32 * 0.1);
                    let ty = by - hgt * (0.15 + tier as f32 * 0.28);
                    draw_triangle(vec2(sx - tw, ty + hgt * 0.15), vec2(sx + tw, ty + hgt * 0.15), vec2(sx, ty - hgt * 0.32), col);
                }
            } else {
                draw_circle(sx, by - hgt * 0.62, hgt * 0.36, col);
                draw_circle(sx - hgt * 0.22, by - hgt * 0.45, hgt * 0.28, col);
                draw_circle(sx + hgt * 0.22, by - hgt * 0.45, hgt * 0.28, col);
                draw_rectangle(sx - hgt * 0.4, by - hgt * 0.45, hgt * 0.8, hgt * 0.45, col);
            }
        }
    }
}

fn mid_layer(cam: &Cam, day: f32, par: f32) {
    let px0 = cam.x0 * par;
    let step = 14.0;
    let crown = mix(hex(0x142014), hex(0x4f7a40), day);
    let crown2 = mix(hex(0x1a2a1a), hex(0x66914f), day);
    let trunk = mix(hex(0x1a1410), hex(0x5d4636), day);
    let i0 = (px0 / step).floor() as i64 - 2;
    let n = (cam.w / cam.ppm / step) as i64 + 6;
    let base = cam.sy(0.0);
    for i in i0..i0 + n {
        if hash(i * 11) < 0.35 {
            continue;
        }
        let wx = i as f32 * step + hash(i) * 6.0;
        let sx = (wx - px0) * cam.ppm;
        let h = (6.0 + hash(i * 17) * 6.0) * cam.ppm * 0.8;
        draw_rectangle(sx - 0.15 * cam.ppm, base - h * 0.5, 0.3 * cam.ppm, h * 0.5, trunk);
        draw_circle(sx, base - h * 0.65, h * 0.28, crown);
        draw_circle(sx - h * 0.15, base - h * 0.8, h * 0.22, crown2);
        draw_circle(sx + h * 0.14, base - h * 0.78, h * 0.2, crown);
    }
}

/// Платформа длиной PLATFORM_LEN, голова поезда останавливается у её переднего края.
fn platform(cam: &Cam, f: &Fonts, line: &Line, st: usize, head: f32, near: bool, day: f32, lc: u32) {
    let (a, b) = (head - PLATFORM_LEN + 15.0, head + 15.0);
    if !cam.visible(a, b) {
        return;
    }
    let concrete = mix(hex(0x3a3a3c), hex(0xb7b5ae), day);
    let top = mix(hex(0x4a4a4d), hex(0xd8d6cf), day);
    if near {
        cam.rect(a, -0.6, b, FLOOR - 0.05, concrete);
        cam.rect(a, FLOOR - 0.05, b, FLOOR + 0.05, top);
        cam.rect(a, FLOOR - 0.12, b, FLOOR - 0.06, hex(0xf3c400));
        // плиты
        let mut x = a;
        while x < b {
            cam.rect(x, -0.6, x + 0.04, FLOOR - 0.12, Color::new(0.0, 0.0, 0.0, 0.12));
            x += 6.0;
        }
    } else {
        cam.rect(a, FLOOR - 0.1, b, FLOOR + 0.05, top);
        // навес
        cam.rect(a + 40.0, 3.9, a + 160.0, 4.15, mix(hex(0x2a2e33), hex(0x8b939a), day));
        let mut x = a + 44.0;
        while x < a + 160.0 {
            cam.rect(x, FLOOR, x + 0.15, 3.9, mix(hex(0x2a2e33), hex(0x7d858c), day));
            x += 12.0;
        }
    }
    // фонарные столбы (лампы светятся ночью — см. Scene::draw)
    for i in 0..8 {
        let lx = head - 10.0 - i as f32 * 28.0;
        let y = if near { 4.6 } else { 5.0 };
        let pole = mix(hex(0x24282d), hex(0x6c737a), day);
        cam.rect(lx - 0.05, FLOOR, lx + 0.05, y, pole);
        cam.rect(lx - 0.45, y - 0.05, lx + 0.05, y + 0.05, pole);
        cam.rect(lx - 0.5, y - 0.12, lx - 0.2, y - 0.02, mix(hex(0x3a3f45), hex(0xd8dadc), day));
    }
    // таблички с названием станции
    let s = &line.stations[st];
    let k = cam.ppm / 30.0;
    for i in 0..3 {
        let x = a + 30.0 + i as f32 * 80.0;
        if !cam.visible(x - 4.0, x + 4.0) {
            continue;
        }
        let (y0, y1) = if near { (FLOOR, 3.6) } else { (FLOOR, 4.6) };
        cam.rect(x - 0.06, y0, x + 0.06, y1 - 0.7, hex(0x5f666d));
        let tw = measure(f, s.ru, 20.0 * k, W::B).max(measure(f, &s.en, 12.0 * k, W::M)) + 26.0 * k;
        let sx = cam.sx(x) - tw / 2.0;
        let sy = cam.sy(y1);
        rrect(sx, sy, tw, 0.95 * cam.ppm, 3.0 * k, WHITE);
        draw_rectangle(sx, sy, 8.0 * k, 0.95 * cam.ppm, hex(lc));
        text(f, s.ru, sx + 16.0 * k, sy + 0.5 * cam.ppm, 20.0 * k, W::B, hex(0x111316));
        text(f, &s.en, sx + 16.0 * k, sy + 0.82 * cam.ppm, 12.0 * k, W::M, hex(0x8a9096));
    }
}

/// Помощник машиниста: скорость, расстояние до остановки, подсказка «тормози/стоп».
fn driver_hud(f: &Fonts, sim: &TrainSim, info: &Info, line: &Line, t: f64) {
    use crate::informer::Phase;
    let (x, y, w, h) = (W_ - 486.0, 14.0, 470.0, 120.0);
    rrect(x, y, w, h, 12.0, Color::new(0.05, 0.07, 0.09, 0.72));
    let v = sim.v;
    text(f, &format!("{:.0}", info.speed_kmh), x + 18.0, y + 62.0, 54.0, W::B, WHITE);
    text(f, "км/ч", x + 18.0, y + 86.0, 16.0, W::M, hex(0x9aa4ad));
    let manual = sim.mode == crate::sim::Mode::Manual;
    let th = sim.throttle;
    let (ctl, cc) = if sim.emergency {
        ("ЭКСТРЕННОЕ", 0xff4d3d)
    } else if th > 0.02 {
        ("тяга", 0x2fb34a)
    } else if th < -0.02 {
        ("тормоз", 0xff9f1c)
    } else {
        ("выбег", 0x9aa4ad)
    };
    text(f, &format!("{} {}", if manual { "ручное ·" } else { "авто ·" }, ctl), x + 18.0, y + 108.0, 15.0, W::S, hex(cc));
    // полоска тяги/тормоза
    let bx = x + 130.0;
    rrect(bx, y + 96.0, 100.0, 8.0, 4.0, hex(0x2a3138));
    let mid = bx + 50.0;
    let tx = mid + th.clamp(-1.0, 1.0) as f32 * 50.0;
    draw_rectangle(mid.min(tx), y + 96.0, (tx - mid).abs(), 8.0, hex(cc));

    let name = line.stations[info.cur_st()].ru;
    let d = info.dist_to_focus;
    let tx0 = x + 150.0;
    match info.phase {
        Phase::Dwell | Phase::Terminal => {
            text(f, name, tx0, y + 34.0, 22.0, W::B, WHITE);
            let msg = if info.phase == Phase::Terminal { "Конечная — R: обратно".to_string() } else if manual { "Стоянка · Пробел — закрыть двери".into() } else { "Стоянка".into() };
            text(f, &msg, tx0, y + 62.0, 17.0, W::S, hex(0x9aa4ad));
        }
        Phase::Closing => {
            text(f, "Двери закрываются…", tx0, y + 34.0, 22.0, W::B, hex(0xffd24a));
            text(f, &format!("Далее: {name}"), tx0, y + 62.0, 17.0, W::S, hex(0x9aa4ad));
        }
        _ => {
            text(f, &format!("до «{name}»"), tx0, y + 30.0, 18.0, W::S, hex(0xc8d0d7));
            text(f, &format!("{:.0} м", d), tx0, y + 62.0, 30.0, W::B, WHITE);
            // подсказка торможения: нужное замедление v²/2d
            let need = v * v / (2.0 * d.max(1.0));
            let (hint, hc) = if d < 4.0 && v < 0.3 {
                ("СТОП ✓ · Пробел — двери", 0x2fb34a)
            } else if need > 0.95 {
                ("ЭКСТРЕННО ТОРМОЗИ (X)", 0xff4d3d)
            } else if need > 0.5 {
                ("ТОРМОЗИ ↓", 0xff9f1c)
            } else if d < 250.0 && v < 3.0 {
                ("подтягивайся к знаку ↑", 0x5aa2ff)
            } else {
                ("", 0xffffff)
            };
            if !hint.is_empty() {
                let blink = hc != 0xff4d3d || (t * 4.0) as i64 % 2 == 0;
                if blink {
                    text(f, hint, tx0 + 130.0, y + 62.0, 18.0, W::B, hex(hc));
                }
            }
            // шкала: последние 400 м до остановки
            let bx = tx0;
            let bw = w - (tx0 - x) - 20.0;
            rrect(bx, y + 76.0, bw, 6.0, 3.0, hex(0x2a3138));
            let k = (1.0 - (d as f32 / 400.0)).clamp(0.0, 1.0);
            draw_rectangle(bx, y + 76.0, bw * k, 6.0, hex(0x5aa2ff));
            draw_rectangle(bx + bw - 3.0, y + 72.0, 3.0, 14.0, hex(0xd62f2f));
        }
    }
}

/// Пассажиры на ближней платформе: ждущие идут к ближайшей двери и заходят,
/// приехавшие выходят из дверей и расходятся по платформе.
fn passengers(cam: &Cam, k: usize, head_stop: f32, boarding: Option<f32>, served: bool, alight: usize, day: f32, cars: &[Car]) {
    if served {
        return;
    }
    let seed = k as i64;
    let n = waiting_count(k) as i64;
    let doors: Vec<f32> = cars.iter().flat_map(|c| ivolga::door_centers(c.kind).map(|d| c.x + d)).collect();
    let person = |x: f32, alpha: f32, i: i64, walking: bool| {
        let coat = [0x3b4a6b, 0x6b3b3b, 0x2f2f33, 0x5e6b3b, 0x8a6d3b, 0x4b3b6b, 0x2f5f6b, 0x7a7a7a][(hash(seed + i * 5) * 8.0) as usize % 8];
        let c = with_alpha(mix(hex(0x111111), hex(coat), 0.35 + 0.65 * day), alpha);
        let skin = with_alpha(mix(hex(0x2a2420), hex(0xe2c2a6), day), alpha);
        let hgt = 1.55 + hash(seed * 9 + i) * 0.3;
        let base = FLOOR;
        let step = if walking { ((x * 3.0).sin() * 0.12).abs() } else { 0.0 };
        let legs = with_alpha(hex(0x222222), alpha);
        cam.rect(x - 0.08 - step, base, x - 0.02 - step, base + 0.8, legs);
        cam.rect(x + 0.02 + step, base, x + 0.08 + step, base + 0.8, legs);
        cam.rrect(x - 0.22, base + 0.75, x + 0.22, base + hgt - 0.25, 0.12, c);
        cam.circle(x, base + hgt - 0.13, 0.13, skin);
        if hash(seed * 31 + i) > 0.7 {
            // сумка / рюкзак
            cam.rrect(x + 0.16, base + 0.8, x + 0.34, base + 1.15, 0.05, with_alpha(hex(0x4a3b2b), alpha));
        }
    };
    // ждущие → заходят
    for i in 0..n {
        let h = hash(seed * 1000 + i);
        let x0 = head_stop - 8.0 - h * (PLATFORM_LEN - 22.0);
        let mut x = x0;
        let mut alpha = 1.0;
        let mut walking = false;
        if let Some(el) = boarding {
            let target = doors.iter().copied().min_by(|a, b| (a - x0).abs().total_cmp(&(b - x0).abs())).unwrap_or(x0);
            // сначала дают выйти, потом заходят
            let delay = 2.5 + hash(seed * 77 + i) * 7.0;
            let dist = (target - x0).abs();
            let walk = ((el - delay) * 1.3).max(0.0);
            walking = walk > 0.0;
            if walk >= dist {
                alpha = (1.0 - (walk - dist) / 0.8).max(0.0);
                x = target;
            } else {
                x = x0 + (target - x0).signum() * walk;
            }
            if alpha <= 0.0 {
                continue;
            }
        }
        person(x, alpha, i, walking);
    }
    // выходящие
    if let Some(el) = boarding {
        for j in 0..alight.min(60) as i64 {
            let door = doors[(j as usize * 7 + 3) % doors.len()];
            let delay = 0.4 + (j / doors.len() as i64) as f32 * 0.9 + hash(seed * 55 + j) * 0.5;
            if el < delay {
                continue;
            }
            let dir = if hash(seed * 91 + j) > 0.5 { 1.0 } else { -1.0 };
            let walk = (el - delay) * 1.35;
            let alpha = (walk / 0.6).min(1.0) * (1.0 - ((walk - 14.0) / 4.0).clamp(0.0, 1.0));
            if alpha <= 0.0 {
                continue;
            }
            person(door + dir * walk, alpha, 500 + j, true);
        }
    }
}
