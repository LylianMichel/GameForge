import { useEffect, useLayoutEffect, useRef, useState, type FormEvent, type MouseEvent } from 'react'
import {
  filterCatalogGames, getCatalogCollections, getCatalogFixture, getCatalogPlatforms,
  getCatalogStats, type CatalogGame as FixtureGame,
} from './catalogFixtures'
import { catalog as localCatalog, catalogError, isDesktop, type CatalogGame } from './catalog'
import { Inventory } from './Inventory'
import { fixtureSteamAppId, officialCoverUrl } from './officialCovers'

const pages = [
  { id: 'home', title: 'Home', label: 'Accueil' },
  { id: 'library', title: 'My Library', label: 'Universal Game Library' },
  { id: 'performance', title: 'Performance', label: 'GameBoost' },
  { id: 'discover', title: 'Discover', label: 'GameRadar' },
  { id: 'retro', title: 'Retro Archive', label: 'Retro Archive' },
] as const
const themes = ['Midnight', 'Paper', 'OLED'] as const
const views = ['Poster Wall', 'Compact', 'Liste', 'Plateformes'] as const
const platformLabels = { manual: 'Manuel', steam: 'Steam', epic: 'Epic Games' } as const
const filters = [
  { name: 'Tous', criteria: {}, count: 'total' },
  { name: 'Installés', criteria: { installed: true }, count: 'installed' },
  { name: 'Favoris', criteria: { favorite: true }, count: 'favorites' },
  { name: 'Modernes', criteria: { retro: false }, count: null },
  { name: 'Rétro', criteria: { retro: true }, count: null },
] as const

type View = typeof views[number]
type Game = CatalogGame | FixtureGame
type Page = typeof pages[number]
type Preview = Game | 'add'
type DialogMode = 'details' | 'edit' | 'delete'

const fixtureQuery = new URLSearchParams(window.location.search).get('fixture')
const desktop = isDesktop()
const fixture = !desktop && ['ready', 'empty', 'error', 'unavailable'].some(name => name === fixtureQuery)
  ? getCatalogFixture(window.location.search)
  : undefined

function platformOf(game: Game) {
  return 'platform' in game ? game.platform : platformLabels[game.source]
}

function searchKey(value: string) {
  return value.trim().normalize('NFD').replace(/\p{M}/gu, '').replace(/’/g, "'").toLowerCase()
}

function Cover({ src }: { src?: string }) {
  const [failed, setFailed] = useState(false)
  if (!src || failed) return <span className="cover-fallback">Jaquette indisponible</span>
  return <img src={src} alt="" crossOrigin="anonymous" referrerPolicy="no-referrer"
    onError={() => setFailed(true)} />
}

function currentPage(fallback: Page) {
  return pages.find(page => page.id === window.location.hash.slice(1)) ?? fallback
}

function GameGrid({ games, view, open }: {
  games: readonly Game[]
  view: View
  open: (game: Game, event: MouseEvent<HTMLButtonElement>) => void
}) {
  if (view === 'Plateformes') {
    return [...new Set(games.map(platformOf))].map(platform => (
      <section key={platform}>
        <h2>{platform}</h2>
        <GameGrid games={games.filter(game => platformOf(game) === platform)} view="Liste" open={open} />
      </section>
    ))
  }
  return (
    <section className="games" data-view={view} aria-label="Jeux">
      {games.map(game => {
        const appId = 'steamAppId' in game ? game.steamAppId : fixtureSteamAppId(game.id)
        const cover = appId == null ? undefined : officialCoverUrl(appId)
        return (
        <article className="game" key={game.id}>
          <div className="poster">
            <Cover key={cover} src={cover} />
            {'installed' in game && <span className="badge" data-installed={game.installed}>
              {game.installed ? 'Installé' : 'Non installé'}
            </span>}
          </div>
          <h2><button onClick={event => open(game, event)}>{game.title}</button></h2>
          <p className="mono">{platformOf(game)}{'playtime' in game && ` • ${game.playtime} • ${game.size}`}</p>
        </article>
        )
      })}
    </section>
  )
}

export function App() {
  const [localGames, setLocalGames] = useState<CatalogGame[]>([])
  const [loadState, setLoadState] = useState<'loading' | 'ready' | 'error'>(desktop ? 'loading' : 'ready')
  const [loadAttempt, setLoadAttempt] = useState(0)
  const games = fixture?.games ?? localGames
  const state = fixture?.state ?? loadState
  const initialPage = state === 'unavailable' ? pages[2] : pages[1]
  const [page, setPage] = useState(() => currentPage(initialPage))
  const [theme, setTheme] = useState(0)
  const [view, setView] = useState<View>('Poster Wall')
  const [filter, setFilter] = useState<typeof filters[number]>(filters[0])
  const [collection, setCollection] = useState<string>()
  const [search, setSearch] = useState('')
  const [searching, setSearching] = useState(false)
  const [preview, setPreview] = useState<Preview>()
  const [inventoryOpen, setInventoryOpen] = useState(false)
  const [dialogMode, setDialogMode] = useState<DialogMode>('details')
  const [mutationError, setMutationError] = useState('')
  const [feedback, setFeedback] = useState('')
  const [pending, setPending] = useState(false)
  const dialog = useRef<HTMLDialogElement>(null)
  const dialogTitle = useRef<HTMLHeadingElement>(null)
  const trigger = useRef<HTMLButtonElement>(null)
  const inventoryTrigger = useRef<HTMLButtonElement>(null)
  const heading = useRef<HTMLHeadingElement>(null)
  const searchInput = useRef<HTMLInputElement>(null)
  const previous = useRef(page)
  const library = page.id === 'library'
  const catalog = library || page.id === 'home'
  const subset = filterCatalogGames(fixture?.games ?? [], { collection, search })
  const stats = getCatalogStats(subset)
  const visible = fixture
    ? filterCatalogGames(subset, filter.criteria)
    : localGames.filter(game => searchKey(game.title).includes(searchKey(search)))
  const catalogGame = preview && preview !== 'add' && 'source' in preview ? preview : undefined
  const manualGame = catalogGame?.source === 'manual' ? catalogGame : undefined
  const adding = preview === 'add'
  const editing = adding || dialogMode === 'edit'

  useEffect(() => {
    if (!desktop) return
    let active = true
    localCatalog.list().then(games => {
      if (!active) return
      setLocalGames(games)
      setLoadState('ready')
    }, () => {
      if (active) setLoadState('error')
    })
    return () => { active = false }
  }, [loadAttempt])

  useEffect(() => {
    function navigate() {
      setPage(currentPage(initialPage))
    }
    function shortcut(event: KeyboardEvent) {
      if (games.length && event.ctrlKey && event.key.toLowerCase() === 'k' && !dialog.current?.open && !inventoryOpen) {
        event.preventDefault()
        openSearch()
      }
    }
    window.addEventListener('hashchange', navigate)
    window.addEventListener('keydown', shortcut)
    return () => {
      window.removeEventListener('hashchange', navigate)
      window.removeEventListener('keydown', shortcut)
    }
  }, [initialPage, games.length, inventoryOpen])

  useLayoutEffect(() => {
    if (previous.current !== page) {
      previous.current = page
      heading.current?.focus({ preventScroll: true })
      heading.current?.closest('main')?.scrollTo(0, 0)
    }
    if (library && searching) searchInput.current?.focus()
  }, [page, library, searching])

  function openSearch() {
    window.location.hash = 'library'
    setSearching(true)
    searchInput.current?.focus()
  }

  function reset() {
    setCollection(undefined)
    setFilter(filters[0])
    setSearch('')
    setSearching(false)
  }

  function resetAndFocus() {
    reset()
    heading.current?.focus()
  }

  function closeSearch() {
    setSearch('')
    setSearching(false)
    heading.current?.focus({ preventScroll: true })
  }

  useLayoutEffect(() => {
    if (preview && !dialog.current?.open) dialog.current?.showModal()
    if (!preview) return
    if (editing) dialog.current?.querySelector<HTMLInputElement>('[name="title"]')?.focus()
    else dialogTitle.current?.focus()
  }, [preview, editing, dialogMode])

  function openPreview(game: Preview, event: MouseEvent<HTMLButtonElement>) {
    trigger.current = event.currentTarget
    setDialogMode('details')
    setMutationError('')
    setPreview(game)
  }

  function changeDialogMode(mode: DialogMode) {
    setMutationError('')
    setDialogMode(mode)
  }

  function onDialogClose() {
    setPreview(undefined)
    const target = trigger.current?.isConnected ? trigger.current : heading.current
    target?.focus({ preventScroll: true })
  }

  async function submitGame(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (!desktop || pending || (!adding && !manualGame)) return
    const form = new FormData(event.currentTarget)
    const steamId = String(form.get('steamAppId') ?? '').trim()
    const steamAppId = steamId ? Number(steamId) : null
    if (steamAppId !== null && (!/^\d+$/.test(steamId) || !Number.isInteger(steamAppId)
      || steamAppId < 1 || steamAppId > 4_294_967_295)) {
      setMutationError(catalogError('invalid_steam_app_id'))
      return
    }
    const input = {
      title: String(form.get('title') ?? ''),
      executablePath: String(form.get('executablePath') ?? ''),
      steamAppId,
    }
    setPending(true)
    setMutationError('')
    setFeedback('')
    try {
      const saved = manualGame ? await localCatalog.update(manualGame.id, input) : await localCatalog.create(input)
      setLocalGames(games => manualGame
        ? games.map(game => game.id === saved.id ? saved : game)
        : [...games, saved])
      setFeedback(manualGame ? 'Jeu modifié.' : 'Jeu ajouté.')
      dialog.current?.close()
    } catch (error) {
      setMutationError(catalogError(error))
    } finally {
      setPending(false)
    }
  }

  async function deleteGame() {
    if (!desktop || pending || !catalogGame) return
    setPending(true)
    setMutationError('')
    setFeedback('')
    try {
      await localCatalog.delete(catalogGame.id)
      setLocalGames(games => games.filter(game => game.id !== catalogGame.id))
      setFeedback('Jeu supprimé.')
      trigger.current = null
      dialog.current?.close()
    } catch (error) {
      setMutationError(catalogError(error))
    } finally {
      setPending(false)
    }
  }

  return (
    <div className="shell" data-theme={themes[theme]}>
      <header className="mono">
        <button className="emblem" onClick={() => setTheme((theme + 1) % themes.length)}
          aria-label={`Changer de thème (actuel : ${themes[theme]})`}
          title={`Thème ${themes[theme]} · Passer à ${themes[(theme + 1) % themes.length]}`}>GF</button>
        <button className="breadcrumb" disabled={!games.length} onClick={openSearch} aria-keyshortcuts="Control+k"
          aria-label="Rechercher dans la bibliothèque" title="Rechercher (Ctrl + K)">{page.label}</button>
        {fixture && state !== 'error' && <span className="warning">EA App hors ligne (cache local actif)</span>}
      </header>

      <aside>
        <nav aria-label="Navigation principale">
          <p className="mono">01 — PLAY</p>
          <div className="links">
            {pages.map(item => (
              <a key={item.id} href={`#${item.id}`} aria-current={page === item ? 'page' : undefined}
                onClick={item.id === 'library' ? reset : undefined}>{item.title}</a>
            ))}
          </div>
        </nav>

        {fixture && games.length > 0 && (
          <section className="collections" aria-label="Collections">
            <p className="mono">COLLECTIONS</p>
            {getCatalogCollections(fixture.games).map(name => (
              <button key={name} aria-pressed={library && collection === name} onClick={() => {
                reset()
                if (!library || collection !== name) setCollection(name)
                window.location.hash = 'library'
              }}>
                {name}<span className="mono">{filterCatalogGames(fixture.games, { collection: name }).length}</span>
              </button>
            ))}
          </section>
        )}
        {(fixture || desktop) && <button className="outlined add"
          disabled={desktop && loadState !== 'ready'}
          onClick={event => openPreview('add', event)}>+ Ajouter jeu manuel</button>}
        {desktop && <button className="outlined" ref={inventoryTrigger} aria-haspopup="dialog"
          onClick={() => setInventoryOpen(true)}>Inventaire local</button>}
      </aside>

      <main aria-labelledby="page-title">
        <div className="page-header">
          <div>
            <p className="mono eyebrow">
              {catalog && state !== 'error' && state !== 'loading'
                ? fixture
                  ? `${games.length} titres unifiés • ${getCatalogPlatforms(fixture.games).length} sources`
                  : 'Catalogue local'
                : page.label}
            </p>
            <h1 id="page-title" tabIndex={-1} ref={heading}>
              {library ? 'Bibliothèque Universelle' : page.title}
            </h1>
          </div>
          {library && games.length > 0 && (
            <div className="views" role="group" aria-label="Affichage">
              {views.map(name => (
                <button key={name} className="outlined" aria-pressed={view === name}
                  onClick={() => setView(name)}>{name}</button>
              ))}
            </div>
          )}
        </div>

        {feedback && <p role="status">{feedback}</p>}
        {!fixture && !desktop && catalog && <p>L’application de bureau est nécessaire pour gérer le catalogue local.</p>}
        {!catalog ? (
          <section className="notice">
            <h2>{page.label} indisponible</h2>
            <p>La bibliothèque reste accessible.</p>
            <button className="outlined" onClick={() => { window.location.hash = 'library' }}>
              Retour à la bibliothèque
            </button>
          </section>
        ) : state === 'loading' ? (
          <p role="status">Lecture du catalogue local…</p>
        ) : state === 'error' ? (
          <section className="notice">
            <p role="alert">{fixture ? 'Erreur de lecture du catalogue de démonstration.' : catalogError('storage_error')}</p>
            {desktop && <button className="outlined" onClick={() => {
              setLoadState('loading')
              setLoadAttempt(attempt => attempt + 1)
              heading.current?.focus()
            }}>Réessayer</button>}
          </section>
        ) : games.length === 0 ? (
          <p role="status">{fixture
            ? 'Bibliothèque vide. Aucun jeu dans le catalogue de démonstration.'
            : 'Bibliothèque vide.'}</p>
        ) : !library ? (
          <section className="notice">
            <h2>{fixture ? 'Favoris' : 'Jeux du catalogue'}</h2>
            <GameGrid games={fixture ? filterCatalogGames(fixture.games, { favorite: true }) : localGames}
              view="Poster Wall" open={openPreview} />
            <a className="outlined" href="#library" onClick={reset}>Voir la bibliothèque</a>
          </section>
        ) : (
          <>
            {(searching || collection) && (
              <div className="toolbar">
                {collection && <button className="outlined" onClick={() => { setCollection(undefined); heading.current?.focus() }}>
                  {collection} ×
                </button>}
                {searching && (
                  <input ref={searchInput} type="search" aria-label="Rechercher un jeu"
                    placeholder="Rechercher un jeu" value={search}
                    onChange={event => setSearch(event.target.value)}
                    onKeyDown={event => { if (event.key === 'Escape') closeSearch() }} />
                )}
                <button className="outlined" onClick={resetAndFocus}>Réinitialiser</button>
              </div>
            )}
            <div className="toolbar mono">
              <div className="filters" role="group" aria-label="Filtres">
                {(fixture ? filters : [filters[0]]).map(item => (
                  <button key={item.name} aria-pressed={item === filter} onClick={() => setFilter(item)}>
                    {item.name}{item.count && ` (${fixture ? stats[item.count] : visible.length})`}
                  </button>
                ))}
              </div>
              {fixture && <span>{stats.storageGb.toLocaleString('fr-FR')} Go sur disque</span>}
            </div>
            {visible.length > 0 ? <GameGrid games={visible} view={view} open={openPreview} /> : (
              <section className="notice">
                <p role="status">Aucun jeu ne correspond aux filtres.</p>
                <button className="outlined" onClick={resetAndFocus}>Afficher tous les jeux</button>
              </section>
            )}
          </>
        )}
      </main>

      <footer className="mono">
        <span>{state === 'error' ? 'Catalogue indisponible' : state === 'loading' ? 'Lecture du catalogue…'
          : `${games.length} ${games.length === 1 ? 'jeu' : 'jeux'}`}
          {(fixture || desktop) && <span className="offline"> • Mode hors ligne pris en charge</span>}
        </span>
        <span>{fixture ? 'Données de démonstration (simulées)' : desktop ? 'Catalogue local' : 'Aperçu web'}</span>
      </footer>

      {inventoryOpen && <Inventory onImported={() => {
        setLoadState('loading')
        setLoadAttempt(attempt => attempt + 1)
      }} onClose={() => {
        setInventoryOpen(false)
        inventoryTrigger.current?.focus({ preventScroll: true })
      }} />}

      <dialog ref={dialog} aria-labelledby="preview-title" onClose={onDialogClose}
        onCancel={event => { if (pending) event.preventDefault() }}>
        {preview && (
          <div className="notice">
            <h2 id="preview-title" ref={dialogTitle} tabIndex={-1}>{adding ? 'Ajouter jeu manuel'
              : dialogMode === 'edit' ? 'Modifier le jeu'
              : dialogMode === 'delete' ? 'Supprimer le jeu'
              : preview.title}</h2>
            {editing && desktop ? (
              <form className="catalog-form" onSubmit={submitGame}>
                <label>Titre
                  <input name="title" defaultValue={manualGame?.title} required disabled={pending} />
                </label>
                <label>Chemin de l’exécutable
                  <input name="executablePath" defaultValue={manualGame?.executablePath ?? ''}
                    required disabled={pending} spellCheck={false} />
                </label>
                <label>Identifiant Steam (facultatif)
                  <input name="steamAppId" defaultValue={manualGame?.steamAppId ?? ''}
                    inputMode="numeric" disabled={pending} aria-describedby="steam-help" />
                </label>
                <p id="steam-help">Utilisé pour afficher la jaquette officielle.</p>
                {mutationError && <p className="warning form-error" role="alert">{mutationError}</p>}
                <div className="dialog-actions">
                  <button className="outlined primary" type="submit"
                    disabled={pending}>{pending ? 'Enregistrement…' : adding ? 'Ajouter' : 'Enregistrer'}</button>
                  <button className="outlined" type="button" disabled={pending} onClick={() =>
                    adding ? dialog.current?.close() : changeDialogMode('details')}>Annuler</button>
                </div>
              </form>
            ) : dialogMode === 'delete' && catalogGame ? (
              <>
                <p>Supprimer « {catalogGame.title} » du catalogue ?</p>
                {mutationError && <p className="warning form-error" role="alert">{mutationError}</p>}
                <div className="dialog-actions">
                  <button className="outlined" disabled={pending} onClick={() => changeDialogMode('details')}>
                    Annuler
                  </button>
                  <button className="outlined destructive" disabled={pending} onClick={deleteGame}>
                    {pending ? 'Suppression…' : 'Confirmer la suppression'}
                  </button>
                </div>
              </>
            ) : preview === 'add' ? (
              <p>L’ajout manuel est indisponible dans cette démonstration.</p>
            ) : 'platform' in preview ? (
              <>
                <p>{preview.platform} • {preview.playtime} • {preview.size}</p>
                <p>Jeu simulé · Lancement indisponible</p>
              </>
            ) : (
              <>
                <p>{platformOf(preview)}</p>
                <dl className="game-details">
                  {preview.executablePath && <>
                    <dt>Chemin de l’exécutable</dt>
                    <dd>{preview.executablePath}</dd>
                  </>}
                  {preview.installPath && <>
                    <dt>Dossier d’installation</dt>
                    <dd>{preview.installPath}</dd>
                  </>}
                  {preview.nativeId != null && <>
                    <dt>Identifiant {platformOf(preview)}</dt>
                    <dd>{preview.nativeId}</dd>
                  </>}
                  {preview.nativeId == null && preview.steamAppId != null && <>
                    <dt>Identifiant Steam</dt>
                    <dd>{preview.steamAppId}</dd>
                  </>}
                </dl>
                <div className="dialog-actions">
                  {manualGame && <button className="outlined" onClick={() => changeDialogMode('edit')}>Modifier</button>}
                  <button className="outlined destructive" onClick={() => changeDialogMode('delete')}>Supprimer</button>
                </div>
              </>
            )}
            {(!desktop || dialogMode === 'details' && !adding) &&
              <button className="outlined" onClick={() => dialog.current?.close()}>Fermer</button>}
          </div>
        )}
      </dialog>
    </div>
  )
}
