# Inventaire local Steam et Epic Games

U-GAME-012 ([ticket #13](https://github.com/LylianMichel/GameForge/issues/13)) met en œuvre P01-015 et P01-016 de la roadmap GameForge Ultimate. L’aperçu se lance depuis **Inventaire local** dans GameForge pour Windows. Chaque analyse doit être déclenchée séparément.

| Source | Dossiers à indiquer | Indices vérifiés |
|---|---|---|
| Steam | Le dossier `steamapps` d’une bibliothèque locale | Fichier `appmanifest_<appid>.acf`, identifiant concordant, état installé et dossier présent sous `common` |
| Epic Games | Le dossier local `Manifests` et le dossier autorisé qui contient les installations | Fichier `.item`, identifiant Epic, installation complète, dossier présent sous la racine autorisée et chemin de lancement relatif indiqué par le client |

Les manifestes sont des formats internes aux clients. Une installation détectée signifie qu’un manifeste compatible et un dossier d’installation ont été trouvés. Certains outils ou applications supplémentaires peuvent apparaître si le client les décrit comme des titres installés. Steamworks Common Redistributables et les DLC Epic identifiables sont filtrés. Chaque bibliothèque Steam doit être analysée séparément.

L’application lit des manifestes locaux et vérifie l’existence des dossiers. Elle ne suit pas les points de réanalyse, ne lit pas le contenu des exécutables et n’écrit pas dans les dossiers. Aucun compte n’est requis. Les manifestes UTF-8 sont plafonnés à 512 Kio par fichier, avec des limites de parcours par dossier. Les entrées invalides ou inaccessibles produisent un résultat partiel et les autres restent visibles. Les chemins d’installation restent dans le rapport local.

L’aperçu actuel n’écrit pas dans le catalogue. Le catalogue manuel reste disponible en cas de dossier inaccessible, format client non pris en charge ou installation située hors des dossiers autorisés.

## Recette

Les fixtures sous `tests/fixtures/platform` couvrent un inventaire valide, une source absente, des entrées tronquées et une source partielle. Les tests vérifient également un dossier d’installation hors du périmètre choisi et le plafonnement de la taille des manifestes. Lancer `cargo test --locked -p gameforge-adapters-platform`.

La recette réelle requiert l’autorisation des dossiers précis. Sur un poste équipé, comparer l’aperçu au contenu des bibliothèques Steam et Epic, vérifier les entrées complètes et partielles et consigner les écarts sans publier de chemin utilisateur.
