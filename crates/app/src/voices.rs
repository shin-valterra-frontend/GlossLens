//! Which voice speaks a foreign language. `voice_registry.json` names the Piper voices and whether each one is enabled by default. A sentence goes to the Piper worker when its voice is enabled; otherwise, or when Piper fails, it falls back to the system voice and the log says why.
use serde_json::Value;

/// The registry, or nothing when the file is missing (an installed copy does not carry it).
pub fn load(root: &std::path::Path) -> Value {
    std::fs::read(root.join("voice_registry.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}

/// The ids of every Piper voice that is enabled by default (or any voice, when `restricted` is not set), for the probe.
pub fn enabled_ids(reg: &Value) -> Vec<String> {
    let Some(langs) = reg.get("languages").and_then(Value::as_object) else { return Vec::new() };
    // Only the languages whose voices are Piper models: Vietnamese has its own voices, which are not loaded here.
    langs.values().filter(|l| l.get("provider").and_then(Value::as_str) == Some("piper_ipc"))
        .filter_map(|l| l.get("voices").and_then(Value::as_object)).flat_map(|vs| vs.values())
        .filter(|v| v.get("disabled_default").and_then(Value::as_bool) != Some(true) && v.get("restricted").and_then(Value::as_bool) != Some(true))
        .filter_map(|v| v.get("id").and_then(Value::as_str).map(str::to_string)).collect()
}

/// The Piper voice for this language and gender when it is enabled and the probe found it working; otherwise the reason it is not.
pub fn usable(reg: &Value, lang: &str, male: Option<bool>, ready: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let id = piper_voice(reg, lang, male)?;
    if ready(&id) { Ok(id) } else { Err(format!("piper_not_ready:{id}")) }
}

/// The Piper voice id for this language and gender when it is enabled, or the reason it is not.
pub fn piper_voice(reg: &Value, lang: &str, male: Option<bool>) -> Result<String, String> {
    let Some(entry) = reg.get("languages").and_then(|l| l.get(lang)) else { return Err("no_registry_entry".into()) };
    let Some(voices) = entry.get("voices").and_then(Value::as_object) else { return Err("no_voice".into()) };
    let gender = match male { Some(true) => "male", Some(false) => "female", None => "unknown" };
    // Languages with one model (ja, ko) route both genders through gender_routing; the others name the gender directly.
    let v = match male {
        // Any voice will do; when every voice of the language is off, the first one says why.
        None => voices.values().find(|v| v.get("disabled_default").and_then(Value::as_bool) != Some(true)).or_else(|| voices.values().next()),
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

/// One voice of the system: its name, its language tag (such as "zh-CN") and whether it is male, when known.
pub type OsVoice = (String, String, Option<bool>);

/// The system voice for a language and gender, the same rule for every layer: a voice of the language only, never of another language. The gender is preferred; when the system has only the other gender, that voice stands in. Returns its name and whether it is male.
pub fn pick_os(list: &[OsVoice], lang: &str, male: Option<bool>) -> Option<(String, Option<bool>)> {
    let same: Vec<&OsVoice> = list.iter().filter(|v| v.1.split('-').next() == Some(lang)).collect();
    let v = same.iter().find(|v| male.is_some() && v.2 == male).or(same.first())?;
    Some((v.0.clone(), v.2))
}

/// The grid's two slots for a language, male first. `os(male)` is the system voice for a gender, with whether it is male when known.
pub fn slots(reg: &Value, lang: &str, os: &dyn Fn(bool) -> Option<(String, Option<bool>)>, ready: &dyn Fn(&str) -> bool) -> [Slot; 2] {
    [true, false].map(|male| {
        let sys = os(male);
        let name = sys.as_ref().map(|s| s.0.trim_start_matches("Microsoft ").to_string()).unwrap_or_default();
        match usable(reg, lang, Some(male), ready) {
            Ok(id) => Slot { male, model: "active", availability: "piper_ready", voice: id },
            Err(r) => {
                let model = if r.starts_with("disabled_default:") { "disabled_default" } else if r.starts_with("piper_not_ready:") { "active" } else { "missing" };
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
/// The short sentence a voice is previewed with, in its language.
pub fn sample(lang: &str) -> &'static str { match lang { "en" => "Hello, this is a voice preview.", "vi" => "Xin chào, đây là giọng thử.", "zh" => "你好，这是语音试听。", "ja" => "こんにちは、音声の試聴です。", "ko" => "안녕하세요, 음성 미리듣기입니다.", "fr" => "Bonjour, voici un aperçu de la voix.", "de" => "Hallo, das ist eine Stimmvorschau.", _ => "Hello." } }

/// One log line for a foreign sentence that falls back to the system voice `os` (name, male or None when unknown), with the model state and availability of the slot.
pub fn line(lang: &str, male: Option<bool>, os: Option<(String, Option<bool>)>, reason: &str) -> String {
    let want = match male { Some(true) => "male", Some(false) => "female", None => "any" };
    let (got, differs) = match &os {
        Some((n, Some(g))) => (format!("os:{n} ({})", if *g { "male" } else { "female" }), male.is_some_and(|m| m != *g)),
        Some((n, None)) => (format!("os:{n}"), false),
        None => ("none".to_string(), false),
    };
    let differs = if differs { ";os_gender_differs" } else { "" };
    let model = if reason.starts_with("disabled_default:") { "disabled_default" } else if reason.starts_with("piper_error") || reason.starts_with("piper_not_ready") { "active" } else { "missing" };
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
        assert_eq!(piper_voice(&r, "zh", Some(false)), Err("disabled_default:zh_CN-xiao_ya-medium".into()));
        assert_eq!(piper_voice(&r, "ko", Some(true)), Err("disabled_default:ko_KR-kss-medium".into()));
        assert_eq!(piper_voice(&r, "ko", Some(false)), Err("disabled_default:ko_KR-kss-medium".into()));
        assert_eq!(piper_voice(&r, "ja", Some(false)), Err("disabled_default:ja_JP-hi_fi_captain-medium".into()));
    }

    #[test]
    fn cc0_and_cc_by_voices_are_the_pool() {
        let r = reg();
        assert_eq!(piper_voice(&r, "de", Some(true)).as_deref(), Ok("de_DE-thorsten-medium"));
        assert_eq!(piper_voice(&r, "de", Some(false)).as_deref(), Ok("de_DE-kerstin-medium"));
        assert_eq!(piper_voice(&r, "fr", Some(false)).as_deref(), Ok("fr_FR-siwis-medium"));
        assert_eq!(piper_voice(&r, "zh", Some(true)).as_deref(), Ok("zh_CN-chaowen-medium"));
        assert_eq!(piper_voice(&r, "ja", Some(true)).as_deref(), Ok("ja_JP-kokoro-medium"));
    }

    #[test]
    fn an_unknown_speaker_gender_reports_the_model_state() {
        let r = reg();
        assert_eq!(piper_voice(&r, "ko", None), Err("disabled_default:ko_KR-kss-medium".into()));
        assert!(piper_voice(&r, "de", None).unwrap().starts_with("de_DE-"));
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
        let [m, f] = slots(&r, "ko", &heami, &|_| true);
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("disabled_default", "single_voice_fallback", "Heami"));
        assert_eq!((f.model, f.availability, f.voice.as_str()), ("disabled_default", "os_fallback", "Heami"));
        let [m, _] = slots(&r, "de", &|m| Some((if m { "Microsoft Stefan" } else { "Microsoft Hedda" }.to_string(), Some(m))), &|_| true);
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("active", "piper_ready", "de_DE-thorsten-medium"));
        let [m, _] = slots(&r, "fr", &|_| Some(("Microsoft Hortense".into(), Some(false))), &|_| true);
        assert_eq!((m.model, m.availability), ("disabled_default", "single_voice_fallback"));
        let [m, f] = slots(&r, "en", &|m| Some((if m { "Microsoft David" } else { "Microsoft Zira" }.to_string(), Some(m))), &|_| true);
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("disabled_default", "os_fallback", "David"));
        assert_eq!((f.model, f.availability, f.voice.as_str()), ("disabled_default", "os_fallback", "Zira"));
        let [m, f] = slots(&r, "es", &|_| None, &|_| true);
        assert_eq!((m.model, m.availability, f.availability), ("missing", "unavailable", "unavailable"));
    }

    /// The system voices of this PC, as Windows lists them (from app.log).
    const OS: &[(&str, &str, Option<bool>)] = &[
        ("Microsoft Ayumi", "ja-JP", Some(false)), ("Microsoft David", "en-US", Some(true)), ("Microsoft Haruka", "ja-JP", Some(false)),
        ("Microsoft Heami", "ko-KR", Some(false)), ("Microsoft Hedda", "de-DE", Some(false)), ("Microsoft Hortense", "fr-FR", Some(false)),
        ("Microsoft Huihui", "zh-CN", Some(false)), ("Microsoft Ichiro", "ja-JP", Some(true)), ("Microsoft Julie", "fr-FR", Some(false)),
        ("Microsoft Kangkang", "zh-CN", Some(true)), ("Microsoft Katja", "de-DE", Some(false)), ("Microsoft Mark", "en-US", Some(true)),
        ("Microsoft Paul", "fr-FR", Some(true)), ("Microsoft Stefan", "de-DE", Some(true)), ("Microsoft Yaoyao", "zh-CN", Some(false)),
        ("Microsoft Zira", "en-US", Some(false)),
    ];
    fn os_list() -> Vec<OsVoice> { OS.iter().map(|(n, l, g)| (n.to_string(), l.to_string(), *g)).collect() }
    const LANGS: [&str; 7] = ["vi", "en", "zh", "de", "ja", "fr", "ko"];

    #[test]
    fn os_voice_is_of_the_language_and_the_gender_when_the_system_has_it() {
        let list = os_list();
        assert_eq!(pick_os(&list, "fr", Some(true)), Some(("Microsoft Paul".into(), Some(true))));
        assert_eq!(pick_os(&list, "ja", Some(true)), Some(("Microsoft Ichiro".into(), Some(true))));
        assert_eq!(pick_os(&list, "zh", Some(true)), Some(("Microsoft Kangkang".into(), Some(true))));
        assert_eq!(pick_os(&list, "zh", Some(false)).map(|v| v.1), Some(Some(false)));
        assert!(pick_os(&list, "zh", Some(false)).unwrap().0.starts_with("Microsoft ") && !pick_os(&list, "zh", Some(false)).unwrap().0.contains("Heami"));
    }

    /// The invariant at every layer: a language never gets a voice of another language, and the grid's slots only name these.
    #[test]
    fn no_cross_locale_fallback_anywhere() {
        let list = os_list();
        for l in LANGS.iter().filter(|l| **l != "vi") {
            for m in [true, false] {
                if let Some((name, _)) = pick_os(&list, l, Some(m)) {
                    let tag = list.iter().find(|v| v.0 == name).unwrap().1.clone();
                    assert_eq!(tag.split('-').next(), Some(*l), "{name} for {l}");
                }
            }
        }
        let r: Value = serde_json::from_str(include_str!("../../../voice_registry.json")).unwrap();
        for l in LANGS.iter().filter(|l| **l != "vi") {
            let os = |m: bool| pick_os(&list, l, Some(m));
            for sl in slots(&r, l, &os, &|_| true) {
                assert!(["piper_ready", "os_fallback", "single_voice_fallback", "unavailable"].contains(&sl.availability), "{}", sl.availability);
                assert!(["active", "disabled_default", "missing"].contains(&sl.model), "{}", sl.model);
            }
        }
    }

    /// The grid for every language, as it would show on this PC. Printed with --nocapture.
    #[test]
    fn matrix_of_seven_languages() {
        let list = os_list();
        let r: Value = serde_json::from_str(include_str!("../../../voice_registry.json")).unwrap();
        for l in LANGS.iter().filter(|l| **l != "vi") {
            let os = |m: bool| pick_os(&list, l, Some(m));
            for sl in slots(&r, l, &os, &|_| true) {
                println!("MATRIX {l} {} {} {} {}", if sl.male { "male" } else { "female" }, sl.voice, sl.model, sl.availability);
            }
        }
    }

    #[test]
    fn a_voice_the_probe_did_not_confirm_is_not_used() {
        let r = reg();
        assert_eq!(usable(&r, "de", Some(true), &|_| true).as_deref(), Ok("de_DE-thorsten-medium"));
        assert_eq!(usable(&r, "de", Some(true), &|_| false), Err("piper_not_ready:de_DE-thorsten-medium".into()));
        let os = |m: bool| Some((if m { "Microsoft Stefan" } else { "Microsoft Hedda" }.to_string(), Some(m)));
        let [m, _] = slots(&r, "de", &os, &|_| false);
        assert_eq!((m.model, m.availability, m.voice.as_str()), ("active", "os_fallback", "Stefan"));
        assert!(enabled_ids(&r).contains(&"de_DE-thorsten-medium".to_string()) && !enabled_ids(&r).contains(&"ko_KR-kss-medium".to_string()));
        assert!(!enabled_ids(&r).iter().any(|id| id.starts_with("vi_native")));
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
