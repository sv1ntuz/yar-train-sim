//! Логика информатора: из состояния `TrainSim` выводит, что показывать на экранах.
//! Рендеры получают только `Info` — их можно переиспользовать в 2D-симуляторе как текстуры.

use crate::data::Side;
use crate::sim::{Served, TrainSim};
use chrono::{DateTime, Local};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Dwell,
    Closing,
    Running,
    Approach,
    Terminal,
}

impl Phase {
    pub fn ru(self) -> &'static str {
        match self {
            Phase::Dwell => "стоянка",
            Phase::Closing => "закрытие",
            Phase::Running => "в пути",
            Phase::Approach => "прибытие",
            Phase::Terminal => "конечная",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passed,
    Current,
    Future,
    Missed,
}

/// Пункт маршрута (индекс совпадает с `sim.stops`).
pub struct Item {
    pub st: usize,
    /// false — проследование без остановки
    pub stop: bool,
    pub status: Status,
    /// минут до прибытия (для будущих пунктов)
    pub eta_min: u32,
}

pub struct Info {
    pub phase: Phase,
    /// индекс пункта в фокусе: текущий (стоянка) или следующий
    pub focus: usize,
    pub exit_side: Side,
    pub speed_kmh: f64,
    pub dist_to_focus: f64,
    pub items: Vec<Item>,
    /// положение поезда в индексах `items` (дробное)
    pub train_idx: f64,
    pub dwell_left: f64,
    /// 0..1 — прогресс закрытия дверей
    pub closing_frac: f32,
    /// секунд с начала закрытия дверей
    pub closing_elapsed: f32,
    /// секунд с отправления (закрытия дверей); большое число — давно
    pub since_depart: f64,
    /// двери открыты: [левые, правые]
    pub doors: [bool; 2],
    pub express: bool,
    pub train_no: String,
    pub clock: DateTime<Local>,
    pub temp_out: i32,
    pub temp_in: i32,
    pub message: Option<String>,
    pub line_color: u32,
    pub badge: &'static str,
    /// отладка: принудительный режим наддверного экрана ("next" | "line" | "station")
    pub force_mode: Option<&'static str>,
}

impl Info {
    pub fn last(&self) -> usize {
        self.items.len() - 1
    }
    pub fn cur_st(&self) -> usize {
        self.items[self.focus].st
    }
    pub fn terminal_st(&self) -> usize {
        self.items[self.last()].st
    }
    /// Следующие остановочные пункты после фокуса.
    pub fn stops_after(&self, from: usize, n: usize) -> Vec<usize> {
        ((from + 1)..self.items.len()).filter(|&j| self.items[j].stop).take(n).collect()
    }
}

pub struct Extra<'a> {
    pub clock_base: DateTime<Local>,
    pub message: Option<&'a str>,
    pub train_no: &'a str,
}

/// Средняя ходовая скорость для оценки «через N мин» и стоянка на промежуточной.
const AVG_KMH: f64 = 58.0;
const DWELL_MIN: f64 = 0.5;

pub fn build(sim: &TrainSim, ex: &Extra) -> Info {
    let last = sim.last();
    let at = sim.at_stop_idx();
    let next = sim.next_stop_idx();

    let (phase, focus) = if sim.finished {
        (Phase::Terminal, Some(last))
    } else if sim.closing > 0.0 {
        (Phase::Closing, next)
    } else if sim.doors_open() && at.is_some() {
        (Phase::Dwell, at)
    } else if next.is_some_and(|n| sim.stops[n].pos - sim.pos < sim.p.approach_dist) {
        (Phase::Approach, next)
    } else {
        (Phase::Running, next)
    };
    let f = focus.unwrap_or(last);
    let dwell_left = if phase == Phase::Dwell { sim.dwell.max(0.0) } else { 0.0 };

    let mut items = Vec::with_capacity(sim.stops.len());
    let mut stops_between = 0.0;
    for (k, s) in sim.stops.iter().enumerate() {
        let status = if sim.served[k] == Served::Missed {
            Status::Missed
        } else if k < f {
            Status::Passed
        } else if k == f {
            Status::Current
        } else {
            Status::Future
        };
        let ahead = (s.pos - sim.pos).max(0.0);
        let eta = ahead / 1000.0 / AVG_KMH * 60.0 + stops_between * DWELL_MIN + dwell_left / 60.0 + sim.closing / 60.0;
        if k > f && s.stop {
            stops_between += 1.0;
        }
        items.push(Item { st: s.st, stop: s.stop, status, eta_min: eta.ceil().max(1.0) as u32 });
    }

    let mut train_idx = 0.0;
    for i in 0..last {
        let (a, b) = (sim.stops[i].pos, sim.stops[i + 1].pos);
        if sim.pos >= a && sim.pos <= b {
            train_idx = i as f64 + (sim.pos - a) / (b - a).max(1.0);
            break;
        }
        if sim.pos > b {
            train_idx = (i + 1) as f64;
        }
    }

    Info {
        phase,
        focus: f,
        exit_side: sim.exit_side(f),
        speed_kmh: sim.v * 3.6,
        dist_to_focus: (sim.stops[f].pos - sim.pos).max(0.0),
        items,
        train_idx,
        dwell_left,
        closing_frac: if sim.closing > 0.0 { (1.0 - sim.closing / sim.p.close_time) as f32 } else { 0.0 },
        closing_elapsed: if sim.closing > 0.0 { (sim.p.close_time - sim.closing) as f32 } else { 0.0 },
        since_depart: sim.sim_time - sim.depart_time,
        doors: sim.doors,
        express: sim.line.routes[sim.route].express,
        train_no: ex.train_no.to_string(),
        clock: ex.clock_base + chrono::Duration::milliseconds((sim.sim_time * 1000.0) as i64),
        temp_out: -3,
        temp_in: 21,
        message: ex.message.map(str::to_string),
        line_color: sim.line.color,
        badge: sim.line.badge,
        force_mode: None,
    }
}
