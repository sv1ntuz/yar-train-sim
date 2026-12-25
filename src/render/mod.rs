//! Экраны информатора рисуются в собственные текстуры нативного разрешения —
//! стенд и будущий 2D-симулятор просто кладут эти текстуры куда нужно.

pub mod bird;
pub mod gfx;
pub mod ivolga;
pub mod scene;
pub mod led;
pub mod mcd;
pub mod overdoor;
pub mod salon;

use crate::data::Line;
use crate::informer::Info;
use gfx::{Fonts, Theme};
use macroquad::prelude::*;

pub fn rt_camera(rt: &RenderTarget, w: f32, h: f32) -> Camera2D {
    Camera2D {
        zoom: vec2(2.0 / w, 2.0 / h),
        target: vec2(w / 2.0, h / 2.0),
        render_target: Some(rt.clone()),
        ..Default::default()
    }
}

fn target(w: f32, h: f32) -> RenderTarget {
    let rt = render_target_msaa(w as u32, h as u32);
    rt.texture.set_filter(FilterMode::Linear);
    rt
}

pub struct Screens {
    pub overdoor: RenderTarget,
    pub salon: RenderTarget,
    pub led: RenderTarget,
    led_state: led::Led,
    over_state: overdoor::Overdoor,
}

impl Screens {
    pub fn new() -> Self {
        Screens {
            overdoor: target(overdoor::W_, overdoor::H_),
            salon: target(salon::W_, salon::H_),
            led: target(led::W_, led::H_),
            led_state: led::Led::new(),
            over_state: overdoor::Overdoor::new(),
        }
    }

    /// Перерисовать все экраны. t — время в секундах (для анимаций).
    pub fn draw(&mut self, f: &Fonts, line: &Line, s: &Info, t: f64, th: &Theme) {
        self.led_state.update(f, &s.train_no, &line.stations[s.terminal_st()].ru.to_uppercase());
        self.over_state.draw(&self.overdoor, f, line, s, t, th);
        set_camera(&rt_camera(&self.salon, salon::W_, salon::H_));
        salon::render(f, line, s, t, th);
        set_camera(&rt_camera(&self.led, led::W_, led::H_));
        self.led_state.render();
        set_default_camera();
    }
}

/// Нарисовать текстуру экрана в окне.
pub fn blit(rt: &RenderTarget, x: f32, y: f32, w: f32, h: f32) {
    draw_texture_ex(&rt.texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
}
