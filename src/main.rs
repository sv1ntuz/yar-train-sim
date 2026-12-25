//! Стенд информатора ЭП2ДМ: модель поезда + экраны + звук + панель управления.
//! Это первый модуль будущего 2D-симулятора Ярославского направления.

mod audio;
mod data;
mod informer;
mod render;
mod sim;

use audio::{phrases, Announcer};
use chrono::{DateTime, Local};
use data::Side;
use informer::Phase;
use macroquad::prelude::*;
use render::gfx::{self, hex, Fonts, W};
use sim::{Ev, Mode, TrainSim};

const SCALES: [f64; 5] = [1.0, 2.0, 5.0, 10.0, 30.0];
const MESSAGES: [&str; 3] = [
    "Поезд задерживается по техническим причинам",
    "Уважаемые пассажиры! Будьте взаимно вежливы",
    "Внимание! Возможны изменения в расписании",
];

fn conf() -> Conf {
    Conf {
        window_title: "Информатор ЭП2ДМ — Ярославское направление".into(),
        window_width: 1600,
        window_height: 1000,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

struct App {
    sim: TrainSim,
    /// пассажиров в поезде; вышло/вошло на последней станции
    onboard: usize,
    last_alight: usize,
    last_board: usize,
    line_idx: usize,
    ann: Announcer,
    paused: bool,
    scale: f64,
    message: Option<String>,
    clock_base: DateTime<Local>,
    train_no: String,
    log: Vec<(String, String)>,
}

impl App {
    fn now(&self) -> DateTime<Local> {
        self.clock_base + chrono::Duration::milliseconds((self.sim.sim_time * 1000.0) as i64)
    }

    fn log(&mut self, s: impl Into<String>) {
        let t = self.now().format("%H:%M:%S").to_string();
        self.log.insert(0, (t, s.into()));
        self.log.truncate(60);
    }

    fn say(&mut self, text: String, chime: bool) {
        self.ann.say(&text, chime);
        self.log(format!("♪ {text}"));
    }

    fn start_route(&mut self, route: usize, reverse: bool) {
        self.sim.set_route(route, reverse);
        self.train_no = self.sim.line.routes[route].no.to_string();
        let (a, b) = (self.sim.station_name(0), self.sim.station_name(self.sim.last()));
        self.log(format!("Маршрут: {a} → {b}"));
    }

    fn handle_events(&mut self) {
        let evs = std::mem::take(&mut self.sim.events);
        for e in evs {
            let s = &self.sim;
            match e {
                Ev::RouteStart => {
                    self.onboard = render::scene::waiting_count(0);
                    self.last_alight = 0;
                    self.last_board = self.onboard;
                    let stops: Vec<&str> = s.stops.iter().filter(|x| x.stop).skip(1)
                        .map(|x| s.line.stations[x.st].ru).collect();
                    let t = phrases::start(s.station_name(s.last()), s.line.routes[s.route].express, &stops);
                    self.say(t, true);
                }
                Ev::DoorsClosing { next: Some(n) } => {
                    let t = phrases::closing(s.station_name(n), n == s.last());
                    self.say(t, true);
                }
                Ev::DoorsClosing { next: None } | Ev::DoorsClosed => {}
                Ev::Approach(k) => {
                    let t = phrases::approach(s.station_name(k), k == s.last(), s.exit_side(k).ru());
                    self.say(t, true);
                }
                Ev::Terminal(_) => self.say(phrases::TERMINAL.into(), false),
                Ev::Missed(k) => {
                    let t = phrases::missed(s.station_name(k));
                    self.say(t, true);
                }
                Ev::Arrive(k) => {
                    let last = k == s.last();
                    let frac = 0.15 + 0.35 * render::scene::hash01(k as i64 * 41 + 7);
                    let alight = if last { self.onboard } else { (self.onboard as f32 * frac) as usize };
                    let board = if last { 0 } else { render::scene::waiting_count(k) };
                    self.onboard = self.onboard - alight + board;
                    self.last_alight = alight;
                    self.last_board = board;
                    let t = format!("Прибытие: {} — вышло {alight}, вошло {board}, в поезде {}", s.station_name(k), self.onboard);
                    self.log(t);
                }
                Ev::DoorsOpen { idx, side, wrong } => {
                    let t = format!(
                        "Двери {} открыты — {}{}",
                        if side == Side::L { "левые" } else { "правые" },
                        s.station_name(idx),
                        if wrong { "  ⚠ не та сторона!" } else { "" }
                    );
                    self.log(t);
                }
                Ev::Warn(w) => self.log(format!("⚠ {w}")),
            }
        }
    }

    fn set_line(&mut self, i: usize) {
        let mut lines = data::all_lines();
        let i = i.min(lines.len() - 1);
        self.sim = TrainSim::new(lines.swap_remove(i));
        self.sim.events.clear();
        self.line_idx = i;
        self.start_route(0, false);
    }

    fn set_throttle(&mut self, v: f64) {
        self.sim.throttle = v.clamp(-1.0, 1.0);
        if v > -1.0 {
            self.sim.emergency = false;
        }
    }

    fn flip_platform_side(&mut self) {
        let Some(k) = self.sim.at_stop_idx().or(self.sim.next_stop_idx()) else { return };
        let st = &mut self.sim.line.stations[self.sim.stops[k].st];
        st.side = st.side.flip();
        let t = format!("Сторона платформы «{}» (из Москвы): {}", st.ru, st.side.ru());
        self.log(t);
    }
}

/// Строка кнопок с автоматической шириной и переносом.
struct Row<'a> {
    f: &'a Fonts,
    x0: f32,
    x: f32,
    y: f32,
    h: f32,
    max_x: f32,
}

impl<'a> Row<'a> {
    fn new(f: &'a Fonts, x: f32, y: f32, max_x: f32) -> Self {
        Row { f, x0: x, x, y, h: 32.0, max_x }
    }
    fn place(&mut self, w: f32) -> (f32, f32) {
        if self.x + w > self.max_x && self.x > self.x0 {
            self.newline();
        }
        let p = (self.x, self.y);
        self.x += w + 8.0;
        p
    }
    fn newline(&mut self) {
        self.x = self.x0;
        self.y += self.h + 8.0;
    }
    fn btn(&mut self, label: &str, on: bool) -> bool {
        self.btn_c(label, on, None)
    }
    fn btn_c(&mut self, label: &str, on: bool, color: Option<u32>) -> bool {
        let w = gfx::measure(self.f, label, 16.0, W::S) + 22.0;
        let (x, y) = self.place(w);
        let (mx, my) = mouse_position();
        let hover = mx >= x && mx <= x + w && my >= y && my <= y + self.h;
        let bg = match (on, color) {
            (true, _) => 0x2fb34a,
            (false, Some(c)) => c,
            _ if hover => 0x2b3540,
            _ => 0x222a32,
        };
        gfx::rrect(x, y, w, self.h, 6.0, hex(bg));
        gfx::text(self.f, label, x + 11.0, y + self.h / 2.0 + 6.0, 16.0, W::S, hex(0xe6ebef));
        hover && is_mouse_button_pressed(MouseButton::Left)
    }
    fn label(&mut self, s: &str) {
        let w = gfx::measure(self.f, s, 16.0, W::M);
        let (x, y) = self.place(w + 2.0);
        gfx::text(self.f, s, x, y + self.h / 2.0 + 6.0, 16.0, W::M, hex(0x8b97a2));
    }
}

fn env(k: &str) -> Option<String> {
    std::env::var(k).ok().filter(|v| !v.is_empty())
}

#[macroquad::main(conf)]
async fn main() {
    let fonts = Fonts::load();
    let mut screens = render::Screens::new();
    let mut app = App {
        sim: TrainSim::new(data::yaroslavl()),
        line_idx: 0,
        ann: Announcer::new(),
        paused: false,
        scale: 1.0,
        message: None,
        clock_base: Local::now(),
        train_no: String::new(),
        log: vec![],
        onboard: 0,
        last_alight: 0,
        last_board: 0,
    };
    let mut dark = env("YT_DARK").is_some();
    let mut scene = render::scene::Scene::new();
    let mut view_scene = env("YT_VIEW").as_deref() != Some("screens");
    // None — по часам симуляции, Some(0) — день, Some(1) — ночь
    let mut night: Option<f32> = env("YT_NIGHT").map(|_| 1.0).or(env("YT_DAY").map(|_| 0.0));

    // отладка/скриншоты: YT_ROUTE=4 YT_REV=1 YT_FF=600 YT_MODE=line|next|station YT_DARK=1 YT_SHOT=out.png
    app.sim.events.clear(); // TrainSim::new уже поставил маршрут по умолчанию — его объявление не нужно
    if let Some(li) = env("YT_LINE").and_then(|v| v.parse::<usize>().ok()) {
        app.set_line(li);
    }
    let route = env("YT_ROUTE").and_then(|v| v.parse().ok()).unwrap_or(0);
    app.start_route(route, env("YT_REV").is_some());
    if let Some(key) = env("YT_AT") {
        if let Some(k) = app.sim.stops.iter().position(|st| app.sim.line.stations[st.st].key == key) {
            app.sim.teleport_to(k);
        }
    }
    if let Some(ff) = env("YT_FF").and_then(|v| v.parse::<f64>().ok()) {
        app.sim.update(ff);
    }
    let force_mode: Option<&'static str> = match env("YT_MODE").as_deref() {
        Some("line") => Some("line"),
        Some("next") => Some("next"),
        Some("station") => Some("station"),
        Some("depart") => Some("depart"),
        _ => None,
    };
    let shot = env("YT_SHOT");
    let mut frame_no = 0;

    loop {
        // ---- клавиатура ----
        if is_key_pressed(KeyCode::P) {
            app.paused = !app.paused;
        }
        if is_key_pressed(KeyCode::M) {
            app.sim.mode = if app.sim.mode == Mode::Auto { Mode::Manual } else { Mode::Auto };
            app.sim.throttle = 0.0;
        }
        for (i, k) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5].iter().enumerate() {
            if is_key_pressed(*k) {
                app.scale = SCALES[i];
            }
        }
        if is_key_pressed(KeyCode::T) {
            app.ann.set_enabled(!app.ann.enabled());
        }
        if is_key_pressed(KeyCode::D) {
            dark = !dark;
        }
        if is_key_pressed(KeyCode::Tab) {
            view_scene = !view_scene;
        }
        if is_key_pressed(KeyCode::G) {
            scene.focus = (scene.focus + 1) % 3;
        }
        if is_key_pressed(KeyCode::N) {
            night = match night {
                None => Some(0.0),
                Some(n) if n < 0.5 => Some(1.0),
                _ => None,
            };
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            scene.zoom = (scene.zoom * if wheel > 0.0 { 1.12 } else { 1.0 / 1.12 }).clamp(4.0, 80.0);
        }
        if is_key_pressed(KeyCode::Escape) {
            app.message = None;
        }
        // простое управление: держишь ↑ — тяга, держишь ↓ — тормоз, отпустил — выбег
        let up = is_key_down(KeyCode::Up) || is_key_down(KeyCode::W);
        let down = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S);
        if (up || down) && app.sim.mode == Mode::Auto {
            app.sim.mode = Mode::Manual;
            app.sim.throttle = 0.0;
            app.log("Ручное управление: ↑ тяга, ↓ тормоз, Пробел — двери");
        }
        if app.sim.mode == Mode::Manual {
            let th = app.sim.throttle;
            let target = if up { 1.0 } else if down { -1.0 } else { 0.0 };
            let rate = get_frame_time() as f64 * if target == 0.0 { 3.0 } else { 1.6 };
            let nt = if th < target { (th + rate).min(target) } else { (th - rate).max(target) };
            if !app.sim.emergency {
                app.set_throttle(nt);
            }
            if is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::Backspace) {
                app.set_throttle(-1.0);
                app.sim.emergency = true;
            }
            if is_key_pressed(KeyCode::Space) {
                app.sim.smart_doors();
            }
            if is_key_pressed(KeyCode::Q) {
                app.sim.open_doors(Side::L);
            }
            if is_key_pressed(KeyCode::E) {
                app.sim.open_doors(Side::R);
            }
            if is_key_pressed(KeyCode::C) {
                app.sim.close_doors();
            }
        }

        // ---- моделирование ----
        let dt = get_frame_time().min(0.25) as f64;
        if !app.paused {
            app.sim.update(dt * app.scale);
        }
        app.handle_events();

        let t = get_time();
        let mut info = informer::build(
            &app.sim,
            &informer::Extra { clock_base: app.clock_base, message: app.message.as_deref(), train_no: &app.train_no },
        );
        info.force_mode = force_mode;
        let theme = if dark { gfx::Theme::dark() } else { gfx::Theme::light() };
        screens.draw(&fonts, &app.sim.line, &info, t, &theme);
        if view_scene {
            scene.alight_now = app.last_alight;
            scene.onboard = app.onboard;
            scene.draw(&fonts, &app.sim, &info, t, night);
        }

        // ---- раскладка окна ----
        clear_background(hex(0x0e1216));
        let (sw, sh) = (screen_width(), screen_height());
        let pad = 16.0;
        let f = &fonts;
        let cap = |s: &str, x: f32, y: f32| gfx::text(f, s, x, y, 13.0, W::S, hex(0x8b97a2));
        let bezel = |x: f32, y: f32, w: f32, h: f32| gfx::rrect(x - 7.0, y - 7.0, w + 14.0, h + 14.0, 12.0, hex(0x3a3f45));

        gfx::text(f, "Информатор ЭП2ДМ", pad, 28.0, 20.0, W::B, hex(0xe6ebef));
        let tw = gfx::measure(f, "Информатор ЭП2ДМ", 20.0, W::B);
        gfx::text(f, "· Ярославское направление · экраны в стиле МЦД", pad + tw + 10.0, 28.0, 18.0, W::M, hex(0x8b97a2));

        let (cx0, ctrl_y, max_x);
        if view_scene {
            // ---- вид «Сцена»: поезд, под ним наддверный экран ----
            let ratio = render::scene::H_ / render::scene::W_;
            let w = sw - 2.0 * pad;
            let h = (w * ratio).min(sh * 0.5);
            let w = h / ratio;
            let x = (sw - w) / 2.0;
            let y = 44.0;
            render::blit(&scene.rt, x, y, w, h);
            let oy = y + h + 26.0;
            let oratio = render::overdoor::H_ / render::overdoor::W_;
            let ow = (sw - 2.0 * pad - 14.0).min((sh - oy - 230.0) / oratio).max(400.0);
            let oh = ow * oratio;
            let ox = (sw - ow) / 2.0;
            cap("НАДДВЕРНЫЙ ЭКРАН", ox, oy - 12.0);
            bezel(ox, oy, ow, oh);
            render::blit(&screens.overdoor, ox, oy, ow, oh);
            cx0 = pad;
            ctrl_y = oy + oh + 22.0;
            max_x = sw - pad;
        } else {
            // лобовой указатель + показатели
            let led_w = 420.0_f32.min(sw * 0.3);
            let led_h = led_w * render::led::H_ / render::led::W_;
            cap("ЛОБОВОЙ УКАЗАТЕЛЬ", pad, 52.0);
            gfx::rrect(pad - 4.0, 58.0, led_w + 8.0, led_h + 8.0, 6.0, hex(0x050607));
            render::blit(&screens.led, pad, 62.0, led_w, led_h);
            let stats = [
                ("Скорость", format!("{:.0} км/ч", info.speed_kmh)),
                ("Путь", format!("{:.2} км", app.sim.pos / 1000.0)),
                ("Фаза", info.phase.ru().to_string()),
                ("До станции", if matches!(info.phase, Phase::Dwell | Phase::Terminal) { "—".into() } else { format!("{:.0} м", info.dist_to_focus) }),
                ("Контроллер", format!("{:+.0}%", app.sim.throttle * 100.0)),
                ("Время", format!("×{}{}", app.scale, if app.paused { " (пауза)" } else { "" })),
            ];
            let sx0 = pad + led_w + 24.0;
            let cw = ((sw - sx0 - pad) / stats.len() as f32).max(90.0);
            for (i, (k, v)) in stats.iter().enumerate() {
                let x = sx0 + i as f32 * cw;
                gfx::rrect(x, 58.0, cw - 8.0, led_h + 8.0, 6.0, hex(0x11161b));
                gfx::text(f, k, x + 10.0, 76.0, 13.0, W::M, hex(0x8b97a2));
                gfx::text(f, v, x + 10.0, 58.0 + led_h, 20.0, W::B, hex(0xe6ebef));
            }

            // наддверный экран — на всю ширину (но не выше, чем позволяет окно)
            let oy = 58.0 + led_h + 44.0;
            let ratio = render::overdoor::H_ / render::overdoor::W_;
            let ow = (sw - 2.0 * pad - 14.0).min((sh - oy - 330.0) / ratio).max(400.0);
            let oh = ow * ratio;
            let ox = (sw - ow) / 2.0;
            cap("НАДДВЕРНЫЙ ЭКРАН", ox, oy - 14.0);
            bezel(ox, oy, ow, oh);
            render::blit(&screens.overdoor, ox, oy, ow, oh);

            // салонный экран слева, управление и журнал справа
            let sy = oy + oh + 40.0;
            let sratio = render::salon::H_ / render::salon::W_;
            let s_h = (sh - sy - pad - 7.0).max(120.0);
            let s_w = (s_h / sratio).min(sw * 0.42);
            let s_h = s_w * sratio;
            cap("ВНУТРИСАЛОННЫЙ ЭКРАН", pad + 7.0, sy - 14.0);
            bezel(pad + 7.0, sy, s_w, s_h);
            render::blit(&screens.salon, pad + 7.0, sy, s_w, s_h);

            cx0 = pad + 7.0 + s_w + 30.0;
            ctrl_y = sy - 10.0;
            max_x = sw - pad;

        }
        let mut r = Row::new(f, cx0, ctrl_y, max_x);
        r.label("Линия:");
        let mut pick_line = None;
        for (i, name) in ["Ярославское", "МЦД-1"].iter().enumerate() {
            if r.btn(name, i == app.line_idx) {
                pick_line = Some(i);
            }
        }
        if let Some(i) = pick_line {
            app.set_line(i);
        }
        r.label("Маршрут:");
        let mut pick = None;
        for (i, rt) in app.sim.line.routes.iter().enumerate() {
            if r.btn(rt.short, i == app.sim.route) {
                pick = Some(i);
            }
        }
        if let Some(i) = pick {
            app.start_route(i, app.sim.reverse);
        }
        if r.btn(if app.sim.reverse { "← в Москву" } else { "→ из Москвы" }, false) || is_key_pressed(KeyCode::R) {
            app.start_route(app.sim.route, !app.sim.reverse);
        }
        if r.btn("Сначала", false) {
            app.start_route(app.sim.route, app.sim.reverse);
        }
        r.newline();
        if r.btn(if app.paused { "▶ Продолжить" } else { "Пауза" }, app.paused) {
            app.paused = !app.paused;
        }
        for k in SCALES {
            if r.btn(&format!("×{k}"), app.scale == k) {
                app.scale = k;
            }
        }
        if r.btn(if app.ann.enabled() { "Звук вкл" } else { "Звук выкл" }, app.ann.enabled()) {
            app.ann.set_enabled(!app.ann.enabled());
        }
        if r.btn(if dark { "Тема: тёмная" } else { "Тема: светлая" }, false) {
            dark = !dark;
        }
        if r.btn(if view_scene { "Вид: сцена" } else { "Вид: экраны" }, false) {
            view_scene = !view_scene;
        }
        if r.btn(match night { None => "Время суток: по часам", Some(n) if n < 0.5 => "Время суток: день", _ => "Время суток: ночь" }, false) {
            night = match night {
                None => Some(0.0),
                Some(n) if n < 0.5 => Some(1.0),
                _ => None,
            };
        }
        r.newline();
        let manual = app.sim.mode == Mode::Manual;
        if r.btn("Автоведение", !manual) {
            app.sim.mode = Mode::Auto;
        }
        if r.btn("Ручное", manual) {
            app.sim.mode = Mode::Manual;
            app.sim.throttle = 0.0;
        }
        if r.btn("Оборот на конечной", app.sim.looping) {
            app.sim.looping = !app.sim.looping;
        }
        if r.btn(&format!("Расстояния ×{}", app.sim.dist_scale), false) {
            const DS: [f64; 4] = [1.0, 0.5, 0.35, 0.2];
            let i = DS.iter().position(|&d| (d - app.sim.dist_scale).abs() < 1e-6).unwrap_or(2);
            app.sim.dist_scale = DS[(i + 1) % DS.len()];
            let (r0, rv) = (app.sim.route, app.sim.reverse);
            app.start_route(r0, rv);
        }
        r.newline();
        // контроллер: полоса −100…+100, клик/перетаскивание в ручном режиме
        r.label("Контроллер");
        let bw = 240.0;
        let (bx, by) = r.place(bw);
        gfx::rrect(bx, by + 10.0, bw, 12.0, 6.0, hex(0x222a32));
        let thr = app.sim.throttle as f32;
        let mid = bx + bw / 2.0;
        let tx = mid + thr.clamp(-1.0, 1.0) * bw / 2.0;
        draw_rectangle(mid.min(tx), by + 10.0, (tx - mid).abs(), 12.0, hex(if thr >= 0.0 { 0x2fb34a } else { 0xd9452b }));
        draw_circle(tx, by + 16.0, 9.0, WHITE);
        let (mx, my) = mouse_position();
        if manual && is_mouse_button_down(MouseButton::Left) && mx >= bx - 10.0 && mx <= bx + bw + 10.0 && my >= by && my <= by + 32.0 {
            let v = (((mx - mid) / (bw / 2.0)) * 20.0).round() / 20.0;
            app.set_throttle(v as f64);
        }
        if r.btn_c("ЭТ", false, Some(0x8c2a1c)) && manual {
            app.set_throttle(-1.0);
            app.sim.emergency = true;
            app.log("Экстренное торможение");
        }
        if r.btn("◀ Открыть левые", app.sim.doors[0]) && manual {
            app.sim.open_doors(Side::L);
        }
        if r.btn("Закрыть", app.sim.closing > 0.0) && manual {
            app.sim.close_doors();
        }
        if r.btn("Открыть правые ▶", app.sim.doors[1]) && manual {
            app.sim.open_doors(Side::R);
        }
        if r.btn("Сменить сторону платформы", false) {
            app.flip_platform_side();
        }
        r.newline();
        r.label("Сообщение:");
        for (i, m) in MESSAGES.iter().enumerate() {
            let short: String = m.chars().take(24).collect::<String>() + "…";
            let fk = [KeyCode::F1, KeyCode::F2, KeyCode::F3][i];
            if r.btn(&short, app.message.as_deref() == Some(*m)) || is_key_pressed(fk) {
                app.message = Some(m.to_string());
                app.say(m.to_string(), true);
            }
        }
        if r.btn("Убрать", false) {
            app.message = None;
        }

        // подсказка и журнал
        let ly = r.y + r.h + 22.0;
        gfx::text(f, "↑/W тяга · ↓/S тормоз · Пробел двери · X ЭТ · P пауза · M авто/ручное · Tab вид · G камера · N ночь · колесо масштаб · 1–5 время · R направление · T звук · D тема",
            cx0, ly, 13.0, W::M, hex(0x6f7b86));
        let log_y = ly + 10.0;
        let log_h = (sh - log_y - pad).max(0.0);
        gfx::rrect(cx0, log_y, max_x - cx0, log_h, 6.0, hex(0x11161b));
        let rows = ((log_h - 10.0) / 19.0).max(0.0) as usize;
        for (i, (tm, s)) in app.log.iter().take(rows).enumerate() {
            let y = log_y + 22.0 + i as f32 * 19.0;
            gfx::text(f, tm, cx0 + 10.0, y, 13.0, W::M, hex(0x5f6b76));
            gfx::text(f, s, cx0 + 80.0, y, 14.0, W::M, hex(0x9aa6b1));
        }

        fonts.end_frame();
        frame_no += 1;
        if let Some(path) = &shot {
            if frame_no == env("YT_SHOT_FRAME").and_then(|v| v.parse().ok()).unwrap_or(4) {
                get_screen_data().export_png(path);
                break;
            }
        }
        next_frame().await;
    }
}
