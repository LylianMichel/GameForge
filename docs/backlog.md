# Suivi du sprint 0

Le sprint S0 couvre neuf tickets GameForge Ultimate, du cadrage au premier contrôle CI. Le tableau est un relevé à l’ouverture de U-GAME-009 sur `dev` au commit `2f9c6db`. Les issues GitHub portent l’état courant.

| Ticket | Livrable | Rôle | Prérequis | État au démarrage de U-GAME-009 | PR |
|---|---|---|---|---|---|
| [U-GAME-001 · #1](https://github.com/LylianMichel/GameForge/issues/1) | Périmètre et scénario | DEV | Aucun | Intégré, clôturé | [#5](https://github.com/LylianMichel/GameForge/pull/5) |
| [U-GAME-002 · #2](https://github.com/LylianMichel/GameForge/issues/2) | Outillage | DEV | #1 | Intégré, clôturé | [#44](https://github.com/LylianMichel/GameForge/pull/44) |
| [U-GAME-003 · #3](https://github.com/LylianMichel/GameForge/issues/3) | Dépôt et licence | IA | #2 | Intégré, clôturé | [#45](https://github.com/LylianMichel/GameForge/pull/45) |
| [U-GAME-004 · #4](https://github.com/LylianMichel/GameForge/issues/4) | Exercices sur fixtures | DEV | #3 | Intégré, clôturé | [#46](https://github.com/LylianMichel/GameForge/pull/46) |
| [U-GAME-005 · #6](https://github.com/LylianMichel/GameForge/issues/6) | Squelette desktop | IA | #4 | Intégré, clôturé | [#47](https://github.com/LylianMichel/GameForge/pull/47) |
| [U-GAME-006 · #7](https://github.com/LylianMichel/GameForge/issues/7) | Contrats v1 | Partagé | #6 | Intégré, clôturé | [#48](https://github.com/LylianMichel/GameForge/pull/48) |
| [U-GAME-007 · #8](https://github.com/LylianMichel/GameForge/issues/8) | Cycle de tests | IA | #7 | Intégré, clôturé | [#49](https://github.com/LylianMichel/GameForge/pull/49) |
| [U-GAME-008 · #9](https://github.com/LylianMichel/GameForge/issues/9) | Intégrations et fixtures | Partagé | #8 | Intégré, clôturé | [#50](https://github.com/LylianMichel/GameForge/pull/50) |
| [U-GAME-009 · #10](https://github.com/LylianMichel/GameForge/issues/10) | CI, suivi S0 et revue | Partagé | #9 | En cours | [#51](https://github.com/LylianMichel/GameForge/pull/51) |

Pour ces tickets S0, compter un livrable codé ou rédigé une fois son contenu complet dans une PR, intégré une fois sa présence vérifiée sur `dev`, et complètement validé une fois ses critères vérifiés et son issue clôturée. Le relevé initial est respectivement de **8/9**, **8/9** et **8/9**, soit **88,9 %** dans chaque catégorie. Le bilan de sprint se recalcule à partir des états courants et des preuves de recette.

## Suivi GitHub

Les neuf issues sont assignées à LylianMichel, de priorité P0 dans la roadmap, avec module et rôle IA, DEV ou partagé renseignés dans leur description. Le [jalon S0 — Socle GameForge Ultimate](https://github.com/LylianMichel/GameForge/milestone/1) regroupe les neuf issues et la PR de CI. Les labels communs sont `sprint:S0`, `priority:P0` et `module:socle`.

Chaque ticket actif a sa branche et sa PR vers `dev`. Consigner les dépendances, le SHA revu, les résultats CI et les limites dans la PR. L’intégration demande le diff vérifié sur l’état courant de `dev`, les checks applicables et une revue indépendante. La PR `dev → main` attend la validation du sprint et l’accord du développeur.

## Vérification de la CI

Le workflow vérifie les contrats, le frontend et la compilation desktop sur les cibles de la matrice. Une VM GitHub atteste les étapes exécutées dans son environnement. Les recettes sur machine physique, les captures de l’interface, l’installation et les appels vers des fournisseurs font l’objet de preuves séparées.

Pour chaque cible, relever le SHA ou merge ref testé, la version de l’image, les versions Rust et Node, les étapes et leur conclusion. Sur la PR brouillon #51, la modification temporaire d’une attente de fixture a déclenché [un échec sur les deux cibles](https://github.com/LylianMichel/GameForge/actions/runs/52623918875). La fixture originale a été restaurée à l’identique. Le run de référence avant cet essai a réussi sur [Windows x64 et ARM64](https://github.com/LylianMichel/GameForge/actions/runs/52009987498). Conserver les liens des runs dans #10 et dans la PR. Le prochain shell, [U-GAME-010 · #11](https://github.com/LylianMichel/GameForge/issues/11), attend l’intégration de #10 et la maquette approuvée.
