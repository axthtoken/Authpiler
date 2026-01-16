pub fn normalize_language(language: &str) -> String {
    language.trim().to_ascii_lowercase()
}

pub fn is_supported_language(language: &str) -> bool {
    matches!(
        language,
        "c" | "cpp" | "c++" | "rust" | "go" | "python" | "py" | "js" | "javascript" | "lua"
    )
}

pub fn supported_language_list() -> &'static str {
    "c, cpp, rust, go, python, js, lua"
}
