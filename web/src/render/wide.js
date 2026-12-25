// Широкий салонный экран (над дверями, «растянутый» LCD ~ 1920×400).
import {
  font, fitFont, rrect, lineBadge, metroDot, metroLogo, trainIcon, busIcon, clockIcon,
  calendarIcon, thermoIcon, fmtTime, fmtDate, fmtTemp, transfersOf, arrow,
} from './common.js';

export const WIDE_SIZE = { w: 1920, h: 440 };

const C = {
  bg: '#141d26', panel: '#1d2834', panel2: '#25323f', text: '#f2f5f7', dim: '#8796a5',
  passed: '#4c5967', closing: '#d9452b', terminal: '#55687a',
};

const TIPS = [
  'Не забывайте свои вещи',
  'Курение в поезде запрещено',
  'Связь с машинистом — кнопка у дверей',
  'Не прислоняйтесь к дверям',
  'Проезд оплачивается до посадки',
];

export function renderWide(ctx, s, t) {
  const { w: W, h: H } = WIDE_SIZE;
  ctx.fillStyle = C.bg; ctx.fillRect(0, 0, W, H);
  const LP = 540;
  leftPanel(ctx, 0, 0, LP, H, s, t);
  banner(ctx, LP + 34, 30, W - LP - 70, 112, s, t);
  strip(ctx, LP + 34, 160, W - LP - 70, H - 175, s, t);
}

function leftPanel(ctx, x, y, w, h, s, t) {
  ctx.fillStyle = C.panel; ctx.fillRect(x, y, w, h);
  const px = x + 30;
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';

  ctx.fillStyle = C.dim; ctx.font = font(20, 500);
  ctx.fillText(`ЭП2ДМ · № ${s.trainNo} · вагон ${s.car}`, px, y + 40);

  ctx.fillStyle = C.dim; ctx.font = font(22, 500);
  ctx.fillText(s.express ? 'Экспресс до станции' : 'Поезд следует до', px, y + 80);
  ctx.fillStyle = C.text;
  fitFont(ctx, s.terminal.ru.toUpperCase(), w - 60, 38, 800);
  ctx.fillText(s.terminal.ru.toUpperCase(), px, y + 122);

  ctx.fillStyle = '#2f3d4b'; ctx.fillRect(px, y + 144, w - 60, 2);

  // блок пересадок / «далее»
  const tr = transfersOf(s.cur);
  let yy = y + 182;
  if (tr.length && s.phase !== 'running') {
    ctx.fillStyle = C.dim; ctx.font = font(20, 500);
    ctx.fillText('Пересадки', px, yy); yy += 16;
    for (const item of tr.slice(0, 3)) {
      rrect(ctx, px, yy, w - 60, 44, 6); ctx.fillStyle = C.panel2; ctx.fill();
      let ix = px + 12;
      if (item.kind === 'metro') {
        metroLogo(ctx, ix + 14, yy + 22, 14); ix += 38;
        for (const l of item.lines) { metroDot(ctx, ix + 12, yy + 22, 12, l); ix += 30; }
      } else if (item.kind === 'rail') { trainIcon(ctx, ix, yy + 8, 28, '#cfd8e0'); ix += 38; }
      else { busIcon(ctx, ix, yy + 9, 26, '#cfd8e0'); ix += 38; }
      ctx.fillStyle = C.text; ctx.textAlign = 'left';
      const label = item.kind === 'metro' ? 'Метро' : item.label;
      fitFont(ctx, label, x + w - 30 - ix - 12, 21, 600);
      ctx.textBaseline = 'middle'; ctx.fillText(label, ix + 4, yy + 23); ctx.textBaseline = 'alphabetic';
      yy += 52;
    }
  } else {
    ctx.fillStyle = C.dim; ctx.font = font(20, 500);
    ctx.fillText(s.upcoming.length ? 'Далее остановки' : 'Конечная станция', px, yy);
    yy += 36;
    for (const st of s.upcoming) {
      ctx.beginPath(); ctx.arc(px + 8, yy - 7, 6, 0, 7); ctx.fillStyle = s.line.color; ctx.fill();
      ctx.fillStyle = C.text; fitFont(ctx, st.ru, w - 90, 24, 600);
      ctx.fillText(st.ru, px + 26, yy); yy += 36;
    }
  }

  // низ: время, дата, температура, подсказка
  ctx.textAlign = 'left';
  const by = y + h - 30;
  ctx.fillStyle = '#2f3d4b'; ctx.fillRect(px, by - 52, w - 60, 2);
  clockIcon(ctx, px + 13, by - 12, 12, C.dim);
  ctx.fillStyle = C.text; ctx.font = font(30, 700); ctx.fillText(fmtTime(s.clock), px + 34, by);
  calendarIcon(ctx, px + 140, by - 25, 24, C.dim);
  ctx.font = font(24, 600); ctx.textAlign = 'left'; ctx.fillText(fmtDate(s.clock), px + 172, by);
  thermoIcon(ctx, px + 250, by - 26, 28, C.dim);
  ctx.textAlign = 'left'; ctx.fillText(`${fmtTemp(s.tempOut)}  ${fmtTemp(s.tempIn)}`, px + 282, by);
  const tip = TIPS[Math.floor(t / 9000) % TIPS.length];
  ctx.fillStyle = C.dim; ctx.font = font(18, 500);
  ctx.fillText(tip, px, by - 66);
}

function banner(ctx, x, y, w, h, s, t) {
  let bg = s.line.color;
  let main, sub;
  const name = s.cur ? s.cur.ru.toUpperCase() : '';
  const en = s.cur ? s.cur.en.toUpperCase() : '';
  switch (s.phase) {
    case 'closing': {
      const blink = Math.floor(t / 500) % 2 === 0;
      bg = blink ? C.closing : '#a8331f';
      main = 'Осторожно, двери закрываются';
      sub = `Следующая остановка ${s.cur?.ru ?? ''} · Mind the closing doors`;
      break;
    }
    case 'dwell':
      main = `Станция ${name}`;
      sub = `${s.cur.en}`;
      break;
    case 'terminal':
      bg = C.terminal;
      main = `Конечная ${name}`;
      sub = 'Terminal station. Please leave the train';
      break;
    case 'approach':
      main = `Станция ${name}`;
      sub = `Arriving at ${en}`;
      break;
    default:
      main = `Следующая остановка ${name}`;
      sub = `Next station is ${en}`;
  }
  if (s.message) { bg = '#e0a400'; main = s.message; sub = 'Информационное сообщение'; }

  ctx.beginPath();
  ctx.moveTo(x, y); ctx.lineTo(x + w, y); ctx.lineTo(x + w - 40, y + h); ctx.lineTo(x, y + h); ctx.closePath();
  ctx.fillStyle = bg; ctx.fill();

  const bh = 64;
  const bw = lineBadge(ctx, x + 22, y + (h - bh) / 2, bh, s.line.badge, bg === s.line.color ? s.line.color : bg, { invert: true });
  const tx = x + 22 + bw + 26;
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic'; ctx.fillStyle = '#fff';
  fitFont(ctx, main, w - (tx - x) - 70, 46, 800);
  ctx.fillText(main, tx, y + 58);
  ctx.fillStyle = 'rgba(255,255,255,0.88)';
  fitFont(ctx, sub, w - (tx - x) - 70, 24, 600);
  ctx.fillText(sub, tx, y + 92);

  // сторона выхода
  if ((s.phase === 'approach' || s.phase === 'dwell') && !s.message) {
    const txt = s.exitSide === 'L' ? 'Выход слева' : 'Выход справа';
    ctx.font = font(22, 700);
    const tw = ctx.measureText(txt).width;
    const ex = x + w - 90 - tw - 50;
    rrect(ctx, ex, y + h - 40, tw + 64, 32, 6); ctx.fillStyle = 'rgba(0,0,0,0.25)'; ctx.fill();
    ctx.fillStyle = '#fff';
    if (s.exitSide === 'L') { arrow(ctx, ex + 38, y + h - 24, 26, 'L', '#fff', 4); ctx.fillText(txt, ex + 48, y + h - 16); }
    else { ctx.fillText(txt, ex + 12, y + h - 16); arrow(ctx, ex + tw + 22, y + h - 24, 26, 'R', '#fff', 4); }
  }
}

/** Какие остановки поместятся на схеме: начальная, «…», окно вокруг текущей, «…», конечная. */
function visibleItems(stopping, focusI, maxSlots = 9) {
  const n = stopping.length;
  for (let K = Math.min(n, maxSlots); K >= 1; K--) {
    const from = Math.max(0, Math.min(focusI - 2, n - K));
    const set = new Set([0, n - 1]);
    for (let i = from; i < from + K; i++) set.add(i);
    const idx = [...set].sort((a, b) => a - b);
    const items = [];
    idx.forEach((i, q) => {
      if (q > 0 && i - idx[q - 1] > 1) items.push({ gap: true });
      items.push({ i });
    });
    if (items.length <= maxSlots) return items;
  }
  return [{ i: 0 }, { gap: true }, { i: n - 1 }];
}

function strip(ctx, x, y, w, h, s, t) {
  const st = s.stopping;
  const focusI = Math.max(0, st.findIndex((p) => p.status === 'current'));
  const items = visibleItems(st, focusI);
  const lineY = y + h - 52;
  const left = x + 70, right = x + w - 250; // справа место под наклонную подпись конечной
  // разрыв «…» занимает половину слота
  let acc = 0;
  items.forEach((it, j) => {
    if (j > 0) acc += ((items[j - 1].gap ? 0.5 : 1) + (it.gap ? 0.5 : 1)) / 2;
    it.u = acc;
  });
  items.forEach((it) => { it.x = left + (it.u / Math.max(1, acc)) * (right - left); });

  // направление
  arrow(ctx, x + 6, lineY, 34, 'R', C.dim, 4);

  // линии между соседними
  for (let j = 0; j < items.length - 1; j++) {
    const a = items[j], b = items[j + 1];
    const ia = a.gap ? items[j - 1].i : a.i;
    const passed = ia < focusI;
    ctx.strokeStyle = passed ? C.passed : s.line.color;
    ctx.lineWidth = 7; ctx.lineCap = 'butt';
    ctx.setLineDash(a.gap || b.gap ? [2, 12] : []);
    ctx.beginPath(); ctx.moveTo(a.x, lineY); ctx.lineTo(b.x, lineY); ctx.stroke();
  }
  ctx.setLineDash([]);

  // маркер поезда
  const segI = Math.floor(s.trainFrac), f = s.trainFrac - segI;
  const ja = items.findIndex((it) => it.i === segI), jb = items.findIndex((it) => it.i === segI + 1);
  if (ja >= 0 && jb === ja + 1 && f > 0.001 && s.phase !== 'dwell') {
    const mx = items[ja].x + (items[jb].x - items[ja].x) * f;
    const pulse = 0.5 + 0.5 * Math.sin(t / 220);
    ctx.beginPath(); ctx.arc(mx, lineY, 13 + pulse * 6, 0, 7);
    ctx.fillStyle = `rgba(255,255,255,${0.15 + 0.15 * pulse})`; ctx.fill();
    rrect(ctx, mx - 16, lineY - 9, 32, 18, 7); ctx.fillStyle = '#fff'; ctx.fill();
    ctx.fillStyle = s.line.color; ctx.fillRect(mx + 6, lineY - 5, 6, 6);
  }

  // точки и подписи
  for (const it of items) {
    if (it.gap) {
      for (let d = -1; d <= 1; d++) {
        ctx.beginPath(); ctx.arc(it.x + d * 12, lineY, 4.5, 0, 7); ctx.fillStyle = C.dim; ctx.fill();
      }
      continue;
    }
    const p = st[it.i];
    const isCur = p.status === 'current';
    const passed = p.status === 'passed' || p.status === 'missed';
    if (isCur) {
      ctx.beginPath(); ctx.arc(it.x, lineY, 17, 0, 7);
      ctx.fillStyle = C.bg; ctx.fill();
      ctx.lineWidth = 6; ctx.strokeStyle = '#fff'; ctx.stroke();
      ctx.beginPath(); ctx.arc(it.x, lineY, 7, 0, 7); ctx.fillStyle = s.line.color; ctx.fill();
    } else {
      ctx.beginPath(); ctx.arc(it.x, lineY, p.terminal ? 12 : 10, 0, 7);
      ctx.fillStyle = passed ? C.passed : s.line.color; ctx.fill();
      ctx.lineWidth = 3; ctx.strokeStyle = C.bg; ctx.stroke();
    }
    // подпись под углом
    ctx.save();
    ctx.translate(it.x + 4, lineY - 30);
    ctx.rotate(-Math.PI / 6);
    ctx.textAlign = 'left'; ctx.textBaseline = 'middle';
    let label = isCur ? p.st.ru.toUpperCase() : p.st.ru;
    if (p.status === 'missed') label += ' ✕';
    fitFont(ctx, label, isCur ? 330 : 270, isCur ? 28 : 23, isCur ? 800 : 600);
    ctx.fillStyle = isCur ? '#fff' : passed ? C.dim : '#dfe6ec';
    ctx.fillText(label, 0, 0);
    ctx.restore();
    // пересадки под точкой
    const metro = p.st.transfers?.metro || [];
    metro.forEach((l, q) => metroDot(ctx, it.x - (metro.length - 1) * 13 + q * 26, lineY + 34, 11, l));
    if (!metro.length && (p.st.transfers?.rail?.length)) trainIcon(ctx, it.x - 11, lineY + 22, 22, C.dim);
  }
}
