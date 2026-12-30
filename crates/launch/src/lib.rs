use std::path::{Path, PathBuf};

use serde::Serialize;

mod plan;
#[cfg(windows)]
mod windows;

/// A launch request assembled from an installation selected in the catalog.
pub enum LaunchRequest<'a> {
    Steam {
        app_id: u32,
        install_dir: &'a Path,
    },
    Epic {
        native_id: &'a str,
        install_dir: &'a Path,
    },
    Manual {
        executable: &'a Path,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMethod {
    Steam,
    Epic,
    Manual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LaunchError {
    InvalidTarget,
    NotInstalled,
    ClientUnavailable,
    ClientUntrusted,
    AccessDenied,
    DispatchFailed,
    Cancelled,
    UnsupportedPlatform,
}

impl LaunchError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidTarget => "invalid_target",
            Self::NotInstalled => "not_installed",
            Self::ClientUnavailable => "client_unavailable",
            Self::ClientUntrusted => "client_untrusted",
            Self::AccessDenied => "access_denied",
            Self::DispatchFailed => "dispatch_failed",
            Self::Cancelled => "cancelled",
            Self::UnsupportedPlatform => "unsupported_platform",
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ApprovedTarget {
    Steam { uri: String, install_dir: PathBuf },
    Epic { uri: String, install_dir: PathBuf },
    Manual { executable: PathBuf },
}

/// Validate a catalog installation and hand its launch off to the OS.
pub fn launch(request: LaunchRequest<'_>) -> Result<LaunchMethod, LaunchError> {
    #[cfg(windows)]
    return launch_with(request, windows::dispatch);
    #[cfg(not(windows))]
    launch_with(request, |_| Err(LaunchError::UnsupportedPlatform))
}

fn launch_with(
    request: LaunchRequest<'_>,
    dispatch: impl FnOnce(ApprovedTarget) -> Result<LaunchMethod, LaunchError>,
) -> Result<LaunchMethod, LaunchError> {
    dispatch(plan::approve(request)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_requests_reach_the_transport_and_propagate_its_result() {
        let install_dir = Path::new(r"D:\Games\Frost");
        let mut calls = Vec::new();
        let steam = launch_with(
            LaunchRequest::Steam {
                app_id: 42,
                install_dir,
            },
            |target| {
                calls.push(target);
                Ok(LaunchMethod::Steam)
            },
        );
        let epic = launch_with(
            LaunchRequest::Epic {
                native_id: "Frost_game-1",
                install_dir,
            },
            |target| {
                calls.push(target);
                Err(LaunchError::ClientUnavailable)
            },
        );
        assert_eq!(steam, Ok(LaunchMethod::Steam));
        assert_eq!(epic, Err(LaunchError::ClientUnavailable));
        assert_eq!(
            calls,
            [
                ApprovedTarget::Steam {
                    uri: "steam://run/42".into(),
                    install_dir: install_dir.to_owned(),
                },
                ApprovedTarget::Epic {
                    uri: "com.epicgames.launcher://apps/D%3A%2FGames%2FFrost?action=launch&silent=true"
                        .into(),
                    install_dir: install_dir.to_owned(),
                },
            ],
        );
    }

    #[test]
    fn rejected_requests_never_reach_the_transport() {
        let install_dir = Path::new(r"D:\Games\Frost");
        let requests = [
            LaunchRequest::Steam {
                app_id: 0,
                install_dir,
            },
            LaunchRequest::Epic {
                native_id: "Frost?action=installer",
                install_dir,
            },
            LaunchRequest::Manual {
                executable: Path::new(r"D:\Games\..\Frost.exe"),
            },
        ];
        for request in requests {
            assert_eq!(
                launch_with(request, |_| panic!("unexpected dispatch")),
                Err(LaunchError::InvalidTarget),
            );
        }
    }

    #[cfg(not(windows))]
    #[test]
    fn valid_request_reports_unsupported_platform() {
        assert_eq!(
            launch(LaunchRequest::Manual {
                executable: Path::new(r"C:\Games\Frost.exe"),
            }),
            Err(LaunchError::UnsupportedPlatform),
        );
    }
}
