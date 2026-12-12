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
