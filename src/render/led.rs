//! Лобовой маршрутный указатель: янтарная светодиодная матрица 160×16.
//! Текст растеризуется шрифтом в маленькую текстуру, затем каждый пиксель рисуется «светодиодом».

use super::gfx::*;
use macroquad::prelude::*;

pub const W_: f32 = 1200.0;
pub const H_: f32 = 120.0;
const COLS: u32 = 160;
const ROWS: u32 = 16;

pub struct Led {
    key: String,
    dots: Vec<bool>,
}

impl Led {
    pub fn new() -> Self {
        Led { key: String::new(), dots: vec![false; (COLS * ROWS) as usize] }
    }

    /// Пересчитать матрицу (только при смене текста). Вызывать вне чужой камеры.
    pub fn update(&mut self, f: &Fonts, no: &str, dest: &str) {
        let key = format!("{no}|{dest}");
        if key == self.key {
            return;
        }
        self.key = key;
        let rt = render_target(COLS, ROWS);
        rt.texture.set_filter(FilterMode::Nearest);
        set_camera(&super::rt_camera(&rt, COLS as f32, ROWS as f32));
        clear_background(BLACK);
        text(f, no, 2.0, 13.0, 13.0, W::B, WHITE);
        let lw = measure(f, no, 13.0, W::B) + 8.0;
        let z = fit(f, dest, COLS as f32 - lw - 2.0, 13.0, W::B).max(8.0);
        let tw = measure(f, dest, z, W::B);
        text(f, dest, lw + (COLS as f32 - lw - tw) / 2.0, 8.0 + z * 0.38, z, W::B, WHITE);
        set_default_camera();
        let img = rt.texture.get_texture_data();
        for y in 0..ROWS {
            for x in 0..COLS {
                self.dots[(y * COLS + x) as usize] = img.get_pixel(x, y).r > 0.45;
            }
        }
    }

    pub fn render(&self) {
        clear_background(hex(0x0b0a08));
        let (cw, ch) = (W_ / COLS as f32, H_ / ROWS as f32);
        let r = cw.min(ch) * 0.38;
        let (on, off) = (hex(0xffb020), hex(0x241b0c));
        for y in 0..ROWS {
            for x in 0..COLS {
                let lit = self.dots[(y * COLS + x) as usize];
                draw_circle(x as f32 * cw + cw / 2.0, y as f32 * ch + ch / 2.0, r, if lit { on } else { off });
            }
        }
    }
}
