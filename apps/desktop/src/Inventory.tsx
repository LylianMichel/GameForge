import { invoke } from '@tauri-apps/api/core'
import { useLayoutEffect, useRef, useState, type FormEvent } from 'react'

type Source = 'steam' | 'epic'

interface InventoryReport {
  games: { nativeId: string; title: string; installPath: string }[]
  status: 'complete' | 'partial' | 'unavailable'
  skippedEntries: number
}

const reportStatus = {
  complete: 'Analyse terminée.',
  partial: 'Analyse partielle.',
  unavailable: 'Dossiers inaccessibles ou non reconnus.',
} satisfies Record<InventoryReport['status'], string>

function InventorySource({ source, label, manifestLabel }: {
  source: Source
  label: string
  manifestLabel: string
}) {
  const [report, setReport] = useState<InventoryReport>()
  const [pending, setPending] = useState(false)
  const [error, setError] = useState('')

  async function scan(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (pending) return

    const form = new FormData(event.currentTarget)
    const manifestRoot = String(form.get('manifestRoot') ?? '').trim()
    const installRoot = source === 'epic' ? String(form.get('installRoot') ?? '').trim() : null
    setReport(undefined)
    setError('')
    if (!manifestRoot || installRoot === '') {
      setError('Renseignez chacun des dossiers demandés.')
      return
    }

    setPending(true)
    try {
      setReport(await invoke<InventoryReport>('inventory_scan', { source, manifestRoot, installRoot }))
    } catch {
      setError('Analyse impossible. Vérifiez les chemins absolus et les droits de lecture.')
    } finally {
      setPending(false)
    }
  }

  return (
    <section className="catalog-form" aria-labelledby={`inventory-${source}`}>
      <h3 id={`inventory-${source}`} style={{ margin: 0 }}>{label}</h3>
      <form className="catalog-form" onSubmit={scan} onChange={() => { setReport(undefined); setError('') }}>
        <label>{manifestLabel}
          <input name="manifestRoot" required disabled={pending} spellCheck={false} autoComplete="off" />
        </label>
        {source === 'epic' && <label>Dossier autorisé contenant vos jeux Epic
          <input name="installRoot" required disabled={pending} spellCheck={false} autoComplete="off" />
        </label>}
        <div className="dialog-actions">
          <button type="submit" className="outlined" disabled={pending}>Analyser {label}</button>
        </div>
      </form>
      {error && <p className="warning form-error" role="alert">{error}</p>}
      <div role="status">
        {pending && 'Analyse en cours…'}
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
    </section>
  )
}

export function Inventory({ onClose }: { onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null)
  const title = useRef<HTMLHeadingElement>(null)

  useLayoutEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal()
    title.current?.focus({ preventScroll: true })
  }, [])

  return (
    <dialog ref={dialog} aria-labelledby="inventory-title" onClose={onClose}>
      <div className="notice">
        <h2 id="inventory-title" ref={title} tabIndex={-1}>Inventaire local</h2>
        <p>Saisissez les chemins absolus des dossiers à analyser. L’aperçu lit les manifestes des titres installés.</p>
        <InventorySource source="steam" label="Steam" manifestLabel="Dossier steamapps de la bibliothèque Steam" />
        <InventorySource source="epic" label="Epic Games" manifestLabel="Dossier Manifests d’Epic Games" />
        <form method="dialog" className="dialog-actions">
          <button className="outlined">Fermer</button>
        </form>
      </div>
    </dialog>
  )
}
