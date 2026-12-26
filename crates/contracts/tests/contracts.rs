use gameforge_contracts::{
    GameId, InstallationId, ManifestError, ModuleId, ModuleManifest, Version,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Fixtures {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Case {
    name: String,
    input: Value,
    expected_error: Option<String>,
}

#[test]
fn shared_manifest_cases() {
    let fixtures: Fixtures = serde_json::from_str(include_str!(
        "../../../tests/fixtures/module-manifests.json"
    ))
    .unwrap();
    assert!(!fixtures.cases.is_empty());
    for Case {
        name,
        input,
        expected_error,
    } in fixtures.cases
    {
        let parsed = ModuleManifest::parse(&input.to_string());
        match expected_error {
            Some(code) => {
                assert_eq!(parsed.unwrap_err().code(), code, "{name}");
                assert!(
                    serde_json::from_value::<ModuleManifest>(input).is_err(),
                    "{name}"
                );
            }
            None => {
                let manifest = parsed.unwrap_or_else(|e| panic!("{name}: {e}"));
                let output = serde_json::to_value(&manifest).unwrap();
                assert_eq!(output, input, "{name}");
                assert_eq!(
                    serde_json::from_value::<ModuleManifest>(output).unwrap(),
                    manifest,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn malformed_json_is_invalid() {
    assert_eq!(
        ModuleManifest::parse("{"),
        Err(ManifestError::InvalidManifest)
    );
}

#[test]
fn canonical_module_identifiers_and_versions() {
    assert_eq!("a2.1-b".parse::<ModuleId>().unwrap().as_str(), "a2.1-b");
    for id in [
        "", "Retro", "2retro", "a..b", "a-", "a.-b", "rétro", "retro\n",
    ] {
        assert_eq!(id.parse::<ModuleId>(), Err(ManifestError::InvalidModuleId));
    }
    for version in [
        "1.0",
        "1.0.0.0",
        "0.+1.2",
        "1.2.00",
        "1.2.3\n",
        "1.2.3+build",
    ] {
        assert_eq!(
            version.parse::<Version>(),
            Err(ManifestError::InvalidVersion)
        );
    }
}

#[test]
fn stable_ids_require_canonical_non_nil_uuids() {
    let valid = "550e8400-e29b-41d4-a716-446655440000";
    let game = valid.parse::<GameId>().unwrap();
    let installation = valid.parse::<InstallationId>().unwrap();
    assert_eq!(serde_json::to_value(game).unwrap(), valid);
    assert_eq!(serde_json::to_value(installation).unwrap(), valid);
    let json = serde_json::to_string(valid).unwrap();
    assert_eq!(serde_json::from_str::<GameId>(&json).unwrap(), game);
    assert_eq!(
        serde_json::from_str::<InstallationId>(&json).unwrap(),
        installation
    );
    for id in [
        "00000000-0000-0000-0000-000000000000",
        "550E8400-E29B-41D4-A716-446655440000",
        "550e8400e29b41d4a716446655440000",
        "{550e8400-e29b-41d4-a716-446655440000}",
        "550e8400-e29b-41d4-a716-44665544000g",
        "",
    ] {
        let json = serde_json::to_string(id).unwrap();
        assert!(serde_json::from_str::<GameId>(&json).is_err(), "{id}");
        assert!(
            serde_json::from_str::<InstallationId>(&json).is_err(),
            "{id}"
        );
    }
}

#[test]
fn schema_number_rounding_matches_json_parse() {
    // Conserver les décimales du JSON source jusqu'au décodage du manifeste.
    let json = r#"{
        "schemaVersion": 1.00000000000000009,
        "id": "retro",
        "version": "0.1.0",
        "minCoreVersion": "0.0.0",
        "capabilities": ["network.request", "storage.write"]
    }"#;
    assert_eq!(ModuleManifest::parse(json).unwrap().schema_version(), 1);
    let fractional = json.replace("1.00000000000000009", "0.99999999999999994");
    assert_eq!(
        ModuleManifest::parse(&fractional),
        Err(ManifestError::InvalidManifest)
    );
}
