# Exercices locaux GameForge Ultimate

Ces exercices utilisent des valeurs fictives en mémoire. Ils n’accèdent ni aux jeux, ni aux archives, ni au réseau. Rust seul suffit.

Depuis la racine du dépôt, sur le poste ARM64 préparé dans [le relevé d’outillage](../docs/setup.md) :

```powershell
$fixtureDir = Join-Path ([System.IO.Path]::GetTempPath()) "gameforge-exercices-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $fixtureDir | Out-Null
$runner = Join-Path $fixtureDir 'gameforge-exercices.exe'
rustc --edition 2021 --test exercises/fixtures.rs -o $runner
if ($LASTEXITCODE -ne 0) { throw 'Compilation des exercices échouée' }
& $runner
if ($LASTEXITCODE -ne 0) { throw 'Un exercice a échoué' }
```

Résultat attendu : huit tests réussis.

| Exercice | Entrée valide et résultat | Entrée invalide et erreur attendue |
|---|---|---|
| Catalogue | `"  Jeu de test  "` donne `"Jeu de test"`. | Un titre composé d’espaces donne `EmptyTitle`. |
| Retro | `"exemple.NDS"` donne `System::NintendoDs`. | `"exemple.txt"` donne `UnsupportedRom`. |
| Radar | Le montant `Some(0)` donne `Offer::PriceCents(0)`. | Une offre sans montant donne `MissingPrice`, que l’interface peut afficher comme indisponible. |
| Mods | Le jeu fictif `demo-game` donne un aperçu pour l’identifiant de mod `demo-mod`. | `other-game` donne `UnsupportedGame` avant tout plan valide. |

## Retour à joindre au ticket #4

Après avoir exécuté les tests, explique pourquoi un titre constitué d’espaces est rejeté, ce que l’extension NDS permet de déduire, comment le code distingue un prix nul d’un montant indisponible et à quel moment le jeu non pris en charge est refusé. Pour un cas, change l’entrée fictive, annonce le résultat attendu, puis rejoue le test et compare le résultat.

La détection par extension et l’aperçu Mods sont des règles de fixture. Les adaptateurs de production et leurs recettes sont traités dans leurs tickets respectifs.
