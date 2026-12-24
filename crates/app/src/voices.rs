//! Which voice speaks a foreign language. `voice_registry.json` names the Piper voices and whether each one is enabled by default. Until the Piper worker is wired in, every foreign sentence falls back to the system voice, and the log says why.
use serde_json::Value;

/// The registry, or nothing when the file is missing (an installed copy does not carry it).
pub fn load(root: &std::path::Path) -> Value {
    std::fs::read(root.join("voice_registry.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}

/// Why the registry gives no usable Piper voice for this language and gender.
pub fn reason(reg: &Value, lang: &str, male: Option<bool>) -> String {
    let Some(entry) = reg.get("languages").and_then(|l| l.get(lang)) else { return "no_registry_entry".into() };
    let Some(voices) = entry.get("voices").and_then(Value::as_object) else { return "no_voice".into() };
    let gender = match male { Some(true) => "male", Some(false) => "female", None => "unknown" };
    // Languages with one model (ja, ko) route both genders through gender_routing; the others name the gender directly.
    let v = match male {
        None => voices.values().next(),
        Some(_) => entry.get("gender_routing").and_then(|r| r.get(gender)).and_then(Value::as_str)
            .and_then(|k| voices.get(k)).or_else(|| voices.get(gender)),
    };
    let Some(v) = v else { return format!("no_{gender}_voice") };
    let id = v.get("id").and_then(Value::as_str).unwrap_or("?");
    if v.get("disabled_default").and_then(Value::as_bool) == Some(true) { format!("disabled_default:{id}") } else { format!("piper_not_wired:{id}") }
}

/// One log line for a foreign sentence that falls back to the system voice `os` (name, male or None when unknown).
pub fn line(reg: &Value, lang: &str, male: Option<bool>, os: Option<(String, Option<bool>)>) -> String {
    let want = match male { Some(true) => "male", Some(false) => "female", None => "any" };
    let (got, differs) = match &os {
        Some((n, Some(g))) => (format!("os:{n} ({})", if *g { "male" } else { "female" }), male.is_some_and(|m| m != *g)),
        Some((n, None)) => (format!("os:{n}"), false),
        None => ("none".to_string(), false),
    };
    let differs = if differs { ";os_gender_differs" } else { "" };
    format!("voice_fallback: lang={lang} requested_gender={want} resolved={got} reason={}{differs}", reason(reg, lang, male))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reg() -> Value { serde_json::from_str(include_str!("../../../voice_registry.json")).unwrap() }

    #[test]
    fn restricted_voices_are_disabled_so_each_language_falls_back() {
        let r = reg();
        assert_eq!(reason(&r, "en", Some(true)), "disabled_default:en_US-ryan-medium");
        assert_eq!(reason(&r, "en", Some(false)), "disabled_default:en_US-amy-medium");
        assert_eq!(reason(&r, "fr", Some(true)), "disabled_default:fr_FR-tom-medium");
        assert_eq!(reason(&r, "zh", Some(false)), "disabled_default:zh_CN-huayan-medium");
        assert_eq!(reason(&r, "ko", Some(true)), "disabled_default:ko_KR-kss-medium");
        assert_eq!(reason(&r, "ko", Some(false)), "disabled_default:ko_KR-kss-medium");
        assert_eq!(reason(&r, "ja", Some(true)), "disabled_default:ja_JP-hi_fi_captain-medium");
    }

    #[test]
    fn cc0_and_cc_by_voices_are_the_pool() {
        let r = reg();
        assert_eq!(reason(&r, "de", Some(true)), "piper_not_wired:de_DE-thorsten-medium");
        assert_eq!(reason(&r, "fr", Some(false)), "piper_not_wired:fr_FR-siwis-medium");
        assert_eq!(reason(&r, "zh", Some(true)), "piper_not_wired:zh_CN-chaowen-medium");
        assert_eq!(reason(&r, "ja", Some(false)), "piper_not_wired:ja_JP-kokoro-medium");
    }

    #[test]
    fn unknown_language_has_no_entry() {
        assert_eq!(reason(&reg(), "es", Some(true)), "no_registry_entry");
        assert_eq!(reason(&Value::Null, "en", None), "no_registry_entry");
    }

    #[test]
    fn line_names_the_os_voice_and_a_gender_difference() {
        let r = reg();
        let l = line(&r, "fr", Some(true), Some(("Hortense".into(), Some(false))));
        assert_eq!(l, "voice_fallback: lang=fr requested_gender=male resolved=os:Hortense (female) reason=disabled_default:fr_FR-tom-medium;os_gender_differs");
        let same = line(&r, "de", Some(false), Some(("Hedda".into(), Some(false))));
        assert_eq!(same, "voice_fallback: lang=de requested_gender=female resolved=os:Hedda (female) reason=piper_not_wired:de_DE-kerstin-medium");
        assert!(line(&r, "ja", None, None).ends_with("resolved=none reason=piper_not_wired:ja_JP-kokoro-medium"));
    }
}
