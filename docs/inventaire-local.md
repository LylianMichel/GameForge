# Inventaire local Steam et Epic Games

U-GAME-012 ([ticket #13](https://github.com/LylianMichel/GameForge/issues/13)) met en œuvre P01-015 et P01-016 de la roadmap GameForge Ultimate. L’aperçu se lance depuis **Inventaire local** dans GameForge pour Windows. Chaque analyse doit être déclenchée séparément.

| Source | Dossiers à indiquer | Indices vérifiés |
|---|---|---|
| Steam | Le dossier `steamapps` d’une bibliothèque locale | Fichier `appmanifest_<appid>.acf`, identifiant concordant, état installé et dossier présent sous `common` |
| Epic Games | Le dossier local `Manifests` et le dossier autorisé qui contient les installations | Fichier `.item`, identifiant Epic, installation complète, dossier présent sous la racine autorisée et chemin de lancement relatif indiqué par le client |

Les manifestes sont des formats internes aux clients. Une installation détectée signifie qu’un manifeste compatible et un dossier d’installation ont été trouvés. Certains outils ou applications supplémentaires peuvent apparaître si le client les décrit comme des titres installés. Steamworks Common Redistributables et les DLC Epic identifiables sont filtrés. Chaque bibliothèque Steam doit être analysée séparément.

L’application lit des manifestes locaux et vérifie l’existence des dossiers. Elle ne suit pas les points de réanalyse, ne lit pas le contenu des exécutables et n’écrit pas dans les dossiers. Aucun compte n’est requis. Les manifestes UTF-8 sont plafonnés à 512 Kio par fichier, avec des limites de parcours par dossier. Les entrées invalides ou inaccessibles produisent un résultat partiel et les autres restent visibles. Les chemins d’installation restent dans le rapport local.

Après l’analyse, **Importer dans le catalogue** enregistre les titres affichés dans la base locale. La fiche conserve la plateforme, l’identifiant natif et le dossier d’installation. L’AppID issu de Steam permet d’afficher la jaquette officielle. Le même identifiant de plateforme dans le même dossier ne crée pas de deuxième installation. Un résultat partiel ne supprime aucune fiche existante. L’ajout manuel reste disponible lorsqu’un client ou un manifeste est indisponible.

## Identité et déplacement

U-GAME-013 ([ticket #14](https://github.com/LylianMichel/GameForge/issues/14)) affiche ensemble les installations portant le même identifiant au sein d’une plateforme. Un ajout manuel avec un AppID Steam explicite utilise la même identité que l’entrée Steam correspondante. Le nom sert à signaler une collision entre fiches distinctes. Les titres homonymes peuvent rester séparés.

Dans le détail d’un jeu, associer explicitement sa fiche à celle de l’autre plateforme pour obtenir une seule carte. Chaque installation conserve sa source et son chemin, et l’association peut être défaite par identité.

Pour une installation déplacée, analyser le nouvel emplacement puis l’importer. Dans la fiche du jeu, choisir l’ancien et le nouveau chemin avant de confirmer le remplacement dans le catalogue. Le catalogue garde l’identifiant de l’ancienne entrée avec le nouvel emplacement. Le choix reste manuel, car la présence du même identifiant dans une autre bibliothèque peut correspondre à une seconde installation. Le remplacement ne déplace aucun fichier.

## Recette

Les fixtures sous `tests/fixtures/platform` couvrent un inventaire valide, une source absente, des entrées tronquées et une source partielle. Les tests vérifient aussi un dossier hors périmètre, le plafonnement de taille, les alias Windows et la persistance du catalogue. Lancer `cargo test --locked -p gameforge-adapters-platform -p gameforge-core`.

La recette réelle requiert l’autorisation des dossiers précis. Sur un poste équipé, comparer l’aperçu au contenu des bibliothèques Steam et Epic, vérifier les entrées complètes et partielles et consigner les écarts sans publier de chemin utilisateur.
