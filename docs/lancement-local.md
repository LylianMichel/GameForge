# Lancement des jeux sur Windows

U-GAME-014 ([ticket #15](https://github.com/LylianMichel/GameForge/issues/15)) ajoute le lancement à partir du détail d’un jeu. L’action s’applique à l’installation sélectionnée. GameForge relit son identifiant et son chemin dans le catalogue local. Les commandes de l’interface transmettent uniquement l’identifiant de la fiche.

| Source | Destination autorisée |
|---|---|
| Steam | `steam://run/<AppID>`, avec un AppID entier positif et un dossier d’installation local vérifié. |
| Epic Games | `com.epicgames.launcher://apps/<dossier encodé>?action=launch&silent=true`, avec un dossier local vérifié et un identifiant Epic valide. |
| Ajout manuel | Le fichier Windows `.exe` enregistré sur la fiche. Une confirmation Windows indique le chemin avant chaque démarrage. Aucun argument additionnel n’est transmis. |

Steam et Epic reçoivent une URI construite par Rust. Windows résout l’association du protocole et le lanceur vérifie le nom attendu de son exécutable. L’association configurée dans Windows fait partie de la frontière de confiance. GameForge vérifie le dossier enregistré. Le client conserve la décision finale sur l’état de l’installation et sur le démarrage du jeu.

Un chemin manquant ou bloqué reçoit une erreur distincte. Pour une entrée manuelle, **Modifier** permet de choisir le chemin corrigé. Pour une entrée Steam ou Epic, **Inventaire local** permet de réimporter le nouvel emplacement et de confirmer le remplacement de chemin depuis la fiche.

## Recette

`cargo test --locked -p gameforge-launch` vérifie les cibles typées et les refus. Les clients sont simulés. Le test natif compile et lance une fixture inerte dans un dossier temporaire avec espaces et caractères Unicode. La fixture écrit un marqueur dans ce dossier. Le lancement sur des clients installés et des jeux personnels nécessite une recette distincte autorisée.

## Références techniques

- [Steamworks, protocole de lancement Steam](https://partner.steamgames.com/doc/api/steam_api#SteamAPI_RestartAppIfNecessary)
- [Epic Games Store, activation de protocole](https://dev.epicgames.com/docs/epic-games-store/protocol-activation?lang=en-US)
- [Microsoft, ShellExecuteExW](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shellexecuteexw)
