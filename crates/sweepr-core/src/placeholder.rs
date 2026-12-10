//! Expand `{NAME}` placeholders in rule-pack paths into real directories.
//!
//! Supported names (case-insensitive) resolve from environment variables,
//! plus two convenience aliases:
//!   - `{SYS_TEMP}`  -> `%WINDIR%\Temp`
//!   - `{USER_TEMP}` -> `%TEMP%`
//! Any other `{NAME}` is looked up directly as an environment variable
//! (e.g. `{LOCALAPPDATA}`, `{APPDATA}`, `{USERPROFILE}`, `{WINDIR}`,
//! `{SYSTEMDRIVE}`, `{PROGRAMDATA}`). Unknown names expand to empty string.

use std::env;

/// Expand every `{NAME}` token found in `input`.
pub fn expand_placeholders(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if let Some(end) = input[i + 1..].find('}') {
                let name = &input[i + 1..i + 1 + end];
                out.push_str(&resolve(name));
                i = i + 1 + end + 1; // skip past '}'
                continue;
            }
        }
        // copy the char at byte i (handle UTF-8 safely)
        let ch_len = utf8_len(bytes[i]);
        out.push_str(&input[i..i + ch_len]);
        i += ch_len;
    }
    out
}

fn resolve(name: &str) -> String {
    let upper = name.trim().to_ascii_uppercase();
    match upper.as_str() {
        "SYS_TEMP" => join_env("WINDIR", "Temp"),
        "USER_TEMP" => env_or_empty("TEMP"),
        other => env_or_empty(other),
    }
}

fn env_or_empty(var: &str) -> String {
    env::var(var).unwrap_or_default()
}

fn join_env(var: &str, suffix: &str) -> String {
    match env::var(var) {
        Ok(base) => format!("{}\\{}", base.trim_end_matches('\\'), suffix),
        Err(_) => String::new(),
    }
}

fn utf8_len(first_byte: u8) -> usize {
    match first_byte {
        b if b < 0x80 => 1,
        b if b >> 5 == 0b110 => 2,
        b if b >> 4 == 0b1110 => 3,
        _ => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_known_env_var() {
        std::env::set_var("TEMP", "C:\\Users\\x\\AppData\\Local\\Temp");
        assert_eq!(
            expand_placeholders("{USER_TEMP}\\sub"),
            "C:\\Users\\x\\AppData\\Local\\Temp\\sub"
        );
    }

    #[test]
    fn sys_temp_joins_windir() {
        std::env::set_var("WINDIR", "C:\\Windows");
        assert_eq!(expand_placeholders("{SYS_TEMP}"), "C:\\Windows\\Temp");
    }

    #[test]
    fn case_insensitive_name() {
        std::env::set_var("WINDIR", "C:\\Windows");
        assert_eq!(expand_placeholders("{windir}\\a"), "C:\\Windows\\a");
    }

    #[test]
    fn unknown_expands_empty_and_keeps_literals() {
        assert_eq!(expand_placeholders("x{__NOPE__}y"), "xy");
        assert_eq!(expand_placeholders("plain\\path"), "plain\\path");
    }

    #[test]
    fn unterminated_brace_is_literal() {
        assert_eq!(expand_placeholders("a{b"), "a{b");
    }
}
