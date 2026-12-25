// Дверной экран (узкий LCD над дверью, ~1280×240). side — сторона вагона, над чьей дверью экран.
import {
  font, fitFont, rrect, lineBadge, metroDot, exitSign, cross, person, arrow,
  clockIcon, calendarIcon, fmtTime, fmtDate, fmtTemp,
} from './common.js';

export const DOOR_SIZE = { w: 1280, h: 240 };

const C = { bg1: '#2d3741', bg2: '#1f272f', text: '#eef2f5', dim: '#aab4bd', no: '#e8622c', ok: '#2fb34a' };

export function renderDoor(ctx, s, t, side) {
  const { w: W, h: H } = DOOR_SIZE;
  const g = ctx.createLinearGradient(0, 0, 0, H);
  g.addColorStop(0, C.bg1); g.addColorStop(1, C.bg2);
  ctx.fillStyle = g; ctx.fillRect(0, 0, W, H);

  const opensHere = s.exitSide === side;
  let mode;
  if (s.message) mode = 'message';
  else if (s.phase === 'closing') mode = 'closing';
  else if (s.phase === 'dwell' || s.phase === 'terminal' || s.phase === 'approach') mode = 'station';
  else mode = s.doorMode || (Math.floor(t / 7000) % 2 === 0 ? 'next' : 'strip');

  if (mode === 'strip') return stripMode(ctx, W, H, s);

  ctx.textAlign = 'center'; ctx.textBaseline = 'alphabetic';
  if (mode === 'message') {
    ctx.fillStyle = '#ffc531';
    fitFont(ctx, s.message, W - 80, 52, 800);
    ctx.fillText(s.message, W / 2, 110);
  } else if (mode === 'closing') {
    const blink = Math.floor(t / 450) % 2 === 0;
    ctx.fillStyle = blink ? '#ff6a4d' : '#ffb3a3';
    fitFont(ctx, 'Осторожно, двери закрываются', W - 80, 56, 800);
    ctx.fillText('Осторожно, двери закрываются', W / 2, 100);
    ctx.fillStyle = C.dim; ctx.font = font(26, 500);
    ctx.fillText(`Следующая: ${s.cur?.ru ?? ''}`, W / 2, 145);
  } else {
    const label = mode === 'next' ? 'Следующая станция' : s.phase === 'terminal' ? 'Конечная' : null;
    const nameY = label ? 112 : 98;
    if (label) { ctx.fillStyle = C.dim; ctx.font = font(24, 500); ctx.fillText(label, W / 2, 48); }
    const name = s.cur?.ru ?? '';
    ctx.fillStyle = s.line.color;
    const px = fitFont(ctx, name, W - 300, 66, 600);
    const tw = ctx.measureText(name).width;
    ctx.fillText(name, W / 2 - 34, nameY);
    lineBadge(ctx, W / 2 - 34 + tw / 2 + 18, nameY - px * 0.72, px * 0.55, s.line.badge, s.line.color);
    ctx.textAlign = 'center'; ctx.textBaseline = 'alphabetic';
    ctx.fillStyle = C.dim; ctx.font = font(26, 500);
    ctx.fillText(s.cur?.en ?? '', W / 2, nameY + 40);
  }

  bottomRow(ctx, W, H, s, side, opensHere, mode);

  // полоса внизу (как на ЭП2ДМ: зелёная — выход здесь)
  const showBar = s.phase === 'dwell' || s.phase === 'terminal' || (s.phase === 'approach' && s.distToFocus < 300);
  if (mode === 'station' && showBar) {
    ctx.fillStyle = opensHere ? C.ok : C.no;
    ctx.fillRect(0, H - 10, W, 10);
  }
}

function bottomRow(ctx, W, H, s, side, opensHere, mode) {
  const y = H - 46;
  ctx.textBaseline = 'middle'; ctx.textAlign = 'left';
  // слева: выход здесь / с другой стороны
  if (mode === 'station' || mode === 'closing') {
    if (opensHere && mode === 'station') {
      exitSign(ctx, 36, y - 20, 40, C.ok);
      ctx.fillStyle = C.text; ctx.font = font(22, 600); ctx.fillText('Выход', 88, y);
    } else {
      cross(ctx, 50, y, 12, C.no, 5);
      rrect(ctx, 74, y - 20, 40, 40, 4); ctx.fillStyle = C.no; ctx.fill();
      person(ctx, 80, y - 15, 30, '#fff');
      ctx.fillStyle = C.text; ctx.font = font(20, 600);
      ctx.fillText(mode === 'closing' ? 'Не задерживайте двери' : 'Выход с другой стороны', 126, y);
    }
  } else {
    ctx.fillStyle = C.dim; ctx.font = font(22, 500);
    ctx.fillText(`№ ${s.trainNo} → ${s.terminal.ru}`, 36, y);
  }

  // центр: дата, время, температура
  const cx = W / 2 - 200;
  calendarIcon(ctx, cx, y - 14, 26, C.dim);
  ctx.fillStyle = C.text; ctx.font = font(28, 700); ctx.fillText(fmtDate(s.clock), cx + 38, y + 1);
  clockIcon(ctx, cx + 140, y, 14, C.dim);
  ctx.fillText(fmtTime(s.clock), cx + 164, y + 1);
  rrect(ctx, cx + 270, y - 20, 70, 40, 4); ctx.strokeStyle = C.text; ctx.lineWidth = 2; ctx.stroke();
  ctx.textAlign = 'center'; ctx.fillText(fmtTemp(s.tempOut), cx + 305, y + 1);
  ctx.fillText(fmtTemp(s.tempIn), cx + 390, y + 1);

  // справа: стрелка к выходу на станции
  if (mode === 'station') {
    const ex = W - 130;
    exitSign(ctx, ex, y - 20, 40, opensHere ? C.ok : '#56636f');
    arrow(ctx, ex + 52, y, 40, s.exitSide, C.text, 5);
  } else {
    ctx.textAlign = 'right'; ctx.fillStyle = C.dim; ctx.font = font(22, 500);
    ctx.fillText(`${Math.round(s.speedKmh)} км/ч`, W - 36, y);
  }
  ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
}

/** Режим «лента»: несколько следующих остановок с пересадками (как на МЦД). */
function stripMode(ctx, W, H, s) {
  const list = s.stopping.filter((p) => p.status === 'current' || p.status === 'future').slice(0, 4);
  const lineY = 150;
  const x0 = 120, x1 = W - 80;
  arrow(ctx, 34, 66, 40, 'R', C.text, 5);
  ctx.strokeStyle = s.line.color; ctx.lineWidth = 6;
  ctx.beginPath(); ctx.moveTo(x0 - 40, lineY); ctx.lineTo(x1 + 60, lineY); ctx.stroke();
  const step = (x1 - x0) / Math.max(1, 4);
  list.forEach((p, i) => {
    const x = x0 + i * step + step * 0.12;
    ctx.beginPath(); ctx.arc(x, lineY, i === 0 ? 11 : 8, 0, 7);
    ctx.fillStyle = i === 0 ? '#fff' : C.bg2; ctx.fill();
    ctx.lineWidth = 4; ctx.strokeStyle = s.line.color; ctx.stroke();
    ctx.textAlign = 'left'; ctx.textBaseline = 'alphabetic';
    ctx.fillStyle = i === 0 ? '#fff' : C.text;
    fitFont(ctx, p.st.ru, step - 30, 32, 700);
    ctx.fillText(p.st.ru, x - 12, 62);
    ctx.fillStyle = C.dim; fitFont(ctx, p.st.en, step - 30, 20, 500);
    ctx.fillText(p.st.en, x - 12, 92);
    const metro = p.st.transfers?.metro || [];
    metro.forEach((l, q) => metroDot(ctx, x + q * 28, 118, 11, l));
  });
  if (s.stopping.filter((p) => p.status === 'future').length > 3) {
    for (let d = 0; d < 3; d++) {
      ctx.beginPath(); ctx.arc(x1 + 10 + d * 16, lineY, 4.5, 0, 7); ctx.fillStyle = C.dim; ctx.fill();
    }
  }
  ctx.fillStyle = C.dim; ctx.font = font(22, 500); ctx.textAlign = 'left';
  ctx.fillText(`Поезд следует до станции ${s.terminal.ru}`, 34, H - 34);
  ctx.textAlign = 'right';
  ctx.fillText(fmtTime(s.clock), W - 36, H - 34);
  ctx.textAlign = 'left';
}
