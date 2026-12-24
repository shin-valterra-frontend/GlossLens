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

/// One voice slot of the grid, for one gender of a foreign language, in two layers.
/// `model`: "active" (the Piper voice is enabled), "disabled_default" (in the registry, off), or "missing" (no such voice).
/// `availability`: "piper_ready" (the Piper voice speaks), "os_fallback" (the system voice of this gender speaks), "single_voice_fallback" (the system has only the other gender), or "unavailable" (no system voice).
/// `voice` is the Piper id when ready, otherwise the system voice's name.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot { pub male: bool, pub model: &'static str, pub availability: &'static str, pub voice: String }

/// The grid's two slots for a language, male first. `os(male)` is the system voice for a gender, with whether it is male when known.
pub fn slots(reg: &Value, lang: &str, os: &dyn Fn(bool) -> Option<(String, Option<bool>)>) -> [Slot; 2] {
    [true, false].map(|male| {
        let sys = os(male);
        let name = sys.as_ref().map(|s| s.0.trim_start_matches("Microsoft ").to_string()).unwrap_or_default();
        match piper_voice(reg, lang, Some(male)) {
            Ok(id) => Slot { male, model: "active", availability: "piper_ready", voice: id },
            Err(r) => {
                let model = if r.starts_with("disabled_default:") { "disabled_default" } else { "missing" };
                let availability = match sys {
                    None => "unavailable",
                    Some((_, Some(g))) if g != male => "single_voice_fallback",
                    Some(_) => "os_fallback",
                };
                Slot { male, model, availability, voice: name }
            }
        }
    })
}

/// A short hello in the language, played when its voice slot is chosen.
pub fn sample(lang: &str) -> &'static str { match lang { "zh" => "你好。", "de" => "Hallo.", "ja" => "こんにちは。", "fr" => "Bonjour.", "ko" => "안녕하세요.", _ => "Hello." } }

/// One log line for a foreign sentence that falls back to the system voice `os` (name, male or None when unknown), with the model state and availability of the slot.
pub fn line(lang: &str, male: Option<bool>, os: Option<(String, Option<bool>)>, reason: &str) -> String {
    let want = match male { Some(true) => "male", Some(false) => "female", None => "any" };
    let (got, differs) = match &os {
        Some((n, Some(g))) => (format!("os:{n} ({})", if *g { "male" } else { "female" }), male.is_some_and(|m| m != *g)),
        Some((n, None)) => (format!("os:{n}"), false),
        None => ("none".to_string(), false),
    };
    let differs = if differs { ";os_gender_differs" } else { "" };
    let model = if reason.starts_with("disabled_default:") { "disabled_default" } else if reason.starts_with("piper_error") { "active" } else { "missing" };
    let availability = match &os {
        None => "unavailable",
        Some((_, Some(g))) if male.is_some_and(|m| m != *g) => "single_voice_fallback",
        Some(_) => "os_fallback",
    };
    format!("voice_fallback: lang={lang} requested_gender={want} resolved={got} model={model} availability={availability} reason={reason}{differs}")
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
    fn slots_show_two_layers_model_and_availability() {
        let r = reg();
        // Korean: the Piper model is off by licence; the female slot has its own system voice, the male slot is served by that female voice.
        let heami = |_: bool| Some(("Microsoft Heami".to_string(), Some(false)));
        let [m, f] = slots(&r, "ko", &heami);
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("disabled_default", "single_voice_fallback", "Heami"));
        assert_eq!((f.model, f.availability, f.voice.as_str()), ("disabled_default", "os_fallback", "Heami"));
        let [m, _] = slots(&r, "de", &|m| Some((if m { "Microsoft Stefan" } else { "Microsoft Hedda" }.to_string(), Some(m))));
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("active", "piper_ready", "de_DE-thorsten-medium"));
        let [m, _] = slots(&r, "fr", &|_| Some(("Microsoft Hortense".into(), Some(false))));
        assert_eq!((m.model, m.availability), ("disabled_default", "single_voice_fallback"));
        let [m, f] = slots(&r, "en", &|m| Some((if m { "Microsoft David" } else { "Microsoft Zira" }.to_string(), Some(m))));
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("disabled_default", "os_fallback", "David"));
        assert_eq!((f.model, f.availability, f.voice.as_str()), ("disabled_default", "os_fallback", "Zira"));
        let [m, f] = slots(&r, "es", &|_| None);
        assert_eq!((m.model, m.availability, f.availability), ("missing", "unavailable", "unavailable"));
    }

    #[test]
    fn line_names_the_os_voice_and_a_gender_difference() {
        let l = line("fr", Some(true), Some(("Hortense".into(), Some(false))), "disabled_default:fr_FR-tom-medium");
        assert_eq!(l, "voice_fallback: lang=fr requested_gender=male resolved=os:Hortense (female) model=disabled_default availability=single_voice_fallback reason=disabled_default:fr_FR-tom-medium;os_gender_differs");
        assert_eq!(line("de", Some(false), Some(("Hedda".into(), Some(false))), "piper_error:timeout"),
            "voice_fallback: lang=de requested_gender=female resolved=os:Hedda (female) model=active availability=os_fallback reason=piper_error:timeout");
        assert!(line("ja", None, None, "x").ends_with("resolved=none model=missing availability=unavailable reason=x"));
    }
}
