# GameForge Ultimate

GameForge Ultimate est un projet de bibliothèque locale de jeux pour Windows 11. Le socle prévoit le catalogue, le lancement via les clients officiels et le suivi de sessions. Retro, Radar et Mods sont des modules optionnels.

Le shell PLAYVERSE utilise React et TypeScript dans Tauri 2. Il affiche la bibliothèque et ses états à partir de données de démonstration locales. Le cœur natif et ses contrats sont en Rust.

- [Périmètre et parcours de référence](docs/objectif.md)
- [Outillage Windows ARM64 et préparation x64](docs/setup.md)
- [Exercices sur fixtures](exercises/README.md)

## Démarrage local

Depuis `apps/desktop`, installer les dépendances frontend avec `npm ci`. Lancer `npm run dev` pour ouvrir la démo dans un navigateur à l’adresse `http://localhost:1420`, ou `npm run tauri dev` pour ouvrir la fenêtre native avec les prérequis Tauri installés.

En mode web, ajouter `?fixture=empty`, `?fixture=error` ou `?fixture=unavailable` à l’adresse de la démo pour inspecter les états synthétiques. Le cas par défaut affiche les jeux de démonstration. Depuis la racine, `node --test tests/catalog-shell/catalogFixtures.test.mjs` vérifie les fixtures du shell.

La direction artistique reprend l’écran « Bibliothèque Universelle » de l’export Stitch PLAYVERSE. Les polices Space Grotesk, Inter et JetBrains Mono sont intégrées localement via Fontsource sous licence SIL OFL 1.1. L’affiche Elden Ring vient du fichier intégré à l’export. Les cinq autres sont recadrées depuis l’écran fourni, les liens d’origine renvoyant une page HTML. Les recadrages excluent les badges de la maquette afin que le statut de chaque jeu reste rendu par l’application.

Construire le frontend avec `npm run build` depuis `apps/desktop`. Ensuite, depuis la racine, vérifier le workspace Rust avec `cargo check --workspace --locked --target aarch64-pc-windows-msvc` sur le poste ARM64 préparé.

Pour produire l’exécutable ARM64 de développement sans installateur, lancer `npm run tauri build -- --debug --no-bundle --target aarch64-pc-windows-msvc` depuis `apps/desktop`.

Exécuter les commandes natives depuis un terminal où les outils du SDK Windows ARM64 sont accessibles. Si `rc.exe` est introuvable, utiliser l’invite développeur MSVC ARM64 ou ajouter le dossier `bin/<version du SDK>/arm64` du SDK au `PATH` du terminal courant.

Les contributions suivent une branche par ticket et une PR vers `dev`. Les preuves de recette sont consignées avec le ticket correspondant.
