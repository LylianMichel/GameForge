# Cycle de tests des contrats

Les suites [Rust](../../crates/contracts/tests/contracts.rs) et [TypeScript](../../packages/contracts-ts/contracts.test.mjs) partagent une [fixture de manifestes](../fixtures/module-manifests.json). La suite couvre un manifeste v1 valide, les refus de format et de schéma, ainsi que l’identification canonique des jeux et des installations.

## Exécution locale

Installer les dépendances verrouillées avec `npm ci` depuis `apps/desktop`, puis lancer depuis la racine du dépôt avec PowerShell 7.

```powershell
pwsh -NoProfile -File scripts/Test-Contracts.ps1
```

La cible par défaut est `aarch64-pc-windows-msvc`. Sur un environnement x64 préparé, passer `-Architecture x64`. Le script enchaîne formatage, lint Rust, tests de contrats verrouillés, vérification TypeScript, tests Node et build frontend. Il s’arrête au premier échec et renvoie un code non nul. Il laisse le terminal appelant dans son dossier d’origine.

## Contrôle négatif isolé

Créer une copie temporaire sans hardlinks depuis la racine du dépôt, puis y ouvrir le SHA à vérifier.

```powershell
$revision = git rev-parse HEAD
$scratch = Join-Path ([System.IO.Path]::GetTempPath()) "gameforge-contracts-$([guid]::NewGuid())"
git clone --no-hardlinks --no-checkout . $scratch
git -C $scratch checkout --detach $revision
Set-Location $scratch
node --test --test-name-pattern '^manifest fixture: duplicate-capability$' packages/contracts-ts/contracts.test.mjs
$LASTEXITCODE
```

Le test sain doit renvoyer `0`. Dans la copie temporaire seulement, retirer le refus des capacités dupliquées dans `parseModuleManifest` et conserver les assertions du test. Rejouer la dernière commande Node et relever immédiatement `$LASTEXITCODE`. Le cas `manifest fixture: duplicate-capability` doit échouer avec un code non nul. Garder la modification hors de la branche et de la PR.

Joindre à la PR le SHA testé, les résultats du runner et du contrôle négatif, puis vérifier `git status --short` et `git diff --check` dans le checkout de travail. Ces preuves concernent les contrats et le cycle Git local.
