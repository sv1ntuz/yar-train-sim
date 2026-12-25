// Речевой информатор: гонг + синтез речи (Web Speech API, голос ru-RU если есть).

export class Announcer {
  constructor() {
    this.enabled = false;
    this.voice = null;
    this.ac = null;
    this.queue = [];
    this.busy = false;
    this.onText = null; // колбэк для журнала
    const pick = () => {
      const vs = window.speechSynthesis?.getVoices() || [];
      this.voice = vs.find((v) => v.lang?.startsWith('ru')) || null;
    };
    if (window.speechSynthesis) { pick(); speechSynthesis.onvoiceschanged = pick; }
  }

  enable(on) {
    this.enabled = on;
    if (on && !this.ac) this.ac = new (window.AudioContext || window.webkitAudioContext)();
    if (!on) { this.queue = []; window.speechSynthesis?.cancel(); }
  }

  chime() {
    if (!this.ac) return Promise.resolve();
    const t0 = this.ac.currentTime + 0.02;
    [[784, 0], [622, 0.38]].forEach(([f, dt]) => {
      const o = this.ac.createOscillator(), g = this.ac.createGain();
      o.type = 'sine'; o.frequency.value = f;
      g.gain.setValueAtTime(0, t0 + dt);
      g.gain.linearRampToValueAtTime(0.25, t0 + dt + 0.02);
      g.gain.exponentialRampToValueAtTime(0.001, t0 + dt + 1.1);
      o.connect(g).connect(this.ac.destination);
      o.start(t0 + dt); o.stop(t0 + dt + 1.2);
    });
    return new Promise((r) => setTimeout(r, 900));
  }

  say(text, { chime = true } = {}) {
    this.onText?.(text);
    if (!this.enabled) return;
    if (this.queue.length > 1) this.queue.shift(); // при ускорении времени не копим хвост
    this.queue.push({ text, chime });
    this.pump();
  }

  async pump() {
    if (this.busy || !this.queue.length) return;
    this.busy = true;
    const { text, chime } = this.queue.shift();
    if (chime) await this.chime();
    await new Promise((resolve) => {
      if (!window.speechSynthesis) return resolve();
      const u = new SpeechSynthesisUtterance(text);
      u.lang = 'ru-RU'; u.rate = 0.95;
      if (this.voice) u.voice = this.voice;
      u.onend = u.onerror = resolve;
      speechSynthesis.speak(u);
      setTimeout(resolve, 15000);
    });
    this.busy = false;
    this.pump();
  }
}

/** Тексты объявлений (по образцу пригородных поездов ЦППК). */
export const PHRASES = {
  start: (term, express, stops) => express
    ? `Уважаемые пассажиры! Поезд следует до станции ${term} с остановками: ${stops.join(', ')}.`
    : `Уважаемые пассажиры! Поезд следует до станции ${term} со всеми остановками.`,
  closing: (next, isTerm) => `Осторожно, двери закрываются. Следующая станция — ${next}${isTerm ? ', конечная' : ''}.`,
  approach: (st, isTerm, side) => isTerm
    ? `Станция ${st}. Конечная. Поезд дальше не идёт, просьба выйти из вагонов.`
    : `Станция ${st}. Платформа ${side === 'L' ? 'слева' : 'справа'}.`,
  terminal: () => 'Уважаемые пассажиры, при выходе из поезда не забывайте свои вещи.',
  missed: (st) => `Поезд проследовал станцию ${st} без остановки.`,
};
