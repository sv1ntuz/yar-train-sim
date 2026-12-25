//! Ярославское направление МЖД: станции, маршруты.
//!
//! ВНИМАНИЕ: километраж приблизительный, сторона платформы (`side`) — заглушка `R`
//! (задана для движения ИЗ Москвы; при обратном движении инвертируется автоматически).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    L,
    R,
}

impl Side {
    pub fn flip(self) -> Side {
        match self {
            Side::L => Side::R,
            Side::R => Side::L,
        }
    }
    pub fn ru(self) -> &'static str {
        match self {
            Side::L => "слева",
            Side::R => "справа",
        }
    }
}

pub struct Station {
    pub key: &'static str,
    pub ru: &'static str,
    pub en: String,
    pub km: f64,
    pub side: Side,
    /// пересадки на метро/МЦК: (линии, название станции)
    pub metro: Vec<(Vec<&'static str>, &'static str)>,
    /// вокзалы/поезда: (рус, англ)
    pub rail: Vec<(&'static str, &'static str)>,
    /// аэроэкспресс и прочее со «звёздочкой»: (рус, англ)
    pub aero: Vec<(&'static str, &'static str)>,
    /// строки номеров автобусов (каждая — отдельной строкой под одним значком)
    pub bus: Vec<&'static str>,
    pub streets: Vec<&'static str>,
    /// «Кассы», «Банкомат»
    pub facilities: Vec<&'static str>,
    /// район/город — плашка над названием
    pub district: Option<&'static str>,
    pub landmark: Option<&'static str>,
}

pub struct Route {
    pub name: &'static str,
    pub short: &'static str,
    pub no: &'static str,
    pub express: bool,
    /// (индекс станции, есть ли остановка)
    pub stops: Vec<(usize, bool)>,
}

pub struct Line {
    pub name: &'static str,
    pub color: u32,
    pub badge: &'static str,
    pub stations: Vec<Station>,
    pub routes: Vec<Route>,
}

impl Line {
    pub fn idx(&self, key: &str) -> usize {
        self.stations
            .iter()
            .position(|s| s.key == key)
            .unwrap_or_else(|| panic!("нет станции {key}"))
    }
}

/// Транслитерация в стиле указателей Москвы: «Марьина Роща» → «Maryina Roscha».
pub fn translit(ru: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = ru.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        let low = ch.to_lowercase().next().unwrap_or(ch);
        // мягкий знак перед гласной читается как «y»: Марьина → Maryina
        if low == 'ь' && chars.get(i + 1).is_some_and(|c| "иеёюя".contains(*c)) {
            out.push('y');
            continue;
        }
        let t = match low {
            'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d", 'е' => "e", 'ё' => "yo",
            'ж' => "zh", 'з' => "z", 'и' => "i", 'й' => "y", 'к' => "k", 'л' => "l", 'м' => "m",
            'н' => "n", 'о' => "o", 'п' => "p", 'р' => "r", 'с' => "s", 'т' => "t", 'у' => "u",
            'ф' => "f", 'х' => "kh", 'ц' => "ts", 'ч' => "ch", 'ш' => "sh", 'щ' => "sch", 'ъ' => "",
            'ы' => "y", 'ь' => "", 'э' => "e", 'ю' => "yu", 'я' => "ya",
            _ => {
                out.push(ch);
                continue;
            }
        };
        if ch != low && !t.is_empty() {
            let mut c = t.chars();
            out.extend(c.next().unwrap().to_uppercase());
            out.push_str(c.as_str());
        } else {
            out.push_str(t);
        }
    }
    out
}

pub fn metro_color(line: &str) -> u32 {
    match line {
        "1" => 0xe42313, "2" => 0x4baf4f, "3" => 0x0072ba, "4" => 0x1ebcef, "5" => 0x924c25,
        "6" => 0xef7e24, "7" => 0x943e90, "8" => 0xffcd1c, "9" => 0xadacac, "10" => 0xbad534,
        "11" => 0x88cdcf, "12" => 0xbac8e8, "14" => 0xffffff, "15" => 0xde64a1, _ => 0x888888,
    }
}

const MAIN_TO_MYT: &[&str] = &["msk", "malenkovskaya", "moskva3", "severyanin", "losinoostrovskaya", "los",
    "perlovskaya", "tayninskaya", "mytishchi"];
const MYT_TO_PUSH: &[&str] = &["stroitel", "chelyuskinskaya", "tarasovskaya", "klyazma", "mamontovskaya", "pushkino"];
const PUSH_TO_SP: &[&str] = &["zavety", "pravda", "zelenogradskaya", "km43", "sofrino", "ashukinskaya", "kalistovo",
    "radonezh", "abramtsevo", "khotkovo", "semkhoz", "sergievposad"];
const SP_TO_ALEX: &[&str] = &["km76", "buzhaninovo", "km90", "arsaki", "strunino", "alexandrov"];
const MONINO: &[&str] = &["podlipki", "bolshevo", "valentinovka", "zagoryanskaya", "sokolovskaya", "chkalovskaya",
    "shchyolkovo", "voronok", "bakhchivandzhi", "monino"];

fn all(parts: &[&[&'static str]]) -> Vec<&'static str> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

pub fn yaroslavl() -> Line {
    let raw: &[(&str, &str, f64)] = &[
        ("msk", "Москва Ярославская", 0.0),
        ("malenkovskaya", "Маленковская", 3.0),
        ("moskva3", "Москва-3", 5.0),
        ("severyanin", "Северянин", 7.0),
        ("losinoostrovskaya", "Лосиноостровская", 10.0),
        ("los", "Лось", 12.0),
        ("perlovskaya", "Перловская", 14.0),
        ("tayninskaya", "Тайнинская", 16.0),
        ("mytishchi", "Мытищи", 18.0),
        ("stroitel", "Строитель", 21.0),
        ("chelyuskinskaya", "Челюскинская", 23.0),
        ("tarasovskaya", "Тарасовская", 25.0),
        ("klyazma", "Клязьма", 26.0),
        ("mamontovskaya", "Мамонтовская", 28.0),
        ("pushkino", "Пушкино", 29.0),
        ("zavety", "Заветы Ильича", 32.0),
        ("pravda", "Правда", 35.0),
        ("zelenogradskaya", "Зеленоградская", 37.0),
        ("km43", "43 км", 42.0),
        ("sofrino", "Софрино", 44.0),
        ("ashukinskaya", "Ашукинская", 47.0),
        ("kalistovo", "Калистово", 50.0),
        ("radonezh", "Радонеж", 53.0),
        ("abramtsevo", "Абрамцево", 56.0),
        ("khotkovo", "Хотьково", 59.0),
        ("semkhoz", "Семхоз", 64.0),
        ("sergievposad", "Сергиев Посад", 70.0),
        ("km76", "76 км", 76.0),
        ("buzhaninovo", "Бужаниново", 83.0),
        ("km90", "90 км", 89.0),
        ("arsaki", "Арсаки", 96.0),
        ("strunino", "Струнино", 104.0),
        ("alexandrov", "Александров", 111.0),
        // Монинская ветка (от Мытищ)
        ("podlipki", "Подлипки-Дачные", 21.0),
        ("bolshevo", "Болшево", 24.0),
        ("valentinovka", "Валентиновка", 26.0),
        ("zagoryanskaya", "Загорянская", 28.0),
        ("sokolovskaya", "Соколовская", 30.0),
        ("chkalovskaya", "Чкаловская", 32.0),
        ("shchyolkovo", "Щёлково", 34.0),
        ("voronok", "Воронок", 36.0),
        ("bakhchivandzhi", "Бахчиванджи", 38.0),
        ("monino", "Монино", 41.0),
    ];
    let mut stations: Vec<Station> = raw
        .iter()
        .map(|&(key, ru, km)| Station {
            key, ru, km, en: translit(ru), side: Side::R,
            metro: vec![], rail: vec![], aero: vec![], bus: vec![], streets: vec![], facilities: vec![],
            district: None, landmark: None,
        })
        .collect();
    {
        let mut set = |key: &str, f: &dyn Fn(&mut Station)| {
            let s = stations.iter_mut().find(|s| s.key == key).unwrap();
            f(s);
        };
        set("msk", &|s| {
            s.en = "Moscow Yaroslavskaya".into();
            s.side = Side::L;
            s.metro = vec![(vec!["1", "5"], "Комсомольская")];
            s.facilities = vec!["Кассы"];
            s.rail = vec![("Ленинградский вокзал", "Leningradsky rail terminal"), ("Казанский вокзал", "Kazansky rail terminal")];
            s.streets = vec!["Комсомольская пл."];
            s.district = Some("Красносельский р-н");
        });
        set("losinoostrovskaya", &|s| s.district = Some("Лосиноостровский р-н"));
        set("podlipki", &|s| s.district = Some("г. Королёв"));
        set("moskva3", &|s| s.en = "Moscow-3".into());
        set("shchyolkovo", &|s| s.en = "Schelkovo".into());
        set("alexandrov", &|s| {
            s.en = "Alexandrov".into();
            s.rail = vec![("Поезда на Ярославль и Иваново", "Trains to Yaroslavl and Ivanovo")];
            s.district = Some("г. Александров");
            s.landmark = Some("Александровская слобода");
        });
        set("mytishchi", &|s| {
            s.bus = vec!["Автобусы по г. Мытищи"];
            s.district = Some("г. Мытищи");
        });
        set("pushkino", &|s| {
            s.bus = vec!["Автобусы по г. Пушкино"];
            s.district = Some("г. Пушкино");
        });
        set("sergievposad", &|s| {
            s.bus = vec!["Автовокзал"];
            s.district = Some("г. Сергиев Посад");
            s.landmark = Some("Троице-Сергиева лавра");
        });
        set("shchyolkovo", &|s| s.district = Some("г. Щёлково"));
    }

    let mut line = Line { name: "Ярославское направление", color: 0x2fb34a, badge: "ЯР", stations, routes: vec![] };
    let mk = |line: &Line, keys: Vec<&str>, only: Option<&[&str]>| -> Vec<(usize, bool)> {
        keys.iter()
            .map(|k| (line.idx(k), only.map_or(true, |o| o.contains(k))))
            .collect()
    };
    let r_alex = mk(&line, all(&[MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP, SP_TO_ALEX]), None);
    let r_sp = mk(&line, all(&[MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP]), None);
    let r_push = mk(&line, all(&[MAIN_TO_MYT, MYT_TO_PUSH]), None);
    let r_mon = mk(&line, all(&[MAIN_TO_MYT, MONINO]), None);
    let r_exp = mk(&line, all(&[MAIN_TO_MYT, MYT_TO_PUSH, PUSH_TO_SP]),
        Some(&["msk", "mytishchi", "pushkino", "sofrino", "khotkovo", "sergievposad"]));
    line.routes = vec![
        Route { name: "Москва — Александров", short: "Александров", no: "6101", express: false, stops: r_alex },
        Route { name: "Москва — Сергиев Посад", short: "Серг. Посад", no: "6103", express: false, stops: r_sp },
        Route { name: "Москва — Пушкино", short: "Пушкино", no: "6105", express: false, stops: r_push },
        Route { name: "Москва — Монино", short: "Монино", no: "6201", express: false, stops: r_mon },
        Route { name: "Москва — Сергиев Посад (экспресс)", short: "Экспресс СП", no: "7101", express: true, stops: r_exp },
    ];
    line
}

/// МЦД-1 «Лобня — Одинцово» — данные как на макете студии (artlebedev.ru/metro/mcd),
/// для сверки экранов 1 в 1. Километраж приблизительный.
pub fn mcd1() -> Line {
    let raw: &[(&str, &str, f64)] = &[
        ("lobnya", "Лобня", 0.0), ("sheremetyevskaya", "Шереметьевская", 2.0), ("khlebnikovo", "Хлебниково", 4.0),
        ("vodniki", "Водники", 6.0), ("dolgoprudnaya", "Долгопрудная", 8.0), ("novodachnaya", "Новодачная", 10.0),
        ("mark", "Марк", 12.0), ("lianozovo", "Лианозово", 14.0), ("ilimskaya", "Илимская", 16.0),
        ("beskudnikovo", "Бескудниково", 17.0), ("degunino", "Дегунино", 18.5), ("okruzhnaya", "Окружная", 20.0),
        ("petrovsko", "Петровско-Разумовская", 21.5), ("timiryazevskaya", "Тимирязевская", 23.0),
        ("dmitrovskaya", "Дмитровская", 24.5), ("savyolovskaya", "Савёловская", 26.0), ("belorusskaya", "Белорусская", 31.0),
        ("begovaya", "Беговая", 34.0), ("testovskaya", "Тестовская", 36.0), ("fili", "Фили", 38.0),
        ("slavyansky", "Славянский бульвар", 40.0), ("kuntsevo", "Кунцево", 42.0), ("rabochy", "Рабочий поселок", 44.0),
        ("setun", "Сетунь", 46.0), ("nemchinovka", "Немчиновка", 49.0), ("skolkovo", "Сколково", 51.0),
        ("bakovka", "Баковка", 53.0), ("odintsovo", "Одинцово", 56.0),
    ];
    let mut stations: Vec<Station> = raw
        .iter()
        .map(|&(key, ru, km)| Station {
            key, ru, km, en: translit(ru), side: Side::R,
            metro: vec![], rail: vec![], aero: vec![], bus: vec![], streets: vec![], facilities: vec![],
            district: None, landmark: None,
        })
        .collect();
    {
        let mut set = |key: &str, f: &dyn Fn(&mut Station)| f(stations.iter_mut().find(|s| s.key == key).unwrap());
        set("sheremetyevskaya", &|s| s.en = "Sheremetyevskaya".into());
        set("dolgoprudnaya", &|s| s.district = Some("Долгопрудный"));
        set("lianozovo", &|s| s.metro = vec![(vec!["10"], "Физтех")]);
        set("ilimskaya", &|s| s.district = Some("Дмитровский р-н"));
        set("okruzhnaya", &|s| {
            s.metro = vec![(vec!["14"], "Окружная"), (vec!["10"], "Окружная")];
            s.district = Some("Отрадное");
        });
        set("petrovsko", &|s| s.metro = vec![(vec!["9", "10"], "Петровско-Разумовская")]);
        set("timiryazevskaya", &|s| {
            s.metro = vec![(vec!["9"], "Тимирязевская")];
            s.district = Some("Марфино");
        });
        set("dmitrovskaya", &|s| s.metro = vec![(vec!["9"], "Дмитровская")]);
        set("savyolovskaya", &|s| {
            s.en = "Savelovskaya".into();
            s.metro = vec![(vec!["9"], "Савёловская")];
            s.rail = vec![("Савёловский вокзал", "Savelovsky rail terminal")];
        });
        set("belorusskaya", &|s| {
            s.metro = vec![(vec!["2", "5"], "Белорусская")];
            s.rail = vec![("Белорусский вокзал", "Belorussky rail terminal")];
            s.aero = vec![("Аэроэкспресс в Шереметьево", "Aeroexpress train to SVO airport")];
            s.bus = vec!["101, 905, Н1"];
            s.streets = vec!["Ленинградский пр-т", "пл. Тверская застава", "ул. Грузинский вал"];
            s.landmark = Some("Памятник Максиму Горькому");
            s.facilities = vec!["Кассы", "Банкомат"];
        });
        set("begovaya", &|s| {
            s.metro = vec![(vec!["7"], "Беговая")];
            s.district = Some("Беговой р-н");
            s.bus = vec!["20, 27, Т79", "39, 64, 65"];
            s.streets = vec!["Хорошёвское шоссе", "ТТК"];
            s.landmark = Some("Ваганьковское кладбище");
        });
        set("testovskaya", &|s| s.metro = vec![(vec!["14"], "Деловой центр"), (vec!["4"], "Международная")]);
        set("fili", &|s| {
            s.metro = vec![(vec!["4"], "Фили")];
            s.district = Some("Филёвский р-н");
        });
        set("slavyansky", &|s| {
            s.en = "Slavyansky bulvar".into();
            s.metro = vec![(vec!["3"], "Славянский бульвар")];
        });
        set("kuntsevo", &|s| {
            s.metro = vec![(vec!["3", "4"], "Кунцевская"), (vec!["11"], "Можайская")];
            s.district = Some("Можайский р-н");
        });
        set("odintsovo", &|s| {
            s.bus = vec!["27, 84, 456, 101, 905, Н1", "7, 9"];
            s.facilities = vec!["Кассы"];
        });
    }
    let mut line = Line { name: "МЦД-1", color: 0xbf96c2, badge: "МЦД1", stations, routes: vec![] };
    let all_keys: Vec<(usize, bool)> = (0..line.stations.len()).map(|i| (i, true)).collect();
    let south: Vec<(usize, bool)> = (line.idx("savyolovskaya")..line.stations.len()).map(|i| (i, true)).collect();
    line.routes = vec![
        Route { name: "Лобня — Одинцово", short: "Лобня—Одинцово", no: "7001", express: false, stops: all_keys },
        Route { name: "Савёловская — Одинцово", short: "Савёловская—Одинцово", no: "7003", express: false, stops: south },
    ];
    line
}

pub fn all_lines() -> Vec<Line> {
    vec![yaroslavl(), mcd1()]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translit_works() {
        assert_eq!(translit("Марьина Роща"), "Maryina Roscha");
        assert_eq!(translit("Мытищи"), "Mytischi");
        assert_eq!(translit("43 км"), "43 km");
    }
}
