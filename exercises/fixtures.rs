use std::path::Path;

#[derive(Debug, PartialEq, Eq)]
enum FixtureError {
    EmptyTitle,
    UnsupportedRom,
    MissingPrice,
    UnsupportedGame,
}

fn catalogue_title(input: &str) -> Result<&str, FixtureError> {
    let title = input.trim();
    if title.is_empty() {
        return Err(FixtureError::EmptyTitle);
    }
    Ok(title)
}

#[derive(Debug, PartialEq, Eq)]
enum System {
    NintendoDs,
}

fn retro_system(filename: &str) -> Result<System, FixtureError> {
    let extension = Path::new(filename).extension().and_then(|value| value.to_str());
    match extension {
        Some(value) if value.eq_ignore_ascii_case("nds") => Ok(System::NintendoDs),
        _ => Err(FixtureError::UnsupportedRom),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Offer {
    PriceCents(u32),
}

fn radar_offer(price_cents: Option<u32>) -> Result<Offer, FixtureError> {
    price_cents.map(Offer::PriceCents).ok_or(FixtureError::MissingPrice)
}

#[derive(Debug, PartialEq, Eq)]
struct ModPreview<'a> {
    game: &'a str,
    package: &'a str,
}

fn mods_preview<'a>(game: &'a str, package: &'a str) -> Result<ModPreview<'a>, FixtureError> {
    if game != "demo-game" {
        return Err(FixtureError::UnsupportedGame);
    }
    Ok(ModPreview { game, package })
}

#[test]
fn catalogue_trims_title() {
    assert_eq!(catalogue_title("  Jeu de test  "), Ok("Jeu de test"));
}

#[test]
fn catalogue_rejects_empty_title() {
    assert_eq!(catalogue_title("   "), Err(FixtureError::EmptyTitle));
}

#[test]
fn retro_accepts_nds_extension_in_uppercase() {
    assert_eq!(retro_system("exemple.NDS"), Ok(System::NintendoDs));
}

#[test]
fn retro_rejects_unsupported_extension() {
    assert_eq!(retro_system("exemple.txt"), Err(FixtureError::UnsupportedRom));
}

#[test]
fn radar_preserves_zero_price() {
    assert_eq!(radar_offer(Some(0)), Ok(Offer::PriceCents(0)));
}

#[test]
fn radar_signals_missing_price() {
    assert_eq!(radar_offer(None), Err(FixtureError::MissingPrice));
}

#[test]
fn mods_previews_supported_fixture() {
    assert_eq!(
        mods_preview("demo-game", "demo-mod"),
        Ok(ModPreview { game: "demo-game", package: "demo-mod" }),
    );
}

#[test]
fn mods_rejects_unsupported_game() {
    assert_eq!(
        mods_preview("other-game", "demo-mod"),
        Err(FixtureError::UnsupportedGame),
    );
}
