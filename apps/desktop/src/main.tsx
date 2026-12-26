import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

function App() {
  return (
    <main>
      <h1>GameForge</h1>
      <p>Squelette de l’application de bureau.</p>
    </main>
  )
}

const root = document.getElementById('root')

if (!root) {
  throw new Error('Élément racine introuvable.')
}

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
