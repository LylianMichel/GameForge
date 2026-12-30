# GameForge Ultimate

GameForge Ultimate est un projet de bibliothèque locale de jeux pour Windows 11. Le socle prévoit le catalogue, le lancement via les clients officiels et le suivi de sessions. Retro, Radar et Mods sont des modules optionnels.

Le shell PLAYVERSE utilise React et TypeScript dans Tauri 2. La bibliothèque démarre vide et charge le catalogue SQLite du poste en mode bureau. Le cœur natif, les contrats et la validation des installations sont en Rust.

- [Périmètre et parcours de référence](docs/objectif.md)
- [Outillage Windows ARM64 et préparation x64](docs/setup.md)
- [Exercices sur fixtures](exercises/README.md)

## Démarrage local

Depuis `apps/desktop`, installer les dépendances frontend avec `npm ci`. Lancer `npm run dev` pour ouvrir la démo dans un navigateur à l’adresse `http://localhost:1420`, ou `npm run tauri dev` pour ouvrir la fenêtre native avec les prérequis Tauri installés.

En mode bureau, ouvrir **Ajouter jeu manuel** et saisir le chemin absolu local de l’exécutable installé. L’application vérifie le chemin, enregistre le titre et conserve ses références après redémarrage. Modifier ou retirer une fiche ne modifie pas les fichiers du jeu et n’exécute aucun fichier. Les dossiers réseau, liens et points de réanalyse sont refusés. L’inventaire par client suit dans U-GAME-012.

La direction artistique reprend l’écran « Bibliothèque Universelle » de l’export Stitch PLAYVERSE. Les polices Space Grotesk, Inter et JetBrains Mono sont intégrées localement via Fontsource sous licence SIL OFL 1.1. Si un AppID Steam explicite est renseigné, la jaquette officielle est affichée depuis le CDN public de Steam, sans compte ni copie des images dans le dépôt. Si l’image est absente ou inaccessible, le catalogue indique que la jaquette est indisponible. Un AppID décrit la jaquette à présenter et ne prouve ni achat ni installation via Steam.

En mode web, ajouter `?fixture=ready`, `?fixture=empty`, `?fixture=error` ou `?fixture=unavailable` pour inspecter les états de recette en lecture seule. Les démonstrations ne sont pas injectées dans le catalogue bureau. Depuis la racine, `node --test tests/catalog-shell/catalogFixtures.test.mjs` vérifie les cas synthétiques et `cargo test --locked -p gameforge-core` vérifie le catalogue sur des fichiers temporaires.

Construire le frontend avec `npm run build` depuis `apps/desktop`. Ensuite, depuis la racine, vérifier le workspace Rust avec `cargo check --workspace --locked --target aarch64-pc-windows-msvc` sur le poste ARM64 préparé.

Pour produire l’exécutable ARM64 de développement sans installateur, lancer `npm run tauri build -- --debug --no-bundle --target aarch64-pc-windows-msvc` depuis `apps/desktop`.

Exécuter les commandes natives depuis un terminal où les outils du SDK Windows ARM64 sont accessibles. Si `rc.exe` est introuvable, utiliser l’invite développeur MSVC ARM64 ou ajouter le dossier `bin/<version du SDK>/arm64` du SDK au `PATH` du terminal courant.

Les contributions suivent une branche par ticket et une PR vers `dev`. Les preuves de recette sont consignées avec le ticket correspondant.
