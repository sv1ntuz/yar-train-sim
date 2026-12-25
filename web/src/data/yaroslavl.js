// Ярославское направление МЖД.
// ВНИМАНИЕ: километраж приблизительный, сторона платформы (side) — заглушка 'R'
// (задана для движения ИЗ Москвы; при обратном движении инвертируется автоматически).
// Проверить и поправить по реальным данным перед использованием в симуляторе.

const TR = {
  а: 'a', б: 'b', в: 'v', г: 'g', д: 'd', е: 'e', ё: 'yo', ж: 'zh', з: 'z', и: 'i', й: 'y',
  к: 'k', л: 'l', м: 'm', н: 'n', о: 'o', п: 'p', р: 'r', с: 's', т: 't', у: 'u', ф: 'f',
  х: 'kh', ц: 'ts', ч: 'ch', ш: 'sh', щ: 'sch', ъ: '', ы: 'y', ь: '', э: 'e', ю: 'yu', я: 'ya',
};

/** Транслитерация в стиле указателей Москвы: «Марьина Роща» → «Maryina Roscha». */
export function translit(ru) {
  let out = '';
  for (const ch of ru) {
    const low = ch.toLowerCase();
    const t = TR[low];
    if (t === undefined) { out += ch; continue; }
    out += ch !== low && t ? t[0].toUpperCase() + t.slice(1) : t;
  }
  return out;
}

// transfers: metro — номера линий метро/МЦК ('14'), rail — вокзалы/направления, bus — автобусы
const st = (ru, km, extra = {}) => ({ ru, km, side: 'R', transfers: {}, ...extra });

const stations = {
  msk: st('Москва Ярославская', 0, {
    en: 'Moscow Yaroslavskaya', side: 'L',
    transfers: { metro: ['1', '5'], rail: ['Ленинградский вокзал', 'Казанский вокзал'] },
  }),
  malenkovskaya: st('Маленковская', 3),
  moskva3: st('Москва-3', 5, { en: 'Moscow-3' }),
  severyanin: st('Северянин', 7),
  losinoostrovskaya: st('Лосиноостровская', 10),
  los: st('Лось', 12, { en: 'Los' }),
  perlovskaya: st('Перловская', 14),
  tayninskaya: st('Тайнинская', 16),
  mytishchi: st('Мытищи', 18, { transfers: { bus: ['Автобусы по г. Мытищи'] } }),
  stroitel: st('Строитель', 21),
  chelyuskinskaya: st('Челюскинская', 23),
  tarasovskaya: st('Тарасовская', 25),
  klyazma: st('Клязьма', 26),
  mamontovskaya: st('Мамонтовская', 28),
  pushkino: st('Пушкино', 29, { transfers: { bus: ['Автобусы по г. Пушкино'] } }),
  zavety: st('Заветы Ильича', 32),
  pravda: st('Правда', 35),
  zelenogradskaya: st('Зеленоградская', 37),
  km43: st('43 км', 42),
  sofrino: st('Софрино', 44),
  ashukinskaya: st('Ашукинская', 47),
  kalistovo: st('Калистово', 50),
  radonezh: st('Радонеж', 53),
  abramtsevo: st('Абрамцево', 56),
  khotkovo: st('Хотьково', 59),
  semkhoz: st('Семхоз', 64),
  sergievposad: st('Сергиев Посад', 70, { transfers: { bus: ['Автовокзал'] } }),
  km76: st('76 км', 76),
  buzhaninovo: st('Бужаниново', 83),
  km90: st('90 км', 89),
  arsaki: st('Арсаки', 96),
  strunino: st('Струнино', 104),
  alexandrov: st('Александров', 111, { en: 'Alexandrov', transfers: { rail: ['Поезда на Ярославль, Иваново, Кольчугино'] } }),
  // Монинская ветка (от Мытищ)
  podlipki: st('Подлипки-Дачные', 21),
  bolshevo: st('Болшево', 24),
  valentinovka: st('Валентиновка', 26),
  zagoryanskaya: st('Загорянская', 28),
  sokolovskaya: st('Соколовская', 30),
  chkalovskaya: st('Чкаловская', 32),
  shchyolkovo: st('Щёлково', 34, { en: 'Schelkovo' }),
  voronok: st('Воронок', 36),
  bakhchivandzhi: st('Бахчиванджи', 38),
  monino: st('Монино', 41),
};
for (const [key, s] of Object.entries(stations)) {
  s.key = key;
  if (!s.en) s.en = translit(s.ru);
}

const MAIN_TO_MYT = ['msk', 'malenkovskaya', 'moskva3', 'severyanin', 'losinoostrovskaya', 'los',
  'perlovskaya', 'tayninskaya', 'mytishchi'];
const MYT_TO_PUSH = ['stroitel', 'chelyuskinskaya', 'tarasovskaya', 'klyazma', 'mamontovskaya', 'pushkino'];
const PUSH_TO_SP = ['zavety', 'pravda', 'zelenogradskaya', 'km43', 'sofrino', 'ashukinskaya', 'kalistovo',
  'radonezh', 'abramtsevo', 'khotkovo', 'semkhoz', 'sergievposad'];
const SP_TO_ALEX = ['km76', 'buzhaninovo', 'km90', 'arsaki', 'strunino', 'alexandrov'];
const MONINO = ['podlipki', 'bolshevo', 'valentinovka', 'zagoryanskaya', 'sokolovskaya', 'chkalovskaya',
  'shchyolkovo', 'voronok', 'bakhchivandzhi', 'monino'];

/** Остановки маршрута: 'key' — остановка, '~key' — проследование без остановки. */
const allStops = (...parts) => parts.flat();
const express = (keys, stopsAt) => keys.map((k) => (stopsAt.includes(k) ? k : '~' + k));

export const LINE = {
  id: 'yar',
  name: 'Ярославское направление',
  color: '#2fb34a',
  badge: 'ЯР',
  stations,
  routes: [
    { id: 'alex', name: 'Москва — Александров', no: '6101', stops: allStops(MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP, SP_TO_ALEX) },
    { id: 'sp', name: 'Москва — Сергиев Посад', no: '6103', stops: allStops(MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP) },
    { id: 'push', name: 'Москва — Пушкино', no: '6105', stops: allStops(MAIN_TO_MYT, MYT_TO_PUSH) },
    { id: 'monino', name: 'Москва — Монино', no: '6201', stops: allStops(MAIN_TO_MYT, MONINO) },
    {
      id: 'sp-exp', name: 'Москва — Сергиев Посад (экспресс)', no: '7101', express: true,
      stops: express(allStops(MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP),
        ['msk', 'mytishchi', 'pushkino', 'sofrino', 'khotkovo', 'sergievposad']),
    },
  ],
};

export const METRO_COLORS = {
  1: '#e42313', 2: '#4baf4f', 3: '#0072ba', 4: '#1ebcef', 5: '#924c25', 6: '#ef7e24',
  7: '#943e90', 8: '#ffcd1c', 9: '#adacac', 10: '#bad534', 11: '#88cdcf', 12: '#bac8e8',
  14: '#ffffff', 15: '#de64a1',
};
