export interface CatalogGame {
  id: string;
  title: string;
  platform: string;
  playtime: string;
  size: string;
  playtimeHours: number;
  storageGb: number;
  installed: boolean;
  favorite: boolean;
  retro: boolean;
  collections: readonly string[];
}

export type CatalogFixtureState = "ready" | "empty" | "error" | "unavailable";

export interface CatalogFixture {
  state: CatalogFixtureState;
  games: readonly CatalogGame[];
}

export interface CatalogFilters {
  search?: string;
  platform?: string;
  installed?: boolean;
  favorite?: boolean;
  retro?: boolean;
  collection?: string;
}

const catalogEntries = [
  {
    id: "elden-ring", title: "Elden Ring", platform: "Steam", playtimeHours: 142,
    storageGb: 68.4, installed: true, favorite: true, collections: ["Souls-like & RPG"],
  },
  {
    id: "cyberpunk-2077", title: "Cyberpunk 2077", platform: "GOG", playtimeHours: 68,
    storageGb: 84.2, installed: true, favorite: false, collections: ["Souls-like & RPG"],
  },
  {
    id: "baldurs-gate-3", title: "Baldur's Gate 3", platform: "Steam", playtimeHours: 92,
    storageGb: 141, installed: true, favorite: false, collections: ["Souls-like & RPG"],
  },
  {
    id: "red-dead-2", title: "Red Dead 2", platform: "Epic", playtimeHours: 54,
    storageGb: 119, installed: false, favorite: false, collections: [],
  },
  {
    id: "counter-strike-2", title: "Counter-Strike 2", platform: "Steam", playtimeHours: 310,
    storageGb: 38.5, installed: true, favorite: false, collections: ["Compétitif 144 Hz"],
  },
  {
    id: "hades", title: "Hades", platform: "Indie", playtimeHours: 44,
    storageGb: 15.2, installed: true, favorite: true, collections: ["À terminer"],
  },
];

const formatNumber = new Intl.NumberFormat("fr-FR");
const games: readonly CatalogGame[] = catalogEntries.map((entry) => ({
  ...entry,
  playtime: `${formatNumber.format(entry.playtimeHours)} h`,
  size: `${formatNumber.format(entry.storageGb)} Go`,
  retro: false,
}));

export function getCatalogFixture(search: string): CatalogFixture {
  const state = new URLSearchParams(search).get("fixture");
  switch (state) {
    case "empty":
    case "error":
      return { state, games: [] };
    case "unavailable":
      return { state, games };
    default:
      return { state: "ready", games };
  }
}

function normalizeSearch(value: string) {
  return value.trim().normalize("NFD").replace(/\p{M}/gu, "").replace(/’/g, "'").toLowerCase();
}

export function filterCatalogGames(games: readonly CatalogGame[], filters: CatalogFilters = {}) {
  const search = normalizeSearch(filters.search ?? "");
  return games.filter((game) =>
    normalizeSearch(game.title).includes(search)
    && (!filters.platform || game.platform === filters.platform)
    && (filters.installed === undefined || game.installed === filters.installed)
    && (filters.favorite === undefined || game.favorite === filters.favorite)
    && (filters.retro === undefined || game.retro === filters.retro)
    && (!filters.collection || game.collections.includes(filters.collection))
  );
}

export function getCatalogPlatforms(games: readonly CatalogGame[]) {
  return [...new Set(games.map((game) => game.platform))];
}

export function getCatalogCollections(games: readonly CatalogGame[]) {
  return [...new Set(games.flatMap((game) => game.collections))];
}

export function getCatalogStats(games: readonly CatalogGame[]) {
  const stats = { total: games.length, installed: 0, favorites: 0, playtimeHours: 0, storageGb: 0 };
  for (const game of games) {
    stats.playtimeHours += game.playtimeHours;
    if (game.favorite) {
      stats.favorites += 1;
    }
    if (game.installed) {
      stats.installed += 1;
      stats.storageGb += game.storageGb;
    }
  }
  stats.storageGb = Math.round(stats.storageGb * 10) / 10;
  return stats;
}
