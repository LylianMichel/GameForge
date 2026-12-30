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

export const isDesktop = isTauri

export const catalog = {
  list: () => invoke<CatalogGame[]>('catalog_list'),
  create: (input: CatalogInput) => invoke<CatalogGame>('catalog_create', { input }),
  update: (id: string, input: CatalogInput) => invoke<CatalogGame>('catalog_update', { id, input }),
  delete: (id: string) => invoke<void>('catalog_delete', { id }),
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
    case 'not_found':
      return 'Ce jeu ne figure plus dans le catalogue.'
    default:
      return 'Le catalogue local est momentanément inaccessible. Réessayez.'
  }
}
