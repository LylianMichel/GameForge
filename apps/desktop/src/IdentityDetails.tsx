import { useState, type FormEvent } from 'react'
import { identityKey, platformLabels, type CatalogGame, type CatalogGroup } from './catalog'

export type LaunchState = { entryId: string } & (
  { kind: 'pending' }
  | { kind: 'status'; message: string }
  | { kind: 'error'; message: string; repair: boolean }
)

function platformIdentity(game: CatalogGame) {
  const platform = platformLabels[game.source]
  if (game.nativeId != null) return `${platform} (${game.nativeId})`
  if (game.steamAppId != null) return `${platform} (Steam ${game.steamAppId})`
  return platform
}

function describeGroup(group: CatalogGroup) {
  const identities = group.entries.map(game => game.source === 'manual' && game.executablePath
    ? `${platformIdentity(game)} · ${game.executablePath}`
    : platformIdentity(game))
  return `${group.entries[0].title} — ${[...new Set(identities)].join(' / ')}`
}

function submitsId(event: FormEvent<HTMLFormElement>, name: string) {
  event.preventDefault()
  return String(new FormData(event.currentTarget).get(name) ?? '')
}

function relocationTargets(entries: CatalogGame[], old: CatalogGame) {
  const key = identityKey(old)
  return entries.filter(game => game.source === old.source && identityKey(game) === key
    && game.installPath !== old.installPath)
}

function uniqueImportedLocations(entries: CatalogGame[]) {
  const known = new Set<string>()
  return entries.filter(game => {
    if (game.source === 'manual' || game.nativeId == null || !game.installPath) return false
    const key = JSON.stringify([identityKey(game), game.installPath])
    if (known.has(key)) return false
    known.add(key)
    return true
  })
}

function Relocation({ entries, pending, relocate }: {
  entries: CatalogGame[]
  pending: boolean
  relocate: (oldId: string, newId: string) => void
}) {
  const imported = uniqueImportedLocations(entries)
  const origins = imported.filter(game => relocationTargets(imported, game).length > 0)
  const [oldId, setOldId] = useState('')
  const old = origins.find(game => game.id === oldId)
  const destinations = old ? relocationTargets(imported, old) : []
  if (origins.length === 0) return null

  return (
    <details>
      <summary>Remplacer un chemin d’installation</summary>
      <form className="catalog-form" onSubmit={event => {
        const newId = submitsId(event, 'newId')
        if (old && destinations.some(game => game.id === newId)) relocate(old.id, newId)
      }}>
        <p>Le nouveau chemin remplacera l’ancien dans le catalogue. Les fichiers des deux dossiers restent sur disque.</p>
        <label>Ancien dossier
          <select className="outlined" value={oldId} required disabled={pending}
            onChange={event => setOldId(event.target.value)}>
            <option value="">Choisir l’ancien dossier</option>
            {origins.map(game => <option key={game.id} value={game.id}>
              {platformIdentity(game)} — {game.installPath}
            </option>)}
          </select>
        </label>
        <label>Nouveau dossier
          <select key={oldId} className="outlined" name="newId" defaultValue="" required disabled={pending || !old}>
            <option value="">Choisir le nouveau dossier</option>
            {destinations.map(game => <option key={game.id} value={game.id}>{game.installPath}</option>)}
          </select>
        </label>
        <div className="dialog-actions">
          <button type="submit" className="outlined" disabled={pending || !old}>Remplacer le chemin</button>
        </div>
      </form>
    </details>
  )
}

export function IdentityDetails({
  group, groups, pending, launchState, launch, openInventory, edit, remove, link, unlink, relocate,
}: {
  group: CatalogGroup
  groups: CatalogGroup[]
  pending: boolean
  launchState: LaunchState | undefined
  launch: (entryId: string) => void
  openInventory: () => void
  edit: (game: CatalogGame) => void
  remove: (game: CatalogGame) => void
  link: (keepId: string, otherId: string) => void
  unlink: (entryId: string) => void
  relocate: (oldId: string, newId: string) => void
}) {
  const canUnlink = new Set(group.entries.map(identityKey)).size > 1
  const candidates = groups.filter(other => other.id !== group.id)
  const unlinkableKeys = new Set<string>()

  return (
    <>
      {group.titleCollision && <p className="warning form-error">Un autre jeu du catalogue porte le même nom.</p>}
      {canUnlink && <p>Dissocier un identifiant crée une fiche séparée pour toutes ses entrées.</p>}
      {group.entries.map(game => {
        const key = identityKey(game)
        const canUnlinkEntry = canUnlink && !unlinkableKeys.has(key)
        const status = launchState?.entryId === game.id ? launchState : undefined
        const manual = game.source === 'manual'
        const launchLabel = manual ? 'Lancer l’exécutable' : `Lancer via le client ${platformLabels[game.source]}`
        unlinkableKeys.add(key)
        return (
          <section className="notice" key={game.id} aria-label={`${game.title} — ${platformIdentity(game)}`}>
            <div>
              <p><strong>{game.title}</strong></p>
              <p>{platformIdentity(game)}</p>
            </div>
            <dl className="game-details">
              {game.executablePath && <>
                <dt>Chemin de l’exécutable</dt>
                <dd>{game.executablePath}</dd>
              </>}
              {game.installPath && <>
                <dt>Dossier d’installation</dt>
                <dd>{game.installPath}</dd>
              </>}
            </dl>
            {manual && <p id={`launch-help-${game.id}`}>Windows affiche une confirmation avant d’ouvrir l’exécutable.</p>}
            <div className="dialog-actions">
              <button className="outlined primary" disabled={pending}
                aria-describedby={manual ? `launch-help-${game.id}` : undefined}
                onClick={() => launch(game.id)}>{launchLabel}</button>
              {manual && <button className="outlined" disabled={pending}
                onClick={() => edit(game)}>{status?.kind === 'error' && status.repair
                  ? 'Corriger le chemin de l’exécutable' : 'Modifier'}</button>}
              <button className="outlined destructive" disabled={pending} onClick={() => remove(game)}>Supprimer</button>
              {canUnlinkEntry && <button className="outlined" disabled={pending}
                onClick={() => unlink(game.id)}>Dissocier cet identifiant</button>}
            </div>
            <div role="status">{status?.kind === 'pending'
              ? manual ? 'Vérification de l’exécutable et confirmation…' : 'Envoi de la demande au client…'
              : status?.kind === 'status' ? status.message : ''}</div>
            {status?.kind === 'error' && <p className="warning form-error" role="alert">{status.message}</p>}
            {!manual && status?.kind === 'error' && status.repair && <>
              <p>Analysez à nouveau les installations et importez l’entrée mise à jour. Si le jeu a été déplacé, utilisez ensuite « Remplacer un chemin d’installation » dans la fiche.</p>
              <div className="dialog-actions">
                <button className="outlined" disabled={pending} onClick={openInventory}>Ouvrir l’inventaire local</button>
              </div>
            </>}
          </section>
        )
      })}
      {candidates.length > 0 && (
        <details>
          <summary>Associer à un autre jeu</summary>
          <form className="catalog-form" onSubmit={event => {
            const otherId = submitsId(event, 'otherId')
            if (candidates.some(other => other.id === otherId)) link(group.id, otherId)
          }}>
            <label>Jeu à associer
              <select className="outlined" name="otherId" defaultValue="" required disabled={pending}>
                <option value="">Choisir un jeu</option>
                {candidates.map(other => <option key={other.id} value={other.id}>{describeGroup(other)}</option>)}
              </select>
            </label>
            <div className="dialog-actions">
              <button type="submit" className="outlined" disabled={pending}>Associer les deux jeux</button>
            </div>
          </form>
        </details>
      )}
      <Relocation entries={group.entries} pending={pending} relocate={relocate} />
    </>
  )
}
