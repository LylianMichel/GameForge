import { invoke } from '@tauri-apps/api/core'
import { useLayoutEffect, useRef, useState, type FormEvent } from 'react'
import { catalogError } from './catalog'

type Source = 'steam' | 'epic'
type Operation = { source: Source; kind: 'scan' | 'import' }

interface InventoryReport {
  games: { nativeId: string; title: string; installPath: string }[]
  status: 'complete' | 'partial' | 'unavailable'
  skippedEntries: number
  reportId?: string | null
}

interface ImportResult {
  added: number
  alreadyPresent: number
}

const reportStatus = {
  complete: 'Analyse terminée.',
  partial: 'Analyse partielle.',
  unavailable: 'Dossiers inaccessibles ou non reconnus.',
} satisfies Record<InventoryReport['status'], string>

function InventorySource({ source, label, manifestLabel, operation, setOperation, onImported }: {
  source: Source
  label: string
  manifestLabel: string
  operation: Operation | null
  setOperation: (operation: Operation | null) => void
  onImported: () => void
}) {
  const [report, setReport] = useState<InventoryReport>()
  const [result, setResult] = useState<ImportResult>()
  const [error, setError] = useState('')
  const pending = operation?.source === source ? operation.kind : undefined
  const canImport = report?.status !== 'unavailable' && !!report?.games.length && !!report.reportId

  function clearPreview() {
    setReport(undefined)
    setResult(undefined)
    setError('')
  }

  async function scan(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (operation) return

    const form = new FormData(event.currentTarget)
    const manifestRoot = String(form.get('manifestRoot') ?? '').trim()
    const installRoot = source === 'epic' ? String(form.get('installRoot') ?? '').trim() : null
    clearPreview()
    if (!manifestRoot || installRoot === '') {
      setError('Renseignez chacun des dossiers demandés.')
      return
    }

    setOperation({ source, kind: 'scan' })
    try {
      setReport(await invoke<InventoryReport>('inventory_scan', { source, manifestRoot, installRoot }))
    } catch {
      setError('Analyse impossible. Vérifiez les chemins absolus et les droits de lecture.')
    } finally {
      setOperation(null)
    }
  }

  async function importGames() {
    if (operation || !canImport || !report.reportId) return

    setOperation({ source, kind: 'import' })
    setError('')
    try {
      const imported = await invoke<ImportResult>('inventory_import', { source, reportId: report.reportId })
      setReport({ ...report, reportId: null })
      setResult(imported)
      onImported()
    } catch (error) {
      if (error === 'inventory_stale') {
        setReport(undefined)
        setError('Cet aperçu a expiré. Relancez l’analyse avant l’importation.')
      } else {
        setError(catalogError(error))
      }
    } finally {
      setOperation(null)
    }
  }

  return (
    <section className="catalog-form" aria-labelledby={`inventory-${source}`}>
      <h3 id={`inventory-${source}`} style={{ margin: 0 }}>{label}</h3>
      <form className="catalog-form" onSubmit={scan} onChange={clearPreview}>
        <label>{manifestLabel}
          <input name="manifestRoot" required disabled={!!operation} spellCheck={false} autoComplete="off" />
        </label>
        {source === 'epic' && <label>Dossier autorisé contenant vos jeux Epic
          <input name="installRoot" required disabled={!!operation} spellCheck={false} autoComplete="off" />
        </label>}
        <div className="dialog-actions">
          <button type="submit" className="outlined" disabled={!!operation}>Analyser {label}</button>
        </div>
      </form>
      {error && <p className="warning form-error" role="alert">{error}</p>}
      <div role="status">
        {pending === 'scan' && 'Analyse en cours…'}
        {pending === 'import' && 'Importation en cours…'}
        {report && <>
          {reportStatus[report.status]}
          {report.status !== 'unavailable' && (report.games.length === 0
            ? ' Aucune installation détectée.'
            : ` ${report.games.length} ${report.games.length === 1 ? 'installation détectée' : 'installations détectées'}.`)}
          {report.skippedEntries > 0 && ` Entrées ignorées : ${report.skippedEntries}.`}
        </>}
      </div>
      {!!report?.games.length && <ul style={{ margin: 0, paddingInlineStart: '20px' }}>
        {report.games.map(game => <li key={JSON.stringify([game.nativeId, game.installPath, game.title])}>
          <details>
            <summary>{game.title} · {game.nativeId}</summary>
            <dl className="game-details">
              <dt>Dossier d’installation</dt>
              <dd>{game.installPath}</dd>
            </dl>
          </details>
        </li>)}
      </ul>}
      {canImport && <div className="dialog-actions">
        <button type="button" className="outlined primary" disabled={!!operation} onClick={importGames}>
          Importer dans le catalogue
        </button>
      </div>}
      {result && <p role="status">
        {result.added} {result.added === 1 ? 'jeu ajouté' : 'jeux ajoutés'} au catalogue.
        {' '}{result.alreadyPresent} {result.alreadyPresent === 1 ? 'jeu déjà présent' : 'jeux déjà présents'}.
      </p>}
    </section>
  )
}

export function Inventory({ onClose, onImported }: { onClose: () => void; onImported: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null)
  const title = useRef<HTMLHeadingElement>(null)
  const [operation, setOperation] = useState<Operation | null>(null)

  useLayoutEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal()
    title.current?.focus({ preventScroll: true })
  }, [])

  return (
    <dialog ref={dialog} aria-labelledby="inventory-title" onClose={onClose}
      onCancel={event => { if (operation) event.preventDefault() }}>
      <div className="notice">
        <h2 id="inventory-title" ref={title} tabIndex={-1}>Inventaire local</h2>
        <p>Saisissez les chemins absolus des dossiers à analyser. L’aperçu lit les manifestes des titres installés.</p>
        <p>Le bouton d’importation ajoute les jeux détectés au catalogue local uniquement.</p>
        <InventorySource source="steam" label="Steam" manifestLabel="Dossier steamapps de la bibliothèque Steam"
          operation={operation} setOperation={setOperation} onImported={onImported} />
        <InventorySource source="epic" label="Epic Games" manifestLabel="Dossier Manifests d’Epic Games"
          operation={operation} setOperation={setOperation} onImported={onImported} />
        <form method="dialog" className="dialog-actions">
          <button className="outlined" disabled={!!operation}>Fermer</button>
        </form>
      </div>
    </dialog>
  )
}
