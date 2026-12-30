//! What the compositor says of the screen reader itself (voice.rs), where no reader can: in the
//! languages that the screens before a sign-in are drawn in (desktop/apps/lock/locales).

pub struct Words {
    pub on: &'static str,
    /// In the two setups, where the reader itself says that it is on once it is, many seconds later.
    pub starting: &'static str,
    pub off: &'static str,
    pub failed: &'static str,
}

const fn words(on: &'static str, starting: &'static str, off: &'static str, failed: &'static str) -> Words {
    Words { on, starting, off, failed }
}

/// The computer's language by what the environment says, as the voice takes it; English where the
/// compositor has no words of its own.
pub fn language(env: impl Fn(&str) -> Option<String>) -> &'static str {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|name| env(name).filter(|v| !v.is_empty())).unwrap_or_default();
    match locale.get(..2) {
        Some("de") => "de",
        Some("es") => "es",
        Some("fr") => "fr",
        Some("it") => "it",
        Some("ko") => "ko",
        Some("pt") => "pt-BR",
        Some("zh") => "zh-CN",
        _ => "en",
    }
}

pub fn of(lang: &str) -> Words {
    match lang.get(..2) {
        Some("de") => words("Bildschirmleser ein", "Bildschirmleser wird gestartet", "Bildschirmleser aus", "Der Bildschirmleser funktioniert nicht."),
        Some("es") => words("Lector de pantalla activado", "Iniciando el lector de pantalla", "Lector de pantalla desactivado", "El lector de pantalla no funciona."),
        Some("fr") => words("Lecteur d’écran activé", "Démarrage du lecteur d’écran", "Lecteur d’écran désactivé", "Le lecteur d’écran ne fonctionne pas."),
        Some("it") => words("Lettore schermo attivato", "Avvio del lettore schermo", "Lettore schermo disattivato", "Il lettore schermo non funziona."),
        Some("ko") => words("화면 낭독기 켜짐", "화면 낭독기를 시작하는 중", "화면 낭독기 꺼짐", "화면 낭독기가 작동하지 않습니다."),
        Some("pt") => words("Leitor de tela ativado", "Iniciando o leitor de tela", "Leitor de tela desativado", "O leitor de tela não está funcionando."),
        Some("zh") => words("屏幕阅读器已开启", "正在启动屏幕阅读器", "屏幕阅读器已关闭", "屏幕阅读器无法使用。"),
        _ => words("Screen reader on", "Starting the screen reader", "Screen reader off", "The screen reader is not working."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computers_language_has_its_words() {
        let env = |set: &'static [(&str, &str)]| move |name: &str| set.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string());
        assert_eq!(language(env(&[])), "en");
        assert_eq!(language(env(&[("LANG", "C.UTF-8")])), "en");
        assert_eq!(language(env(&[("LANG", "de_DE.UTF-8")])), "de");
        assert_eq!(language(env(&[("LANG", "de_DE.UTF-8"), ("LC_MESSAGES", "fr_FR.UTF-8")])), "fr");
        for lang in ["de", "es", "fr", "it", "ko", "pt-BR", "zh-CN"] {
            assert!(of(lang).on != of("en").on && of(lang).starting != of("en").starting && of(lang).off != of("en").off && of(lang).failed != of("en").failed, "{lang}");
        }
    }
}
