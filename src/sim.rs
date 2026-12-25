//! Ядро движения поезда: позиция, скорость, двери, автоведение.
//! Ничего не знает про отрисовку — информатор и звук читают очередь событий `events`.

use crate::data::{Line, Side};

#[derive(Clone, Copy)]
pub struct Params {
    pub a_max: f64,
    pub b_service: f64,
    pub b_emergency: f64,
    pub v_max: f64,
    pub v_cruise: f64,
    pub platform_tol: f64,
    pub approach_dist: f64,
    pub close_time: f64,
    pub dwell: f64,
    pub dwell_origin: f64,
    pub turnaround: f64,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            a_max: 0.6,           // м/с², тяга ЭП2Д ~0.6–0.7
            b_service: 0.75,      // служебное торможение
            b_emergency: 1.3,     // экстренное
            v_max: 110.0 / 3.6,   // конструкционная 120
            v_cruise: 90.0 / 3.6, // скорость автоведения
            platform_tol: 130.0,  // м: «у платформы»
            approach_dist: 350.0, // м: объявление «Станция …»
            close_time: 5.0,      // с: «Осторожно, двери закрываются» → закрыты
            dwell: 25.0,
            dwell_origin: 45.0,
            turnaround: 90.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Stop {
    pub st: usize,
    pub pos: f64,
    pub stop: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Served {
    No,
    Yes,
    Missed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Auto,
    Manual,
}

#[derive(Clone, Debug)]
pub enum Ev {
    RouteStart,
    Arrive(usize),
    DoorsOpen { idx: usize, side: Side, wrong: bool },
    DoorsClosing { next: Option<usize> },
    DoorsClosed,
    Approach(usize),
    Terminal(usize),
    Missed(usize),
    Warn(String),
}

pub struct TrainSim {
    pub line: Line,
    pub p: Params,
    pub mode: Mode,
    pub looping: bool,
    /// масштаб расстояний между пунктами (перегон не короче 600 м)
    pub dist_scale: f64,
    pub route: usize,
    pub reverse: bool,
    pub stops: Vec<Stop>,
    pub pos: f64,
    pub v: f64,
    /// -1..1: <0 тормоз, >0 тяга
    pub throttle: f64,
    pub emergency: bool,
    /// [левые, правые]
    pub doors: [bool; 2],
    pub closing: f64,
    pub dwell: f64,
    pub finished: bool,
    pub turn_timer: f64,
    pub served: Vec<Served>,
    approached: Vec<bool>,
    pub sim_time: f64,
    /// момент закрытия дверей (отправления) — для экранов «после отправления»
    pub depart_time: f64,
    pub events: Vec<Ev>,
}

fn si(s: Side) -> usize {
    match s {
        Side::L => 0,
        Side::R => 1,
    }
}

impl TrainSim {
    pub fn new(line: Line) -> Self {
        let mut s = TrainSim {
            line, p: Params::default(), mode: Mode::Auto, looping: true, dist_scale: 0.35, route: 0, reverse: false,
            stops: vec![], pos: 0.0, v: 0.0, throttle: 0.0, emergency: false, doors: [false; 2],
            closing: 0.0, dwell: 0.0, finished: false, turn_timer: 0.0, served: vec![], approached: vec![],
            sim_time: 0.0, depart_time: -1e9, events: vec![],
        };
        s.set_route(0, false);
        s
    }

    pub fn set_route(&mut self, route: usize, reverse: bool) {
        let mut keys = self.line.routes[route].stops.clone();
        if reverse {
            keys.reverse();
        }
        let mut pos = 0.0;
        let mut prev: Option<f64> = None;
        self.stops = keys
            .iter()
            .map(|&(st, stop)| {
                let km = self.line.stations[st].km;
                if let Some(p) = prev {
                    pos += ((km - p).abs() * 1000.0 * self.dist_scale).max(600.0);
                }
                prev = Some(km);
                Stop { st, pos, stop }
            })
            .collect();
        self.route = route;
        self.reverse = reverse;
        self.reset();
    }

    pub fn last(&self) -> usize {
        self.stops.len() - 1
    }

    fn reset(&mut self) {
        self.pos = 0.0;
        self.v = 0.0;
        self.throttle = 0.0;
        self.emergency = false;
        self.doors = [false; 2];
        self.closing = 0.0;
        self.finished = false;
        self.turn_timer = 0.0;
        self.served = vec![Served::No; self.stops.len()];
        self.approached = vec![false; self.stops.len()];
        // на начальной стоим с открытыми дверями
        self.served[0] = Served::Yes;
        self.doors[si(self.exit_side(0))] = true;
        self.dwell = self.p.dwell_origin;
        self.events.push(Ev::RouteStart);
    }

    /// Сторона выхода на остановке k относительно направления движения.
    pub fn exit_side(&self, k: usize) -> Side {
        let s = self.line.stations[self.stops[k].st].side;
        if self.reverse { s.flip() } else { s }
    }

    pub fn doors_open(&self) -> bool {
        self.doors[0] || self.doors[1]
    }

    pub fn station_name(&self, k: usize) -> &'static str {
        self.line.stations[self.stops[k].st].ru
    }

    /// Остановка, у платформы которой стоит (или проходит) голова поезда.
    pub fn at_stop_idx(&self) -> Option<usize> {
        self.stops
            .iter()
            .enumerate()
            .filter(|(_, s)| s.stop && (self.pos - s.pos).abs() <= self.p.platform_tol)
            .min_by(|a, b| (self.pos - a.1.pos).abs().total_cmp(&(self.pos - b.1.pos).abs()))
            .map(|(k, _)| k)
    }

    /// Ближайшая впереди остановка, на которой ещё не стояли.
    pub fn next_stop_idx(&self) -> Option<usize> {
        (0..self.stops.len()).find(|&k| {
            let s = &self.stops[k];
            s.stop && self.served[k] == Served::No && s.pos > self.pos - self.p.platform_tol
        })
    }

    // ---- команды ----

    pub fn open_doors(&mut self, side: Side) {
        if self.v > 0.05 {
            return self.events.push(Ev::Warn("Двери: поезд в движении".into()));
        }
        let Some(at) = self.at_stop_idx() else {
            return self.events.push(Ev::Warn("Двери: поезд не у платформы".into()));
        };
        if self.closing > 0.0 {
            return;
        }
        if self.served[at] == Served::No {
            self.served[at] = Served::Yes;
            self.events.push(Ev::Arrive(at));
        }
        if !self.doors[si(side)] {
            self.doors[si(side)] = true;
            let wrong = side != self.exit_side(at);
            self.events.push(Ev::DoorsOpen { idx: at, side, wrong });
        }
        if at == self.last() && !self.finished {
            self.finished = true;
            self.turn_timer = self.p.turnaround;
            self.events.push(Ev::Terminal(at));
        }
    }

    /// «Одна кнопка»: у платформы открыть двери с нужной стороны, открытые — закрыть.
    pub fn smart_doors(&mut self) {
        if self.doors_open() {
            return self.close_doors();
        }
        match self.at_stop_idx() {
            Some(k) if self.v < 0.05 => {
                let side = self.exit_side(k);
                self.open_doors(side);
            }
            Some(_) => self.events.push(Ev::Warn("Двери: сначала остановитесь".into())),
            None => self.events.push(Ev::Warn("Двери: поезд не у платформы".into())),
        }
    }

    pub fn close_doors(&mut self) {
        if !self.doors_open() || self.closing > 0.0 {
            return;
        }
        if self.finished {
            return self.events.push(Ev::Warn("Конечная: смените направление".into()));
        }
        self.closing = self.p.close_time;
        let next = self.next_stop_idx();
        self.events.push(Ev::DoorsClosing { next });
    }

    /// Поставить поезд к платформе пункта k (предыдущие считаются пройденными).
    pub fn teleport_to(&mut self, k: usize) {
        let k = k.min(self.last());
        self.pos = self.stops[k].pos;
        self.v = 0.0;
        self.throttle = 0.0;
        self.doors = [false; 2];
        self.closing = 0.0;
        self.finished = false;
        for j in 0..self.stops.len() {
            self.served[j] = if j < k { Served::Yes } else { Served::No };
            self.approached[j] = j <= k;
        }
        self.events.clear();
    }

    pub fn turn_around(&mut self) {
        self.set_route(self.route, !self.reverse);
    }

    // ---- моделирование ----

    pub fn update(&mut self, mut dt: f64) {
        const STEP: f64 = 0.05;
        while dt > 1e-9 {
            let h = dt.min(STEP);
            self.step(h);
            dt -= h;
        }
    }

    fn step(&mut self, dt: f64) {
        self.sim_time += dt;
        if self.mode == Mode::Auto {
            self.autopilot(dt);
        }
        if self.closing > 0.0 {
            self.closing -= dt;
            if self.closing <= 0.0 {
                self.closing = 0.0;
                self.doors = [false; 2];
                self.depart_time = self.sim_time;
                self.events.push(Ev::DoorsClosed);
            }
        }

        // тяга блокируется при открытых дверях
        let mut th = self.throttle;
        if self.doors_open() && th > 0.0 {
            th = 0.0;
        }
        let a = if th > 0.0 {
            th * self.p.a_max * (1.0 - (self.v / self.p.v_max).powi(2)).max(0.0)
        } else if th < 0.0 {
            th * if self.emergency { self.p.b_emergency } else { self.p.b_service }
        } else {
            -(0.015 + 0.00025 * self.v * self.v) // сопротивление движению
        };
        let was_moving = self.v > 0.05;
        self.v = (self.v + a * dt).max(0.0);
        self.pos += self.v * dt;

        let end = self.stops[self.last()].pos + 100.0; // упор тупика в пределах платформы
        if self.pos > end {
            self.pos = end;
            self.v = 0.0;
        }
        if was_moving && self.v <= 0.05 && self.emergency {
            self.emergency = false;
        }

        if let Some(n) = self.next_stop_idx() {
            if !self.approached[n] && self.v > 1.0 && self.stops[n].pos - self.pos < self.p.approach_dist {
                self.approached[n] = true;
                self.events.push(Ev::Approach(n));
            }
        }
        for k in 0..self.stops.len() {
            let s = self.stops[k];
            if s.stop && self.served[k] == Served::No && self.pos > s.pos + self.p.platform_tol {
                self.served[k] = Served::Missed;
                self.events.push(Ev::Missed(k));
            }
        }
    }

    fn autopilot(&mut self, dt: f64) {
        if self.finished {
            self.throttle = 0.0;
            if self.looping {
                self.turn_timer -= dt;
                if self.turn_timer <= 0.0 {
                    self.turn_around();
                }
            }
            return;
        }
        if let Some(at) = self.at_stop_idx() {
            if self.v < 0.05 && (self.served[at] == Served::No || self.doors_open() || self.closing > 0.0) {
                self.v = 0.0;
                self.throttle = 0.0;
                if self.served[at] == Served::No {
                    self.open_doors(self.exit_side(at));
                    self.dwell = self.p.dwell;
                } else if self.closing == 0.0 {
                    self.dwell -= dt;
                    if self.dwell <= 0.0 {
                        self.close_doors();
                    }
                }
                return;
            }
        }
        let Some(n) = self.next_stop_idx() else {
            self.throttle = -1.0;
            return;
        };
        let d = self.stops[n].pos - self.pos;
        if d < 0.8 && self.v < 0.6 {
            self.pos = self.stops[n].pos;
            self.v = 0.0;
            self.throttle = 0.0;
            return;
        }
        let need = self.v * self.v / (2.0 * d.max(0.05));
        self.throttle = if need > 0.5 {
            -(need / self.p.b_service).min(1.4)
        } else {
            let vt = self.p.v_cruise;
            if self.v < vt - 1.0 { 1.0 } else if self.v > vt + 0.5 { -0.2 } else { 0.25 }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::yaroslavl;

    #[test]
    fn autopilot_completes_all_routes() {
        let n = yaroslavl().routes.len();
        for r in 0..n {
            for rev in [false, true] {
                let mut sim = TrainSim::new(yaroslavl());
                sim.looping = false;
                sim.set_route(r, rev);
                let mut t = 0;
                while !sim.finished && t < 20_000 {
                    sim.update(1.0);
                    t += 1;
                }
                assert!(sim.finished, "маршрут {r} rev={rev} не доехал");
                assert!(!sim.served.contains(&Served::Missed), "автоведение проехало остановку");
                assert!(sim.served.iter().zip(&sim.stops).all(|(s, st)| !st.stop || *s == Served::Yes));
            }
        }
    }

    #[test]
    fn traction_blocked_with_open_doors() {
        let mut sim = TrainSim::new(yaroslavl());
        sim.mode = Mode::Manual;
        sim.throttle = 1.0;
        sim.update(10.0);
        assert_eq!(sim.v, 0.0);
    }
}
