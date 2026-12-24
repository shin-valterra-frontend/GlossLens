//! Which voice speaks a foreign language. `voice_registry.json` names the Piper voices and whether each one is enabled by default. A sentence goes to the Piper worker when its voice is enabled; otherwise, or when Piper fails, it falls back to the system voice and the log says why.
use serde_json::Value;

/// The registry, or nothing when the file is missing (an installed copy does not carry it).
pub fn load(root: &std::path::Path) -> Value {
    std::fs::read(root.join("voice_registry.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}

/// The Piper voice id for this language and gender when it is enabled, or the reason it is not.
pub fn piper_voice(reg: &Value, lang: &str, male: Option<bool>) -> Result<String, String> {
    let Some(entry) = reg.get("languages").and_then(|l| l.get(lang)) else { return Err("no_registry_entry".into()) };
    let Some(voices) = entry.get("voices").and_then(Value::as_object) else { return Err("no_voice".into()) };
    let gender = match male { Some(true) => "male", Some(false) => "female", None => "unknown" };
    // Languages with one model (ja, ko) route both genders through gender_routing; the others name the gender directly.
    let v = match male {
        None => voices.values().find(|v| v.get("disabled_default").and_then(Value::as_bool) != Some(true)),
        Some(_) => entry.get("gender_routing").and_then(|r| r.get(gender)).and_then(Value::as_str)
            .and_then(|k| voices.get(k)).or_else(|| voices.get(gender)),
    };
    let Some(v) = v else { return Err(format!("no_{gender}_voice")) };
    let id = v.get("id").and_then(Value::as_str).unwrap_or("?");
    let restricted = v.get("restricted").and_then(Value::as_bool) == Some(true);
    if v.get("disabled_default").and_then(Value::as_bool) == Some(true) || restricted { return Err(format!("disabled_default:{id}")); }
    Ok(id.to_string())
}

/// One log line for a foreign sentence that falls back to the system voice `os` (name, male or None when unknown).
pub fn line(lang: &str, male: Option<bool>, os: Option<(String, Option<bool>)>, reason: &str) -> String {
    let want = match male { Some(true) => "male", Some(false) => "female", None => "any" };
    let (got, differs) = match &os {
        Some((n, Some(g))) => (format!("os:{n} ({})", if *g { "male" } else { "female" }), male.is_some_and(|m| m != *g)),
        Some((n, None)) => (format!("os:{n}"), false),
        None => ("none".to_string(), false),
    };
    let differs = if differs { ";os_gender_differs" } else { "" };
    format!("voice_fallback: lang={lang} requested_gender={want} resolved={got} reason={reason}{differs}")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reg() -> Value { serde_json::from_str(include_str!("../../../voice_registry.json")).unwrap() }

    #[test]
    fn restricted_voices_are_disabled_so_each_language_falls_back() {
        let r = reg();
        assert_eq!(piper_voice(&r, "en", Some(true)), Err("disabled_default:en_US-ryan-medium".into()));
        assert_eq!(piper_voice(&r, "en", Some(false)), Err("disabled_default:en_US-amy-medium".into()));
        assert_eq!(piper_voice(&r, "fr", Some(true)), Err("disabled_default:fr_FR-tom-medium".into()));
        assert_eq!(piper_voice(&r, "zh", Some(false)), Err("disabled_default:zh_CN-huayan-medium".into()));
        assert_eq!(piper_voice(&r, "ko", Some(true)), Err("disabled_default:ko_KR-kss-medium".into()));
        assert_eq!(piper_voice(&r, "ko", Some(false)), Err("disabled_default:ko_KR-kss-medium".into()));
        assert_eq!(piper_voice(&r, "ja", Some(true)), Err("disabled_default:ja_JP-hi_fi_captain-medium".into()));
    }

    #[test]
    fn cc0_and_cc_by_voices_are_the_pool() {
        let r = reg();
        assert_eq!(piper_voice(&r, "de", Some(true)).as_deref(), Ok("de_DE-thorsten-medium"));
        assert_eq!(piper_voice(&r, "de", Some(false)).as_deref(), Ok("de_DE-kerstin-medium"));
        assert_eq!(piper_voice(&r, "fr", Some(false)).as_deref(), Ok("fr_FR-siwis-medium"));
        assert_eq!(piper_voice(&r, "zh", Some(true)).as_deref(), Ok("zh_CN-chaowen-medium"));
        assert_eq!(piper_voice(&r, "ja", Some(false)).as_deref(), Ok("ja_JP-kokoro-medium"));
    }

    #[test]
    fn unknown_language_has_no_entry() {
        assert_eq!(piper_voice(&reg(), "es", Some(true)), Err("no_registry_entry".into()));
        assert_eq!(piper_voice(&Value::Null, "en", None), Err("no_registry_entry".into()));
    }

    #[test]
    fn line_names_the_os_voice_and_a_gender_difference() {
        let l = line("fr", Some(true), Some(("Hortense".into(), Some(false))), "disabled_default:fr_FR-tom-medium");
        assert_eq!(l, "voice_fallback: lang=fr requested_gender=male resolved=os:Hortense (female) reason=disabled_default:fr_FR-tom-medium;os_gender_differs");
        assert_eq!(line("de", Some(false), Some(("Hedda".into(), Some(false))), "piper_error:timeout"),
            "voice_fallback: lang=de requested_gender=female resolved=os:Hedda (female) reason=piper_error:timeout");
        assert!(line("ja", None, None, "x").ends_with("resolved=none reason=x"));
    }
}
