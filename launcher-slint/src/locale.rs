//! Launcher-only language preference; isolated from the official launcher's settings.
use std::sync::atomic::{AtomicBool, Ordering};

static UKRAINIAN: AtomicBool = AtomicBool::new(false);

fn path() -> Option<std::path::PathBuf> {
    setup::app_data_dir().map(|d| d.join("launcher-ui-language.txt"))
}

pub fn selected() -> &'static str {
    if path().and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|s| s.trim() == "uk") {
        "uk"
    } else {
        "en"
    }
}

pub fn save(language: &str) -> Result<(), String> {
    if !matches!(language, "en" | "uk") {
        return Err("Unsupported interface language".into());
    }
    let p = path().ok_or("Application data folder unavailable")?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(p, language).map_err(|e| e.to_string())
}

/// Called on the UI thread after the first Slint component is created.
pub fn init() {
    let language = selected();
    match slint::select_bundled_translation(language) {
        Ok(()) => UKRAINIAN.store(language == "uk", Ordering::Relaxed),
        Err(e) => {
            tracing::warn!("Interface translation unavailable: {e:?}");
            let _ = slint::select_bundled_translation("en");
        }
    }
}

/// Translate only known interface strings, never IDs or user-generated data.
pub fn is_uk() -> bool {
    UKRAINIAN.load(Ordering::Relaxed)
}

pub fn text(source: &str) -> &str {
    if !UKRAINIAN.load(Ordering::Relaxed) {
        return source;
    }
    match source {
        "Play" => "Грати",
        "Play SvM" => "Шпигуни проти найманців",
        "Play Co-op" => "Спільна гра",
        "In game" => "У грі",
        "Find the game" => "Знайти гру",
        "Game not found" => "Гру не знайдено",
        "Choose the game's folder first." => "Спочатку виберіть папку гри.",
        "Choose a server" => "Вибрати сервер",
        "No server yet" => "Сервер ще не вибрано",
        "Server updating" => "Сервер оновлюється",
        "Checking…" => "Перевірка…",
        "Fixing…" => "Виправлення…",
        "See what to fix" => "Переглянути проблеми",
        "A new match" => "Новий матч",
        "Ready to play" => "Готово до гри",
        "Game files incomplete" => "Відсутні файли гри",
        "Global matchmaking" => "Глобальний пошук матчів",
        "Server" => "Сервер",
        "No VPN needed" => "VPN не потрібен",
        "NO VPN NEEDED" => "VPN НЕ ПОТРІБЕН",
        "1 thing to fix" => "Проблем: 1",
        "Game" => "Гра",
        "Network" => "Мережа",
        "Servers and accounts" => "Сервери й облікові записи",
        "Identity and friends" => "Ідентифікація та друзі",
        "Notifications" => "Сповіщення",
        "Save game" => "Збереження гри",
        "5th Echelon client" => "Клієнт 5th Echelon",
        "Advanced" => "Додатково",
        "Display" => "Відображення",
        "Feedback" => "Зворотний зв’язок",
        "Beta testing" => "Бета-тестування",
        "About" => "Про програму",
        "Loadout" => "Конфігурація",
        "Settings" => "Налаштування",
        "Interface language" => "Мова інтерфейсу",
        "Restart the launcher to apply the selected language." => "Перезапустіть лаунчер, щоб застосувати вибрану мову.",
        "Look" => "Оформлення",
        "Dark" => "Темна",
        "Light" => "Світла",
        "As the system" => "Системна",
        "Starting" => "Запуск",
        "Dark, light, or as your system is; the title bar's button changes it too. The game's overlay follows it." => "Темна, світла або системна тема. Її також можна змінити кнопкою у заголовку вікна. Ігровий оверлей використовує цю саму тему.",
        "Diagnostic build: client DLL not embedded" => "Діагностична збірка: клієнтську DLL не вбудовано",
        "The game folder was found. This build does not contain the client DLL, so its compatibility cannot be checked. Use the official launcher to play." => "Папку гри знайдено. Ця збірка не містить клієнтської DLL, тому її сумісність неможливо перевірити. Для гри використовуйте офіційний лаунчер.",
        "uplay_r1_loader.dll is missing. Verify the game's files in Steam or Ubisoft Connect." => "Файл uplay_r1_loader.dll відсутній. Перевірте файли гри у Steam або Ubisoft Connect.",
        "Game folder" => "Папка гри",
        "Not found yet." => "Ще не знайдено.",
        "Other installs found" => "Знайдено інші встановлені копії",
        "Choose folder…" => "Вибрати папку…",
        "Open folder" => "Відкрити папку",
        "Options" => "Параметри",
        "Renderer" => "Графічний API",
        "DirectX 11 (recommended)" => "DirectX 11 (рекомендовано)",
        "Start the game through Steam (for Steam Input and controllers)" => "Запускати гру через Steam (для Steam Input і контролерів)",
        "Steam then picks DirectX 9 or 11 (its Play menu or launch options), not the Renderer above, and the launcher can't tell from its exit code whether the game crashed." => "У такому разі DirectX 9 або 11 вибирає Steam (у меню запуску або параметрах запуску), а не налаштування вище. Лаунчер не може визначити за кодом завершення, чи сталася аварія гри.",
        "Runs through Steam and Proton; Play asks Steam to start it." => "Гра працює через Steam і Proton; кнопка «Грати» запускає її через Steam.",
        "This PC needs these Steam launch options (Properties › Launch options): for its CPU, or the game can freeze at start, and for its AMD graphics, or the sonar goggles show a flat white screen on DirectX 11:" => "Цьому ПК потрібні такі параметри запуску Steam (Властивості › Параметри запуску): для процесора, інакше гра може зависнути під час запуску, та для графіки AMD, інакше сонарні окуляри показуватимуть білий екран у DirectX 11:",
        "This CPU needs these Steam launch options (Properties › Launch options) or the game can freeze at start:" => "Цьому процесору потрібні такі параметри запуску Steam (Властивості › Параметри запуску), інакше гра може зависнути під час запуску:",
        "AMD graphics: on DirectX 11 the sonar goggles show a flat white screen without these Steam launch options (Properties › Launch options):" => "Графіка AMD: у DirectX 11 сонарні окуляри показують білий екран без цих параметрів запуску Steam (Властивості › Параметри запуску):",
        "Copy" => "Копіювати",
        "In-game overlay" => "Ігровий оверлей",
        "Opened with" => "Клавіша відкриття",
        "Bug report opened with (beta mode)" => "Клавіша звіту про помилку (бета-режим)",
        "Join invites automatically" => "Автоматично приєднуватися за запрошенням",
        "Start without Ubisoft Connect" => "Запускати без Ubisoft Connect",
        "On by default: the game starts without opening Ubisoft Connect. Ubisoft's own overlay isn't there; everything 5th Echelon does works the same. Turn it off to start through Ubisoft Connect." => "Увімкнено за замовчуванням: гра запускається без відкриття Ubisoft Connect. Оверлей Ubisoft недоступний, але функції 5th Echelon працюють як раніше. Вимкніть цей параметр для запуску через Ubisoft Connect.",
        "Starting without Ubisoft Connect is offered here once the game has started through it and signed in on this PC." => "Запуск без Ubisoft Connect стане доступним після запуску гри через нього та входу до облікового запису на цьому ПК.",
        "Mouse moves 1:1" => "Рух миші 1:1",
        "The game caps how far the view can turn in one frame, so fast flicks feel like the mouse slows down. This widens that cap for a linear, 1:1 feel." => "Гра обмежує кут повороту камери за один кадр, тому під час різких рухів здається, що миша сповільнюється. Цей параметр збільшує обмеження для лінійного руху 1:1.",
        "RECOMMENDED" => "РЕКОМЕНДОВАНО",
        "Brighten the picture" => "Підвищити яскравість зображення",
        "Brightness" => "Яскравість",
        "In the game, Home turns the brightening off and on." => "У грі клавіша Home вмикає та вимикає підвищену яскравість.",
        "Close the game to change the picture brightness." => "Закрийте гру, щоб змінити яскравість зображення.",
        "No automatic climbing (Active Sprint)" => "Без автоматичного перелазання (Active Sprint)",
        "The game climbs and vaults over edges by itself when you sprint into them. This turns that off, so climbing is only ever manual. Takes effect the next time the game starts." => "Під час бігу гра автоматично долає перешкоди. Цей параметр вимикає автоматичне перелазання, залишаючи лише ручне керування. Застосовується після наступного запуску гри.",
        "Close the game to change automatic climbing." => "Закрийте гру, щоб змінити автоматичне перелазання.",
        "Everyone" => "Усі",
        "Team only" => "Лише команда",
        "Off" => "Вимкнено",
        "In-match chat: whose lines the game's text chat shows you in a match. Blocked players are never shown; the overlay's Match tab mutes someone for a match. Takes effect the next time the game starts." => "Чат матчу: чиї повідомлення відображати у грі. Повідомлення заблокованих гравців не відображаються; у вкладці «Матч» оверлею можна вимкнути повідомлення окремого гравця на час матчу. Застосовується після наступного запуску гри.",
        "Client log detail" => "Деталізація журналу клієнта",
        "Extra command line" => "Додаткові параметри запуску",
        "Unreal Engine options" => "Параметри Unreal Engine",
        "Save" => "Зберегти",
        "Beta features" => "Бета-функції",
        "Experimental: these may feel wrong, stutter, or crash the game. Turn one off if it gives you trouble." => "Експериментальні функції можуть працювати некоректно, спричиняти ривки або аварійне завершення гри. Вимкніть функцію, якщо виникають проблеми.",
        "While any of them is on, the launcher sends the game's full log (names, folders and addresses on your PC hidden) to your server's admins each time the game closes, so they can see how it went. Each takes effect the next time the game starts." => "Якщо ввімкнено хоча б одну з них, після кожного завершення гри лаунчер надсилає повний журнал гри адміністраторам сервера (імена, папки й адреси на вашому ПК приховано). Кожна функція застосовується після наступного запуску гри.",
        "Beta on: your game's log is sent after each game." => "Бета-режим увімкнено: журнал надсилається після кожної гри.",
        "Internet play" => "Гра через інтернет",
        "How other players reach this PC." => "Як інші гравці підключаються до цього ПК.",
        "Automatic" => "Автоматично",
        "Always through the server" => "Завжди через сервер",
        "LAN or VPN only" => "Лише локальна мережа або VPN",
        "All match traffic goes through the server. Use it when direct connections fail; it adds a little delay." => "Увесь трафік матчу проходить через сервер. Використовуйте, якщо пряме з’єднання не працює; це дещо збільшує затримку.",
        "The game advertises this PC's local address, as it always did: other players must be on your network or VPN." => "Гра повідомляє локальну адресу цього ПК: інші гравці мають бути у вашій мережі або VPN.",
        "The server tells the game this PC's public address, so players connect directly; when your router can't be reached, play goes through the server." => "Сервер повідомляє грі публічну адресу цього ПК, щоб гравці підключалися напряму. Якщо маршрутизатор недоступний, трафік гри проходить через сервер.",
        "On a server with a relay, like the community network, players on the internet can't join you, and you can't join players whose games play through the relay. Use it for LAN or VPN servers." => "На сервері з ретранслятором, як у мережі спільноти, гравці з інтернету не зможуть приєднатися до вас, а ви — до гравців, чия гра працює через ретранслятор. Використовуйте цей режим для локальних або VPN-серверів.",
        "Open the game's port on the router (UPnP / NAT-PMP)" => "Відкривати порт гри на маршрутизаторі (UPnP / NAT-PMP)",
        "Asks the router to forward UDP 13000 to this PC while the game runs, so other players can always reach you directly." => "Запитує переадресацію порту UDP 13000 на цей ПК під час гри, щоб інші гравці могли підключатися напряму.",
        "The launcher checks each network you play on, and starts your games the way that works there." => "Лаунчер перевіряє кожну мережу, у якій ви граєте, і вибирає робочий спосіб запуску гри.",
        "Checking this network…" => "Перевірка цієї мережі…",
        "Check this network" => "Перевірити цю мережу",
        "Connection test" => "Перевірка з’єднання",
        "Checks each part of the connection in turn: the server's config, its API, signing in to the game service, how other players reach this PC (as the overlay shows it in game), and the server's helper for playing over the internet." => "Послідовно перевіряє конфігурацію сервера, його API, вхід до ігрової служби, доступність цього ПК для інших гравців (як в оверлеї) та серверну службу для гри через інтернет.",
        "Testing…" => "Перевірка…",
        "Run the test" => "Запустити перевірку",
        "Allow the game" => "Дозволити гру",
        "Network adapter" => "Мережевий адаптер",
        "The game uses one network adapter for matches: automatically, the one that reaches your server, chosen each time the game starts. Pin one only if your group plays over a VPN on purpose." => "Гра використовує один мережевий адаптер для матчів: автоматично вибирається той, через який доступний сервер. Фіксуйте адаптер лише тоді, коли ваша група навмисно грає через VPN.",
        "Automatic (the one that reaches the server)" => "Автоматично (адаптер із доступом до сервера)",
        "Adapter" => "Адаптер",
        "Don't start the game without this adapter" => "Не запускати гру без цього адаптера",
        "Stops the game from quietly playing over the wrong network when your VPN is off." => "Запобігає запуску гри через іншу мережу, коли VPN вимкнено.",
        "Through HTTPS" => "Через HTTPS",
        "Where the game's traffic (UDP) is blocked, as on some mobile data, the game goes through the server over HTTPS instead: the launcher checks at every start. Slower than usual, so only when needed." => "Якщо ігровий трафік UDP заблоковано, наприклад у деяких мобільних мережах, гра працює через сервер за протоколом HTTPS. Лаунчер перевіряє це під час кожного запуску. Такий режим повільніший, тому використовується лише за потреби.",
        "Always go through HTTPS" => "Завжди використовувати HTTPS",
        "For a connection that lets some of the game's traffic through but loses most of it, which the check at start can miss." => "Для з’єднання, яке пропускає частину ігрового трафіку, але втрачає більшість пакетів; початкова перевірка може цього не виявити.",
        "Signing in" => "Вхід до облікового запису",
        "Where your connection to the server keeps losing its answers, the game signs in through the relay near you instead: the game notices, and the next start goes that way on this network for a week." => "Якщо відповіді сервера постійно втрачаються, гра входить через найближчий ретранслятор. Гра виявляє це й протягом тижня використовує цей спосіб входу в цій мережі.",
        "Always sign in through the relay near you" => "Завжди входити через найближчий ретранслятор",
        "On every network. Only on a network with relays, and slower to sign in than directly when the direct way works." => "У будь-якій мережі, де є ретранслятори. Вхід повільніший за прямий, якщо пряме з’єднання працює.",
        "None yet. Join one on the Play screen." => "Ще немає. Приєднайтеся до сервера в розділі «Грати».",
        "Show passwords" => "Показати паролі",
        "A new name on this server; friends and invites carry on" => "Нове ім’я на цьому сервері; друзі та запрошення зберігаються",
        "new name" => "нове ім’я",
        "Save name" => "Зберегти ім’я",
        "Cancel" => "Скасувати",
        "Rename" => "Перейменувати",
        "Use" => "Використати",
        "Remove" => "Видалити",
        "Your identity follows you between servers that share friends: friends you make on one show up on the others. It also signs you in to your accounts on a new PC." => "Ваш ідентифікатор діє на серверах зі спільним списком друзів: друзі з одного сервера відображаються на інших. Він також забезпечує вхід до облікових записів на новому ПК.",
        "Copy to move it to another PC" => "Скопіювати для перенесення на інший ПК",
        "None yet: it's made when you join a server that supports it." => "Ще немає: створюється під час підключення до сервера, який його підтримує.",
        "On a new PC, import your identity before you connect to a server: connecting first makes a new identity, and a new account under another name." => "На новому ПК імпортуйте ідентифікатор до підключення до сервера: інакше буде створено новий ідентифікатор і обліковий запис з іншим ім’ям.",
        "Import" => "Імпортувати",
        "Use this identity" => "Використати цей ідентифікатор",
        "Replace it" => "Замінити",
        "Server directory" => "Каталог серверів",
        "The community network" => "Мережа спільноти",
        "The servers to choose from: the community network unless you join another network. Empty: none." => "Список доступних серверів: мережа спільноти, якщо ви не приєдналися до іншої мережі. Порожнє поле — немає каталогу.",
        "No save yet" => "Збереження ще немає",
        "Play makes a rank 5 one, or bring one in below." => "Кнопка «Грати» створить збереження 5-го рангу, або імпортуйте його нижче.",
        "Last saved" => "Останнє збереження",
        "Progress" => "Прогрес",
        "Backups" => "Резервні копії",
        "None yet: one's made before anything replaces it" => "Ще немає: копію буде створено перед заміною збереження",
        "Back up now" => "Створити резервну копію",
        "Bring in another save" => "Імпортувати інше збереження",
        "Yours from Ubisoft Connect, a save file, or a new one at rank 5. The current save is backed up first." => "Ваше збереження з Ubisoft Connect, файл збереження або нове збереження 5-го рангу. Спочатку буде створено резервну копію поточного.",
        "From Ubisoft Connect" => "З Ubisoft Connect",
        "A save file…" => "Файл збереження…",
        "New rank 5 save…" => "Нове збереження 5-го рангу…",
        "Replace your save with a new rank 5 one? The current save is backed up first." => "Замінити ваше збереження новим збереженням 5-го рангу? Спочатку буде створено резервну копію поточного.",
        "Replace" => "Замінити",
        "Install" => "Встановити",
        "Uninstall…" => "Видалити…",
        "Put the game's own online DLL back? The game then won't connect to 5th Echelon servers. Your 5th Echelon settings, accounts, saves and identity stay on this PC, so Install brings it all back." => "Відновити оригінальну мережеву DLL гри? Після цього гра не підключатиметься до серверів 5th Echelon. Налаштування, облікові записи, збереження та ідентифікатор залишаться на ПК, тому кнопка «Встановити» поверне все назад.",
        "Uninstall" => "Видалити",
        "Start the launcher when you sign in to Windows, so friends and invitations reach you: minimised, or in the tray (no window until you click its icon). Windows' Startup apps can turn it off too." => "Запускайте лаунчер під час входу до Windows, щоб отримувати запрошення та повідомлення друзів: згорнутим або в системному треї (вікно відкривається після натискання значка). Автозапуск також можна вимкнути в параметрах Windows.",
        "Start the launcher when you sign in, minimised, so friends and invitations reach you." => "Запускайте лаунчер згорнутим під час входу до системи, щоб отримувати запрошення та повідомлення друзів.",
        "Start with Windows" => "Запускати разом із Windows",
        "Start when I sign in" => "Запускати під час входу",
        "Minimised" => "Згорнутим",
        "In the tray" => "У системному треї",
        "Size" => "Масштаб",
        "The launcher scales with its window: resize it, maximise it, or go full screen. Make everything bigger or smaller here; Reset puts it back." => "Масштаб лаунчера залежить від розміру вікна. Змініть його розмір, розгорніть вікно або перейдіть у повноекранний режим. Тут можна збільшити або зменшити інтерфейс; «Скинути» відновлює початковий масштаб.",
        "Reset" => "Скинути",
        "Full screen (F11)" => "На весь екран (F11)",
        "While you play" => "Під час гри",
        "The game sends the server it's signed in to its warnings, errors and network events as they happen, and what it's doing (the game session it's in, its checkpoint saves, which of 5th Echelon's fixes went in and what they did), so the server's admins can see why a join, a connection or a mission failed. If the game crashed or froze, it says where in the game's code (and what it was doing) when it next starts, so crashes can be fixed even when nobody sends a report. Your PC's name, your user folder and your internet address are hidden first." => "Гра надсилає серверу, на якому ви авторизовані, попередження, помилки, мережеві події та відомості про поточні дії (ігровий сеанс, контрольні збереження, застосовані виправлення 5th Echelon та їхню дію). Це допомагає адміністраторам визначити причини невдалого приєднання, з’єднання або місії. Після аварії чи зависання під час наступного запуску надсилаються відомості про місце в коді та дії гри, щоб виправляти помилки навіть без звітів. Ім’я ПК, папка користувача та IP-адреса попередньо приховуються.",
        "Send the game's diagnostics to the server" => "Надсилати діагностику гри на сервер",
        "With it on, when the server sees a problem in your game (a join that failed, your connection dropping, the game restarting in a match), it can also ask for the 15 minutes of the game's log before it, at most once an hour (never the whole log), private details hidden the same way." => "Якщо параметр увімкнено, сервер у разі проблеми (невдале приєднання, розрив з’єднання, перезапуск гри під час матчу) може запросити журнал за попередні 15 хвилин, не частіше одного разу на годину (ніколи весь журнал). Особисті дані так само приховуються.",
        "After a game" => "Після гри",
        "When something goes wrong in a game (a join that fails, a crash), and now and then otherwise, the launcher asks how it went once the game closes. Your answer goes to the server's admins, with your logs if you agree: your PC's name, your user folder and your internet address are hidden first." => "Якщо виникає проблема (невдале приєднання, аварія), а іноді й без проблем, після завершення гри лаунчер запитує, як вона минула. Відповідь отримують адміністратори сервера разом із журналами, якщо ви погодитеся. Ім’я ПК, папка користувача та IP-адреса попередньо приховуються.",
        "Ask me how my games went" => "Запитувати, як минула гра",
        "Report a problem" => "Повідомити про проблему",
        "Something wrong now? Tell the admins of the server you play on, with your logs." => "Щось пішло не так? Повідомте адміністраторам вашого сервера та надішліть журнали.",
        "Send feedback" => "Надіслати відгук",
        "Your reports" => "Ваші звіти",
        "What you sent, and what the admins replied." => "Ваші повідомлення та відповіді адміністраторів.",
        "Connect to a server first: your reports are read with the identity made then." => "Спочатку підключіться до сервера: ваші звіти доступні за створеним тоді ідентифікатором.",
        "None yet." => "Ще немає.",
        "Check again" => "Перевірити ще раз",
        "Help test what's coming before it's released. Builds are unfinished and may crash; while beta mode is on the game's logs go to the admins after every game; the beta's files and its test server's address are not to be shared. Leaving is one click, and Back to normal play puts the game's own files back." => "Допоможіть протестувати майбутні функції до випуску. Збірки незавершені й можуть аварійно завершуватися. У бета-режимі журнали надсилаються адміністраторам після кожної гри; файли бета-версії та адресу тестового сервера не можна поширювати. Вихід доступний одним натисканням, а повернення до звичайної гри відновлює її файли.",
        "Beta mode is on" => "Бета-режим увімкнено",
        "Move the mods aside" => "Тимчасово прибрати модифікації",
        "Back to normal play" => "Повернутися до звичайної гри",
        "No beta is taking requests now." => "Наразі заявки на бета-тестування не приймаються.",
        "Turn on beta mode" => "Увімкнути бета-режим",
        "Ask to join" => "Подати заявку",
        "Take the place" => "Зайняти місце",
        "Withdraw my request" => "Відкликати заявку",
        "Leave this beta" => "Вийти з бета-тестування",
        "Playtests" => "Ігрові тестування",
        "Beta mode is on: press Play to join the playtest." => "Бета-режим увімкнено: натисніть «Грати», щоб приєднатися до тестування.",
        "Join the playtest (turns on beta mode)" => "Приєднатися до тестування (вмикає бета-режим)",
        "Coming" => "Буду",
        "Maybe" => "Можливо",
        "Can't" => "Не зможу",
        "What to test" => "Що тестувати",
        "Works" => "Працює",
        "Broken" => "Не працює",
        "Didn't try" => "Не перевіряв",
        "Show a TESTER tag by my name in chat" => "Показувати позначку ТЕСТУВАЛЬНИК біля мого імені в чаті",
        "Lead tester: a known issue to add" => "Провідний тестувальник: відома проблема для додавання",
        "Add the known issue" => "Додати відому проблему",
        "Lead tester: something to test on this build" => "Провідний тестувальник: що перевірити в цій збірці",
        "Add to what to test" => "Додати до переліку перевірок",
        "Feedback: what you found, what broke, what you'd change" => "Відгук: що ви виявили, що не працює, що варто змінити",
        "Your game's log goes with every game in beta mode already. The admins answer in Support." => "У бета-режимі журнал і так надсилається після кожної гри. Адміністратори відповідають у розділі «Підтримка».",
        "Why you'd like to test (at most 500 characters)" => "Чому ви бажаєте тестувати (до 500 символів)",
        "Which DirectX you play" => "Яку версію DirectX ви використовуєте",
        "Your system" => "Ваша система",
        "Linux or Steam Deck (Proton)" => "Linux або Steam Deck (Proton)",
        "Your region (optional)" => "Ваш регіон (необов’язково)",
        "When you usually play:" => "Коли ви зазвичай граєте:",
        "A contact, e.g. your Discord name (optional)" => "Контакт, наприклад ім’я Discord (необов’язково)",
        "Thank me by name in What's new" => "Згадати моє ім’я в розділі «Що нового»",
        "I agree: unfinished builds, logs sent after each game, files and address kept private" => "Погоджуюся: незавершені збірки, надсилання журналів після кожної гри, нерозголошення файлів та адреси",
        "Send my request" => "Надіслати заявку",
        "Splinter Cell: Blacklist · online again" => "Splinter Cell: Blacklist · знову онлайн",
        "Free servers and launcher that bring back Splinter Cell: Blacklist's online play: Spies vs Mercs and co-op, kept running by its players." => "Безкоштовні сервери та лаунчер, які відновлюють мережеву гру Splinter Cell: Blacklist: «Шпигуни проти найманців» і спільну гру, підтримувані гравцями.",
        "Check for updates" => "Перевірити оновлення",
        "What's new" => "Що нового",
        "Source on GitHub" => "Вихідний код на GitHub",
        "Release notes" => "Примітки до випуску",
        "Developed by" => "Розробник",
        "Builds the launcher, the servers and the game client, and runs the community network." => "Розробляє лаунчер, сервери та ігровий клієнт і підтримує мережу спільноти.",
        "Other game revivals" => "Інші відновлені ігри",
        "Built on the shoulders of" => "На основі роботи",
        "5th Echelon is where this began: unixoide reverse-engineered Blacklist's online services and wrote the original server, launcher and game hook. Everything here, the matchmaking, the relays and the fixes, stands on that work." => "Усе почалося з 5th Echelon: unixoide дослідив мережеві служби Blacklist і написав оригінальний сервер, лаунчер та ігровий модуль. Пошук матчів, ретранслятори й виправлення ґрунтуються на цій роботі.",
        "· creator of 5th Echelon" => "· творець 5th Echelon",
        "Upstream's code keeps its authors' rights (see the licence)" => "Права на вихідний код залишаються за його авторами (див. ліцензію)",
        "Contributors" => "Учасники розробки",
        "Host migration, so a match carries on when its host leaves; in-match chat that reaches every player; quick start straight into Spies vs Mercs or Co-op; a fix for the crash on the way back to the lobby; and much of the Linux and Steam Deck support." => "Зміна ведучого для продовження матчу після його виходу; чат для всіх гравців матчу; швидкий запуск «Шпигунів проти найманців» або спільної гри; виправлення аварії під час повернення до лобі та значна частина підтримки Linux і Steam Deck.",
        "Active contributor" => "Активний учасник",
        "And every player who reports a problem, sends a log or tests a release." => "А також кожен гравець, який повідомляє про проблеми, надсилає журнали або тестує випуски.",
        "Support the community servers" => "Підтримати сервери спільноти",
        "5th Echelon Enhanced is free, and always will be. If you'd like to, you can chip in towards hosting the community servers, about US$50 a month. It's entirely optional: there are no perks, and any amount is appreciated." => "5th Echelon Enhanced безкоштовний і завжди таким залишатиметься. За бажанням можна долучитися до фінансування серверів спільноти (близько 50 доларів США на місяць). Це добровільно, без привілеїв; будь-який внесок цінується.",
        "A matchmaking server in Canada, and relays in Germany, Canada, California, Chile, Singapore and Australia." => "Сервер пошуку матчів у Канаді та ретранслятори в Німеччині, Канаді, Каліфорнії, Чилі, Сінгапурі й Австралії.",
        "Support on Ko-fi" => "Підтримати на Ko-fi",
        "Free, and provided as is, without warranty of any kind. Not affiliated with or endorsed by Ubisoft. The launcher is made with Slint (slint.dev), under its royalty-free licence; its type is IBM Plex (SIL Open Font License). Every library it uses and its licence is listed in THIRD-PARTY-NOTICES.txt, with each release's downloads." => "Безкоштовно, надається як є, без будь-яких гарантій. Не пов’язано з Ubisoft та не схвалено нею. Лаунчер створено з використанням Slint (slint.dev) за безроялтійною ліцензією; шрифт IBM Plex — за SIL Open Font License. Перелік бібліотек і їхніх ліцензій міститься у THIRD-PARTY-NOTICES.txt разом із файлами кожного випуску.",
        "Chat in the game" => "Чат у грі",
        "When a chat message pops up in the corner of the game. Messages that name you (@name) count as mentions. Invitations and friend requests always pop up." => "Коли повідомлення чату з’являються в кутку екрана гри. Повідомлення з вашим ім’ям (@name) вважаються згадками. Запрошення та запити в друзі відображаються завжди.",
        "Global" => "Загальний",
        "Lobby" => "Лобі",
        "Messages from friends" => "Повідомлення від друзів",
        "Hooks" => "Перехоплення",
        "Which parts of the game the client patches. Leave these alone unless you're debugging." => "Частини гри, які змінює клієнт. Не змінюйте ці параметри, якщо не виконуєте налагодження.",
        "All hooks" => "Усі перехоплення",
        "Write the game's data version (bl-dataversion.txt)" => "Записувати версію даних гри (bl-dataversion.txt)",
        "Find the game first (Settings › Game)." => "Спочатку знайдіть гру (Налаштування › Гра).",
        "Choose the folder with Blacklist_game.exe" => "Виберіть папку з Blacklist_game.exe",
        "The game last ran with DirectX 11." => "Останній запуск гри — DirectX 11.",
        "The game last ran with DirectX 9." => "Останній запуск гри — DirectX 9.",
        "Online" => "У мережі",
        "Offline" => "Не в мережі",
        "Squad" => "Загін",
        "Friends" => "Друзі",
        "Requests" => "Запити",
        "Find players" => "Знайти гравців",
        "Blocked" => "Заблоковані",
        "Back to your friends" => "Повернутися до друзів",
        "Your friends" => "Ваші друзі",
        "Nobody's waiting for your answer, and you haven't asked anyone." => "Ніхто не очікує вашої відповіді, і ви не надсилали запитів.",
        "No requests" => "Немає запитів",
        "Waiting for your answer" => "Очікують на вашу відповідь",
        "Neither of you can message, invite or friend the other, you don't see each other online, and quick match leaves out matches they're in." => "Ви не зможете обмінюватися повідомленнями, запрошувати одне одного чи додаватися до друзів, не бачитимете одне одного в мережі, а швидкий матч оминатиме матчі за участю заблокованого гравця.",
        "Block" => "Заблокувати",
        "You can ask them to be friends again later." => "Пізніше ви зможете знову надіслати запит на дружбу.",
        "Switch" => "Перейти",
        "Undo" => "Скасувати дію",
        "A player's name" => "Ім’я гравця",
        "Search" => "Пошук",
        "None of your friends are online right now." => "Наразі ніхто з друзів не в мережі.",
        "Nobody else is online right now." => "Наразі більше нікого немає в мережі.",
        "Friends online now" => "Друзі в мережі",
        "Online now" => "Зараз у мережі",
        "Your friend" => "Ваш друг",
        "Asked" => "Запит надіслано",
        "Accept" => "Прийняти",
        "Add friend" => "Додати до друзів",
        "No friends yet" => "Друзів ще немає",
        "Find players to add some, or accept a request when one comes." => "Знайдіть гравців і додайте їх до друзів або прийміть вхідний запит.",
        "You're in it" => "Ви вже в грі",
        "Join" => "Приєднатися",
        "Invite" => "Запросити",
        "Playing on other servers" => "Грають на інших серверах",
        "Switch server" => "Змінити сервер",
        "Wants to be friends" => "Хоче додатися до друзів",
        "Decline" => "Відхилити",
        "You asked" => "Ваші запити",
        "Hasn't answered yet" => "Ще немає відповіді",
        "Cancel request" => "Скасувати запит",
        "Nobody blocked" => "Нікого не заблоковано",
        "You haven't blocked anyone." => "Ви нікого не заблокували.",
        "Unblock" => "Розблокувати",
        "Set up the game and a server first: your friends are kept by your account there." => "Спочатку налаштуйте гру й сервер: список друзів зберігається у вашому обліковому записі на сервері.",
        "Set up on Play" => "Налаштувати в розділі «Грати»",
        "No account yet" => "Облікового запису ще немає",
        "Make an account on your server first: friends are kept by your account." => "Спочатку створіть обліковий запис на сервері: у ньому зберігається список друзів.",
        "Go to Play" => "Перейти до «Грати»",
        "Try again" => "Повторити",
        "The community network is on the Play screen. Here: a server of your own, a LAN party, or another network." => "Мережа спільноти доступна в розділі «Грати». Тут — власний сервер, локальна гра або інша мережа.",
        "Find the game first (Play)." => "Спочатку знайдіть гру (розділ «Грати»).",
        "Another tool manages this install: change the server there." => "Цією копією гри керує інший засіб: змінюйте сервер у ньому.",
        "1 server · " => "1 сервер · ",
        "The 5th Echelon community network · " => "Мережа спільноти 5th Echelon · ",
        "In use" => "Використовується",
        "No network" => "Немає мережі",
        "The server menu on the Play screen is empty until you use one." => "Меню серверів у розділі «Грати» порожнє, доки не вибрано мережу.",
        "Use another network" => "Використати іншу мережу",
        "its address, e.g. play.mygroup.org" => "адреса, наприклад play.mygroup.org",
        "Look it up" => "Знайти",
        "Another group's network of servers: its servers then fill the server menu on the Play screen." => "Мережа серверів іншої групи: її сервери відображатимуться в меню розділу «Грати».",
        "Back to the community network" => "Повернутися до мережі спільноти",
        "A server of your own" => "Власний сервер",
        "play.example.org or 192.168.1.20" => "play.example.org або 192.168.1.20",
        "Connect" => "Підключитися",
        "A private server for your group, outside the network: the server menu takes you back." => "Приватний сервер вашої групи поза мережею; повернутися можна через меню серверів.",
        "Recent" => "Нещодавні",
        "On your network" => "У вашій мережі",
        "Looks for a server running at a LAN party, on this network." => "Шукає сервер для локальної гри в цій мережі.",
        "Find on my network" => "Знайти в моїй мережі",
        "No server answered on this network." => "Жоден сервер у цій мережі не відповів.",
        "found on your network" => "знайдено у вашій мережі",
        "Host on this PC" => "Створити сервер на цьому ПК",
        "Run a server for your group: a LAN party, or friends over the internet. Their launchers find it on your network." => "Запустіть сервер для своєї групи: локальної гри або друзів через інтернет. Їхні лаунчери знайдуть його у вашій мережі.",
        "Host a server" => "Створити сервер",
        "Servers" => "Сервери",
        "A block of a player with a 5th Echelon identity holds on every server that shares friends, when you have one too." => "Якщо ви обоє маєте ідентифікатор 5th Echelon, блокування гравця діє на всіх серверах зі спільним списком друзів.",
        "Briefings" => "Брифінги",
        "Roadmap" => "План розвитку",
        "What's being built" => "У розробці",
        "From your server" => "З вашого сервера",
        "No briefings" => "Немає брифінгів",
        "This server hasn't any news right now." => "Наразі на цьому сервері немає новин.",
        "Reading" => "Завантаження",
        "Read" => "Прочитати",
        "Choose a server first: its news shows here." => "Спочатку виберіть сервер: тут відображатимуться його новини.",
        "What's being built for 5th Echelon Enhanced, and what's next." => "Що зараз розробляється для 5th Echelon Enhanced і що заплановано далі.",
        " This is the roadmap as last read." => " Це остання завантажена версія плану розвитку.",
        "Nothing here yet." => "Тут ще нічого немає.",
        "Suggest a feature or improvement" => "Запропонувати функцію або покращення",
        "It goes to the project's admins, with your name and server. You'll see their answer below." => "Пропозицію отримають адміністратори проєкту разом із вашим ім’ям та сервером. Їхню відповідь ви побачите нижче.",
        "Connect to a server first: suggestions are signed with the identity the launcher makes then." => "Спочатку підключіться до сервера: пропозиції підписуються створеним тоді ідентифікатором.",
        "Title" => "Заголовок",
        "In a few words" => "Коротко",
        "Details" => "Подробиці",
        "What would you like, and what would it help with?" => "Що ви хотіли б змінити та чим це допоможе?",
        "Send" => "Надіслати",
        "Sent: it's in the activity bar, and below once the admins have it." => "Надіслано: статус відображається на панелі активності, а пропозиція з’явиться нижче після отримання адміністраторами.",
        "Your suggestions" => "Ваші пропозиції",
        "None yet. What you send shows here, with the admins' answer." => "Ще немає. Тут відображатимуться ваші пропозиції та відповіді адміністраторів.",
        "Intel" => "Новини",
        "Connect to a server first: your messages are signed with the identity the launcher makes then." => "Спочатку підключіться до сервера: повідомлення підписуються створеним тоді ідентифікатором.",
        "Reading your conversation…" => "Завантаження розмови…",
        "Nothing yet. Say what went wrong: when, on which server, and what you saw. Ticking the logs below helps the admins find it." => "Поки нічого немає. Опишіть проблему: коли, на якому сервері та що саме сталося. Позначте журнали нижче, щоб допомогти адміністраторам знайти причину.",
        "Your conversation" => "Ваша розмова",
        "The admins marked this solved. Write again if it isn't, and it opens again." => "Адміністратори позначили проблему вирішеною. Якщо це не так, напишіть знову, щоб відновити звернення.",
        "Message" => "Повідомлення",
        "What went wrong, when, and on which server?" => "Що сталося, коли та на якому сервері?",
        "The game's log (its last part, and the one before)" => "Журнал гри (остання та попередня частини)",
        "The launcher's log" => "Журнал лаунчера",
        "Your PC's name, your user folder and your internet address are hidden in them first." => "Ім’я ПК, папка користувача та IP-адреса попередньо приховуються.",
        "Sending…" => "Надсилання…",
        "Something went wrong?" => "Щось пішло не так?",
        "The report goes to your server's admins, with the game's and the launcher's logs; the checks are the Play screen's Status." => "Звіт отримають адміністратори вашого сервера разом із журналами гри та лаунчера. Перевірки доступні в розділі «Стан» на екрані «Грати».",
        "Send a report with the logs" => "Надіслати звіт із журналами",
        "Run all checks" => "Запустити всі перевірки",
        "Field manual" => "Посібник",
        "The network's admins" => "Адміністратори мережі",
        "Support" => "Підтримка",
        "Write to the community network's admins about anything that goes wrong. They answer here, and you're told when they do, here and in the game." => "Повідомляйте адміністраторам мережі спільноти про проблеми. Вони відповідатимуть тут, а сповіщення про відповідь з’явиться тут і в грі.",
        "Conversation" => "Розмова",
        "Friend · online" => "Друг · у мережі",
        "Friend" => "Друг",
        "+ Message a friend" => "+ Написати другу",
        "+ Message" => "+ Повідомлення",
        "Chat is for players with an account on a community server: set one up on Play." => "Чат доступний гравцям з обліковим записом на сервері спільноти. Створіть його в розділі «Грати».",
        "Reconnecting…" => "Повторне підключення…",
        "Read only" => "Лише читання",
        "Connected" => "Підключено",
        "The network can't be reached right now: you can read, not send." => "Мережа наразі недоступна: можна читати, але не надсилати.",
        "TX // GLOBAL" => "ПЕРЕДАЧА // ЗАГАЛЬНИЙ",
        "TX // LOBBY" => "ПЕРЕДАЧА // ЛОБІ",
        "Can't send until the network is back" => "Надсилання недоступне до відновлення мережі",
        "Join a lobby or a match first" => "Спочатку приєднайтеся до лобі або матчу",
        "You can read Global; posting opens soon" => "Загальний чат доступний для читання; надсилання скоро відкриється",
        "Say something to everyone…" => "Напишіть усім…",
        "Say something to your lobby…" => "Напишіть учасникам лобі…",
        "Some words will show as ***." => "Деякі слова відображатимуться як ***.",
        "The players in your party or match · also in the game's overlay" => "Гравці вашої групи або матчу · також в ігровому оверлеї",
        "Join a lobby or a match in the game: its players can talk here, and in the game's overlay." => "Приєднайтеся до лобі або матчу: його учасники зможуть спілкуватися тут та в ігровому оверлеї.",
        "No messages yet." => "Повідомлень ще немає.",
        "Offline · they see your messages when they're back" => "Не в мережі · повідомлення буде видно після повернення",
        "Only the two of you see this" => "Це бачите лише ви двоє",
        "You" => "Ви",
        "New traffic" => "Нові повідомлення",
        "In a match" => "У матчі",
        "In the menus" => "У меню",
        "Not online here" => "Не в мережі тут",
        "Comms" => "Зв’язок",
        "Chat" => "Чат",
        " · Global is everyone on the community network" => " · Загальний чат для всіх у мережі спільноти",
        "Between rounds" => "Між раундами",
        "Sudden death" => "Раптова смерть",
        "Results" => "Результати",
        "Mission under way" => "Місія триває",
        "Under way" => "Триває",
        "In lobby" => "У лобі",
        "Under way: you join mid-round" => "Триває: приєднання посеред раунду",
        "Time limit" => "Обмеження часу",
        "Score limit" => "Обмеження очок",
        "Sudden death limit" => "Ліміт раптової смерті",
        "Spies' respawn" => "Відродження шпигунів",
        "Mercs' respawn" => "Відродження найманців",
        "Defenders' respawn" => "Відродження захисників",
        "Couriers' respawn" => "Відродження кур’єрів",
        "Respawn" => "Відродження",
        "Auto respawn" => "Автоматичне відродження",
        _ => source,
    }
}

pub fn check_title(id: &str, title: &str) -> String {
    if id == "client" && !cfg!(feature = "embed-dll") && title == "Game files incomplete" {
        return text("Diagnostic build: client DLL not embedded").into();
    }
    if id == "vpn" && UKRAINIAN.load(Ordering::Relaxed) {
        if let Some(vpn) = title.strip_prefix("Playing through ") {
            return format!("Гра через {vpn}");
        }
    }
    text(title).into()
}

pub fn check_detail(id: &str, title: &str, detail: &str) -> String {
    if id == "client" && !cfg!(feature = "embed-dll") && title == "Game files incomplete" {
        return text("The game folder was found. This build does not contain the client DLL, so its compatibility cannot be checked. Use the official launcher to play.").into();
    }
    if id == "vpn" && UKRAINIAN.load(Ordering::Relaxed) {
        if let Some(connection) = detail.strip_prefix("Your connection to ").and_then(|s| s.strip_suffix(". It works, but adds delay, and your matches go through the server's relay. Turn it off while you play to connect directly, then check again.")) {
            if let Some((ip, vpn)) = connection.split_once(" goes through ") {
                return format!("Ваше з’єднання з {ip} проходить через {vpn}. Це працює, але збільшує затримку, а матчі проходять через ретранслятор сервера. Вимкніть VPN під час гри для прямого з’єднання, потім перевірте ще раз.");
            }
        }
    }
    text(detail).into()
}

fn number(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Translate only the generated numeric match summary, leaving unknown formats intact.
pub fn match_summary(source: &str) -> String {
    if !is_uk() { return source.into(); }
    source.split(" · ").map(|part| {
        if let Some((n, label)) = part.split_once(' ') {
            if number(n) {
                let translated = match label {
                    "online" => "У мережі",
                    "public" => "Публічних матчів",
                    "player" | "players" => "Гравців",
                    "private match" | "private matches" => "Приватних матчів",
                    "in parties" => "У групах",
                    _ => return part.to_owned(),
                };
                return format!("{translated}: {n}");
            }
        }
        part.to_owned()
    }).collect::<Vec<_>>().join(" · ")
}

pub fn match_duration(source: &str) -> String {
    if !is_uk() { return source.into(); }
    let words: Vec<_> = source.split_whitespace().collect();
    if words.len() % 2 != 0 || !words.chunks(2).all(|p| number(p[0]) && matches!(p[1], "s" | "min" | "h")) {
        return source.into();
    }
    words.chunks(2).map(|p| format!("{} {}", p[0], match p[1] { "s" => "с", "min" => "хв", "h" => "год", _ => p[1] })).collect::<Vec<_>>().join(" ")
}

pub fn match_status(source: &str) -> String {
    if !is_uk() { return source.into(); }
    if let Some(n) = source.strip_prefix("In lobby · waiting for ").and_then(|s| s.strip_suffix(" more")).filter(|n| number(n)) {
        return format!("У лобі · бракує гравців: {n}");
    }
    let (status, time) = source.split_once(" · ").unwrap_or((source, ""));
    let title = if let Some(rest) = status.strip_prefix("Round ") {
        let (n, state) = rest.split_once(' ').filter(|(n, _)| number(n)).unwrap_or(("", rest));
        let state = match state { "under way" => "триває", "starting" => "починається", "ending" => "завершується", _ => return source.into() };
        if n.is_empty() { format!("Раунд {state}") } else { format!("Раунд {n} {state}") }
    } else { text(status).to_owned() };
    if time.is_empty() { title } else { format!("{title} · {}", match_duration(time)) }
}
