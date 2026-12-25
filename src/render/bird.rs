//! Птичка-подсказчик (свой персонаж, по мотивам идеи МЦД; не копия «Иволги»).
//! Рисуется примитивами: позы «стоит», «показывает в сторону», «машет крыльями».

use super::gfx::*;
use crate::data::Side;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Stand,
    Point(Side),
    Flap,
}

const YELLOW: u32 = 0xffc928;
const INK: u32 = 0x1b1b1b;
const BEAK: u32 = 0xff7a1a;

/// cx — центр, base — уровень лап, h — высота фигурки.
pub fn draw(cx: f32, base: f32, h: f32, pose: Pose, t: f64) {
    let s = h / 100.0;
    let dir = match pose {
        Pose::Point(Side::L) => -1.0,
        _ => 1.0,
    };
    let bob = match pose {
        Pose::Flap => ((t * 9.0).sin().abs() * -8.0) as f32 * s,
        _ => ((t * 3.0).sin() * 1.5) as f32 * s,
    };
    let x = |dx: f32| cx + dx * s * dir;
    let y = |dy: f32| base - dy * s + bob;

    // тень
    draw_ellipse(cx, base + 2.0 * s, 26.0 * s, 4.0 * s, 0.0, Color::new(0.0, 0.0, 0.0, 0.12));
    // лапки
    for dx in [-6.0, 6.0] {
        draw_line(x(dx), y(22.0), x(dx), base - 1.0 * s, 2.4 * s, hex(INK));
        draw_line(x(dx), base - 1.0 * s, x(dx + 5.0), base - 1.0 * s, 2.4 * s, hex(INK));
    }
    // тело: контур + заливка (контур — чуть больший эллипс)
    let o = 3.0 * s;
    draw_ellipse(x(0.0), y(45.0), 24.0 * s + o, 26.0 * s + o, 0.0, hex(INK));
    draw_circle(x(5.0), y(72.0), 19.0 * s + o, hex(INK));
    draw_ellipse(x(0.0), y(45.0), 24.0 * s, 26.0 * s, 0.0, hex(YELLOW));
    draw_circle(x(5.0), y(72.0), 19.0 * s, hex(YELLOW));
    // хохолок — три круглых пёрышка
    for (dx, dy, r) in [(-2.0, 93.0, 5.0), (5.0, 96.0, 5.5), (12.0, 92.0, 4.5)] {
        draw_circle(x(dx), y(dy), (r + 2.0) * s, hex(INK));
        draw_circle(x(dx), y(dy), r * s, hex(YELLOW));
    }
    draw_circle(x(5.0), y(72.0), 18.0 * s, hex(YELLOW));
    // глаз
    draw_circle(x(12.0), y(76.0), 5.5 * s, WHITE);
    draw_circle(x(13.5), y(76.0), 3.0 * s, hex(INK));
    // щёчка
    draw_circle(x(9.0), y(65.0), 3.5 * s, Color::new(1.0, 0.45, 0.3, 0.45));
    // клюв
    draw_triangle(vec2(x(20.0), y(74.0)), vec2(x(20.0), y(65.0)), vec2(x(32.0), y(70.0)), hex(BEAK));
    // крыло
    let wing_rot = match pose {
        Pose::Stand => -15.0,
        Pose::Point(_) => -75.0,
        Pose::Flap => -20.0 - ((t * 18.0).sin() * 45.0) as f32,
    } * dir;
    let (wx, wy) = match pose {
        Pose::Point(_) => (x(14.0), y(52.0)),
        _ => (x(-6.0), y(44.0)),
    };
    draw_ellipse(wx, wy, 9.0 * s, 20.0 * s, wing_rot, hex(INK));
    // хвост
    draw_triangle(vec2(x(-20.0), y(30.0)), vec2(x(-36.0), y(20.0)), vec2(x(-26.0), y(40.0)), hex(INK));
}
