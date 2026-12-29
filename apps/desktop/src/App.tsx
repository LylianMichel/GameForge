import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import {
  filterCatalogGames, getCatalogCollections, getCatalogFixture, getCatalogPlatforms,
  getCatalogStats, type CatalogGame,
} from './catalogFixtures'

const pages = [
  { id: 'home', title: 'Home', label: 'Accueil' },
  { id: 'library', title: 'My Library', label: 'Universal Game Library' },
  { id: 'performance', title: 'Performance', label: 'GameBoost' },
  { id: 'discover', title: 'Discover', label: 'GameRadar' },
  { id: 'retro', title: 'Retro Archive', label: 'Retro Archive' },
] as const
const themes = ['Midnight', 'Paper', 'OLED'] as const
const views = ['Poster Wall', 'Compact', 'Liste', 'Plateformes'] as const
const filters = [
  { name: 'Tous', criteria: {}, count: 'total' },
  { name: 'Installés', criteria: { installed: true }, count: 'installed' },
  { name: 'Favoris', criteria: { favorite: true }, count: 'favorites' },
  { name: 'Modernes', criteria: { retro: false }, count: null },
  { name: 'Rétro', criteria: { retro: true }, count: null },
] as const

type View = typeof views[number]
type Games = readonly CatalogGame[]
type Page = typeof pages[number]
type Preview = CatalogGame | 'add'

function currentPage(fallback: Page) {
  return pages.find(page => page.id === window.location.hash.slice(1)) ?? fallback
}

function GameGrid({ games, view, open }: {
  games: Games
  view: View
  open: (game: CatalogGame) => void
}) {
  if (view === 'Plateformes') {
    return getCatalogPlatforms(games).map(platform => (
      <section key={platform}>
        <h2>{platform}</h2>
        <GameGrid games={filterCatalogGames(games, { platform })} view="Liste" open={open} />
      </section>
    ))
  }
  return (
    <section className="games" data-view={view} aria-label="Jeux">
      {games.map(game => (
        <article className="game" key={game.id}>
          <div className="poster">
            <img src={`/covers/${game.id}.webp`} alt="" />
            <span className="badge" data-installed={game.installed}>
              {game.installed ? 'Installé' : 'Non installé'}
            </span>
          </div>
          <h2><button onClick={() => open(game)}>{game.title}</button></h2>
          <p className="mono">{game.platform} • {game.playtime} • {game.size}</p>
        </article>
      ))}
    </section>
  )
}

export function App() {
  const { games, state } = getCatalogFixture(window.location.search)
  const initialPage = state === 'unavailable' ? pages[2] : pages[1]
  const [page, setPage] = useState(() => currentPage(initialPage))
  const [theme, setTheme] = useState(0)
  const [view, setView] = useState<View>('Poster Wall')
  const [filter, setFilter] = useState<typeof filters[number]>(filters[0])
  const [collection, setCollection] = useState<string>()
  const [search, setSearch] = useState('')
  const [searching, setSearching] = useState(false)
  const [preview, setPreview] = useState<Preview>()
  const dialog = useRef<HTMLDialogElement>(null)
  const heading = useRef<HTMLHeadingElement>(null)
  const searchInput = useRef<HTMLInputElement>(null)
  const previous = useRef(page)
  const library = page.id === 'library'
  const catalog = library || page.id === 'home'
  const subset = filterCatalogGames(games, { collection, search })
  const stats = getCatalogStats(subset)
  const visible = filterCatalogGames(subset, filter.criteria)

  useEffect(() => {
    function navigate() {
      setPage(currentPage(initialPage))
    }
    function shortcut(event: KeyboardEvent) {
      if (games.length && event.ctrlKey && event.key.toLowerCase() === 'k' && !dialog.current?.open) {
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
  }, [initialPage, games.length])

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
    if (preview) dialog.current?.showModal()
  }, [preview])

  return (
    <div className="shell" data-theme={themes[theme]}>
      <header className="mono">
        <button className="emblem" onClick={() => setTheme((theme + 1) % themes.length)}
          aria-label={`Changer de thème (actuel : ${themes[theme]})`}
          title={`Thème ${themes[theme]} · Passer à ${themes[(theme + 1) % themes.length]}`}>GF</button>
        <button className="breadcrumb" disabled={!games.length} onClick={openSearch} aria-keyshortcuts="Control+k"
          aria-label="Rechercher dans la bibliothèque" title="Rechercher (Ctrl + K)">{page.label}</button>
        {state !== 'error' && <span className="warning">EA App hors ligne (cache local actif)</span>}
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

        {games.length > 0 && (
          <section className="collections" aria-label="Collections">
            <p className="mono">COLLECTIONS</p>
            {getCatalogCollections(games).map(name => (
              <button key={name} aria-pressed={library && collection === name} onClick={() => {
                reset()
                if (!library || collection !== name) setCollection(name)
                window.location.hash = 'library'
              }}>
                {name}<span className="mono">{filterCatalogGames(games, { collection: name }).length}</span>
              </button>
            ))}
          </section>
        )}
        <button className="outlined add" onClick={() => setPreview('add')}>+ Ajouter jeu manuel</button>
      </aside>

      <main aria-labelledby="page-title">
        <div className="page-header">
          <div>
            <p className="mono eyebrow">
              {catalog && state !== 'error'
                ? `${games.length} titres unifiés • ${getCatalogPlatforms(games).length} sources`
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

        {!catalog ? (
          <section className="notice">
            <h2>{page.label} indisponible</h2>
            <p>Ce module est indisponible dans cette démonstration. La bibliothèque reste accessible.</p>
            <button className="outlined" onClick={() => { window.location.hash = 'library' }}>
              Retour à la bibliothèque
            </button>
          </section>
        ) : state === 'error' ? (
          <p role="alert">Erreur de lecture du catalogue de démonstration.</p>
        ) : games.length === 0 ? (
          <p role="status">Bibliothèque vide. Aucun jeu dans le catalogue de démonstration.</p>
        ) : !library ? (
          <section className="notice">
            <h2>Favoris</h2>
            <GameGrid games={filterCatalogGames(games, { favorite: true })} view="Poster Wall" open={setPreview} />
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
                {filters.map(item => (
                  <button key={item.name} aria-pressed={item === filter} onClick={() => setFilter(item)}>
                    {item.name}{item.count && ` (${stats[item.count]})`}
                  </button>
                ))}
              </div>
              <span>{stats.storageGb.toLocaleString('fr-FR')} Go sur disque</span>
            </div>
            {visible.length > 0 ? <GameGrid games={visible} view={view} open={setPreview} /> : (
              <section className="notice">
                <p role="status">Aucun jeu ne correspond aux filtres.</p>
                <button className="outlined" onClick={resetAndFocus}>Afficher tous les jeux</button>
              </section>
            )}
          </>
        )}
      </main>

      <footer className="mono">
        <span>{state === 'error' ? 'Catalogue indisponible' : `${games.length} jeux indexés`}
          <span className="offline"> • Mode hors ligne pris en charge</span>
        </span>
        <span>Données de démonstration (simulées)</span>
      </footer>

      <dialog ref={dialog} aria-labelledby="preview-title" onClose={() => setPreview(undefined)}>
        {preview && (
          <div className="notice">
            <h2 id="preview-title">{preview === 'add' ? 'Ajouter jeu manuel' : preview.title}</h2>
            {preview === 'add' ? (
              <p>L’ajout manuel est indisponible dans cette démonstration.</p>
            ) : (
              <>
                <p>{preview.platform} • {preview.playtime} • {preview.size}</p>
                <p>Jeu simulé · Lancement indisponible</p>
              </>
            )}
            <button className="outlined" onClick={() => dialog.current?.close()}>Fermer</button>
          </div>
        )}
      </dialog>
    </div>
  )
}
