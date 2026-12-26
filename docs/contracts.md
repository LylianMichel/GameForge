# Contrats core et modules

Le manifeste v1 décrit un module avant son chargement. Sa validation ne donne aucun droit et ne lance aucune action. Le registre de modules et la vérification des droits aboutiront dans leurs tickets respectifs.

| Champ | Règle v1 |
|---|---|
| `schemaVersion` | Entier non négatif sur 32 bits. Seule la valeur 1 est prise en charge. |
| `id` | Identifiant ASCII qui commence par une lettre minuscule. Les chiffres sont ensuite autorisés. Points et tirets séparent des groupes non vides. |
| `version`, `minCoreVersion` | Trois segments décimaux canoniques, chacun entre 0 et 4 294 967 295. Les versions de prépublication ne font pas partie de cette première version. |
| `capabilities` | Liste de demandes distinctes parmi `catalog.read`, `launch.request`, `storage.read`, `storage.write` et `network.request`. Une liste vide est valide. |

Le parseur valide la version du schéma avant les champs propres à v1. Le schéma v1 refuse les propriétés inconnues. L’état d’installation et les capacités effectivement accordées ne sont pas des champs du manifeste. La compatibilité avec la version du core dépendra du registre.

`GameId` et `InstallationId` utilisent une représentation UUID canonique minuscule avec tirets. L’UUID nul est refusé. Ils désignent deux identités distinctes. Ni un nom de jeu, ni un chemin, ni une référence à un fournisseur ne sert directement d’identifiant interne.

Les codes de refus sont stables pour ce schéma : `invalid_manifest`, `unsupported_schema_version`, `invalid_module_id`, `invalid_version`, `unknown_capability` et `duplicate_capability`. La [fixture commune](../tests/fixtures/module-manifests.json) alimente les tests Rust et TypeScript. Elle illustre les données échangées et les erreurs attendues. Les tests ne chargent aucun module.

## Vérification locale

Depuis la racine du dépôt, après `npm ci` dans `apps/desktop`, exécuter les contrôles suivants sur le poste ARM64 préparé.

```powershell
cargo test --locked -p gameforge-contracts --target aarch64-pc-windows-msvc
npm.cmd --prefix packages/contracts-ts run typecheck
npm.cmd --prefix packages/contracts-ts test
```
