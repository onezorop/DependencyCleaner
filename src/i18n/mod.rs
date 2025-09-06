pub mod locales;

use std::collections::HashMap;

/// 支持的语言
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    English,
    Chinese,
    French,
    Japanese,
    German,
    Spanish,
    Italian,
    Russian,
    Korean,
    Portuguese,
    Arabic,
    Dutch,
}

impl Language {
    /// 获取语言代码
    #[allow(dead_code)] // 预留未来功能
    pub fn code(&self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Chinese => "zh",
            Language::French => "fr",
            Language::Japanese => "ja",
            Language::German => "de",
            Language::Spanish => "es",
            Language::Italian => "it",
            Language::Russian => "ru",
            Language::Korean => "ko",
            Language::Portuguese => "pt",
            Language::Arabic => "ar",
            Language::Dutch => "nl",
        }
    }

    /// 获取语言显示名称
    pub fn display_name(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Chinese => "中文",
            Language::French => "Français",
            Language::Japanese => "日本語",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
            Language::Italian => "Italiano",
            Language::Russian => "Русский",
            Language::Korean => "한국어",
            Language::Portuguese => "Português",
            Language::Arabic => "العربية",
            Language::Dutch => "Nederlands",
        }
    }

    /// 从语言代码获取语言
    pub fn from_code(code: &str) -> Option<Language> {
        match code.to_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Some(Language::English),
            "zh" | "zh-cn" | "zh-tw" => Some(Language::Chinese),
            "fr" | "fr-fr" => Some(Language::French),
            "ja" | "ja-jp" => Some(Language::Japanese),
            "de" | "de-de" => Some(Language::German),
            "es" | "es-es" => Some(Language::Spanish),
            "it" | "it-it" => Some(Language::Italian),
            "ru" | "ru-ru" => Some(Language::Russian),
            "ko" | "ko-kr" => Some(Language::Korean),
            "pt" | "pt-br" | "pt-pt" => Some(Language::Portuguese),
            "ar" | "ar-sa" => Some(Language::Arabic),
            "nl" | "nl-nl" => Some(Language::Dutch),
            _ => None,
        }
    }

    /// 获取所有支持的语言
    pub fn all() -> &'static [Language] {
        &[
            Language::English,
            Language::Chinese,
            Language::French,
            Language::Japanese,
            Language::German,
            Language::Spanish,
            Language::Italian,
            Language::Russian,
            Language::Korean,
            Language::Portuguese,
            Language::Arabic,
            Language::Dutch,
        ]
    }
}

/// 国际化管理器
#[derive(Debug, Clone)]
pub struct I18n {
    current_language: Language,
    translations: HashMap<Language, HashMap<&'static str, &'static str>>,
}

impl I18n {
    /// 创建新的国际化管理器
    pub fn new() -> Self {
        let mut i18n = Self {
            current_language: Language::English,
            translations: HashMap::new(),
        };

        // 加载所有语言的翻译
        i18n.load_translations();

        // 检测系统语言
        if let Some(system_lang) = detect_system_language() {
            i18n.current_language = system_lang;
        }

        i18n
    }

    /// 加载所有翻译
    fn load_translations(&mut self) {
        for &lang in Language::all() {
            self.translations.insert(lang, locales::get_translations(lang));
        }
    }

    /// 设置当前语言
    pub fn set_language(&mut self, language: Language) {
        self.current_language = language;
    }

    /// 获取当前语言
    pub fn current_language(&self) -> Language {
        self.current_language
    }

    /// 获取翻译文本
    pub fn t(&self, key: &str) -> String {
        self.translations
            .get(&self.current_language)
            .and_then(|translations| translations.get(key))
            .copied()
            .unwrap_or_else(|| {
                // 如果当前语言没有找到，尝试使用英文
                self.translations
                    .get(&Language::English)
                    .and_then(|translations| translations.get(key))
                    .copied()
                    .unwrap_or(key) // 最后回退到键名
            })
            .to_string()
    }

    /// 获取格式化文本
    pub fn tf(&self, key: &str, args: &[&str]) -> String {
        let template = self.t(key);
        let mut result = template.to_string();
        
        for (i, arg) in args.iter().enumerate() {
            let placeholder = format!("{{{}}}", i);
            result = result.replace(&placeholder, arg);
        }
        
        result
    }
}

impl Default for I18n {
    fn default() -> Self {
        Self::new()
    }
}

/// 检测系统语言
fn detect_system_language() -> Option<Language> {
    // macOS语言检测 - 优先检查系统设置
    #[cfg(target_os = "macos")]
    {
        if let Some(lang) = detect_macos_language() {
            return Some(lang);
        }
    }

    // Windows系统语言检测
    #[cfg(windows)]
    {
        if let Some(lang) = detect_windows_language() {
            return Some(lang);
        }
    }

    // 尝试从环境变量获取语言设置（备用方案）
    if let Ok(lang) = std::env::var("LANG") {
        let lang_code = lang.split('.').next()?.split('_').next()?;
        return Language::from_code(lang_code);
    }

    None
}

#[cfg(windows)]
fn detect_windows_language() -> Option<Language> {
    use std::process::Command;
    
    // 尝试通过PowerShell获取系统语言
    if let Ok(output) = Command::new("powershell")
        .args(&["-Command", "Get-Culture | Select-Object -ExpandProperty Name"])
        .output()
    {
        let output_str = String::from_utf8_lossy(&output.stdout).trim().to_lowercase();
        
        // 根据Windows文化代码匹配语言
        if output_str.starts_with("zh") {
            return Some(Language::Chinese);
        } else if output_str.starts_with("ja") {
            return Some(Language::Japanese);
        } else if output_str.starts_with("fr") {
            return Some(Language::French);
        } else if output_str.starts_with("de") {
            return Some(Language::German);
        } else if output_str.starts_with("es") {
            return Some(Language::Spanish);
        } else if output_str.starts_with("it") {
            return Some(Language::Italian);
        } else if output_str.starts_with("ru") {
            return Some(Language::Russian);
        } else if output_str.starts_with("ko") {
            return Some(Language::Korean);
        } else if output_str.starts_with("pt") {
            return Some(Language::Portuguese);
        } else if output_str.starts_with("ar") {
            return Some(Language::Arabic);
        } else if output_str.starts_with("nl") {
            return Some(Language::Dutch);
        }
    }
    
    // 备用方案：尝试通过环境变量
    if let Ok(lang) = std::env::var("LANG") {
        let lang_code = lang.split('.').next()?.split('_').next()?;
        return Language::from_code(lang_code);
    }
    
    None
}

#[cfg(target_os = "macos")]
fn detect_macos_language() -> Option<Language> {
    use std::process::Command;
    
    if let Ok(output) = Command::new("defaults")
        .args(&["read", "-g", "AppleLanguages"])
        .output()
    {
        let output_str = String::from_utf8_lossy(&output.stdout);
        
        // 检测中文（包括简体和繁体）
        if output_str.contains("zh") {
            return Some(Language::Chinese);
        }
        // 检测日语
        else if output_str.contains("ja") {
            return Some(Language::Japanese);
        }
        // 检测法语
        else if output_str.contains("fr") {
            return Some(Language::French);
        }
        // 检测德语
        else if output_str.contains("de") {
            return Some(Language::German);
        }
        // 检测西班牙语
        else if output_str.contains("es") {
            return Some(Language::Spanish);
        }
        // 检测意大利语
        else if output_str.contains("it") {
            return Some(Language::Italian);
        }
        // 检测俄语
        else if output_str.contains("ru") {
            return Some(Language::Russian);
        }
        // 检测韩语
        else if output_str.contains("ko") {
            return Some(Language::Korean);
        }
        // 检测葡萄牙语
        else if output_str.contains("pt") {
            return Some(Language::Portuguese);
        }
        // 检测阿拉伯语
        else if output_str.contains("ar") {
            return Some(Language::Arabic);
        }
        // 检测荷兰语
        else if output_str.contains("nl") {
            return Some(Language::Dutch);
        }
    }
    
    None
}