// Логика информатора: из состояния TrainSim выводит, что показывать на экранах.
// Рендереры получают только этот объект — так их легко переиспользовать в 2D-симуляторе.

export function buildInformer(sim, opts = {}) {
  const stops = sim.stops, last = sim.last;
  const at = sim.atStopIdx();
  const nextIdx = sim.nextStopIdx();

  let phase, focus;
  if (sim.finished) { phase = 'terminal'; focus = last; }
  else if (sim.closing > 0) { phase = 'closing'; focus = nextIdx; }
  else if (sim.doorsOpen && at >= 0) { phase = 'dwell'; focus = at; }
  else if (nextIdx >= 0 && stops[nextIdx].pos - sim.pos < sim.p.approachDist) { phase = 'approach'; focus = nextIdx; }
  else { phase = 'running'; focus = nextIdx; }

  const nextAfterFocus = phase === 'dwell' ? nextIdx : focus;
  const stopping = [];
  stops.forEach((s, k) => {
    if (!s.stop) return;
    let status = k < focus ? 'passed' : k === focus ? 'current' : 'future';
    if (sim.served[k] === 'missed') status = 'missed';
    stopping.push({ k, st: s.st, pos: s.pos, status, terminal: k === last, origin: k === 0 });
  });

  // положение поезда в «индексах» остановочных станций (для маркера на схеме)
  let trainFrac = 0;
  for (let i = 0; i < stopping.length - 1; i++) {
    const a = stopping[i].pos, b = stopping[i + 1].pos;
    if (sim.pos >= a && sim.pos <= b) { trainFrac = i + (sim.pos - a) / Math.max(1, b - a); break; }
    if (sim.pos > b) trainFrac = i + 1;
  }

  const cur = focus >= 0 ? stops[focus] : null;
  const nxt = nextAfterFocus >= 0 ? stops[nextAfterFocus] : null;
  const clock = new Date((opts.clockBase ?? Date.now()) + sim.simTime * 1000);
  const upcoming = [];
  for (let j = focus + 1; j <= last && upcoming.length < 3; j++) if (stops[j].stop) upcoming.push(stops[j].st);

  return {
    phase,
    line: sim.line,
    route: sim.route,
    trainNo: opts.trainNo ?? sim.route.no,
    car: opts.car ?? 5,
    express: !!sim.route.express,
    origin: stops[0].st,
    terminal: stops[last].st,
    cur: cur && cur.st,
    curIsTerminal: focus === last,
    next: nxt && nxt.st,
    nextIsTerminal: nextAfterFocus === last,
    exitSide: focus >= 0 ? sim.exitSide(focus) : 'R',
    doors: { ...sim.doors },
    closing: sim.closing,
    speedKmh: sim.v * 3.6,
    distToFocus: cur ? Math.max(0, cur.pos - sim.pos) : 0,
    etaMin: cur ? Math.max(1, Math.round((cur.pos - sim.pos) / 1000 / 55 * 60)) : 0,
    stopping,
    trainFrac,
    upcoming,
    clock,
    tempOut: opts.tempOut ?? -3,
    tempIn: opts.tempIn ?? 21,
    message: opts.message || null,
  };
}
