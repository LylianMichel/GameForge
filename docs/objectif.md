# GameForge Ultimate — objectif et périmètre

## Besoin et scénario validé

Réunir les jeux PC et rétro dans une bibliothèque Windows 11 locale. L’utilisateur peut retrouver un jeu, l’ouvrir avec son client ou émulateur configuré et consulter ses sessions. Retro, Radar et Mods sont des modules optionnels. Le catalogue et le lanceur restent utilisables lorsqu’un module ou un fournisseur est absent.

Le scénario de référence du socle, approuvé par le développeur, utilise une fixture isolée.

1. Importer manuellement une fiche « Jeu de test » et fermer puis rouvrir le catalogue. La fiche conserve son identifiant et son titre.
2. Rechercher la fiche et vérifier que la liste renvoie le jeu attendu.
3. Demander son lancement. L’adaptateur simulé reçoit une requête typée et renvoie un succès. Aucun client ni jeu réel n’est lancé pendant cet essai.
4. Le suivi simulé reçoit le démarrage et l’arrêt. L’historique persiste une seule session, liée à la fiche, avec une durée conforme aux horodatages de la fixture.
5. Rejouer avec un client indisponible. L’application explique l’échec, propose de corriger la référence et ne crée aucune session réussie.

## Parcours et critères de version

| Parcours | Entrée et action | Résultat observable |
|---|---|---|
| Bibliothèque et lancement PC | Import manuel et deux sources locales autorisées. Retrouver un jeu puis lancer via le client officiel. | Identité stable et installations distinctes, source indisponible isolée, résultat du lancement explicite, session sans injection. Refus d’une cible arbitraire. |
| Retro | ROM personnelle dans un dossier choisi, émulateur externe configuré, première console NDS. Lancer puis demander une sauvegarde. | Entrée indexée par empreinte avec source conservée, lancement par arguments validés, état clair si l’émulateur manque. Prévisualisation de restauration et refus si l’émulateur est actif. Recette V1 sur trois systèmes réellement testés. |
| Mods | Archive et jeu pris en charge. Importer en staging, prévisualiser les collisions, puis confirmer une opération autorisée. | Refus des chemins hors zone, conflit explicite et aucun changement avant confirmation. Journal, sauvegarde et restauration vérifiable en cas d’échec. Jeu incompatible en lecture seule. La roadmap cible deux jeux testés. Le cahier constitutif ModForge reste hors du corpus validé pour ce ticket. |
| Radar | Une fiche catalogue, une édition explicitement associée, une région et un seuil choisi. Consulter les offres et activer une alerte. | Fraîcheur, source, devise et indisponibilité visibles. Prix nul distinct d’une offre indisponible. Une notification par événement après consentement, avec désinscription. Recette des deux fournisseurs conditionnée à leurs droits et à la disponibilité réelle. |

Les modules absents, désactivés et incompatibles restent identifiables dans le shell. L’activation d’un module se limite aux bundles internes prévus et à leurs permissions déclarées. Une désactivation préserve les données exportables.

## Exclusions

- Distribution ou téléchargement de jeux, de ROM ou d’émulateurs intégrés, manipulation de licences ou de comptes et contournement des protections.
- Injection de processus, pilotes et opérations sur l’anti-triche.
- GameForge OS (P31), monitoring matériel, stockage global, profils de performance et assistant. Les liens futurs passent par des contrats versionnés.
- Actions d’écriture sur les jeux, leurs fichiers et les réglages Windows sans sélection explicite, plan, autorisation et garde adaptée.

## Preuves attendues avant validation produit

| Type | Vérification |
|---|---|
| Synthétique | Rejouer le scénario avec fixtures, valider la persistance, les refus et le rollback avec erreurs injectées. |
| Physique | Exécuter sur Windows 11 x64 et ARM64 autorisés. Identifier les versions, tester les clients et émulateurs ciblés et vérifier la restauration des fichiers de recette. |
| Graphique | Vérifier les écrans sur la DA approuvée, la navigation clavier et les états vide, indisponible et erreur. |
| Réseau | Vérifier les droits, régions et quotas des fournisseurs, puis tester fraîcheur, panne, repli et alertes sur intégrations autorisées. |

Ce document fixe le périmètre de l’issue #1. Les parcours Retro, Mods et Radar définissent les résultats attendus de leurs recettes. Leur implémentation et leurs preuves relèvent des tickets suivants.
