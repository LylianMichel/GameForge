use std::{iter::Peekable, path::PathBuf, str::Chars};

use super::{valid_component, Manifest};

const INSTALLED: u32 = 4;

#[derive(Debug, PartialEq, Eq)]
enum Token {
    Text(String),
    Open,
    Close,
}

fn next_token(chars: &mut Peekable<Chars<'_>>) -> Result<Option<Token>, ()> {
    let first = loop {
        match chars.next() {
            Some(ch) if ch.is_ascii_whitespace() => {}
            Some('/') if chars.peek() == Some(&'/') => {
                for ch in chars.by_ref() {
                    if ch == '\n' || ch == '\r' {
                        break;
                    }
                }
            }
            Some(ch) => break ch,
            None => return Ok(None),
        }
    };

    match first {
        '{' => Ok(Some(Token::Open)),
        '}' => Ok(Some(Token::Close)),
        '"' => {
            let mut value = String::new();
            while let Some(ch) = chars.next() {
                match ch {
                    '"' => return Ok(Some(Token::Text(value))),
                    '\\' if matches!(chars.peek(), Some('"' | '\\')) => {
                        value.push(chars.next().ok_or(())?);
                    }
                    '\r' | '\n' | '\0' => return Err(()),
                    _ => value.push(ch),
                }
            }
            Err(())
        }
        '\0' => Err(()),
        _ => {
            let mut value = String::from(first);
            while let Some(&ch) = chars.peek() {
                if ch.is_ascii_whitespace() || matches!(ch, '{' | '}' | '"' | '\0') {
                    break;
                }
                value.push(ch);
                chars.next();
            }
            Ok(Some(Token::Text(value)))
        }
    }
}

fn decimal(value: &str) -> Result<u32, ()> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    value.parse().map_err(|_| ())
}

pub(crate) fn parse(text: &str) -> Result<Option<Manifest>, ()> {
    let mut chars = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .peekable();
    if !matches!(next_token(&mut chars)?, Some(Token::Text(key)) if key.eq_ignore_ascii_case("AppState"))
        || next_token(&mut chars)? != Some(Token::Open)
    {
        return Err(());
    }

    let mut app_id = None;
    let mut title = None;
    let mut directory = None;
    let mut flags = None;
    let mut depth = 1;
    while depth > 0 {
        let key = match next_token(&mut chars)? {
            Some(Token::Text(key)) => key,
            Some(Token::Close) => {
                depth -= 1;
                continue;
            }
            _ => return Err(()),
        };
        let field = if depth == 1 {
            match key.to_ascii_lowercase().as_str() {
                "appid" => Some(&mut app_id),
                "name" => Some(&mut title),
                "installdir" => Some(&mut directory),
                "stateflags" => Some(&mut flags),
                _ => None,
            }
        } else {
            None
        };
        match (field, next_token(&mut chars)?) {
            (Some(field), Some(Token::Text(value))) if field.is_none() => *field = Some(value),
            (None, Some(Token::Text(_))) => {}
            (None, Some(Token::Open)) => depth += 1,
            _ => return Err(()),
        }
    }
    if next_token(&mut chars)?.is_some() {
        return Err(());
    }

    let app_id = decimal(&app_id.ok_or(())?)?;
    let title = title.ok_or(())?;
    let directory = directory.ok_or(())?;
    let flags = decimal(&flags.ok_or(())?)?;
    if app_id == 0 || title.trim().is_empty() || !valid_component(&directory) {
        return Err(());
    }
    if flags & INSTALLED == 0 {
        return Ok(None);
    }

    Ok(Some(Manifest {
        native_id: app_id.to_string(),
        title,
        relative_dir: PathBuf::from(directory),
        install_location: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_installed_manifest_with_nested_sections() {
        let manifest = parse(
            r#"// Steam manifest
            "AppState" {
                "appid" "42"
                "name" "Café \"Arcade\""
                "StateFlags" "6"
                "installdir" "Cafe Arcade"
                "InstalledDepots" { "42" { "manifest" "123" } }
            }"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(manifest.native_id, "42");
        assert_eq!(manifest.title, "Café \"Arcade\"");
        assert_eq!(manifest.relative_dir, PathBuf::from("Cafe Arcade"));
        assert_eq!(manifest.install_location, None);
    }

    #[test]
    fn ignores_manifest_without_installed_bit() {
        let text = r#"AppState { appid 42 name Arcade StateFlags 2 installdir Arcade }"#;
        assert!(parse(text).unwrap().is_none());
    }

    #[test]
    fn rejects_truncated_and_partial_manifests() {
        for text in [
            r#"AppState { appid 42 name "Unfinished"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir Arcade"#,
            r#"AppState { appid 42 StateFlags 4 installdir Arcade }"#,
            r#"AppState { appid 42 StateFlags 4 installdir Arcade Nested { name Arcade } }"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir Arcade Nested { key } }"#,
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn rejects_suspicious_or_incorrect_fields() {
        for text in [
            r#"AppState { appid 0 name Arcade StateFlags 4 installdir Arcade }"#,
            r#"AppState { appid 4294967296 name Arcade StateFlags 4 installdir Arcade }"#,
            r#"AppState { appid 42 name " " StateFlags 4 installdir Arcade }"#,
            r#"AppState { appid 42 name Arcade StateFlags +4 installdir Arcade }"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir "../Arcade" }"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir "C:\Games" }"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir CON }"#,
            r#"AppState { appid 42 appid 43 name Arcade StateFlags 4 installdir Arcade }"#,
            r#"AppState { appid 42 name Arcade StateFlags 4 installdir { } }"#,
        ] {
            assert!(parse(text).is_err(), "{text}");
        }
    }
}
