//! Электропоезд ЭГ2Тв «Иволга», вид сбоку. Рисуется векторно (без чужих спрайтов),
//! в мировых координатах: x — метры вдоль пути, y — метры над головкой рельса.

use super::gfx::*;
use macroquad::prelude::*;

pub const CAR_LEN: f32 = 25.0;
pub const ROOF: f32 = 4.15;
pub const FLOOR: f32 = 1.15;
pub const WIRE_H: f32 = 5.6;

/// Камера сцены: мир → экран.
#[derive(Clone, Copy)]
pub struct Cam {
    pub x0: f32,
    pub ppm: f32,
    pub rail_y: f32,
    pub w: f32,
}

impl Cam {
    pub fn sx(&self, wx: f32) -> f32 {
        (wx - self.x0) * self.ppm
    }
    pub fn sy(&self, wy: f32) -> f32 {
        self.rail_y - wy * self.ppm
    }
    pub fn p(&self, wx: f32, wy: f32) -> Vec2 {
        vec2(self.sx(wx), self.sy(wy))
    }
    pub fn visible(&self, a: f32, b: f32) -> bool {
        self.sx(b) >= -60.0 && self.sx(a) <= self.w + 60.0
    }
    /// прямоугольник в мировых координатах
    pub fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Color) {
        draw_rectangle(self.sx(x0), self.sy(y1), (x1 - x0) * self.ppm, (y1 - y0) * self.ppm, c);
    }
    pub fn rrect(&self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: Color) {
        rrect(self.sx(x0), self.sy(y1), (x1 - x0) * self.ppm, (y1 - y0) * self.ppm, r * self.ppm, c);
    }
    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, w: f32, c: Color) {
        draw_line(self.sx(x0), self.sy(y0), self.sx(x1), self.sy(y1), (w * self.ppm).max(1.0), c);
    }
    pub fn circle(&self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle(self.sx(x), self.sy(y), r * self.ppm, c);
    }
    /// Звёздный многоугольник веером из точки `c`.
    pub fn poly(&self, c: (f32, f32), pts: &[(f32, f32)], col: Color) {
        let cc = self.p(c.0, c.1);
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            draw_triangle(cc, self.p(a.0, a.1), self.p(b.0, b.1), col);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Head,
    Mid,
    Tail,
}

pub struct Car {
    /// задний (левый на экране) край вагона, м
    pub x: f32,
    pub kind: Kind,
    pub index: usize,
    /// 0..1 — открытие дверей видимого борта
    pub door: f32,
    /// лампы над дверями (мигают перед закрытием)
    pub door_lamp: bool,
    pub pantograph: bool,
    pub wheel_angle: f32,
    /// 0 — день, 1 — ночь
    pub night: f32,
    pub accent: Color,
}

const WHITE_BODY: u32 = 0xf5f6f7;
const RED: u32 = 0xe0262e;
const GLASS: u32 = 0x27313b;
const DARK: u32 = 0x2b2f34;
const ROOF_C: u32 = 0xc9ced3;

fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747796405).wrapping_add(2891336453);
    x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277803737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32
}

/// Центры дверей вдоль вагона (м от заднего края).
pub fn door_centers(kind: Kind) -> [f32; 2] {
    match kind {
        Kind::Head => [6.5, 17.6],
        Kind::Tail => [CAR_LEN - 17.6, CAR_LEN - 6.5],
        Kind::Mid => [6.3, CAR_LEN - 6.3],
    }
}

/// Окна: промежутки между дверями и кабинами, нарезанные по ~2.2 м.
fn windows(kind: Kind) -> Vec<(f32, f32)> {
    let d = door_centers(kind);
    let (lo, hi) = match kind {
        Kind::Head => (0.6, CAR_LEN - 3.6),
        Kind::Tail => (3.6, CAR_LEN - 0.6),
        Kind::Mid => (0.6, CAR_LEN - 0.6),
    };
    let spans = [(lo, d[0] - 1.05), (d[0] + 1.05, d[1] - 1.05), (d[1] + 1.05, hi)];
    let mut out = vec![];
    for (a, b) in spans {
        if b - a < 0.8 {
            continue;
        }
        let n = ((b - a) / 2.3).round().max(1.0) as usize;
        let w = (b - a) / n as f32;
        for i in 0..n {
            out.push((a + i as f32 * w + 0.12, a + (i + 1) as f32 * w - 0.12));
        }
    }
    out
}

/// Кабина: профиль «морды» (вперёд = +x) относительно переднего торца `e`.
fn nose_pts(e: f32, dir: f32) -> Vec<(f32, f32)> {
    let p = |dx: f32, y: f32| (e - dir * dx, y);
    vec![
        p(3.0, ROOF), p(1.9, ROOF - 0.08), p(1.05, 3.55), p(0.45, 2.75), p(0.12, 2.0),
        p(0.0, 1.35), p(0.08, 0.95), p(0.35, 0.72), p(3.0, 0.72),
    ]
}

pub fn draw_car(cam: &Cam, f: &Fonts, c: &Car, t: f64) {
    let (x0, x1) = (c.x, c.x + CAR_LEN);
    if !cam.visible(x0 - 2.0, x1 + 2.0) {
        return;
    }
    let night = c.night;
    // --- ходовая часть ---
    let bogies = match c.kind {
        Kind::Head => [x0 + 3.3, x1 - 4.0],
        Kind::Tail => [x0 + 4.0, x1 - 3.3],
        Kind::Mid => [x0 + 3.3, x1 - 3.3],
    };
    cam.rect(x0 + 4.8, 0.42, x1 - 4.8, 0.74, hex(0x3a3f45));
    for i in 0..6 {
        let bx = x0 + 6.0 + i as f32 * (CAR_LEN - 12.0) / 6.0;
        cam.rrect(bx, 0.36, bx + 1.6, 0.72, 0.05, hex(0x2c3035));
    }
    for b in bogies {
        cam.rrect(b - 1.45, 0.3, b + 1.45, 0.78, 0.12, hex(0x24272b));
        for wx in [b - 1.1, b + 1.1] {
            cam.circle(wx, 0.43, 0.45, hex(0x1b1d20));
            cam.circle(wx, 0.43, 0.36, hex(0x4a4f55));
            cam.circle(wx, 0.43, 0.12, hex(0x7b8188));
            for k in 0..3 {
                let a = c.wheel_angle + k as f32 * std::f32::consts::TAU / 3.0;
                cam.line(wx, 0.43, wx + a.cos() * 0.32, 0.43 + a.sin() * 0.32, 0.05, hex(0x6b7178));
            }
        }
        cam.rect(b - 0.25, 0.55, b + 0.25, 0.8, hex(0x8a2a2a)); // демпфер
    }

    // --- кузов ---
    let body_x0 = if c.kind == Kind::Tail { x0 + 3.0 } else { x0 };
    let body_x1 = if c.kind == Kind::Head { x1 - 3.0 } else { x1 };
    cam.rect(body_x0, 0.72, body_x1, ROOF, hex(WHITE_BODY));
    // нижний пояс и юбка
    cam.rect(body_x0, 0.72, body_x1, 0.98, hex(0x5b6168));
    cam.rect(body_x0, 0.98, body_x1, 1.06, hex(RED));
    // крыша
    cam.rrect(x0 + 0.3, ROOF - 0.12, x1 - 0.3, ROOF + 0.12, 0.1, hex(ROOF_C));
    for k in 0..2 {
        let ax = x0 + CAR_LEN * (0.33 + k as f32 * 0.22);
        cam.rrect(ax, ROOF + 0.05, ax + 3.2, ROOF + 0.42, 0.12, hex(0xb8bec4));
        cam.rect(ax + 0.2, ROOF + 0.15, ax + 3.0, ROOF + 0.2, hex(0xa3a9b0));
    }

    // --- кабины ---
    if c.kind != Kind::Mid {
        let (e, dir) = if c.kind == Kind::Head { (x1, 1.0) } else { (x0, -1.0) };
        let pts = nose_pts(e, dir);
        let cen = (e - dir * 1.4, 2.3);
        cam.poly(cen, &pts, hex(RED));
        // «шлейф» красного на борт
        cam.poly((e - dir * 3.6, 1.4), &[(e - dir * 3.0, 0.98), (e - dir * 3.0, ROOF), (e - dir * 5.8, 0.98)], hex(RED));
        // лобовое стекло (видно сбоку как наклонная полоса) и боковое окно кабины
        cam.poly((e - dir * 1.1, 3.25), &[(e - dir * 1.75, 3.95), (e - dir * 1.0, 3.5), (e - dir * 0.52, 2.8), (e - dir * 1.55, 2.8)], hex(GLASS));
        cam.rrect(e - dir * 2.75 - if dir > 0.0 { 0.0 } else { 0.9 }, 2.2, e - dir * 2.75 + if dir > 0.0 { 0.9 } else { 0.0 }, 3.25, 0.12, hex(GLASS));
        // сцепка
        cam.rect(e.min(e + dir * 0.45), 0.85, e.max(e + dir * 0.45), 1.0, hex(DARK));
        // фары / хвостовые огни
        let lamp = if c.kind == Kind::Head { hex(0xfff6d8) } else { hex(0xff3b30) };
        cam.circle(e - dir * 0.18, 1.55, 0.11, lamp);
        cam.circle(e - dir * 0.3, 1.25, 0.08, lamp);
    }

    // --- окна ---
    for (i, (a, b)) in windows(c.kind).iter().enumerate() {
        let (wa, wb) = (x0 + a, x0 + b);
        cam.rrect(wa, 2.02, wb, 3.18, 0.14, hex(GLASS));
        // пассажиры силуэтами
        let h = hash(c.index as u32 * 97 + i as u32 * 13);
        if h > 0.35 {
            let px = wa + (wb - wa) * (0.25 + 0.5 * hash(i as u32 + c.index as u32 * 7));
            let col = Color::new(0.08, 0.1, 0.12, 0.55);
            cam.circle(px, 2.72, 0.17, col);
            cam.rrect(px - 0.28, 2.02, px + 0.28, 2.55, 0.15, col);
        }
        // блик
        cam.rect(wa + 0.1, 2.95, wb - 0.1, 3.08, Color::new(1.0, 1.0, 1.0, 0.10 * (1.0 - night)));
    }

    // --- двери ---
    let s_plug = (c.door / 0.2).clamp(0.0, 1.0);
    let s_slide = {
        let u = ((c.door - 0.2) / 0.8).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    for dc in door_centers(c.kind) {
        let d = x0 + dc;
        let (y0, y1) = (FLOOR, 3.32);
        cam.rect(d - 0.82, y0 - 0.04, d + 0.82, y1 + 0.06, hex(0x9aa1a8));
        // проём: салон
        let inside = mix(hex(0x9b9385), hex(0xffd98a), night);
        cam.rect(d - 0.74, y0, d + 0.74, y1, inside);
        cam.rect(d - 0.74, y0, d + 0.74, y0 + 0.12, hex(0x5d5a55));
        cam.rect(d - 0.04, y0 + 0.12, d + 0.04, y1, Color::new(0.75, 0.75, 0.75, 0.6)); // поручень
        // створки: «отжим» (тень вокруг) и сдвиг в стороны
        let leaf = 0.74;
        for side in [-1.0f32, 1.0] {
            let inner = d + side * leaf * s_slide;
            let outer = inner + side * leaf;
            let (la, lb) = (inner.min(outer), inner.max(outer));
            if s_plug > 0.0 {
                cam.rect(la - 0.04, y0 - 0.05, lb + 0.04, y1 + 0.05, Color::new(0.0, 0.0, 0.0, 0.25 * s_plug));
            }
            cam.rect(la, y0, lb, y1, hex(0xe9ecee));
            cam.rrect(la + 0.13, 1.75, lb - 0.13, 3.1, 0.08, hex(GLASS));
            cam.rect(la, y0, lb, y0 + 0.08, hex(0x6b7178));
        }
        // лампа над дверью
        let on = c.door_lamp || c.door > 0.98;
        let lamp = if on { hex(0xffa526) } else { hex(0x7d6a52) };
        cam.rect(d - 0.25, y1 + 0.16, d + 0.25, y1 + 0.26, lamp);

    }

    // логотип «МЦД» и номер вагона
    let mid = x0 + CAR_LEN * 0.5;
    let fs = 0.42 * cam.ppm;
    if fs > 7.0 {
        text(f, "МЦД", cam.sx(mid - 1.0), cam.sy(3.42), fs, W::B, c.accent);
        let no = format!("{:02}", c.index + 1);
        text(f, &no, cam.sx(x0 + 1.0), cam.sy(3.42), fs * 0.8, W::S, hex(0x8a9097));
    }
    let _ = t;
    // токоприёмник
    if c.pantograph {
        let px = x0 + CAR_LEN * 0.5;
        let base = ROOF + 0.12;
        let knee = (px + 0.9, base + (WIRE_H - base) * 0.45);
        let head = (px - 0.2, WIRE_H - 0.06);
        cam.rect(px - 1.0, base, px + 1.2, base + 0.14, hex(0x50565d));
        cam.line(px - 0.8, base + 0.14, knee.0, knee.1, 0.07, hex(0x3a3f45));
        cam.line(knee.0, knee.1, head.0, head.1, 0.06, hex(0x3a3f45));
        cam.rect(head.0 - 0.75, head.1, head.0 + 0.75, head.1 + 0.07, hex(0x3a3f45));
    }
}

/// Светящиеся части поверх ночного затемнения: окна, проёмы, фары, лампы.
pub fn draw_car_emissive(cam: &Cam, c: &Car) {
    let (x0, x1) = (c.x, c.x + CAR_LEN);
    if !cam.visible(x0 - 30.0, x1 + 30.0) || c.night < 0.05 {
        return;
    }
    let n = c.night;
    for (a, b) in windows(c.kind) {
        cam.rect(x0 + a + 0.05, 2.07, x0 + b - 0.05, 3.13, Color::new(1.0, 0.86, 0.55, 0.55 * n));
    }
    for dc in door_centers(c.kind) {
        let d = x0 + dc;
        let open = 0.74 * c.door.clamp(0.0, 1.0);
        if open > 0.02 {
            cam.rect(d - open, FLOOR, d + open, 3.32, Color::new(1.0, 0.85, 0.5, 0.75 * n));
            // свет на платформу
            cam.rect(d - open - 0.4, FLOOR - 0.02, d + open + 0.4, FLOOR + 0.1, Color::new(1.0, 0.85, 0.5, 0.35 * n));
        }
        if c.door_lamp || c.door > 0.98 {
            cam.rect(d - 0.25, 3.48, d + 0.25, 3.58, Color::new(1.0, 0.65, 0.15, n));
        }
    }
    if c.kind == Kind::Head {
        // луч фар
        let o = cam.p(x1 - 0.18, 1.55);
        let len = 40.0 * cam.ppm;
        draw_triangle(o, vec2(o.x + len, o.y - 0.9 * cam.ppm), vec2(o.x + len, o.y + 1.6 * cam.ppm), Color::new(1.0, 0.97, 0.85, 0.18 * n));
        cam.circle(x1 - 0.18, 1.55, 0.2, Color::new(1.0, 1.0, 0.9, n));
    }
    if c.kind == Kind::Tail {
        cam.circle(x0 + 0.18, 1.55, 0.16, Color::new(1.0, 0.2, 0.15, n));
    }
}
