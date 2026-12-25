// Общие примитивы отрисовки для экранов информатора (Canvas 2D).
import { METRO_COLORS } from '../data/yaroslavl.js';

export const FONT = 'Inter, "Segoe UI", "Helvetica Neue", Arial, sans-serif';
export const font = (px, w = 600) => `${w} ${px}px ${FONT}`;

/** Ставит шрифт, уменьшая размер, пока текст не влезет в maxW. Возвращает итоговый размер. */
export function fitFont(ctx, text, maxW, px, w = 600, min = 12) {
  let s = px;
  ctx.font = font(s, w);
  while (s > min && ctx.measureText(text).width > maxW) { s -= 1; ctx.font = font(s, w); }
  return s;
}

export function rrect(ctx, x, y, w, h, r) {
  ctx.beginPath();
  ctx.roundRect(x, y, w, h, r);
}

export const pad2 = (n) => String(n).padStart(2, '0');
export const fmtTime = (d) => `${d.getHours()}:${pad2(d.getMinutes())}`;
export const fmtDate = (d) => `${d.getDate()}.${d.getMonth() + 1}`;
export const fmtTemp = (t) => (t > 0 ? '+' : t < 0 ? '−' : '') + Math.abs(Math.round(t)) + '°';

/** Бейдж линии (как «D2»/«D3» на МЦД). */
export function lineBadge(ctx, x, y, h, text, color, { invert = false } = {}) {
  ctx.font = font(h * 0.62, 800);
  const w = ctx.measureText(text).width + h * 0.5;
  rrect(ctx, x, y, w, h, h * 0.22);
  ctx.fillStyle = invert ? '#fff' : color;
  ctx.fill();
  ctx.fillStyle = invert ? color : '#fff';
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  ctx.fillText(text, x + w / 2, y + h / 2 + h * 0.03);
  return w;
}

/** Кружок линии метро с номером. */
export function metroDot(ctx, cx, cy, r, line) {
  const c = METRO_COLORS[line] || '#888';
  ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fillStyle = c; ctx.fill();
  if (line === '14') { ctx.lineWidth = r * 0.3; ctx.strokeStyle = '#e42313'; ctx.stroke(); }
  ctx.fillStyle = ['8', '14', '12', '11', '9', '10'].includes(line) ? '#222' : '#fff';
  ctx.font = font(r * 1.15, 800);
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  ctx.fillText(line === '14' ? 'МЦК' : line, cx, cy + r * 0.06);
}

export function metroLogo(ctx, cx, cy, r) {
  ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2);
  ctx.fillStyle = '#e42313'; ctx.fill();
  ctx.fillStyle = '#fff'; ctx.font = font(r * 1.3, 800);
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  ctx.fillText('М', cx, cy + r * 0.08);
}

/** Пиктограмма идущего человека. */
export function person(ctx, x, y, s, color) {
  ctx.save();
  ctx.translate(x, y); ctx.scale(s / 24, s / 24);
  ctx.fillStyle = color; ctx.strokeStyle = color;
  ctx.lineWidth = 2.6; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  ctx.beginPath(); ctx.arc(13.5, 3.2, 2.6, 0, Math.PI * 2); ctx.fill();
  ctx.beginPath();
  ctx.moveTo(12, 7.5); ctx.lineTo(10.5, 14.5);     // туловище
  ctx.moveTo(10.5, 14.5); ctx.lineTo(14, 18); ctx.lineTo(13.5, 23); // правая нога
  ctx.moveTo(10.5, 14.5); ctx.lineTo(8.5, 19); ctx.lineTo(5, 22);   // левая нога
  ctx.moveTo(12, 8); ctx.lineTo(16, 11); ctx.lineTo(19, 11);        // рука
  ctx.moveTo(11.5, 8.5); ctx.lineTo(8, 11.5); ctx.lineTo(6.5, 14.5);
  ctx.stroke();
  ctx.restore();
}

/** Знак «выход» — человек в проёме (зелёный/оранжевый квадрат). */
export function exitSign(ctx, x, y, s, bg) {
  rrect(ctx, x, y, s, s, s * 0.08); ctx.fillStyle = bg; ctx.fill();
  ctx.fillStyle = '#fff';
  ctx.fillRect(x + s * 0.58, y + s * 0.12, s * 0.3, s * 0.76);
  person(ctx, x + s * 0.02, y + s * 0.14, s * 0.7, '#fff');
}

export function arrow(ctx, x, y, len, dir, color, lw = 4) {
  const d = dir === 'L' ? -1 : 1;
  ctx.strokeStyle = color; ctx.lineWidth = lw; ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  ctx.beginPath();
  ctx.moveTo(x, y); ctx.lineTo(x + d * len, y);
  ctx.moveTo(x + d * (len - len * 0.4), y - len * 0.4); ctx.lineTo(x + d * len, y); ctx.lineTo(x + d * (len - len * 0.4), y + len * 0.4);
  ctx.stroke();
}

export function cross(ctx, cx, cy, s, color, lw = 4) {
  ctx.strokeStyle = color; ctx.lineWidth = lw; ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(cx - s, cy - s); ctx.lineTo(cx + s, cy + s);
  ctx.moveTo(cx + s, cy - s); ctx.lineTo(cx - s, cy + s);
  ctx.stroke();
}

export function clockIcon(ctx, cx, cy, r, color) {
  ctx.strokeStyle = color; ctx.lineWidth = r * 0.18; ctx.lineCap = 'round';
  ctx.beginPath(); ctx.arc(cx, cy, r, 0, Math.PI * 2); ctx.stroke();
  ctx.beginPath(); ctx.moveTo(cx, cy - r * 0.55); ctx.lineTo(cx, cy); ctx.lineTo(cx + r * 0.45, cy + r * 0.3); ctx.stroke();
}

export function calendarIcon(ctx, x, y, s, color) {
  ctx.strokeStyle = color; ctx.lineWidth = s * 0.09; ctx.lineJoin = 'round';
  rrect(ctx, x, y + s * 0.12, s, s * 0.88, s * 0.1); ctx.stroke();
  ctx.beginPath(); ctx.moveTo(x, y + s * 0.36); ctx.lineTo(x + s, y + s * 0.36); ctx.stroke();
  ctx.beginPath(); ctx.moveTo(x + s * 0.28, y); ctx.lineTo(x + s * 0.28, y + s * 0.22);
  ctx.moveTo(x + s * 0.72, y); ctx.lineTo(x + s * 0.72, y + s * 0.22); ctx.stroke();
}

export function trainIcon(ctx, x, y, s, color) {
  ctx.fillStyle = color;
  rrect(ctx, x + s * 0.18, y, s * 0.64, s * 0.78, s * 0.14); ctx.fill();
  ctx.fillStyle = '#1b2530';
  ctx.fillRect(x + s * 0.27, y + s * 0.12, s * 0.46, s * 0.26);
  ctx.beginPath(); ctx.arc(x + s * 0.33, y + s * 0.6, s * 0.06, 0, 7); ctx.arc(x + s * 0.67, y + s * 0.6, s * 0.06, 0, 7); ctx.fill();
  ctx.strokeStyle = color; ctx.lineWidth = s * 0.08;
  ctx.beginPath(); ctx.moveTo(x + s * 0.3, y + s * 0.8); ctx.lineTo(x + s * 0.18, y + s);
  ctx.moveTo(x + s * 0.7, y + s * 0.8); ctx.lineTo(x + s * 0.82, y + s); ctx.stroke();
}

export function busIcon(ctx, x, y, s, color) {
  ctx.fillStyle = color;
  rrect(ctx, x + s * 0.1, y, s * 0.8, s * 0.85, s * 0.12); ctx.fill();
  ctx.fillStyle = '#1b2530';
  ctx.fillRect(x + s * 0.2, y + s * 0.12, s * 0.6, s * 0.32);
  ctx.fillStyle = color;
  ctx.fillRect(x + s * 0.18, y + s * 0.82, s * 0.16, s * 0.18);
  ctx.fillRect(x + s * 0.66, y + s * 0.82, s * 0.16, s * 0.18);
}

export function thermoIcon(ctx, x, y, s, color) {
  ctx.strokeStyle = color; ctx.lineWidth = s * 0.1;
  rrect(ctx, x + s * 0.38, y, s * 0.24, s * 0.68, s * 0.12); ctx.stroke();
  ctx.beginPath(); ctx.arc(x + s * 0.5, y + s * 0.8, s * 0.18, 0, 7); ctx.fillStyle = color; ctx.fill();
}

/** Список пересадок станции в виде [{kind, label, lines?}] */
export function transfersOf(st) {
  const t = st?.transfers || {};
  const out = [];
  if (t.metro?.length) out.push({ kind: 'metro', lines: t.metro, label: 'Метро' });
  for (const r of t.rail || []) out.push({ kind: 'rail', label: r });
  for (const b of t.bus || []) out.push({ kind: 'bus', label: b });
  return out;
}
