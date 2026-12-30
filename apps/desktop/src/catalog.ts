import { invoke, isTauri } from '@tauri-apps/api/core'

export interface CatalogInput {
  title: string
  executablePath: string
  steamAppId: number | null
}

export interface CatalogGame {
  id: string
  title: string
  steamAppId: number | null
  executablePath: string | null
  installPath: string | null
  source: 'manual' | 'steam' | 'epic'
  nativeId: string | null
}

export interface CatalogGroup {
  id: string
  entries: [CatalogGame, ...CatalogGame[]]
  titleCollision: boolean
}

export const isDesktop = isTauri

export const catalog = {
  list: () => invoke<CatalogGroup[]>('catalog_list'),
  create: (input: CatalogInput) => invoke<CatalogGame>('catalog_create', { input }),
  update: (id: string, input: CatalogInput) => invoke<CatalogGame>('catalog_update', { id, input }),
  delete: (id: string) => invoke<void>('catalog_delete', { id }),
  linkGroups: (keepId: string, otherId: string) => invoke<void>('catalog_link_groups', { keepId, otherId }),
  unlinkIdentity: (entryId: string) => invoke<void>('catalog_unlink_identity', { entryId }),
  relocate: (oldId: string, newId: string) => invoke<void>('catalog_relocate', { oldId, newId }),
  launch: (entryId: string) => invoke<'steam' | 'epic' | 'manual'>('launch_game', { entryId }),
}

export const platformLabels = { manual: 'Manuel', steam: 'Steam', epic: 'Epic Games' } as const

export function launchError(error: unknown): string {
  switch (error) {
    case 'invalid_target':
      return 'La cible enregistrée est invalide.'
    case 'not_installed':
      return 'L’installation enregistrée est introuvable.'
    case 'client_unavailable':
      return 'Le client de cette plateforme est introuvable. Vérifiez son installation.'
    case 'client_untrusted':
      return 'Le client de cette plateforme n’a pas pu être vérifié. Réinstallez-le depuis sa source officielle.'
    case 'access_denied':
      return 'Windows a refusé l’accès nécessaire au lancement.'
    case 'dispatch_failed':
      return 'Windows n’a pas pu transmettre la demande de lancement.'
    case 'unsupported_platform':
      return 'Le lancement de jeux est disponible sur Windows.'
    case 'not_found':
      return 'Cette entrée ne figure plus dans le catalogue.'
    case 'storage_error':
      return 'Impossible de lire le catalogue local. Réessayez.'
    case 'launch_busy':
      return 'Un lancement est déjà en cours. Réessayez dans un instant.'
    default:
      return 'Impossible de traiter la demande de lancement. Réessayez.'
  }
}

export function identityKey(game: CatalogGame): string {
  if (game.steamAppId != null) return `steam:${game.steamAppId}`
  if (game.source === 'steam') return `steam:${Number(game.nativeId)}`
  if (game.source === 'epic') return `epic:${game.nativeId}`
  return `manual:${game.id}`
}

export function catalogError(error: unknown): string {
  switch (error) {
    case 'invalid_title':
      return 'Saisissez un titre valide.'
    case 'invalid_path':
      return 'Saisissez un chemin absolu Windows vers un fichier .exe.'
    case 'invalid_steam_app_id':
      return 'Saisissez un identifiant Steam entier positif valide, ou laissez le champ vide.'
    case 'duplicate_path':
      return 'Un jeu utilise déjà ce chemin d’exécutable.'
    case 'identity_conflict':
      return 'Ces entrées ne permettent pas cette action d’identité.'
    case 'not_found':
      return 'Ce jeu ne figure plus dans le catalogue.'
    default:
      return 'Le catalogue local est momentanément inaccessible. Réessayez.'
  }
}
