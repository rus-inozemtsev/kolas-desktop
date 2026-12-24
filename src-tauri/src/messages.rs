/// Texts of the menus and of the page after the sign-in in one language.
pub struct Texts {
    /// Code of the language.
    pub language: &'static str,
    pub about: &'static str,
    pub check_updates: &'static str,
    pub close_window: &'static str,
    pub copy: &'static str,
    pub cut: &'static str,
    pub docs: &'static str,
    /// Address of the documentation.
    pub docs_url: &'static str,
    pub edit: &'static str,
    pub file: &'static str,
    pub full_screen: &'static str,
    pub help: &'static str,
    pub hide: &'static str,
    pub hide_others: &'static str,
    pub minimize: &'static str,
    pub new_task: &'static str,
    pub open: &'static str,
    pub paste: &'static str,
    pub quit: &'static str,
    pub redo: &'static str,
    pub select_all: &'static str,
    pub services: &'static str,
    pub settings: &'static str,
    pub show_all: &'static str,
    /// Text of the page that the browser shows after the sign-in.
    pub signed_in: &'static str,
    pub undo: &'static str,
    pub view: &'static str,
    pub window: &'static str,
    pub zoom: &'static str,
}

const EN: Texts = Texts {
    language: "en",
    about: "About Kolas",
    check_updates: "Check for Updates…",
    close_window: "Close Window",
    copy: "Copy",
    cut: "Cut",
    docs: "Kolas Documentation",
    docs_url: "https://plotno.by/docs/kolas",
    edit: "Edit",
    file: "File",
    full_screen: "Toggle Full Screen",
    help: "Help",
    hide: "Hide Kolas",
    hide_others: "Hide Others",
    minimize: "Minimize",
    new_task: "New Task",
    open: "Open Kolas",
    paste: "Paste",
    quit: "Quit Kolas",
    redo: "Redo",
    select_all: "Select All",
    services: "Services",
    settings: "Settings…",
    show_all: "Show All",
    signed_in: "You can close this tab and return to Kolas.",
    undo: "Undo",
    view: "View",
    window: "Window",
    zoom: "Zoom",
};

const BE: Texts = Texts {
    language: "be",
    about: "Пра Kolas",
    check_updates: "Праверыць абнаўленні…",
    close_window: "Закрыць акно",
    copy: "Капіяваць",
    cut: "Выразаць",
    docs: "Дакументацыя Kolas",
    docs_url: "https://plotno.by/be/docs/kolas",
    edit: "Праўка",
    file: "Файл",
    full_screen: "На ўвесь экран",
    help: "Даведка",
    hide: "Схаваць Kolas",
    hide_others: "Схаваць астатнія",
    minimize: "Згарнуць",
    new_task: "Новая задача",
    open: "Адкрыць Kolas",
    paste: "Уставіць",
    quit: "Завяршыць Kolas",
    redo: "Паўтарыць",
    select_all: "Вылучыць усё",
    services: "Службы",
    settings: "Налады…",
    show_all: "Паказаць усе",
    signed_in: "Гэтую ўкладку можна закрыць і вярнуцца ў Kolas.",
    undo: "Адмяніць",
    view: "Выгляд",
    window: "Акно",
    zoom: "Змяніць маштаб",
};

const RU: Texts = Texts {
    language: "ru",
    about: "О Kolas",
    check_updates: "Проверить обновления…",
    close_window: "Закрыть окно",
    copy: "Копировать",
    cut: "Вырезать",
    docs: "Документация Kolas",
    docs_url: "https://plotno.by/ru/docs/kolas",
    edit: "Правка",
    file: "Файл",
    full_screen: "Во весь экран",
    help: "Справка",
    hide: "Скрыть Kolas",
    hide_others: "Скрыть остальные",
    minimize: "Свернуть",
    new_task: "Новая задача",
    open: "Открыть Kolas",
    paste: "Вставить",
    quit: "Завершить Kolas",
    redo: "Повторить",
    select_all: "Выбрать все",
    services: "Службы",
    settings: "Настройки…",
    show_all: "Показать все",
    signed_in: "Эту вкладку можно закрыть и вернуться в Kolas.",
    undo: "Отменить",
    view: "Вид",
    window: "Окно",
    zoom: "Изменить масштаб",
};

/// Returns the texts for a language code, which may contain a region.
pub fn find(language: &str) -> Option<&'static Texts> {
    match language.split('-').next() {
        Some("en") => Some(&EN),
        Some("be") => Some(&BE),
        Some("ru") => Some(&RU),
        _ => None,
    }
}

/// Returns the texts for the first supported language of a list, or the English texts.
pub fn select(languages: impl IntoIterator<Item = String>) -> &'static Texts {
    languages
        .into_iter()
        .find_map(|language| find(&language))
        .unwrap_or(&EN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_first_supported_language() {
        let select = |languages: &[&str]| {
            select(languages.iter().map(|language| (*language).to_owned())).language
        };
        assert_eq!(select(&["pl-PL", "be-BY", "ru"]), "be");
        assert_eq!(select(&["en-US", "ru-BY"]), "en");
        assert_eq!(select(&["pl"]), "en");
        assert_eq!(select(&[]), "en");
    }
}
