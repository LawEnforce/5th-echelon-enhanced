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
        _ => source,
    }
}
