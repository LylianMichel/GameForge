const fixtureAppIds = new Map([
  ['elden-ring', 1245620],
  ['cyberpunk-2077', 1091500],
  ['baldurs-gate-3', 1086940],
  ['red-dead-2', 1174180],
  ['counter-strike-2', 730],
  ['hades', 1145360],
])

export function fixtureSteamAppId(id: string): number | undefined {
  return fixtureAppIds.get(id)
}

export function officialCoverUrl(appId: number): string | undefined {
  if (!Number.isInteger(appId) || appId <= 0 || appId > 0xffff_ffff) {
    return undefined
  }
  return `https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/${appId}/library_600x900.jpg`
}
