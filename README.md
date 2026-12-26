# GameForge Ultimate

GameForge Ultimate est un projet de bibliothèque locale de jeux pour Windows 11. Le socle prévoit le catalogue, le lancement via les clients officiels et le suivi de sessions. Retro, Radar et Mods sont des modules optionnels.

Le dépôt contient le premier squelette React, TypeScript et Tauri 2. Il affiche un écran local de démarrage. Les fonctionnalités du catalogue et les modules suivent dans leurs tickets respectifs.

- [Périmètre et parcours de référence](docs/objectif.md)
- [Outillage Windows ARM64 et préparation x64](docs/setup.md)
- [Exercices sur fixtures](exercises/README.md)

## Démarrage local

Depuis `apps/desktop`, installer les dépendances frontend avec `npm ci`. Lancer `npm run dev` pour ouvrir la démo dans un navigateur à l’adresse `http://localhost:1420`, ou `npm run tauri dev` pour ouvrir la fenêtre native avec les prérequis Tauri installés.

Construire le frontend avec `npm run build` depuis `apps/desktop`. Ensuite, depuis la racine, vérifier le workspace Rust avec `cargo check --workspace --locked --target aarch64-pc-windows-msvc` sur le poste ARM64 préparé.

Pour produire l’exécutable ARM64 de développement sans installateur, lancer `npm run tauri build -- --debug --no-bundle --target aarch64-pc-windows-msvc` depuis `apps/desktop`.

Exécuter les commandes natives depuis un terminal où les outils du SDK Windows ARM64 sont accessibles. Si `rc.exe` est introuvable, utiliser l’invite développeur MSVC ARM64 ou ajouter le dossier `bin/<version du SDK>/arm64` du SDK au `PATH` du terminal courant.

Les contributions suivent une branche par ticket et une PR vers `dev`. Les preuves de recette sont consignées avec le ticket correspondant.
