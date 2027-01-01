//! Localization: a Fluent-compatible subset (`key = value` messages with
//! `{ $var }` placeholders). All languages are embedded at build time and the
//! active one can be switched at runtime.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    PtBr,
    En,
    Es,
    Fr,
    De,
    It,
    Lo,
    Pl,
    Uk,
    Ru,
    ZhTw,
    ZhCn,
    Ja,
}

impl Language {
    pub const ALL: [Language; 13] = [
        Language::PtBr,
        Language::En,
        Language::Es,
        Language::Fr,
        Language::De,
        Language::It,
        Language::Lo,
        Language::Pl,
        Language::Uk,
        Language::Ru,
        Language::ZhTw,
        Language::ZhCn,
        Language::Ja,
    ];

    /// BCP 47 code, used for persistence.
    pub fn code(self) -> &'static str {
        match self {
            Language::PtBr => "pt-BR",
            Language::En => "en",
            Language::Es => "es",
            Language::Fr => "fr",
            Language::De => "de",
            Language::It => "it",
            Language::Lo => "lo",
            Language::Pl => "pl",
            Language::Uk => "uk-UA",
            Language::Ru => "ru",
            Language::ZhTw => "zh-TW",
            Language::ZhCn => "zh-CN",
            Language::Ja => "ja",
        }
    }

    /// Name in the language itself, so it is recognizable whatever is active.
    pub fn native_name(self) -> &'static str {
        match self {
            Language::PtBr => "Português (Brasil)",
            Language::En => "English",
            Language::Es => "Español",
            Language::Fr => "Français",
            Language::De => "Deutsch",
            Language::It => "Italiano",
            Language::Lo => "ພາສາລາວ",
            Language::Pl => "Polski",
            Language::Uk => "Українська",
            Language::Ru => "Русский",
            Language::ZhTw => "繁體中文",
            Language::ZhCn => "简体中文",
            Language::Ja => "日本語",
        }
    }

    pub fn from_code(code: &str) -> Option<Language> {
        let code = code.to_ascii_lowercase();
        // Chinese: traditional forms for Taiwan, Hong Kong, Macau and Hant
        // (zh-TW, zh-HK, zh-Hant…); simplified for the rest (zh, zh-CN,
        // zh-SG, zh-Hans…). An explicit script wins over the region
        // (zh-Hans-HK is simplified, zh-Hant-CN traditional).
        // POSIX locales may carry an encoding or modifier (zh_TW.UTF-8).
        let tag = code.split(['.', '@']).next().unwrap_or("");
        let parts: Vec<&str> = tag.get(2..).unwrap_or("").split(['-', '_']).filter(|p| !p.is_empty()).collect();
        let traditional = if parts.contains(&"hant") {
            true
        } else if parts.contains(&"hans") {
            false
        } else {
            parts.iter().any(|part| matches!(*part, "tw" | "hk" | "mo"))
        };
        let lang = match code.get(..2)? {
            "pt" => Language::PtBr,
            "en" => Language::En,
            "es" => Language::Es,
            "fr" => Language::Fr,
            "de" => Language::De,
            "it" => Language::It,
            "lo" => Language::Lo,
            "pl" => Language::Pl,
            "uk" => Language::Uk,
            "ru" => Language::Ru,
            "zh" if traditional => Language::ZhTw,
            "zh" => Language::ZhCn,
            "ja" => Language::Ja,
            _ => return None,
        };
        Some(lang)
    }

    /// Language of the operating system, English when unsupported.
    pub fn from_system() -> Language {
        sys_locale::get_locale().and_then(|l| Language::from_code(&l)).unwrap_or(Language::En)
    }

    /// The embedded message file of the language.
    pub fn source(self) -> &'static str {
        match self {
            Language::PtBr => include_str!("../../../assets/i18n/pt-BR.ftl"),
            Language::En => include_str!("../../../assets/i18n/en.ftl"),
            Language::Es => include_str!("../../../assets/i18n/es.ftl"),
            Language::Fr => include_str!("../../../assets/i18n/fr.ftl"),
            Language::De => include_str!("../../../assets/i18n/de.ftl"),
            Language::It => include_str!("../../../assets/i18n/it.ftl"),
            Language::Lo => include_str!("../../../assets/i18n/lo.ftl"),
            Language::Pl => include_str!("../../../assets/i18n/pl.ftl"),
            Language::Uk => include_str!("../../../assets/i18n/uk-UA.ftl"),
            Language::Ru => include_str!("../../../assets/i18n/ru.ftl"),
            Language::ZhTw => include_str!("../../../assets/i18n/zh-TW.ftl"),
            Language::ZhCn => include_str!("../../../assets/i18n/zh-CN.ftl"),
            Language::Ja => include_str!("../../../assets/i18n/ja.ftl"),
        }
    }

    fn index(self) -> usize {
        Language::ALL.iter().position(|l| *l == self).unwrap_or(0)
    }

    /// Whether numbers use a decimal comma.
    pub fn decimal_comma(self) -> bool {
        !matches!(self, Language::En | Language::ZhTw | Language::ZhCn | Language::Ja)
    }
}

static CURRENT: AtomicUsize = AtomicUsize::new(0);

fn bundle(lang: Language) -> &'static HashMap<String, String> {
    static BUNDLES: OnceLock<Vec<HashMap<String, String>>> = OnceLock::new();
    &BUNDLES.get_or_init(|| Language::ALL.iter().map(|l| parse_messages(l.source())).collect())[lang.index()]
}

pub fn language() -> Language {
    Language::ALL[CURRENT.load(Ordering::Relaxed)]
}

/// Switch the active language (also sets decimal and unit symbols).
pub fn set_language(lang: Language) {
    CURRENT.store(lang.index(), Ordering::Relaxed);
    cc_views::format::set_decimal_comma(lang.decimal_comma());
    cc_views::format::set_russian_unit_symbols(lang == Language::Ru);
}

/// Parse `key = value` lines; `#` starts a comment line.
pub fn parse_messages(source: &str) -> HashMap<String, String> {
    source
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

/// Translate `key` if the active language defines it.
pub fn try_tr(key: &str) -> Option<String> {
    bundle(language()).get(key).cloned()
}

/// Translate `key`; falls back to Portuguese, then to the key itself so gaps are visible.
pub fn tr(key: &str) -> String {
    try_tr(key).or_else(|| bundle(Language::PtBr).get(key).cloned()).unwrap_or_else(|| key.to_string())
}

/// Translate `key`, substituting `{ $name }` placeholders.
pub fn tr_args(key: &str, args: &[(&str, String)]) -> String {
    let mut s = tr(key);
    for (name, value) in args {
        s = s.replace(&format!("{{ ${name} }}"), value);
    }
    s
}

/// The room-finish measurement convention as a schedule note in the active
/// language, with its opening threshold in `units` and their decimals.
pub fn finish_measurement_note(m: &cc_core::finish::FinishMeasurement, units: &cc_core::Units, comma: bool) -> String {
    let basis = tr(match m.area_basis {
        cc_core::finish::AreaBasis::Net => "schedule-finish-basis-net",
        cc_core::finish::AreaBasis::Gross => "schedule-finish-basis-gross",
    });
    let threshold = cc_views::format::area_with(units, comma, m.opening_threshold);
    let walls = if m.deduct_openings_from_walls {
        tr_args("schedule-finish-walls", &[("threshold", threshold)])
    } else {
        tr("schedule-finish-walls-none")
    };
    let base = tr(if m.deduct_doors_from_base { "schedule-finish-base" } else { "schedule-finish-base-none" });
    tr_args("schedule-finish-note", &[("basis", basis), ("walls", walls), ("base", base)])
}

/// Render a structured schedule note in the active language and project units.
pub fn table_note_text(note: &cc_views::TableNote, units: &cc_core::Units, comma: bool) -> String {
    match note {
        cc_views::TableNote::FinishMeasurement(m) => finish_measurement_note(m, units, comma),
    }
}

/// A date written the way the current language writes it.
pub fn format_date(y: i32, m: u32, d: u32) -> String {
    match language() {
        Language::En | Language::Ja | Language::ZhCn | Language::ZhTw => format!("{y:04}-{m:02}-{d:02}"),
        Language::De | Language::Pl | Language::Uk | Language::Ru => format!("{d:02}.{m:02}.{y:04}"),
        Language::PtBr | Language::Es | Language::Fr | Language::It | Language::Lo => {
            format!("{d:02}/{m:02}/{y:04}")
        }
    }
}

/// Today's date (UTC), from the system clock.
pub fn today() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    civil_from_days((secs / 86_400) as i64)
}

/// Year, month, day of a count of days since 1970-01-01 (proleptic Gregorian).
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    (y, m, d)
}

/// `t!("key")` or `t!("key", "name" => value, ...)`.
#[macro_export]
macro_rules! t {
    ($key:literal) => {
        $crate::i18n::tr($key)
    };
    ($key:literal, $($name:literal => $value:expr),+ $(,)?) => {
        $crate::i18n::tr_args($key, &[$(($name, $value.to_string())),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_398), (2025, 11, 6));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }

    #[test]
    fn placeholders() {
        let m = parse_messages("a = Olá { $name }!\n# comment\nb=x");
        assert_eq!(m["a"], "Olá { $name }!");
        assert_eq!(m["b"], "x");
    }

    #[test]
    fn language_codes() {
        assert_eq!(Language::from_code("pt_BR"), Some(Language::PtBr));
        assert_eq!(Language::from_code("en-US"), Some(Language::En));
        assert_eq!(Language::from_code("es-MX"), Some(Language::Es));
        assert_eq!(Language::from_code("es-ES"), Some(Language::Es));
        assert_eq!(Language::from_code("fr-FR"), Some(Language::Fr));
        assert_eq!(Language::from_code("de_DE"), Some(Language::De));
        assert_eq!(Language::from_code("it-IT"), Some(Language::It));
        assert_eq!(Language::from_code("lo-LA"), Some(Language::Lo));
        assert_eq!(Language::from_code("pl-PL"), Some(Language::Pl));
        assert_eq!(Language::from_code("uk-UA"), Some(Language::Uk));
        assert_eq!(Language::from_code("ru"), Some(Language::Ru));
        assert_eq!(Language::from_code("ru_RU"), Some(Language::Ru));
        assert_eq!(Language::from_code("zh-TW"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh_HK"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh-Hant-TW"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh-MO"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh_TW.UTF-8"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh-Hant-CN"), Some(Language::ZhTw));
        assert_eq!(Language::from_code("zh-CN"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh_CN.UTF-8"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh-SG"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh-Hans"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh-Hans-CN"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh-Hans-HK"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("zh"), Some(Language::ZhCn));
        assert_eq!(Language::from_code("ja-JP"), Some(Language::Ja));
        assert_eq!(Language::from_code("ja_JP.UTF-8"), Some(Language::Ja));
        assert_eq!(Language::from_code("ko-KR"), None);
        assert_eq!(Language::from_code("p"), None);
        for l in Language::ALL {
            assert_eq!(Language::from_code(l.code()), Some(l));
        }
    }

    #[test]
    fn unit_symbols_follow_the_interface_language() {
        use cc_core::{AreaUnit, LengthUnit, Units, VolumeUnit};
        use cc_views::format::{area_with, length_with, volume_with};

        let previous = language();
        // Switch back from Russian too, as when changing the language in Preferences.
        for lang in [Language::Ru].into_iter().chain(Language::ALL.into_iter().filter(|l| *l != Language::Ru)) {
            set_language(lang);
            let russian = lang == Language::Ru;
            let comma = lang.decimal_comma();
            let mut units = Units::default();
            units.length.decimals = 0;
            units.length.symbol = true;
            units.area.decimals = 0;
            units.volume.decimals = 0;

            for (unit, (latin, cyrillic)) in LengthUnit::ALL.into_iter().zip([
                ("1 mm", "1 мм"),
                ("1 cm", "1 см"),
                ("1 m", "1 м"),
                ("1 ft", "1 фут"),
                ("1 in", "1 дюйм"),
                ("1'-0\"", "1'-0\""),
                ("1\"", "1\""),
            ]) {
                units.length.unit = unit;
                assert_eq!(length_with(&units, comma, 1.0 / unit.per_meter()), if russian { cyrillic } else { latin });
            }
            for (unit, (latin, cyrillic)) in AreaUnit::ALL.into_iter().zip([
                ("1 m²", "1 м²"),
                ("1 cm²", "1 см²"),
                ("1 ft²", "1 фут²"),
                ("1 in²", "1 дюйм²"),
            ]) {
                units.area.unit = unit;
                assert_eq!(
                    area_with(&units, comma, 1.0 / unit.per_square_meter()),
                    if russian { cyrillic } else { latin }
                );
            }
            for (unit, (latin, cyrillic)) in VolumeUnit::ALL.into_iter().zip([
                ("1 m³", "1 м³"),
                ("1 L", "1 л"),
                ("1 ft³", "1 фут³"),
                ("1 yd³", "1 ярд³"),
                ("1 gal", "1 галлон"),
            ]) {
                units.volume.unit = unit;
                assert_eq!(
                    volume_with(&units, comma, 1.0 / unit.per_cubic_meter()),
                    if russian { cyrillic } else { latin }
                );
            }
        }
        set_language(previous);
    }

    fn placeholders_of(s: &str) -> BTreeSet<&str> {
        s.split("{ $").skip(1).filter_map(|p| p.split(" }").next()).collect()
    }

    /// Every language defines exactly the same keys with the same placeholders.
    #[test]
    fn languages_are_complete() {
        let reference = parse_messages(Language::PtBr.source());
        for lang in Language::ALL {
            let messages = parse_messages(lang.source());
            let missing: Vec<_> = reference.keys().filter(|k| !messages.contains_key(*k)).collect();
            let extra: Vec<_> = messages.keys().filter(|k| !reference.contains_key(*k)).collect();
            assert!(missing.is_empty() && extra.is_empty(), "{lang:?}: missing {missing:?}, extra {extra:?}");
            for (k, v) in &messages {
                assert_eq!(placeholders_of(v), placeholders_of(&reference[k]), "{lang:?}: placeholders of {k}");
            }
        }
    }

    /// No language defines a key twice: the last one would win without a word.
    #[test]
    fn languages_define_each_key_once() {
        for lang in Language::ALL {
            let mut seen = BTreeSet::new();
            let lines = lang.source().lines().map(str::trim).filter(|l| !l.starts_with('#'));
            let keys = lines.filter_map(|l| l.split_once('=')).map(|(k, _)| k.trim());
            let twice: Vec<_> = keys.filter(|k| !seen.insert(*k)).collect();
            assert!(twice.is_empty(), "{lang:?}: defined twice {twice:?}");
        }
    }

    /// The localized template resolves every name it asks for.
    #[test]
    fn template_names_translated() {
        let messages = parse_messages(Language::En.source());
        let asked = std::cell::RefCell::new(Vec::new());
        let project = cc_core::Project::from_template_localized(&|k| {
            asked.borrow_mut().push(k.to_string());
            messages.get(k).cloned()
        });
        let missing: Vec<_> = asked.borrow().iter().filter(|k| !messages.contains_key(*k)).cloned().collect();
        assert!(missing.is_empty(), "missing template names: {missing:?}");
        assert!(project.levels.iter().all(|l| !l.name.is_empty()));
        // Layers must reference materials that exist under their translated names.
        for t in project.types.values() {
            for layer in t.layers() {
                assert!(project.materials.iter().any(|m| m.name == layer.material), "{}", layer.material);
            }
        }
    }

    /// The imperial template is named in every language, and no type name
    /// there states a metric size.
    #[test]
    fn imperial_template_names_in_every_language() {
        let metric_units = [" cm", " mm", " см", " мм", " ຊມ", " ມມ", "公分", "公尺"];
        let metric_ends = [" m", " м", " ມ"];
        for lang in Language::ALL {
            let messages = parse_messages(lang.source());
            let asked = std::cell::RefCell::new(Vec::new());
            let project = cc_core::Project::from_template_system(cc_core::MeasurementSystem::Imperial, &|k| {
                asked.borrow_mut().push(k.to_string());
                messages.get(k).cloned()
            });
            let missing: Vec<_> = asked.borrow().iter().filter(|k| !messages.contains_key(*k)).cloned().collect();
            assert!(missing.is_empty(), "{lang:?}: missing template names: {missing:?}");
            for t in project.types.values() {
                let name = &t.name;
                assert!(
                    !metric_units.iter().any(|u| name.contains(u)) && !metric_ends.iter().any(|u| name.ends_with(u)),
                    "{lang:?}: {name}"
                );
                for layer in t.layers() {
                    assert!(project.materials.iter().any(|m| m.name == layer.material), "{}", layer.material);
                }
            }
        }
    }
}
