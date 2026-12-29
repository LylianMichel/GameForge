import assert from "node:assert/strict";
import test from "node:test";
import {
  filterCatalogGames,
  getCatalogCollections,
  getCatalogFixture,
  getCatalogPlatforms,
  getCatalogStats,
} from "../../apps/desktop/src/catalogFixtures.ts";

const { games } = getCatalogFixture("");
const ids = (entries) => entries.map(({ id }) => id);

test("les six cartes reprennent les métadonnées visibles dans la maquette", () => {
  assert.deepEqual(games.map(({ id, title, platform, playtime, size, installed }) =>
    [id, title, platform, playtime, size, installed]
  ), [
    ["elden-ring", "Elden Ring", "Steam", "142 h", "68,4 Go", true],
    ["cyberpunk-2077", "Cyberpunk 2077", "GOG", "68 h", "84,2 Go", true],
    ["baldurs-gate-3", "Baldur's Gate 3", "Steam", "92 h", "141 Go", true],
    ["red-dead-2", "Red Dead 2", "Epic", "54 h", "119 Go", false],
    ["counter-strike-2", "Counter-Strike 2", "Steam", "310 h", "38,5 Go", true],
    ["hades", "Hades", "Indie", "44 h", "15,2 Go", true],
  ]);
});

test("le paramètre de fixture reproduit chaque état et tolère les valeurs inconnues", () => {
  assert.deepEqual(getCatalogFixture("?fixture=empty"), { state: "empty", games: [] });
  assert.deepEqual(getCatalogFixture("?fixture=error"), { state: "error", games: [] });
  assert.deepEqual(getCatalogFixture("?fixture=unavailable"), { state: "unavailable", games });
  for (const search of ["", "?fixture=ready", "?fixture=unknown", "?other=empty", "?fixture=%"]) {
    assert.deepEqual(getCatalogFixture(search), { state: "ready", games });
  }
});

test("la recherche tolère casse, accents, espaces en bordure et apostrophe typographique", () => {
  assert.deepEqual(ids(filterCatalogGames(games, { search: "   BÁLDUR’S  " })), ["baldurs-gate-3"]);
  assert.deepEqual(filterCatalogGames(games, { search: "   " }), games);
  assert.deepEqual(filterCatalogGames(games, { search: "jeu inexistant" }), []);
});

test("les filtres se combinent et gèrent les sélections sans résultat", () => {
  assert.deepEqual(ids(filterCatalogGames(games, {
    platform: "Steam", installed: true, favorite: true, collection: "Souls-like & RPG",
  })), ["elden-ring"]);
  assert.deepEqual(ids(filterCatalogGames(games, { installed: false })), ["red-dead-2"]);
  assert.deepEqual(ids(filterCatalogGames(games, { platform: "Indie", favorite: true })), ["hades"]);
  assert.deepEqual(filterCatalogGames(games, { retro: false }), games);
  assert.deepEqual(filterCatalogGames(games, { retro: true }), []);
  assert.deepEqual(filterCatalogGames(games, { collection: "inconnue" }), []);
});

test("les options et les statistiques sont calculées sur les jeux représentés", () => {
  assert.deepEqual(getCatalogPlatforms(games), ["Steam", "GOG", "Epic", "Indie"]);
  assert.deepEqual(getCatalogCollections(games), ["Souls-like & RPG", "Compétitif 144 Hz", "À terminer"]);
  assert.deepEqual(getCatalogStats(games), {
    total: 6, installed: 5, favorites: 2, playtimeHours: 710, storageGb: 347.3,
  });
  assert.deepEqual(getCatalogStats(filterCatalogGames(games, { installed: false })), {
    total: 1, installed: 0, favorites: 0, playtimeHours: 54, storageGb: 0,
  });
  assert.deepEqual(getCatalogPlatforms([]), []);
  assert.deepEqual(getCatalogCollections([]), []);
  assert.deepEqual(getCatalogStats([]), {
    total: 0, installed: 0, favorites: 0, playtimeHours: 0, storageGb: 0,
  });
});
