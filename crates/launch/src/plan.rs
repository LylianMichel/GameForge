use std::path::Path;

use crate::{ApprovedTarget, LaunchError, LaunchRequest};

pub(super) fn approve(request: LaunchRequest<'_>) -> Result<ApprovedTarget, LaunchError> {
    match request {
        LaunchRequest::Steam {
            app_id,
            install_dir,
        } => {
            if app_id == 0 {
                return Err(LaunchError::InvalidTarget);
            }
            validate_path(install_dir, false)?;
            Ok(ApprovedTarget::Steam {
                uri: format!("steam://run/{app_id}"),
                install_dir: install_dir.to_owned(),
            })
        }
        LaunchRequest::Epic {
            native_id,
            install_dir,
        } => {
            if native_id.is_empty()
                || native_id.len() > 128
                || !native_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
            {
                return Err(LaunchError::InvalidTarget);
            }
            let path = validate_path(install_dir, false)?;
            Ok(ApprovedTarget::Epic {
                uri: epic_uri(path),
                install_dir: install_dir.to_owned(),
            })
        }
        LaunchRequest::Manual { executable } => {
            validate_path(executable, true)?;
            Ok(ApprovedTarget::Manual {
                executable: executable.to_owned(),
            })
        }
    }
}

fn validate_path(path: &Path, executable: bool) -> Result<&str, LaunchError> {
    let path = path.to_str().ok_or(LaunchError::InvalidTarget)?;
    // Path::components normalizes some dot components and repeated separators.
    let [drive, b':', b'\\' | b'/', ..] = path.as_bytes() else {
        return Err(LaunchError::InvalidTarget);
    };
    if !drive.is_ascii_alphabetic() {
        return Err(LaunchError::InvalidTarget);
    }
    let tail = &path[3..];
    if !executable && tail.is_empty() {
        return Ok(path);
    }
    let entries = if executable {
        tail
    } else {
        tail.strip_suffix(['\\', '/']).unwrap_or(tail)
    };
    if !entries.split(['\\', '/']).all(valid_component) {
        return Err(LaunchError::InvalidTarget);
    }
    if executable {
        let name = entries.rsplit(['\\', '/']).next().unwrap_or_default();
        if !name
            .rsplit_once('.')
            .is_some_and(|(stem, ext)| !stem.is_empty() && ext.eq_ignore_ascii_case("exe"))
            || is_interpreter(name)
        {
            return Err(LaunchError::InvalidTarget);
        }
    }
    Ok(path)
}

fn valid_component(name: &str) -> bool {
    if name.is_empty()
        || name.ends_with(['.', ' '])
        || name.chars().any(|character| {
            character.is_control() || matches!(character, '<' | '>' | ':' | '"' | '|' | '?' | '*')
        })
    {
        return false;
    }

    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    let reserved = matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    let short_alias = stem.rsplit_once('~').is_some_and(|(base, number)| {
        !base.is_empty() && !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    });
    !reserved && !short_alias
}

pub(crate) fn is_interpreter(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    if !extension.eq_ignore_ascii_case("exe") {
        return false;
    }
    let stem = stem.trim().to_ascii_lowercase();
    matches!(
        stem.as_str(),
        "cmd"
            | "command"
            | "powershell"
            | "powershell_ise"
            | "pwsh"
            | "wscript"
            | "cscript"
            | "mshta"
            | "rundll32"
            | "regsvr32"
            | "msiexec"
            | "explorer"
            | "wsl"
            | "wslhost"
            | "bash"
            | "sh"
            | "zsh"
            | "dash"
            | "fish"
            | "ksh"
            | "csh"
            | "tcsh"
            | "busybox"
            | "py"
            | "pyw"
            | "node"
            | "deno"
            | "bun"
            | "perl"
            | "php"
            | "ruby"
            | "irb"
            | "lua"
            | "luajit"
            | "tclsh"
            | "wish"
            | "java"
            | "javaw"
            | "dotnet"
    ) || ["pythonw", "python"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|version| {
            version.is_empty()
                || (version.starts_with(|character: char| character.is_ascii_digit())
                    && version
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || byte == b'.'))
        })
    })
}

fn epic_uri(path: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut uri = String::from("com.epicgames.launcher://apps/");
    // Encode the raw path bytes as one opaque segment. In particular, a literal
    // percent sign is encoded even when followed by characters that look like hex.
    for byte in path.bytes() {
        let byte = if byte == b'\\' { b'/' } else { byte };
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            uri.push(char::from(byte));
        } else {
            uri.push('%');
            uri.push(char::from(HEX[usize::from(byte >> 4)]));
            uri.push(char::from(HEX[usize::from(byte & 0x0F)]));
        }
    }
    uri.push_str("?action=launch&silent=true");
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_accepts_only_positive_ids_and_local_installations() {
        let install_dir = Path::new(r"D:\Games\Frost");
        assert_eq!(
            approve(LaunchRequest::Steam {
                app_id: u32::MAX,
                install_dir,
            }),
            Ok(ApprovedTarget::Steam {
                uri: "steam://run/4294967295".into(),
                install_dir: install_dir.to_owned(),
            }),
        );
        assert_eq!(
            approve(LaunchRequest::Steam {
                app_id: 42,
                install_dir: Path::new(r"\\server\share\Frost"),
            }),
            Err(LaunchError::InvalidTarget),
        );
    }

    #[test]
    fn epic_encodes_the_installation_in_one_uri_segment() {
        let install_dir = Path::new(r"D:\Jeux\Été & 100% #1%2F");
        let expected = concat!(
            "com.epicgames.launcher://apps/",
            "D%3A%2FJeux%2F%C3%89t%C3%A9%20%26%20100%25%20%231%252F",
            "?action=launch&silent=true"
        );
        assert_eq!(
            approve(LaunchRequest::Epic {
                native_id: "Frost_game-1",
                install_dir,
            }),
            Ok(ApprovedTarget::Epic {
                uri: expected.into(),
                install_dir: install_dir.to_owned(),
            }),
        );
    }

    #[test]
    fn epic_rejects_unexpected_ids_and_indirect_install_paths() {
        let too_long = "x".repeat(129);
        for native_id in ["", "a%3Fb", "a?b", "a&b", "a/b", "a:b", "été", &too_long] {
            assert_eq!(
                approve(LaunchRequest::Epic {
                    native_id,
                    install_dir: Path::new("D:/Games/Frost"),
                }),
                Err(LaunchError::InvalidTarget),
                "{native_id:?}",
            );
        }
        for path in [
            r"D:\Games\..\Frost",
            r"D:Games\Frost",
            "https://example.com",
        ] {
            assert_eq!(
                approve(LaunchRequest::Epic {
                    native_id: "Frost",
                    install_dir: Path::new(path),
                }),
                Err(LaunchError::InvalidTarget),
                "{path:?}",
            );
        }
    }

    #[test]
    fn manual_accepts_unicode_spaces_and_case_insensitive_exe() {
        let executable = Path::new(r"D:\Jeux d'été\第２章 & amis.ExE");
        assert_eq!(
            approve(LaunchRequest::Manual { executable }),
            Ok(ApprovedTarget::Manual {
                executable: executable.to_owned(),
            }),
        );
    }

    #[test]
    fn manual_rejects_indirect_paths_and_command_forms() {
        for path in [
            "Frost.exe",
            "D:Frost.exe",
            r"\Games\Frost.exe",
            r"\\server\share\Frost.exe",
            r"\\?\D:\Frost.exe",
            r"\\.\D:\Frost.exe",
            r"D:\Games\..\Frost.exe",
            r"D:\Games\.\Frost.exe",
            r"D:\Games\\Frost.exe",
            r"D:\Games.\Frost.exe",
            r"D:\Games \Frost.exe",
            r"D:\Games\Frost.exe\",
            r"D:\Games\Frost.exe:stream",
            r"D:\Games\Frost.exe /silent",
            r#"D:\Games\Frost.exe" -flag"#,
            r"D:\Games\Frost.bat",
            r"D:\Games\.exe",
            r"D:\Games\CON.txt\Frost.exe",
            r"D:\Games\LPT¹.exe",
            r"D:\GAMES~1\Frost.exe",
            r"D:\Games\POWERS~1.EXE",
            r"D:\Tools\cmd.exe",
            r"D:\Tools\PowerShell_ISE.EXE",
            r"D:\Tools\wscript.exe",
            r"D:\Tools\python3.12.exe",
            "D:/Games/Frost\n.exe",
        ] {
            assert_eq!(
                approve(LaunchRequest::Manual {
                    executable: Path::new(path),
                }),
                Err(LaunchError::InvalidTarget),
                "{path:?}",
            );
        }
    }
}
