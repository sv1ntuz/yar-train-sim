// Лобовой маршрутный указатель: янтарная светодиодная матрица.
import { FONT } from './common.js';

export const LED_SIZE = { w: 1200, h: 120 };
const COLS = 160, ROWS = 16;
let cacheKey = null, cacheCanvas = null;

function bitmap(left, text) {
  const c = document.createElement('canvas');
  c.width = COLS; c.height = ROWS;
  const x = c.getContext('2d');
  x.fillStyle = '#000'; x.fillRect(0, 0, COLS, ROWS);
  x.fillStyle = '#fff'; x.textBaseline = 'middle';
  x.font = `700 13px ${FONT}`;
  x.textAlign = 'left'; x.fillText(left, 2, ROWS / 2 + 1);
  const lw = x.measureText(left).width + 8;
  let px = 13;
  x.font = `700 ${px}px ${FONT}`;
  while (px > 8 && x.measureText(text).width > COLS - lw - 2) { px--; x.font = `700 ${px}px ${FONT}`; }
  x.textAlign = 'center'; x.fillText(text, lw + (COLS - lw) / 2, ROWS / 2 + 1);
  return x.getImageData(0, 0, COLS, ROWS).data;
}

export function renderLed(ctx, s) {
  const { w: W, h: H } = LED_SIZE;
  const text = s.terminal.ru.toUpperCase();
  const key = s.trainNo + '|' + text;
  if (key !== cacheKey) {
    const data = bitmap(String(s.trainNo), text);
    cacheCanvas = document.createElement('canvas');
    cacheCanvas.width = W; cacheCanvas.height = H;
    const c = cacheCanvas.getContext('2d');
    c.fillStyle = '#0b0a08'; c.fillRect(0, 0, W, H);
    const cw = W / COLS, ch = H / ROWS, r = Math.min(cw, ch) * 0.38;
    for (let yy = 0; yy < ROWS; yy++) for (let xx = 0; xx < COLS; xx++) {
      const on = data[(yy * COLS + xx) * 4] > 110;
      c.beginPath(); c.arc(xx * cw + cw / 2, yy * ch + ch / 2, r, 0, 7);
      c.fillStyle = on ? '#ffb020' : '#241b0c'; c.fill();
    }
    cacheKey = key;
  }
  ctx.drawImage(cacheCanvas, 0, 0);
}
