use std::path::PathBuf;

use serde::Deserialize;

use super::Manifest;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Item {
    app_name: Option<String>,
    display_name: Option<String>,
    install_location: Option<PathBuf>,
    launch_executable: Option<String>,
    main_game_app_name: Option<String>,
    #[serde(rename = "bIsIncompleteInstall", default)]
    incomplete: bool,
    #[serde(rename = "bIsDLC", default)]
    dlc: bool,
    #[serde(rename = "bIsApplication")]
    application: Option<bool>,
    #[serde(rename = "bIsExecutable")]
    executable: Option<bool>,
}

pub(crate) fn parse(text: &str) -> Result<Option<Manifest>, ()> {
    let item: Item = serde_json::from_str(text).map_err(|_| ())?;
    if item.incomplete
        || item.dlc
        || item.application == Some(false)
        || item.executable == Some(false)
    {
        return Ok(None);
    }

    let native_id = item.app_name.ok_or(())?;
    if native_id.is_empty()
        || !native_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(());
    }
    if item
        .main_game_app_name
        .is_some_and(|main| !main.is_empty() && main != native_id)
    {
        return Ok(None);
    }

    let title = item.display_name.ok_or(())?;
    let install_location = item.install_location.ok_or(())?;
    if title.trim().is_empty() || !install_location.is_absolute() {
        return Err(());
    }

    let executable = item.launch_executable.ok_or(())?;
    if executable.is_empty() {
        return Ok(None);
    }
    let mut relative_dir = PathBuf::new();
    for component in executable.split(['/', '\\']) {
        if component.is_empty()
            || component.ends_with(['.', ' '])
            || component.chars().any(|character| {
                character.is_control()
                    || matches!(character, ':' | '*' | '?' | '"' | '<' | '>' | '|')
            })
        {
            return Err(());
        }
        relative_dir.push(component);
    }

    Ok(Some(Manifest {
        native_id,
        title,
        relative_dir,
        install_location: Some(install_location),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn installed_item() -> Value {
        let location = if cfg!(windows) {
            r"C:\Games\Frost"
        } else {
            "/games/frost"
        };
        json!({
            "AppName": "Frost_game-1",
            "DisplayName": "Frost",
            "MainGameAppName": "Frost_game-1",
            "InstallLocation": location,
            "LaunchExecutable": r"Binaries\Frost.exe",
            "bIsApplication": true,
        })
    }

    #[test]
    fn reads_complete_item() {
        let item = installed_item();
        let manifest = parse(&item.to_string()).unwrap().unwrap();
        assert_eq!(manifest.native_id, "Frost_game-1");
        assert_eq!(manifest.title, "Frost");
        assert_eq!(
            manifest.relative_dir,
            PathBuf::from("Binaries").join("Frost.exe")
        );
        assert_eq!(
            manifest.install_location,
            Some(PathBuf::from(item["InstallLocation"].as_str().unwrap()))
        );
    }

    #[test]
    fn rejects_truncated_and_partial_items() {
        assert!(parse(r#"{"AppName": "Frost""#).is_err());
        assert!(parse(r#"{"AppName": "Frost", "DisplayName": "Frost"}"#).is_err());
    }

    #[test]
    fn skips_incomplete_and_non_launchable_items() {
        assert!(matches!(
            parse(r#"{"bIsIncompleteInstall":true}"#),
            Ok(None)
        ));
        for (field, value) in [
            ("bIsDLC", json!(true)),
            ("bIsApplication", json!(false)),
            ("bIsExecutable", json!(false)),
            ("MainGameAppName", json!("Other")),
            ("LaunchExecutable", json!("")),
        ] {
            let mut item = installed_item();
            item[field] = value;
            assert!(matches!(parse(&item.to_string()), Ok(None)));
        }
    }

    #[test]
    fn rejects_unsafe_identifiers_and_paths() {
        for (field, value) in [
            ("AppName", "Frost?other"),
            ("DisplayName", " "),
            ("InstallLocation", "Games/Frost"),
            ("LaunchExecutable", "../Frost.exe"),
            ("LaunchExecutable", r"Binaries\..\Frost.exe"),
            ("LaunchExecutable", "./Frost.exe"),
            ("LaunchExecutable", r"C:\Frost.exe"),
            ("LaunchExecutable", r"\Frost.exe"),
            ("LaunchExecutable", "Frost.exe:stream"),
        ] {
            let mut item = installed_item();
            item[field] = json!(value);
            assert!(parse(&item.to_string()).is_err());
        }
    }
}
