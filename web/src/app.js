import { LINE } from './data/yaroslavl.js';
import { TrainSim } from './core/sim.js';
import { buildInformer } from './core/informer.js';
import { renderWide, WIDE_SIZE } from './render/wide.js';
import { renderDoor, DOOR_SIZE } from './render/door.js';
import { renderLed, LED_SIZE } from './render/led.js';
import { Announcer, PHRASES } from './audio/announcer.js';

const $ = (id) => document.getElementById(id);
const setup = (id, size) => {
  const c = $(id); c.width = size.w; c.height = size.h;
  return c.getContext('2d');
};
const ctxWide = setup('wide', WIDE_SIZE);
const ctxL = setup('doorL', DOOR_SIZE);
const ctxR = setup('doorR', DOOR_SIZE);
const ctxLed = setup('led', LED_SIZE);

const sim = new TrainSim(LINE);
const ann = new Announcer();
const ui = { paused: false, scale: 1, message: null, trainNo: null, clockBase: Date.now() };

// ---- журнал и объявления ----
function log(text) {
  const p = document.createElement('p');
  const d = new Date(ui.clockBase + sim.simTime * 1000);
  p.innerHTML = `<time>${d.toLocaleTimeString('ru-RU')}</time>`;
  p.append(text);
  $('log').prepend(p);
  while ($('log').children.length > 60) $('log').lastChild.remove();
}
ann.onText = (t) => log('🔊 ' + t);
const stName = (k) => sim.stops[k].st.ru;

sim.on('route-start', () => {
  const stops = sim.stops.filter((s) => s.stop).slice(1).map((s) => s.st.ru);
  ann.say(PHRASES.start(stName(sim.last), !!sim.route.express, stops));
});
sim.on('doors-closing', ({ next }) => next >= 0 && ann.say(PHRASES.closing(stName(next), next === sim.last)));
sim.on('approach', ({ idx }) => ann.say(PHRASES.approach(stName(idx), idx === sim.last, sim.exitSide(idx))));
sim.on('terminal', () => ann.say(PHRASES.terminal(), { chime: false }));
sim.on('missed', ({ idx }) => ann.say(PHRASES.missed(stName(idx))));
sim.on('doors-open', ({ idx, side, wrongSide }) =>
  log(`Двери ${side === 'L' ? 'левые' : 'правые'} открыты — ${stName(idx)}${wrongSide ? ' ⚠ не та сторона!' : ''}`));
sim.on('arrive', ({ idx }) => log(`Прибытие: ${stName(idx)}`));
sim.on('warn', ({ text }) => log('⚠ ' + text));

// ---- маршруты ----
LINE.routes.forEach((r) => $('route').add(new Option(`${r.name} (№${r.no})`, r.id)));
function startRoute() {
  const r = LINE.routes.find((x) => x.id === $('route').value);
  ui.trainNo = null; $('trainNo').value = r.no;
  sim.setRoute(r, $('reverse').checked);
  log(`Маршрут: ${sim.stops[0].st.ru} → ${sim.stops[sim.last].st.ru}`);
}
$('route').onchange = startRoute;
$('reverse').onchange = startRoute;
$('restart').onclick = startRoute;
$('trainNo').oninput = (e) => { ui.trainNo = e.target.value || null; };
// при обороте синхронизируем чекбокс направления
sim.on('route-start', () => { $('reverse').checked = !!sim.reverse; });

// ---- управление ----
const SCALES = [1, 2, 5, 10, 30];
SCALES.forEach((k) => {
  const b = document.createElement('button');
  b.textContent = '×' + k; b.dataset.k = k;
  b.onclick = () => setScale(k);
  $('scales').append(b, ' ');
});
function setScale(k) {
  ui.scale = k;
  document.querySelectorAll('#scales button').forEach((b) => b.classList.toggle('on', +b.dataset.k === k));
}
setScale(1);

function togglePause() { ui.paused = !ui.paused; $('pause').textContent = ui.paused ? 'Продолжить' : 'Пауза'; }
$('pause').onclick = togglePause;
$('sound').onclick = () => {
  ann.enable(!ann.enabled);
  $('sound').textContent = ann.enabled ? '🔊 Звук' : '🔇 Звук';
  $('sound').classList.toggle('on', ann.enabled);
};
function setMode(m) {
  sim.mode = m;
  $('modeAuto').classList.toggle('on', m === 'auto');
  $('modeManual').classList.toggle('on', m === 'manual');
  if (m === 'manual') { sim.throttle = 0; $('throttle').value = 0; }
}
$('modeAuto').onclick = () => setMode('auto');
$('modeManual').onclick = () => setMode('manual');
$('loop').onchange = (e) => { sim.loop = e.target.checked; };

const manual = () => sim.mode === 'manual' || (log('Переключитесь в ручной режим'), false);
function setThrottle(v) {
  v = Math.max(-100, Math.min(100, v));
  $('throttle').value = v; sim.throttle = v / 100;
  if (v > -100) sim.emergency = false;
}
$('throttle').oninput = (e) => manual() && setThrottle(+e.target.value);
$('emerg').onclick = () => { if (manual()) { setThrottle(-100); sim.emergency = true; log('Экстренное торможение'); } };
$('openL').onclick = () => manual() && sim.openDoors('L');
$('openR').onclick = () => manual() && sim.openDoors('R');
$('close').onclick = () => manual() && sim.closeDoors();
$('flipSide').onclick = () => {
  const k = sim.atStopIdx() >= 0 ? sim.atStopIdx() : sim.nextStopIdx();
  if (k < 0) return;
  const st = sim.stops[k].st;
  st.side = st.side === 'L' ? 'R' : 'L';
  log(`Сторона платформы «${st.ru}» (из Москвы): ${st.side === 'L' ? 'слева' : 'справа'}`);
};
$('sendMsg').onclick = () => {
  ui.message = $('msg').value.trim() || null;
  if (ui.message) ann.say(ui.message);
};
$('clearMsg').onclick = () => { ui.message = null; };

addEventListener('keydown', (e) => {
  if (e.target.tagName === 'INPUT' && e.target.type !== 'range' && e.target.type !== 'checkbox') return;
  const k = e.key.toLowerCase();
  if (k === ' ') { e.preventDefault(); togglePause(); return; }
  if (k === 'm' || k === 'ь') { setMode(sim.mode === 'auto' ? 'manual' : 'auto'); return; }
  if (sim.mode !== 'manual') return;
  if (k === 'w' || k === 'ц' || k === 'arrowup') { e.preventDefault(); setThrottle(+$('throttle').value + 25); }
  if (k === 's' || k === 'ы' || k === 'arrowdown') { e.preventDefault(); setThrottle(+$('throttle').value - 25); }
  if (k === 'x' || k === 'ч') { setThrottle(-100); sim.emergency = true; }
  if (k === 'q' || k === 'й') sim.openDoors('L');
  if (k === 'e' || k === 'у') sim.openDoors('R');
  if (k === 'c' || k === 'с') sim.closeDoors();
});

// ---- цикл ----
const PHASE_RU = { dwell: 'стоянка', closing: 'закрытие', running: 'в пути', approach: 'прибытие', terminal: 'конечная' };
let lastT = performance.now();
function frame(t) {
  const dt = Math.min(0.25, (t - lastT) / 1000);
  lastT = t;
  if (!ui.paused) sim.update(dt * ui.scale);
  if (sim.mode === 'auto') $('throttle').value = Math.round(sim.throttle * 100);

  const s = buildInformer(sim, { clockBase: ui.clockBase, message: ui.message, trainNo: ui.trainNo ?? undefined });
  s.doorMode = qp.get('door'); // отладка: ?door=strip|next
  renderWide(ctxWide, s, t);
  renderDoor(ctxL, s, t, 'L');
  renderDoor(ctxR, s, t, 'R');
  renderLed(ctxLed, s);

  $('sSpeed').textContent = `${Math.round(s.speedKmh)} км/ч`;
  $('sKm').textContent = `${(sim.pos / 1000).toFixed(2)} км`;
  $('sPhase').textContent = PHASE_RU[s.phase];
  $('sSt').textContent = s.cur?.ru ?? '—';
  $('sDist').textContent = s.phase === 'dwell' || s.phase === 'terminal' ? '—' : `${Math.round(s.distToFocus)} м`;
  $('sTh').textContent = `${Math.round(sim.throttle * 100)}%`;
  requestAnimationFrame(frame);
}

const qp = new URLSearchParams(location.search);
// параметры URL: ?route=sp&rev=1&ff=600 (перемотка, с) — удобно для отладки
if (qp.get('route')) $('route').value = qp.get('route');
if (qp.get('rev')) $('reverse').checked = true;
startRoute();
if (qp.get('ff')) sim.update(+qp.get('ff'));
requestAnimationFrame(frame);

// для отладки из консоли
Object.assign(window, { sim, LINE });
