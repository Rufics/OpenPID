//! UI language (DESIGN §7.2, #34): a string table keyed by the English text,
//! no dependency. `tr("Settings")` returns the text in the current language
//! and falls back to the English key, so a missing entry is never an error.
//!
//! The current language is thread-local: the GUI draws on one thread, and the
//! headless tests run one app per test thread without affecting each other.

use serde::{Deserialize, Serialize};
use std::cell::Cell;

/// Languages of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    /// English (the keys of the table).
    #[default]
    En,
    /// Ukrainian.
    Ua,
}

impl Lang {
    /// Every language, for the Settings switch.
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Ua];

    /// The language's own name.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ua => "Українська",
        }
    }
}

thread_local! {
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

/// Set the language this thread draws in.
pub fn set(lang: Lang) {
    CURRENT.with(|c| c.set(lang));
}

/// The language this thread draws in.
pub fn current() -> Lang {
    CURRENT.with(Cell::get)
}

/// `en` in the current language (the English text when there is no entry).
pub fn tr(en: &'static str) -> &'static str {
    match current() {
        Lang::En => en,
        Lang::Ua => UA
            .binary_search_by_key(&en, |(k, _)| k)
            .map_or(en, |i| UA[i].1),
    }
}

/// [`tr`] for a text that is not a literal of the app: a label a firmware
/// profile wrote. The English text when there is no entry.
pub fn tr_text(en: &str) -> String {
    match current() {
        Lang::En => en.to_string(),
        Lang::Ua => UA
            .binary_search_by_key(&en, |(k, _)| k)
            .map_or_else(|_| en.to_string(), |i| UA[i].1.to_string()),
    }
}

/// English → Ukrainian, sorted by the English key (binary search).
static UA: &[(&str, &str)] = &[
    ("1 change proposed", "запропоновано 1 зміну"),
    ("< 100 Hz", "< 100 Гц"),
    ("< step", "< крок"),
    ("Acceleration", "Прискорення"),
    ("Add log", "Додати лог"),
    (
        "Add log: open another log to compare (up to 8), or drop it on the window",
        "Додати лог: відкрити ще один для порівняння (до 8) або перетягнути на вікно",
    ),
    ("Advice", "Поради"),
    (
        "Advice with its evidence and ready CLI commands. Copy and apply.",
        "Поради з доказами й готові команди CLI. Скопіюйте й застосуйте.",
    ),
    ("All", "Увесь"),
    ("All headers", "Усі заголовки"),
    ("Analysis", "Аналіз"),
    ("Angular rate", "Кутова швидкість"),
    ("Anti-gravity", "Anti-gravity"),
    ("Appearance", "Вигляд"),
    ("Auto", "Авто"),
    ("Axes", "Осі"),
    ("Axis", "Вісь"),
    ("Back", "Назад"),
    ("Bandwidth", "Смуга пропускання"),
    ("Battery", "Батарея"),
    ("Blackbox Explorer", "Blackbox Explorer"),
    (
        "Blackbox Explorer's line colours and its black-red-white heatmaps",
        "кольори ліній Blackbox Explorer і його чорно-червоно-білі теплові карти",
    ),
    (
        "Blackbox analysis for tuning: noise, filters, step response, advice.",
        "Аналіз blackbox для налаштування: шум, фільтри, step response, поради.",
    ),
    ("Board", "Плата"),
    ("Centre", "Центр"),
    ("Changed", "Змінено"),
    ("Channel", "Канал"),
    ("Checked", "Перевірено"),
    ("Checks without a proposal", "Перевірки без пропозиції"),
    (
        "Choose the analysis window: drag the handles, or press Auto.",
        "Оберіть вікно аналізу: перетягніть межі або натисніть Auto.",
    ),
    ("Cinematic", "Кіно"),
    ("Clear markers", "Прибрати маркери"),
    (
        "Click or tap the plot to place the cursor and then the second mark.",
        "Клацніть або торкніться графіка, щоб поставити курсор, а потім другу мітку.",
    ),
    (
        "Click or tap the plot to place the cursor, then set the epoch from it.",
        "Клацніть або торкніться графіка, щоб поставити курсор, і виставте епоху з нього.",
    ),
    ("Close the help window", "Закрити вікно довідки"),
    (
        "Close the last opened slot",
        "Закрити останній відкритий слот",
    ),
    ("Colour", "Колір"),
    ("Colour max", "Макс. кольору"),
    ("Colour scale", "Шкала кольору"),
    ("Colour-blind safe", "Для дальтоніків"),
    ("Control panel", "Панель керування"),
    ("Copy", "Копіювати"),
    ("Copy the table", "Скопіювати таблицю"),
    ("Corrupt frames", "Пошкоджені кадри"),
    ("Count", "Кількість"),
    ("Craft name", "Назва апарата"),
    ("Crossover freq", "Частота перетину"),
    ("Cursor", "Курсор"),
    ("Custom", "Власні"),
    ("Cut-off", "Зріз"),
    ("D gain", "Підсилення D"),
    ("D step", "крок D"),
    ("D-max gain", "Підсилення D-max"),
    ("D-term", "D-складова"),
    ("D-term RPM filter", "RPM-фільтр D-term"),
    ("D-term dynamic notch", "Динамічний notch D-term"),
    ("D-term filter", "Фільтр D-term"),
    ("D-term filter sliders", "Повзунки фільтра D-term"),
    ("D-term low-pass 1", "Low-pass 1 D-term"),
    ("D-term low-pass 2", "Low-pass 2 D-term"),
    ("D-term notch 1", "Notch 1 D-term"),
    ("D-term notch 2", "Notch 2 D-term"),
    ("Dark", "Темна"),
    ("Data", "Дані"),
    ("Debug", "Налагодження"),
    ("Debug mode", "Режим debug"),
    ("Decibels", "Децибели"),
    ("Decoder", "Декодер"),
    ("Delay", "Затримка"),
    ("Delay at", "Затримка на"),
    ("Desynchronised frames", "Розсинхронізовані кадри"),
    ("Details", "Деталі"),
    ("Differences only", "Лише відмінності"),
    ("Display", "Показ"),
    ("Dist. to median", "Відст. до медіани"),
    ("Done", "Готово"),
    ("Drop a log here, or", "Перетягніть лог сюди або"),
    ("Dyn max", "Дин. макс"),
    ("Dyn min", "Дин. мін"),
    ("Dyn notch", "Dyn notch"),
    ("Dynamic notch", "Динамічний notch"),
    ("ESC protocol", "Протокол ESC"),
    ("Export", "Експорт"),
    ("F-term", "F-складова"),
    ("Feedforward", "Feedforward"),
    ("Feedforward gain", "Підсилення feedforward"),
    ("Filter Sim", "Симуляція фільтрів"),
    ("Filter sliders", "Повзунки фільтрів"),
    ("Final tolerance", "Допуск кінцевого"),
    ("Firmware", "Прошивка"),
    ("Firmware date", "Дата прошивки"),
    ("Firmware defaults", "Типові значення прошивки"),
    ("First run", "Перший запуск"),
    ("Flight modes", "Режими польоту"),
    ("Frames", "Кадри"),
    ("Freestyle", "Фрістайл"),
    ("Freq lims", "Межі частот"),
    ("Freq smoothing", "Згладж. частоти"),
    ("Freq × throttle", "Частота × газ"),
    ("Freq × time", "Частота × час"),
    ("Go to Advice", "До порад"),
    ("Gyro", "Гіро"),
    ("Gyro filter", "Фільтр гіроскопа"),
    ("Gyro low-pass", "Low-pass гіроскопа"),
    ("Gyro low-pass 1", "Low-pass 1 гіроскопа"),
    ("Gyro low-pass 2", "Low-pass 2 гіроскопа"),
    ("Gyro notch 1", "Notch 1 гіроскопа"),
    ("Gyro notch 2", "Notch 2 гіроскопа"),
    ("Gyro prefilt", "Гіро до фільтра"),
    ("Gyro rate", "Частота гіроскопа"),
    ("Harmonics", "Гармоніки"),
    ("Help", "Довідка"),
    ("Hide the control panel", "Сховати панель керування"),
    ("High input", "Сильний вхід"),
    ("High limit", "Верхня межа"),
    ("I gain", "Підсилення I"),
    ("I-term", "I-складова"),
    ("I-term relax", "I-term relax"),
    ("I-term windup", "I-term windup"),
    ("Keyboard shortcuts", "Гарячі клавіші"),
    ("LPF headroom", "запас над LPF"),
    ("Language", "Мова"),
    ("Latency", "Затримка відгуку"),
    ("Latency | SP-gyro delay", "Затримка | уставка→гіро"),
    ("Light", "Світла"),
    ("Line smoothing", "Згладжування ліній"),
    ("Link scales", "Спільна шкала"),
    ("Log", "Лог"),
    ("Log check", "Перевірка логу"),
    ("Log date", "Дата логу"),
    ("Log frequency", "Лог. частота"),
    ("Log viewer", "Перегляд логу"),
    ("Logging rate", "Частота запису"),
    ("Logs", "Логи"),
    ("Low limit", "Нижня межа"),
    ("Low-pass 1", "Low-pass 1"),
    ("Low-pass 2", "Low-pass 2"),
    ("Master multiplier", "Загальний множник"),
    ("Max", "Макс"),
    ("Max frequency", "Макс. частота"),
    ("Max start", "Макс. старт"),
    ("Menu", "Меню"),
    ("Method", "Метод"),
    ("Min", "Мін"),
    ("Min input", "Мін. вхід"),
    ("Min segments", "Мін. сегментів"),
    ("Min windows ok", "Мін. вікон (ok)"),
    ("Min windows weak", "Мін. вікон (слабко)"),
    ("Mode changes", "Зміни режиму"),
    ("Model", "Модель"),
    ("Most active 20 s", "Найактивніші 20 с"),
    ("Motor KV", "KV моторів"),
    ("Motor idle", "Холостий хід моторів"),
    ("Motor output", "Вихід на мотори"),
    ("Motor poles", "Полюси мотора"),
    ("Motor speed", "Оберти моторів"),
    ("Motors", "Мотори"),
    ("Next", "Далі"),
    ("Next tab", "Наступна вкладка"),
    (
        "No configuration directory: settings last until the app closes.",
        "Немає теки конфігурації: налаштування діють до закриття програми.",
    ),
    (
        "Noise over throttle, and the motor harmonics (RPM overlay).",
        "Шум по газу і гармоніки моторів (RPM overlay).",
    ),
    ("Noise peak", "Пік шуму"),
    (
        "Noise: peaks above 80 Hz are notch candidates.",
        "Шум: піки вище 80 Гц — кандидати на notch.",
    ),
    ("Notch", "Notch"),
    ("Notches", "Нотчі"),
    ("Note", "Примітка"),
    ("ON THE LOG", "НА ЛОЗІ"),
    ("Off", "Вимк."),
    (
        "Okabe-Ito line colours and viridis heatmaps, readable with colour-vision deficiencies",
        "кольори ліній Okabe–Ito і теплові карти viridis, розрізнювані при порушеннях кольорового зору",
    ),
    ("Open", "Відкрити"),
    ("Open log", "Відкрити лог"),
    ("Open sample log", "Відкрити зразковий лог"),
    ("Open…", "Відкрити…"),
    ("Other channels", "Інші канали"),
    ("Overlays", "Накладки"),
    ("Overshoot", "Перерегулювання"),
    ("Overshoot fail", "Перерегулювання: межа"),
    ("Overshoot limit", "Межа перерегулювання"),
    ("Overshoot warn", "Перерегулювання: увага"),
    ("P & I gain", "Підсилення P та I"),
    ("P-term", "P-складова"),
    ("P:D ratio", "Співвідношення P:D"),
    ("P:I ratio", "Співвідношення P:I"),
    ("PID error", "Помилка PID"),
    ("PID loop rate", "Частота PID-циклу"),
    ("PID mode", "Режим PID"),
    ("PID pitch", "PID pitch"),
    ("PID roll", "PID roll"),
    ("PID sliders", "PID-слайдери"),
    ("PID sum", "Сума PID"),
    ("PID yaw", "PID yaw"),
    ("Pause", "Пауза"),
    ("Peak", "Пік"),
    ("Peak prominence", "Виразність піка"),
    ("Peak | Latency", "Пік | Затримка"),
    ("Peaks", "Піки"),
    ("Per motor", "По моторах"),
    ("Period", "Період"),
    ("Phase margin", "Запас за фазою"),
    ("Phase margin | Crossover", "Запас за фазою | перетин"),
    ("Pitch D gain", "D по pitch"),
    ("Pitch P & I gain", "P та I по pitch"),
    ("Play", "Відтворити"),
    ("Player", "Плеєр"),
    ("Plot as PNG…", "Графік як PNG…"),
    ("Plot colours", "Кольори графіків"),
    ("Plots", "Графіки"),
    ("Position", "Позиція"),
    ("Prefilt", "До фільтра"),
    ("Prefilt (dotted)", "До фільтра (пунктир)"),
    ("Prefilt beside it", "До фільтра поруч"),
    ("Preset", "Пресет"),
    ("Previous tab", "Попередня вкладка"),
    ("Profile", "Профіль"),
    ("Project", "Проєкт"),
    ("Prominence", "Виразність"),
    ("Quantities", "Величини"),
    (
        "RMS of sim minus logged filtered gyro, relative to the logged RMS: how well the model matches the flight controller",
        "RMS різниці sim і записаного відфільтрованого гіро відносно записаного RMS: наскільки модель збігається з контролером",
    ),
    ("RPM filter", "RPM-фільтр"),
    ("RPM notch", "RPM notch"),
    ("RPM overlay", "RPM-overlay"),
    ("Racing", "Гонки"),
    ("Range", "Діапазон"),
    ("Rate limit", "Обмеження швидкості"),
    ("Rates", "Rates"),
    ("Raw responses", "Сирі відгуки"),
    ("Recent files", "Нещодавні файли"),
    ("Reset first-run state", "Скинути стан першого запуску"),
    ("Reset to defaults", "Скинути до типових"),
    ("Reset to log", "Скинути до логу"),
    ("Residual", "Залишок"),
    ("Rise max", "Підйом макс"),
    ("Rise time", "Час наростання"),
    ("Rise time | Bandwidth", "Наростання | Смуга"),
    ("Roll:pitch ratio", "Співвідношення roll:pitch"),
    ("Rules", "Правила"),
    (
        "Rules are hints with their evidence, not an autotune: apply one change, fly, compare the new log.",
        "Правила — підказки з доказами, не autotune: застосуйте одну зміну, політайте, порівняйте новий лог.",
    ),
    ("SP-gyro delay", "Затримка уставка→гіро"),
    ("SP-gyro delay (ms)", "уставка→гіро (мс)"),
    ("Sample step", "Крок семплів"),
    ("Samples", "Семпли"),
    ("Save as…", "Зберегти як…"),
    ("Saved in", "Збережено в"),
    ("Scale", "Шкала"),
    ("Search", "Пошук"),
    ("Sections", "Розділи"),
    ("Segment", "Сегмент"),
    ("Sensitivity freq", "Частота чутливості"),
    ("Sensitivity peak", "Пік чутливості"),
    ("Sensitivity peak | freq", "Пік чутливості | частота"),
    ("Setpoint", "Уставка"),
    ("Settings", "Налаштування"),
    ("Settling max", "Усталення макс"),
    ("Setup", "Налаштування апарата"),
    ("Setup info", "Конфігурація"),
    ("Show", "Показати"),
    ("Show on", "Показати на"),
    ("Show the control panel", "Показати панель керування"),
    (
        "Show the tour on the first opened log",
        "Показувати тур при першому відкритому лозі",
    ),
    ("Show tour", "Показати тур"),
    ("Simplified tuning", "Спрощене налаштування"),
    (
        "Single keys work while no text field has the keyboard; Cmd on macOS, Ctrl elsewhere.",
        "Одиночні клавіші працюють, коли фокус не в текстовому полі; Cmd на macOS, Ctrl на інших ОС.",
    ),
    ("Skip", "Пропустити"),
    ("Skipped bytes", "Пропущені байти"),
    ("Sliders", "Повзунки"),
    ("Slot", "Слот"),
    ("Smoothing", "Згладжування"),
    ("Spectrum", "Спектр"),
    ("Speed", "Швидкість"),
    ("Start the tour", "Почати тур"),
    ("Static notch", "Статичний notch"),
    ("Step", "Крок"),
    ("Step response", "Перехідна характеристика"),
    (
        "Stick response: overshoot and delay, judged against your targets.",
        "Відгук на стік: перерегулювання і затримка проти ваших цілей.",
    ),
    ("Sticks", "Стіки"),
    ("THE FILTER CHAIN", "ЛАНЦЮЖОК ФІЛЬТРІВ"),
    ("TPA", "TPA"),
    ("Tab", "Вкладка"),
    ("Target", "Ціль збірки"),
    ("Targets", "Цілі"),
    ("Theme", "Тема"),
    (
        "These sliders scale the gains the log flew with; this firmware has no sliders of its own, so type the result into its configurator.",
        "Ці повзунки масштабують коефіцієнти, з якими літав лог; власних повзунків у цієї прошивки немає, тож впишіть результат у її конфігуратор.",
    ),
    (
        "Thresholds behind the step-response verdicts and the Advice overshoot rule.",
        "Пороги вердиктів step response і правила перерегулювання в Порадах.",
    ),
    ("Throttle", "Газ"),
    ("Throttle boost", "Throttle boost"),
    ("Throttle curve", "Крива газу"),
    ("Time smoothing", "Згладж. часу"),
    ("To start", "На початок"),
    ("Touch mode", "Сенсорний режим"),
    ("Tour", "Тур"),
    ("Trim take-off and landing", "Обрізати зліт і посадку"),
    (
        "Try new filters without flying.",
        "Перевірте нові фільтри без польоту.",
    ),
    ("Type", "Тип"),
    ("Unfiltered", "Без фільтрів"),
    ("Units", "Одиниці"),
    (
        "Units apply to the log viewer traces; analyses stay in deg/s.",
        "Одиниці стосуються кривих перегляду логу; аналізи лишаються в °/с.",
    ),
    ("Unmapped fields", "Незіставлені поля"),
    ("User guide", "Посібник користувача"),
    ("Wiener with cut-off", "Вінер із частотою зрізу"),
    ("Window", "Вікно"),
    (
        "Without the first and last second",
        "Без першої й останньої секунди",
    ),
    ("Y correction", "Корекція Y"),
    ("Y max", "Y макс."),
    ("Y min", "Y мін."),
    ("Y scale ±", "Шкала Y ±"),
    ("Y-offset", "Зсув Y"),
    ("Yaw ratio", "Співвідношення yaw"),
    (
        "Your logs live here. Drop another one to compare.",
        "Тут ваші логи. Перетягніть ще один, щоб порівняти.",
    ),
    ("Z max", "Z макс."),
    ("Z min", "Z мін."),
    ("Zoom to the flown range", "Лише діапазон польоту"),
    (
        "a cell is the power of the signal per Hz in decibels, averaged along the frequency; it is not the amplitude of a tone",
        "комірка — це потужність сигналу на Гц у децибелах, усереднена вздовж частоти; це не амплітуда тону",
    ),
    (
        "a coloured line per motor and harmonic instead of one line at the mean of the motors",
        "кольорова лінія на кожен мотор і гармоніку замість однієї лінії за середнім моторів",
    ),
    (
        "a dashed line where the flight modes change, with the modes from then on, on the throttle / motors row",
        "пунктир там, де змінюються режими польоту, з режимами від цього моменту, на рядку газу й моторів",
    ),
    (
        "a fresh install starts the seven-step tour when its first log opens",
        "після встановлення тур із семи кроків починається, щойно відкрито перший лог",
    ),
    (
        "a local regression of the gyro before the response is computed: off, 5, 11 or 21 samples; it brings back windows that noise had dropped, and blurs a sharp step",
        "локальна регресія гіроскопа перед обчисленням відгуку: вимк., 5, 11 або 21 відлік; повертає вікна, відкинуті через шум, і розмиває різку сходинку",
    ),
    (
        "a logarithmic frequency axis on the full spectrum",
        "логарифмічна вісь частот на повному спектрі",
    ),
    (
        "a moving average of the curve's decibels over 51, 151, 301 or 601 points, as in the reference tool; medium by default. The points are closer for a longer log, so the same level is a narrower band",
        "ковзне середнє децибелів кривої по 51, 151, 301 або 601 точці, як в еталонному інструменті; за замовчуванням середнє. Що довший лог, то ближчі точки, тож той самий рівень — вужча смуга",
    ),
    (
        "a moving average of the power over 0, 2, 4, 8, 16 or 32 Hz; medium (8 Hz) by default",
        "ковзне середнє потужності по 0, 2, 4, 8, 16 або 32 Гц; за замовчуванням середнє (8 Гц)",
    ),
    (
        "a moving average over the mean response: off, 10, 20 or 40 ms; more smoothing hides noise, and a little of the overshoot",
        "ковзне середнє середнього відгуку: вимк., 10, 20 або 40 мс; сильніше згладжування ховає шум і трохи перерегулювання",
    ),
    (
        "a synthetic 30 s flight: no file needed",
        "синтетичний політ 30 с, файл не потрібен",
    ),
    (
        "a term of the PID output, in the firmware's units, on the axis rows",
        "складова виходу PID в одиницях прошивки, у рядках осей",
    ),
    (
        "a window counts only when its response starts within this of zero, as in the web edition of the reference tool; raise it for a craft whose gyro moves with the stick at once",
        "вікно зараховується, лише якщо його відгук починається не далі від нуля, ніж це значення, як у вебверсії еталонного інструмента; збільште для апарата, гіроскоп якого рухається разом зі стіком одразу",
    ),
    (
        "a window counts only when the level its response settles at lies within three scaled median absolute deviations of the median of the other windows, as in the web edition of the reference tool; off takes every window that stays between 0.5 and 1.5",
        "вікно зараховується, лише якщо рівень, на якому усталюється його відгук, лежить у межах трьох масштабованих медіанних абсолютних відхилень від медіани інших вікон, як у вебверсії еталонного інструмента; вимкнено — враховується кожне вікно, що лишається між 0,5 та 1,5",
    ),
    ("all", "усі"),
    (
        "all three axes, or one at full height; the key of the shown axis brings all three back",
        "усі три осі або одна на всю висоту; клавіша показаної осі повертає всі три",
    ),
    ("amplitude", "амплітуда"),
    (
        "an axis that overshoots more gets more D; the same target as on the Step tab (Settings, Targets)",
        "вісь, що перерегульовує більше, отримує більше D; та сама ціль, що й на вкладці Step (Налаштування, Цілі)",
    ),
    (
        "an overshoot above this fails the axis",
        "перерегулювання вище цього — вісь не проходить",
    ),
    (
        "an overshoot above this is a warning, and the Advice rule proposes more D",
        "перерегулювання вище цього — попередження, і правило Порад пропонує більше D",
    ),
    ("as flown", "як у польоті"),
    ("as flown (dashed)", "як у польоті (пунктир)"),
    ("as flown:", "як у польоті:"),
    ("at", "при"),
    ("auto", "авто"),
    ("automatic", "автоматична"),
    ("axes", "осі"),
    ("axis", "вісь"),
    (
        "back to the automatic range",
        "повернути автоматичний діапазон",
    ),
    (
        "back to the filters the log flew with",
        "повернутися до фільтрів, з якими літав лог",
    ),
    ("bandwidth (Hz)", "смуга (Гц)"),
    ("below 100 Hz", "нижче 100 Гц"),
    ("below 100 Hz (1 s segments)", "нижче 100 Гц (сегменти 1 с)"),
    ("changes proposed", "змін запропоновано"),
    ("channel", "канал"),
    (
        "click a plot to place a marker",
        "клацніть графік, щоб поставити мітку",
    ),
    (
        "click: this axis at full height",
        "клік: ця вісь на всю висоту",
    ),
    ("close", "закрити"),
    (
        "commands to apply (select all, copy)",
        "команди для застосування (виділити все, скопіювати)",
    ),
    ("computed at", "обчислено на"),
    ("confidence", "впевненість"),
    ("copy", "скопіювати"),
    (
        "copy the rows shown as tab-separated text, to paste into a spreadsheet or a message",
        "скопіювати показані рядки як текст із табуляцією, щоб вставити в таблицю чи повідомлення",
    ),
    ("crossover (Hz)", "перетин (Гц)"),
    (
        "dB (20·log10 of the amplitude) shows weak and strong lines at once, as the reference tool; linear shows the strongest only",
        "dB (20·log10 амплітуди) показує слабкі й сильні лінії разом, як в еталонному інструменті; лінійна — лише найсильніші",
    ),
    ("debug", "налагодження"),
    ("delay", "затримка"),
    ("delay (ms)", "затримка (мс)"),
    ("delay at", "затримка на"),
    ("delay at 100 Hz", "затримка на 100 Гц"),
    (
        "drag a handle or the window; double-click = whole log",
        "тягніть ручку або вікно; подвійний клік = весь лог",
    ),
    ("drives LPF1", "керує LPF1"),
    (
        "each harmonic of the RPM notches on one motor: its centre, its weight (it fades in with the motor frequency over the fade range above the minimum, times the harmonic's own weight) and its delay; the notch column counts it once per motor",
        "кожна гармоніка RPM-notch на одному моторі: її центр, вага (наростає з частотою мотора в діапазоні згасання над мінімумом, помножена на власну вагу гармоніки) і затримка; стовпець notch враховує її один раз на кожен мотор",
    ),
    ("empty", "порожній"),
    ("end", "кінець"),
    ("end = cursor", "кінець = курсор"),
    ("epoch", "епоха"),
    ("error", "помилка"),
    (
        "every header of the log, as the firmware wrote it",
        "усі заголовки логу, як їх записала прошивка",
    ),
    ("every section is hidden", "усі розділи приховано"),
    (
        "every setting on this tab back to its default; the recent files stay",
        "усі налаштування цієї вкладки до типових; список недавніх файлів лишається",
    ),
    (
        "every slider back to the position the log flew with",
        "усі повзунки назад у позиції, з якими літав лог",
    ),
    (
        "every slider to the position the firmware ships with",
        "усі повзунки в заводські позиції прошивки",
    ),
    ("filter", "фільтр"),
    ("filter…", "фільтр…"),
    ("final", "кінцеве"),
    ("first empty slot", "перший порожній слот"),
    ("fix", "як виправити"),
    (
        "forget that the tour was seen, so the next first log starts it again",
        "забути, що тур уже переглянуто: наступний перший лог почне його знову",
    ),
    ("frequency (Hz)", "частота (Гц)"),
    ("frequency (Hz, log)", "частота (Гц, лог.)"),
    ("from the sliders", "з повзунків"),
    ("gyro", "гіро"),
    ("headers", "заголовків"),
    ("hide", "сховати"),
    ("high", "висока"),
    (
        "hover the map for a value",
        "наведіть на карту, щоб побачити значення",
    ),
    (
        "how close the columns are: each is the spectrum of 0.3 s of the log, 0.3 s apart (low), 0.15 (medium), 0.06 (high) or 0.03 s (max); nothing is averaged along the time",
        "наскільки щільно стоять стовпці: кожен — спектр 0.3 с логу, через 0.3 с (низька), 0.15 (середня), 0.06 (висока) або 0.03 с (максимальна); уздовж часу нічого не усереднюється",
    ),
    (
        "how far a cell is spread over its neighbours along the throttle and the frequency: higher reads calmer and lowers the peaks",
        "наскільки комірка розмивається на сусідні вздовж газу й частоти: вище дає спокійнішу карту й нижчі піки",
    ),
    (
        "how far a noise peak must stand above the spectrum around it to count",
        "наскільки пік шуму має підніматися над спектром довкола, щоб його врахувати",
    ),
    (
        "how far a peak must stand above its surroundings to be marked",
        "наскільки пік має підніматися над оточенням, щоб його позначити",
    ),
    (
        "how far from 1 the settled response may be: 0.10 is within 10 %",
        "наскільки усталений відгук може відрізнятися від 1: 0.10 — у межах 10 %",
    ),
    (
        "how far the open loop's phase is from -180° at the crossover: the less, the nearer the loop is to oscillating",
        "наскільки фаза розімкненого контуру далека від -180° на частоті перетину: що менше, то ближче контур до коливань",
    ),
    (
        "how many automatic peaks to mark on each solid line, from 20 Hz up; 0 = none",
        "скільки автоматичних піків позначати на кожній суцільній лінії, від 20 Гц; 0 = жодного",
    ),
    (
        "how many harmonics per motor; 0 = as many as the RPM filter removes",
        "скільки гармонік на мотор; 0 = стільки, скільки знімає RPM-фільтр",
    ),
    (
        "how many rows a cell is averaged over along the frequency: low 3, medium 5, high 11, max 21; higher reads calmer and lowers and widens the lines",
        "за скількома рядками усереднюється комірка вздовж частоти: низька — 3, середня — 5, висока — 11, максимальна — 21; вище дає спокійнішу карту, нижчі й ширші лінії",
    ),
    (
        "how much D is raised in one proposal; small steps keep the motors cool",
        "на скільки D піднімається за одну пропозицію; малі кроки бережуть мотори від перегріву",
    ),
    (
        "how much quieter the band above the gyro low-pass must be than the low band before its cut-off is raised",
        "наскільки тихішою за низьку смугу має бути смуга над low-pass гіроскопа, щоб підняти його частоту зрізу",
    ),
    (
        "how sure the rule is, from how far the measurement is past its threshold",
        "наскільки правило впевнене: за тим, як далеко вимір за порогом",
    ),
    (
        "how the craft was set up, in plain words: firmware, rates, PID gains, filters, motors",
        "як налаштовано апарат, простими словами: прошивка, частоти, PID, фільтри, мотори",
    ),
    ("its PID loop rate", "частота його PID-циклу"),
    ("its gyro rate", "частота його гіроскопа"),
    ("judged", "оцінено"),
    (
        "keys: Right / Enter, Left, Esc",
        "клавіші: → / Enter, ←, Esc",
    ),
    (
        "lag of the sim behind the logged gyro; negative: the sim leads",
        "відставання sim від записаного гіро; від’ємне: sim випереджає",
    ),
    (
        "larger controls and touch gestures (pinch, two-finger pan, long press); it also switches itself on at the first touch",
        "більші елементи керування й сенсорні жести (щипок, прокрутка двома пальцями, довге натискання); вмикається й сам за першого дотику",
    ),
    ("latency", "лаг"),
    ("latency (ms)", "затримка (мс)"),
    (
        "length of each averaged piece of the full spectrum: longer gives finer frequency steps and less averaging",
        "довжина кожного усередненого шматка повного спектра: довший дає дрібніший крок частоти й менше усереднення",
    ),
    (
        "length of each piece of the log the response is computed on; longer windows see slow settling, shorter ones give more windows",
        "довжина кожного шматка логу, на якому рахується відгук; довші вікна бачать повільне встановлення, коротші дають більше вікон",
    ),
    (
        "length of each spectrum segment: longer gives finer frequency steps and fewer averages",
        "довжина сегмента спектра: довший дає дрібніший крок частоти і менше усереднень",
    ),
    ("loading", "завантаження"),
    ("log ok", "лог ок"),
    ("log shorter than 20 s", "лог коротший за 20 с"),
    ("log too short to trim", "лог закороткий для обрізання"),
    ("log unfit", "лог непридатний"),
    ("log usable", "лог придатний"),
    ("log:", "лог:"),
    ("logged", "у лозі"),
    ("logged filtered", "записаний відфільтрований"),
    ("low", "низька"),
    ("low-med", "нижче середньої"),
    ("low-pass", "low-pass"),
    (
        "low-pass on setpoint and gyro before the deconvolution: noise above it is ignored",
        "фільтр нижніх частот на уставці й гіро перед деконволюцією: шум вище нього ігнорується",
    ),
    (
        "lower end of the power axis; auto follows the drawn data",
        "нижня межа осі потужності; авто — за показаними даними",
    ),
    ("magnitude (dB)", "амплітуда (дБ)"),
    ("markers", "мітки"),
    ("max", "максимальна"),
    (
        "measures a period: the next click or long press places a second mark, and the time from the cursor to it is read out with its frequency; off removes the mark",
        "вимірює період: наступне клацання або довге натискання ставить другу мітку, і час від курсора до неї показано разом із частотою; вимкнення прибирає мітку",
    ),
    ("med-high", "вище середньої"),
    ("medium", "середня"),
    ("motors", "мотори"),
    (
        "motors whose logged speed moved the RPM notches",
        "мотори, чиї записані оберти рухали RPM notch",
    ),
    ("name or value", "назва або значення"),
    ("new slot, to compare", "новий слот, для порівняння"),
    (
        "no PID gains in this log, so there is nothing for sliders to scale",
        "у цьому лозі немає PID-коефіцієнтів, тож повзункам нічого масштабувати",
    ),
    (
        "no gyro.filtered in the log to validate against",
        "у лозі немає gyro.filtered для перевірки",
    ),
    ("no log shown", "жоден лог не показано"),
    ("no mode", "без режиму"),
    (
        "no ready commands for this firmware; set the values by hand",
        "для цієї прошивки готових команд немає; встановіть значення вручну",
    ),
    (
        "no row mentions this text",
        "жоден рядок не містить цього тексту",
    ),
    ("no sliders for this log", "для цього логу повзунків немає"),
    (
        "no unfiltered gyro in this log",
        "у цьому лозі немає нефільтрованого гіро",
    ),
    (
        "normalise every window on its settled tail before averaging",
        "нормувати кожне вікно за усталеним хвостом перед усередненням",
    ),
    ("not in this log", "немає в цьому лозі"),
    (
        "not judged: the text says why",
        "не оцінено: у тексті сказано чому",
    ),
    ("not logged", "не записано"),
    ("notch", "notch"),
    (
        "notches per motor, at the motor frequency and its multiples; 0 switches them off",
        "notch на мотор, на частоті мотора та її кратних; 0 вимикає їх",
    ),
    (
        "notches that follow the strongest peaks of the gyro; 0 switches them off",
        "notch, що йдуть за найсильнішими піками гіро; 0 вимикає їх",
    ),
    ("nothing to change", "нічого змінювати"),
    (
        "nothing to change: every rule that could be judged is satisfied",
        "нічого змінювати: кожне правило, яке вдалося оцінити, виконано",
    ),
    (
        "nothing: the sliders are as flown",
        "нічого: повзунки як у польоті",
    ),
    ("of", "з"),
    ("off", "вимк."),
    (
        "one colour scale for every log (the largest automatic maximum), so the same colour means the same value",
        "одна шкала кольору для всіх логів (найбільша з автоматичних стель): однаковий колір означає однакове значення",
    ),
    (
        "only the rows the logs do not agree in: the tinted ones",
        "лише рядки, у яких логи різняться: підфарбовані",
    ),
    (
        "only the rows whose name or value contains this text, any case",
        "лише рядки, назва або значення яких містить цей текст, без урахування регістру",
    ),
    (
        "open a second log to compare the setups",
        "відкрийте другий лог, щоб порівняти налаштування",
    ),
    ("other", "інше"),
    ("overshoot", "перерегулювання"),
    ("peak", "пік"),
    ("per motor", "на мотор"),
    ("phase (deg)", "фаза (°)"),
    ("phase margin (°)", "запас за фазою (°)"),
    (
        "playback speed relative to the flight",
        "швидкість відтворення відносно польоту",
    ),
    ("position", "позиція"),
    (
        "position in % (100 = as the firmware ships)",
        "позиція у % (100 = як у заводській прошивці)",
    ),
    (
        "position in % (100 = the gains as flown)",
        "позиція у % (100 = коефіцієнти як у польоті)",
    ),
    ("power density", "щільність потужності"),
    ("power density (dB)", "густина потужності (дБ)"),
    (
        "power in decibels (10·log10) instead of unit²/Hz",
        "потужність у децибелах (10·log10) замість одиниця²/Гц",
    ),
    ("prefilt", "до фільтра"),
    ("raw", "сирий"),
    (
        "ready thresholds for a flying style; editing a value below makes them custom",
        "готові пороги під стиль польоту; зміна значення нижче робить їх власними",
    ),
    ("response", "відгук"),
    ("rest", "спокої"),
    ("rise", "підйом"),
    ("rise time (ms)", "наростання (мс)"),
    ("rows differ", "рядків різняться"),
    ("rpm", "об/хв"),
    ("running", "рахується"),
    ("sensitivity (Hz)", "чутливість (Гц)"),
    ("sensitivity (dB)", "чутливість (дБ)"),
    ("session", "сесія"),
    ("setpoint", "уставка"),
    ("setpoint minus gyro", "уставка мінус гіро"),
    ("settling", "усталення"),
    (
        "seven steps through the tuning loop, on the sample log",
        "сім кроків циклом налаштування на зразковому лозі",
    ),
    ("show", "показувати"),
    (
        "show only the channels whose name contains this",
        "показати лише канали, назва яких містить цей текст",
    ),
    ("show this motor's lines", "показати лінії цього мотора"),
    ("sim", "sim"),
    ("sim as flown", "sim як у польоті"),
    ("sim as flown (dashed)", "sim як у польоті (пунктир)"),
    (
        "sim: the same filters at the rate of the log,",
        "sim: ті самі фільтри на частоті логу,",
    ),
    ("smooth", "згладжування"),
    ("smoothed curve", "згладжена крива"),
    (
        "smoothed curve: one transform of the whole log with its decibels smoothed, as the reference tool draws it; broad noise shows well, a steady tone almost vanishes. power density: averaged segments (Welch); noise reads its true density and a steady tone stands out",
        "згладжена крива: одне перетворення всього логу зі згладженими децибелами, як малює еталонний інструмент; широкий шум видно добре, сталий тон майже зникає. щільність потужності: усереднені сегменти (Велч); шум читається за справжньою щільністю, сталий тон виразний",
    ),
    ("smoothing", "згладжування"),
    (
        "smooths every line as drawn and its value at the cursor: a centred moving average over 3, 5, 11 or 21 samples, cut at the log's ends; the channels and the analyses stay as logged",
        "згладжує кожну лінію на графіку та її значення під курсором: центроване ковзне середнє за 3, 5, 11 або 21 відліком, обрізане на краях логу; канали та аналізи лишаються як у лозі",
    ),
    ("solo", "лише цей"),
    (
        "something is off; the text says what to look at",
        "щось не так; у тексті сказано, на що глянути",
    ),
    ("spectrum at", "спектр на"),
    ("start", "початок"),
    ("start = cursor", "початок = курсор"),
    ("step >", "крок >"),
    ("sum", "сума"),
    (
        "the amplitude drawn in the brightest colour; auto: the 99th percentile above 20 Hz",
        "амплітуда найяскравішого кольору; авто: 99-й перцентиль вище 20 Гц",
    ),
    (
        "the analysis window of the docked log ends here",
        "вікно аналізу закріпленого логу закінчується тут",
    ),
    (
        "the analysis window of the docked log starts here",
        "вікно аналізу закріпленого логу починається тут",
    ),
    (
        "the axis whose gyro runs through the chain",
        "вісь, чиє гіро проходить через ланцюжок",
    ),
    (
        "the colours of the interface: dark or light",
        "кольори інтерфейсу: темні або світлі",
    ),
    (
        "the colours of the logs' lines and of the heatmaps",
        "кольори ліній логів і теплових карт",
    ),
    (
        "the craft's filters, computed at",
        "фільтри апарата, обчислені на",
    ),
    ("the cut-off at full throttle", "зріз на повному газі"),
    (
        "the cut-off at zero throttle when the throttle moves it",
        "зріз на нульовому газі, коли газ його рухає",
    ),
    (
        "the cut-off frequency; 0 switches the filter off",
        "частота зрізу; 0 вимикає фільтр",
    ),
    (
        "the debug values of the log's debug mode, in a row of their own",
        "значення debug-режиму логу, в окремому рядку",
    ),
    (
        "the delay from setpoint to gyro, by cross-correlation",
        "затримка від уставки до гіро за взаємною кореляцією",
    ),
    (
        "the filtered gyro, what the PID controller sees",
        "відфільтроване гіро, те, що бачить PID-регулятор",
    ),
    (
        "the flight modes active at the pointer or the cursor, on the same card",
        "режими польоту під вказівником або курсором, на тій самій картці",
    ),
    (
        "the frequencies from 0 to 100 Hz, with dashed lines at the two frequency limits and the printed mean and peak taken between them instead of from 100 Hz up; the maps are the same",
        "частоти від 0 до 100 Гц, з пунктирними лініями на двох межах частот, а надруковані середнє та пік беруться між ними замість від 100 Гц і вище; карти ті самі",
    ),
    (
        "the frequency at which the closed loop falls to -3 dB: up to there the gyro follows the setpoint",
        "частота, на якій замкнений контур спадає до -3 дБ: до неї гіро йде за уставкою",
    ),
    (
        "the frequency at which the loop amplifies a disturbance the most",
        "частота, на якій контур підсилює збурення найбільше",
    ),
    (
        "the frequency at which the open-loop gain is 0 dB",
        "частота, на якій підсилення розімкненого контуру дорівнює 0 дБ",
    ),
    (
        "the frequency the notch removes; 0 switches it off",
        "частота, яку вирізає notch; 0 вимикає його",
    ),
    (
        "the frequency the printed delays and phase lags are read at: 25 Hz as the reference tool prints them, 1 Hz for the low end of the curve",
        "частота, на якій читаються надруковані затримки й фазові відставання: 25 Гц, як їх друкує еталонний інструмент, 1 Гц — нижній кінець кривої",
    ),
    (
        "the gyro before the software filters, where the noise shows",
        "гіро до програмних фільтрів, де видно шум",
    ),
    (
        "the highest frequency the notches follow",
        "найвища частота, за якою йдуть notch",
    ),
    (
        "the individual responses behind the mean, as a density",
        "окремі відгуки за середнім, як щільність",
    ),
    (
        "the language of the interface, switched at once; units and numbers do not change",
        "мова інтерфейсу, перемикається одразу; одиниці й числа не змінюються",
    ),
    (
        "the log's unfiltered gyro through the modelled chain (sim) against the filtered gyro the flight controller logged",
        "нефільтроване гіро логу через модель ланцюжка (sim) проти відфільтрованого гіро, яке записав польотний контролер",
    ),
    (
        "the logs differ in this row",
        "у цьому рядку логи різняться",
    ),
    (
        "the logs do not differ in the sections shown",
        "у показаних розділах логи не різняться",
    ),
    (
        "the longest rise time (10 to 90 %) that is still fine",
        "найдовший час наростання (від 10 до 90 %), який ще прийнятний",
    ),
    (
        "the longest time to settle within the final tolerance that is still fine",
        "найдовший час встановлення в межах кінцевого допуску, який ще прийнятний",
    ),
    (
        "the low-pass topology: PT1 is gentle and quick; PT2, PT3 and biquad cut harder and delay more",
        "тип low-pass: PT1 м’який і швидкий; PT2, PT3 і biquad ріжуть сильніше і затримують більше",
    ),
    (
        "the lower edge of the notch: closer to the centre is narrower",
        "нижній край notch: ближче до центру — вужчий",
    ),
    (
        "the lowest frequency the notches follow",
        "найнижча частота, за якою йдуть notch",
    ),
    ("the lowest notch centre", "найнижчий центр notch"),
    (
        "the map in decibels of a power density, on −40 … 10 dB, instead of the linear one on 0 … 0.5; an empty throttle bin is −40 dB",
        "карта в децибелах густини потужності, на шкалі −40 … 10 дБ, замість лінійної на 0 … 0.5; порожній бін газу має −40 дБ",
    ),
    (
        "the mean and the largest cell of this map between the two frequency limits, both included; a cell is not the amplitude of a tone",
        "середнє та найбільша комірка цієї карти між двома межами частот, обидві включно; комірка не є амплітудою тону",
    ),
    (
        "the mean and the largest cell of this map, from 100 Hz up; a cell is not the amplitude of a tone",
        "середнє та найбільша комірка цієї карти, від 100 Гц і вище; комірка не є амплітудою тону",
    ),
    (
        "the most the loop amplifies a disturbance: below 4 dB is comfortable, 6 dB and more is too little stability margin",
        "найбільше підсилення збурення контуром: менше 4 дБ — спокійно, 6 дБ і більше — замалий запас стійкості",
    ),
    (
        "the motor outputs, in the row under the axes (%)",
        "виходи моторів, у рядку під осями (%)",
    ),
    (
        "the motor speeds from the ESC telemetry, in revolutions per second (Hz), in a row of their own",
        "оберти моторів з телеметрії ESC, в обертах за секунду (Гц), в окремому рядку",
    ),
    (
        "the motors' speed and its harmonics over the map: noise that follows them is motor noise",
        "оберти моторів та їх гармоніки поверх карти: шум, що йде за ними, — це шум моторів",
    ),
    (
        "the notch quality: higher is narrower, with less delay and less removed",
        "добротність notch: вища — вужчий, з меншою затримкою і меншим вирізанням",
    ),
    (
        "the peak of the mean response; the bar is the spread of the windows' peaks",
        "пік середнього відгуку; риска — розкид піків окремих вікон",
    ),
    (
        "the phase delay and phase lag of each filter at the frequency chosen in the panel, as the reference tool prints them: the low-passes together, the notches (RPM on every motor, static, dynamic) together, and both; each filter's own stands beside its name",
        "фазова затримка й фазове відставання кожного фільтра на частоті, вибраній на панелі, як їх друкує еталонний інструмент: усі low-pass разом, усі notch (RPM на кожному моторі, статичні, динамічні) разом і все разом; значення кожного фільтра — біля його назви",
    ),
    (
        "the rate of the log: the headers give a loop rate below it",
        "частота логу: частота циклу в заголовках нижча за неї",
    ),
    (
        "the rate of the log: the headers give no loop rate",
        "частота логу: у заголовках немає частоти циклу",
    ),
    ("the rate the pilot asked for", "швидкість, яку задав пілот"),
    (
        "the response of each filter at a typical moment of the flight: the mean throttle, the mean motor speeds, the median dynamic-notch centres",
        "відгук кожного фільтра в типовий момент польоту: середній газ, середні оберти моторів, медіанні центри динамічних notch",
    ),
    (
        "the roll, pitch and yaw rows span ± this rate; the same on every row, so the axes compare",
        "рядки roll, pitch і yaw охоплюють ± цю швидкість; однаково в кожному рядку, щоб осі можна було порівняти",
    ),
    ("the rule is satisfied", "правило виконано"),
    (
        "the same for the unfiltered gyro: what the filters remove",
        "те саме для нефільтрованого гіро: що прибирають фільтри",
    ),
    (
        "the simulation runs on the samples of the log, so at the rate of the log; the curves on the left are the craft's filters at the rate of its loops, which is usually faster, so the two part towards half the rate of the log",
        "симуляція працює на семплах логу, тобто на частоті логу; криві ліворуч — фільтри апарата на частоті його циклів, зазвичай вищій, тож ближче до половини частоти логу вони розходяться",
    ),
    (
        "the static notches, the dynamic-notch band and the RPM filter minimum",
        "статичні нотчі, смуга динамічного нотча й мінімум RPM-фільтра",
    ),
    (
        "the sticks at the pointer or the cursor, at the bottom right of the throttle / motors row",
        "стіки під вказівником або курсором, у правому нижньому куті рядка газу й моторів",
    ),
    (
        "the stretch other analysis tools take, to compare numbers with theirs",
        "відрізок, який беруть інші інструменти аналізу, щоб порівнювати числа з їхніми",
    ),
    (
        "the tab with what this proposal was read from",
        "вкладка з даними, з яких зроблено цю пропозицію",
    ),
    (
        "the throttle axis from the first to the last sampled bin instead of 0–100 %",
        "вісь газу від першого до останнього біна з даними замість 0–100 %",
    ),
    (
        "the throttle, in the row under the axes (%)",
        "газ, у рядку під осями (%)",
    ),
    (
        "the time from the cursor to the second mark, and one over it",
        "час від курсора до другої мітки та обернена до нього величина",
    ),
    (
        "the time of the cursor; the values at it are on every row",
        "час курсора; значення в ньому показано в кожному рядку",
    ),
    (
        "the time the cursor and the spectra show",
        "момент, який показують курсор і спектри",
    ),
    (
        "the time the mean response takes from 10 % to 90 % of 1",
        "час, за який середній відгук проходить від 10 % до 90 % від 1",
    ),
    (
        "the time the response takes to reach 50 % (SR latency); the bar is its spread over the windows",
        "час, за який відгук сягає 50 % (SR latency); риска — його розкид між вікнами",
    ),
    (
        "the top of the frequency axes; auto: half the logging rate",
        "верх осей частоти; auto: половина частоти логування",
    ),
    (
        "the two frequencies between which the printed mean and peak are taken, both included, drawn as dashed lines; 20 and 60 Hz by default, at most half the logging rate",
        "дві частоти, між якими беруться надруковані середнє та пік, обидві включно, позначені пунктирними лініями; типово 20 і 60 Гц, не більше половини частоти запису",
    ),
    (
        "the unfiltered gyro beside the filtered one; the gyro only",
        "нефільтрований гіро поруч із фільтрованим; лише для гіро",
    ),
    (
        "the unfiltered gyro in a column of its own, on the same colour scale; the gyro only",
        "нефільтрований гіро в окремій колонці, на тій самій шкалі кольору; лише для гіро",
    ),
    (
        "the unfiltered gyro, where the motor noise shows; off: the filtered gyro",
        "нефільтрований гіро, де видно шум моторів; вимкнено: фільтрований гіро",
    ),
    (
        "the unit of the accelerometer traces in the log viewer",
        "одиниця кривих акселерометра в перегляді логу",
    ),
    (
        "the unit of the gyro and setpoint traces in the log viewer",
        "одиниця кривих гіроскопа та уставки в перегляді логу",
    ),
    ("the value drawn black", "значення, що малюється чорним"),
    (
        "the value drawn brightest; at least 1 dB above Z min",
        "значення, що малюється найяскравішим; щонайменше на 1 дБ вище за Z мін.",
    ),
    (
        "the value drawn in the brightest colour",
        "значення найяскравішого кольору",
    ),
    (
        "the verdict table: every log and axis against the targets",
        "таблиця вердиктів: кожен лог і вісь проти цілей",
    ),
    (
        "these curves are the filters as the craft runs them, each at the rate of the loop it runs in there, from the log's headers; the simulation on the right runs the same filters on the samples of the log, at the rate of the log",
        "ці криві — фільтри так, як їх виконує апарат, кожен на частоті свого циклу із заголовків логу; симуляція праворуч пропускає семпли логу через ті самі фільтри на частоті логу",
    ),
    (
        "this log has no such row",
        "у цьому лозі такого рядка немає",
    ),
    ("throttle", "газ"),
    ("throttle (%)", "газ (%)"),
    (
        "throttle bins with fewer segments are dimmed: they are unsampled, not quiet",
        "біни газу з меншою кількістю сегментів затемнено: там немає даних, а не тиша",
    ),
    ("time (ms)", "час (мс)"),
    ("time (s)", "час (с)"),
    ("timeline", "таймлайн"),
    (
        "top of the frequency axis; auto: half the logging rate, as far as the map goes",
        "верх осі частот; авто: половина частоти запису, доки сягає карта",
    ),
    ("top peak", "головний пік"),
    ("total", "разом"),
    ("total as flown", "разом, як у польоті"),
    ("type", "тип"),
    ("typed in", "задана вручну"),
    (
        "under the proposals, what every other rule saw: satisfied, or not judged and why",
        "під пропозиціями — що побачило кожне інше правило: виконано або не оцінено й чому",
    ),
    (
        "upper end of the power axis; auto follows the drawn data",
        "верхня межа осі потужності; авто — за показаними даними",
    ),
    (
        "upper end of the response axis; 1 is the setpoint",
        "верхня межа осі відгуку; 1 — це уставка",
    ),
    ("verdict", "вердикт"),
    (
        "walk through the tabs now, on the log that is open",
        "пройти вкладками зараз, на відкритому лозі",
    ),
    (
        "what the rows show, on roll, pitch and yaw",
        "що показують ряди, на roll, pitch і yaw",
    ),
    (
        "what the two narrow plots beside each response show, one point per log",
        "що показують два вузькі графіки біля кожного відгуку, по точці на лог",
    ),
    (
        "what was read from the file: samples, frames, and what could not be read",
        "що прочитано з файлу: семпли, кадри і те, що прочитати не вдалося",
    ),
    ("what-if", "що-якщо"),
    (
        "where the colours end, in decibels: the fixed scale, on which every log reads alike; automatic, from the background noise to the strongest lines of the maps, for a quiet log; or two ends typed in",
        "де закінчуються кольори, у децибелах: фіксована шкала, на якій усі логи читаються однаково; автоматична, від фонового шуму до найсильніших ліній карт, для тихого логу; або два краї, задані вручну",
    ),
    (
        "where the colours end: the fixed scale, on which every log and every map reads alike; automatic, the 99th percentile of the log's maps above 20 Hz, for a quiet log; or a maximum typed in",
        "де закінчуються кольори: фіксована шкала, на якій усі логи й усі карти читаються однаково; автоматична, 99-й перцентиль карт логу вище 20 Гц, для тихого логу; або стеля, задана вручну",
    ),
    (
        "whether the log is fit for analysis: its rate, length, what was logged, and the fix where something is missing",
        "чи придатний лог для аналізу: частота, тривалість, що записано, і як виправити, якщо чогось бракує",
    ),
    (
        "whether the logged throttle moved the dynamic low-pass",
        "чи рухав записаний газ динамічний low-pass",
    ),
    ("whole log", "весь лог"),
    ("whole log, every slot", "весь лог, усі слоти"),
    ("windowed division", "ділення у вікнах"),
    (
        "windowed division: windows of 2 s every 0.05 s, the gyro's spectrum divided by the setpoint's; a window counts when the stick was 20 °/s from its centre on average and its response stays between 0.5 and 1.5 after 150 ms; the plain mean of those, as the reference tool computes it. Wiener with cut-off: OpenPID's former estimate, which rounds a sharp response and reads a peak a little high",
        "ділення у вікнах: вікна по 2 с кожні 0,05 с, спектр гіроскопа ділиться на спектр setpoint; вікно зараховується, якщо стік у середньому був за 20 °/с від центру, а відгук після 150 мс лишається між 0,5 та 1,5; звичайне середнє таких вікон, як рахує еталонний інструмент. Вінер із частотою зрізу: попередня оцінка OpenPID, яка заокруглює різкий відгук і трохи завищує пік",
    ),
    ("windows", "вікна"),
    (
        "windows above this rate form the \"high input\" group, drawn apart from the low one",
        "вікна вище цієї швидкості утворюють групу «сильний вхід», окремо від слабкого",
    ),
    (
        "windows whose stick input stays below this rate are skipped: too small a step to judge",
        "вікна, де вхід стіків не перевищує цієї швидкості, пропускаються: замалий крок для оцінки",
    ),
    (
        "with at least this many step windows the verdicts are trusted",
        "коли вікон кроку не менше за це, вердиктам можна довіряти",
    ),
    (
        "with fewer step windows than this the verdicts are greyed out",
        "коли вікон кроку менше за це, вердикти сірі",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_unique() {
        for w in UA.windows(2) {
            assert!(w[0].0 < w[1].0, "{:?} before {:?}", w[0].0, w[1].0);
        }
        assert!(UA.iter().all(|(k, v)| !k.is_empty() && !v.is_empty()));
    }

    #[test]
    fn translates_and_falls_back() {
        set(Lang::En);
        assert_eq!(tr("Settings"), "Settings");
        set(Lang::Ua);
        assert_eq!(tr("Settings"), "Налаштування");
        assert_eq!(tr("no such key"), "no such key");
        assert_eq!(current(), Lang::Ua);
        set(Lang::En);
        assert_eq!(Lang::Ua.native_name(), "Українська");
        assert_eq!(Lang::ALL.len(), 2);
    }
}
