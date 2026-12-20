use std::collections::HashMap;

fn embedded_json(lang: &str) -> &'static str {
    match lang {
        "ar-SA" => include_str!("../../assets/i18n/ar-SA.json"),
        "de-DE" => include_str!("../../assets/i18n/de-DE.json"),
        "es-ES" => include_str!("../../assets/i18n/es-ES.json"),
        "fa-IR" => include_str!("../../assets/i18n/fa-IR.json"),
        "fr-FR" => include_str!("../../assets/i18n/fr-FR.json"),
        "he-IL" => include_str!("../../assets/i18n/he-IL.json"),
        "hu-HU" => include_str!("../../assets/i18n/hu-HU.json"),
        "id-ID" => include_str!("../../assets/i18n/id-ID.json"),
        "it-IT" => include_str!("../../assets/i18n/it-IT.json"),
        "ja-JP" => include_str!("../../assets/i18n/ja-JP.json"),
        "ko-KR" => include_str!("../../assets/i18n/ko-KR.json"),
        "pl-PL" => include_str!("../../assets/i18n/pl-PL.json"),
        "pt-BR" => include_str!("../../assets/i18n/pt-BR.json"),
        "ru-RU" => include_str!("../../assets/i18n/ru-RU.json"),
        "tr-TR" => include_str!("../../assets/i18n/tr-TR.json"),
        "uk-UA" => include_str!("../../assets/i18n/uk-UA.json"),
        "vi-VN" => include_str!("../../assets/i18n/vi-VN.json"),
        "zh-CN" => include_str!("../../assets/i18n/zh-CN.json"),
        "zh-TW" => include_str!("../../assets/i18n/zh-TW.json"),
        _ => include_str!("../../assets/i18n/en-US.json"),
    }
}

pub struct I18n {
    pub language: String,
    fallback: HashMap<String, String>,
    active: HashMap<String, String>,
}

impl I18n {
    pub fn new(language: &str) -> Self {
        let fallback: HashMap<String, String> =
            serde_json::from_str(embedded_json("en-US")).unwrap_or_default();
        let active: HashMap<String, String> = if language == "en-US" {
            HashMap::new()
        } else {
            serde_json::from_str(embedded_json(language)).unwrap_or_default()
        };
        Self {
            language: language.to_string(),
            fallback,
            active,
        }
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
        self.active = if language == "en-US" {
            HashMap::new()
        } else {
            serde_json::from_str(embedded_json(language)).unwrap_or_default()
        };
    }

    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(v) = self.active.get(key) {
            if !v.is_empty() {
                return v.as_str();
            }
        }
        if let Some(v) = self.fallback.get(key) {
            return v.as_str();
        }
        key
    }

    pub fn t_fmt(&self, key: &str, args: &[&str]) -> String {
        let mut out = self.t(key).to_string();
        for (i, arg) in args.iter().enumerate() {
            let token = format!("{{{i}}}");
            out = out.replace(&token, arg);
        }
        out
    }

    pub fn key_count(&self) -> usize {
        self.fallback.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_i18n_loads_en_and_de() {
        let i18n = I18n::new("de-DE");
        assert!(i18n.key_count() > 500);
        assert_eq!(i18n.t("Button.Ok"), "OK");
    }
}
