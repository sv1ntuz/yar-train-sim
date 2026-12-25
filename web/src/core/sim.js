// Ядро движения поезда: позиция, скорость, двери, автоведение.
// Ничего не знает про отрисовку — информатор и будущий 2D-симулятор подписываются на события.

export const PARAMS = {
  aMax: 0.6,          // м/с², тяга (ЭП2Д ~0.6–0.7)
  bService: 0.75,     // м/с², служебное торможение
  bEmergency: 1.3,    // м/с², экстренное
  vMax: 110 / 3.6,    // конструкционная 120, в расписании ~110
  vCruise: 90 / 3.6,  // скорость автоведения
  platformTol: 130,   // м: остановка «у платформы», если голова в этих пределах
  approachDist: 700,  // м: объявление «Станция …»
  closeTime: 5,       // с: «Осторожно, двери закрываются» → двери закрыты
  dwell: 25, dwellOrigin: 45, turnaround: 90,
};

export class TrainSim {
  constructor(line) {
    this.line = line;
    this.mode = 'auto';
    this.loop = true;
    this.listeners = {};
    this.p = { ...PARAMS };
  }

  on(evt, fn) { (this.listeners[evt] ??= []).push(fn); }
  emit(evt, data = {}) { for (const fn of this.listeners[evt] || []) fn({ type: evt, ...data }); }

  setRoute(route, reverse = false) {
    let keys = route.stops.map((s) => (s.startsWith('~') ? { key: s.slice(1), stop: false } : { key: s, stop: true }));
    if (reverse) keys = keys.reverse();
    let pos = 0, prevKm = null;
    this.stops = keys.map(({ key, stop }) => {
      const st = this.line.stations[key];
      if (!st) throw new Error('Нет станции ' + key);
      if (prevKm !== null) pos += Math.abs(st.km - prevKm) * 1000;
      prevKm = st.km;
      return { key, st, pos, stop };
    });
    this.route = route;
    this.reverse = reverse;
    this.reset();
  }

  get last() { return this.stops.length - 1; }

  reset() {
    this.pos = 0; this.v = 0; this.throttle = 0; this.emergency = false;
    this.doors = { L: false, R: false };
    this.closing = 0;
    this.finished = false;
    this.turnTimer = 0;
    this.served = this.stops.map(() => false);
    this.approached = this.stops.map(() => false);
    this.simTime = this.simTime ?? 0;
    // на начальной станции стоим с открытыми дверями
    this.served[0] = true;
    this.doors[this.exitSide(0)] = true;
    this.dwell = this.p.dwellOrigin;
    this.emit('route-start', { idx: 0 });
  }

  /** Сторона выхода на станции k относительно направления движения. */
  exitSide(k) {
    const s = this.stops[k].st.side || 'R';
    return this.reverse ? (s === 'L' ? 'R' : 'L') : s;
  }

  get doorsOpen() { return this.doors.L || this.doors.R; }

  /** Индекс остановочной станции, у платформы которой стоит (или проходит) голова поезда. */
  atStopIdx() {
    let best = -1, bestD = Infinity;
    this.stops.forEach((s, k) => {
      const d = Math.abs(this.pos - s.pos);
      if (s.stop && d <= this.p.platformTol && d < bestD) { best = k; bestD = d; }
    });
    return best;
  }

  /** Ближайшая впереди остановка, на которой ещё не стояли. */
  nextStopIdx() {
    for (let k = 0; k <= this.last; k++) {
      const s = this.stops[k];
      if (s.stop && !this.served[k] && s.pos > this.pos - this.p.platformTol) return k;
    }
    return -1;
  }

  nextStopAfter(k) {
    for (let j = k + 1; j <= this.last; j++) if (this.stops[j].stop) return j;
    return -1;
  }

  // ---- команды (ручной режим и автоведение) ----

  openDoors(side) {
    if (this.v > 0.05) return this.emit('warn', { text: 'Двери: поезд в движении' });
    const at = this.atStopIdx();
    if (at < 0) return this.emit('warn', { text: 'Двери: поезд не у платформы' });
    if (this.closing > 0) return;
    if (!this.served[at]) {
      this.served[at] = true;
      this.emit('arrive', { idx: at });
    }
    if (!this.doors[side]) {
      this.doors[side] = true;
      this.emit('doors-open', { idx: at, side, wrongSide: side !== this.exitSide(at) });
    }
    if (at === this.last && !this.finished) {
      this.finished = true;
      this.turnTimer = this.p.turnaround;
      this.emit('terminal', { idx: at });
    }
  }

  closeDoors() {
    if (!this.doorsOpen || this.closing > 0) return;
    if (this.finished) return this.emit('warn', { text: 'Конечная: смените направление' });
    this.closing = this.p.closeTime;
    this.emit('doors-closing', { next: this.nextStopIdx() });
  }

  turnAround() {
    this.setRoute(this.route, !this.reverse);
  }

  // ---- шаг моделирования ----

  update(dt) {
    const STEP = 0.05;
    while (dt > 1e-6) {
      const h = Math.min(STEP, dt);
      this.step(h);
      dt -= h;
    }
  }

  step(dt) {
    this.simTime += dt;
    if (this.mode === 'auto') this.autopilot(dt);

    if (this.closing > 0) {
      this.closing -= dt;
      if (this.closing <= 0) {
        this.closing = 0;
        this.doors = { L: false, R: false };
        this.emit('doors-closed', { next: this.nextStopIdx() });
      }
    }

    // тяга блокируется при открытых дверях
    let th = this.throttle;
    if (this.doorsOpen && th > 0) th = 0;
    let a;
    if (th > 0) a = th * this.p.aMax * Math.max(0, 1 - (this.v / this.p.vMax) ** 2);
    else if (th < 0) a = th * (this.emergency ? this.p.bEmergency : this.p.bService);
    else a = -(0.015 + 0.00025 * this.v * this.v); // сопротивление движению
    const wasMoving = this.v > 0.05;
    this.v = Math.max(0, this.v + a * dt);
    this.pos += this.v * dt;

    const endPos = this.stops[this.last].pos + 100; // тупик/упор (в пределах платформы)
    if (this.pos > endPos) { this.pos = endPos; this.v = 0; }
    if (wasMoving && this.v <= 0.05 && this.emergency) this.emergency = false;

    // события пути
    const n = this.nextStopIdx();
    if (n >= 0 && !this.approached[n] && this.v > 1 && this.stops[n].pos - this.pos < this.p.approachDist) {
      this.approached[n] = true;
      this.emit('approach', { idx: n });
    }
    this.stops.forEach((s, k) => {
      if (s.stop && !this.served[k] && this.pos > s.pos + this.p.platformTol) {
        this.served[k] = 'missed';
        this.emit('missed', { idx: k });
      }
    });
  }

  autopilot(dt) {
    if (this.finished) {
      this.throttle = 0;
      if (this.loop) {
        this.turnTimer -= dt;
        if (this.turnTimer <= 0) this.turnAround();
      }
      return;
    }
    const at = this.atStopIdx();
    if (at >= 0 && this.v < 0.05 && (!this.served[at] || this.doorsOpen || this.closing > 0)) {
      this.v = 0;
      if (!this.served[at]) {
        this.throttle = 0;
        this.openDoors(this.exitSide(at));
        this.dwell = this.p.dwell;
        return;
      }
      if (this.doorsOpen || this.closing > 0) {
        this.throttle = 0;
        if (this.closing === 0) {
          this.dwell -= dt;
          if (this.dwell <= 0) this.closeDoors();
        }
        return;
      }
    }
    const n = this.nextStopIdx();
    if (n < 0) { this.throttle = -1; return; }
    const d = this.stops[n].pos - this.pos;
    if (d < 0.8 && this.v < 0.6) { this.pos = this.stops[n].pos; this.v = 0; this.throttle = 0; return; }
    const need = (this.v * this.v) / (2 * Math.max(d, 0.05));
    if (need > 0.5) {
      this.throttle = -Math.min(1.4, need / this.p.bService);
    } else {
      const vt = this.p.vCruise;
      this.throttle = this.v < vt - 1 ? 1 : this.v > vt + 0.5 ? -0.2 : 0.25;
    }
  }
}
