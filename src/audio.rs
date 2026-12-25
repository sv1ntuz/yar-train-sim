//! Речевой информатор: гонг + синтез речи в фоновом потоке.
//! Без звуковых крейтов (нет libasound-devel): гонг пишется в WAV и играется через
//! pw-play/paplay/aplay, речь — через speech-dispatcher (`spd-say`) или `espeak-ng`.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

struct Msg {
    text: String,
    chime: bool,
}

pub struct Announcer {
    tx: Sender<Msg>,
    enabled: Arc<AtomicBool>,
}

impl Announcer {
    pub fn new() -> Self {
        let (tx, rx) = channel();
        let enabled = Arc::new(AtomicBool::new(false));
        let en = enabled.clone();
        std::thread::spawn(move || worker(rx, en));
        Announcer { tx, enabled }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        if !on {
            let _ = Command::new("spd-say").arg("-S").stderr(Stdio::null()).status();
        }
    }

    pub fn say(&self, text: &str, chime: bool) {
        if self.enabled() {
            let _ = self.tx.send(Msg { text: text.to_string(), chime });
        }
    }
}

fn worker(rx: Receiver<Msg>, enabled: Arc<AtomicBool>) {
    let chime_path = std::env::temp_dir().join("yar-train-sim-chime.wav");
    let _ = std::fs::write(&chime_path, chime_wav());
    while let Ok(mut m) = rx.recv() {
        // при ускорении времени не копим хвост: берём самое свежее (но не больше одного пропуска)
        while let Ok(newer) = rx.recv_timeout(Duration::from_millis(10)) {
            m = newer;
        }
        if !enabled.load(Ordering::Relaxed) {
            continue;
        }
        if m.chime {
            for player in ["pw-play", "paplay", "aplay"] {
                let ok = Command::new(player).arg(&chime_path).stdout(Stdio::null()).stderr(Stdio::null()).status();
                if ok.is_ok_and(|s| s.success()) {
                    break;
                }
            }
        }
        let spd = Command::new("spd-say")
            .args(["-l", "ru", "-r", "-10", "-w"])
            .arg(&m.text)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !spd.is_ok_and(|s| s.success()) {
            let _ = Command::new("espeak-ng").args(["-v", "ru", "-s", "150"]).arg(&m.text)
                .stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
    }
}

/// Двухтоновый гонг «динь-дон», 16 бит моно 22 050 Гц.
fn chime_wav() -> Vec<u8> {
    const SR: u32 = 22_050;
    let n = (SR as f32 * 1.6) as usize;
    let mut pcm = vec![0f32; n];
    for (f, start) in [(784.0f32, 0.0f32), (622.0, 0.38)] {
        let s0 = (start * SR as f32) as usize;
        for i in s0..n {
            let t = (i - s0) as f32 / SR as f32;
            let env = (t / 0.02).min(1.0) * (-t * 4.0).exp();
            pcm[i] += 0.3 * env * ((2.0 * std::f32::consts::PI * f * t).sin() + 0.2 * (4.0 * std::f32::consts::PI * f * t).sin());
        }
    }
    let data: Vec<u8> = pcm.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()).collect();
    let mut w = Vec::with_capacity(44 + data.len());
    w.extend(b"RIFF");
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(SR.to_le_bytes());
    w.extend((SR * 2).to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    w
}

/// Тексты объявлений (по образцу пригородных поездов ЦППК).
pub mod phrases {
    pub fn start(term: &str, express: bool, stops: &[&str]) -> String {
        if express {
            format!("Уважаемые пассажиры! Поезд следует до станции {term} с остановками: {}.", stops.join(", "))
        } else {
            format!("Уважаемые пассажиры! Поезд следует до станции {term} со всеми остановками.")
        }
    }
    pub fn closing(next: &str, is_term: bool) -> String {
        format!("Осторожно, двери закрываются. Следующая станция — {next}{}.", if is_term { ", конечная" } else { "" })
    }
    pub fn approach(st: &str, is_term: bool, side: &str) -> String {
        if is_term {
            format!("Станция {st}. Конечная. Поезд дальше не идёт, просьба выйти из вагонов.")
        } else {
            format!("Станция {st}. Платформа {side}.")
        }
    }
    pub const TERMINAL: &str = "Уважаемые пассажиры, при выходе из поезда не забывайте свои вещи.";
    pub fn missed(st: &str) -> String {
        format!("Поезд проследовал станцию {st} без остановки.")
    }
}
