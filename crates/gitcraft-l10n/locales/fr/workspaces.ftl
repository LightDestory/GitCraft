# Espaces de travail et gestion des dépôts.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## manage.rs

workspaces-failed = Échec
workspaces-succeeded = Réussi
workspaces-scan-for-repositories = Analyser à la recherche de dépôts
workspaces-checked-folders =
    { $count ->
        [one] { $count } dossier vérifié
       *[other] { $count } dossiers vérifiés
    }
workspaces-close = Fermer
# After scanning a folder for repositories.
workspaces-repositories-found =
    { $count ->
        [one] { $count } dépôt trouvé
       *[other] { $count } dépôts trouvés
    }
# After scanning: linked worktrees are shown with their main repository.
workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } worktree lié regroupé
       *[other] { $count } worktrees liés regroupés
    }
workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } dossier n’a pas pu être lu
       *[other] { $count } dossiers n’ont pas pu être lus
    }
workspaces-filter-discovered-repositories = Filtrer les dépôts découverts
workspaces-select-visible = Sélectionner les visibles
workspaces-clear-visible = Désélectionner les visibles
# How many repositories are selected.
workspaces-selected-count = Sélection : { $count }
workspaces-no-git-working-directories-found = Aucun dossier de travail Git trouvé.
workspaces-no-repositories-match-the-filter = Aucun dépôt ne correspond au filtre.
workspaces-already-in-favorites = Déjà dans les favoris
workspaces-review-discovered-repositories = Vérifier les dépôts découverts
workspaces-add-to-favorites = Ajouter aux favoris
workspaces-added-to-favorites =
    { $count ->
        [one] { $count } dépôt ajouté aux favoris
       *[other] { $count } dépôts ajoutés aux favoris
    }
workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Attention : { $count } branche distante sera supprimée. Cette action est irréversible.
       *[other] Attention : { $count } branches distantes seront supprimées. Cette action est irréversible.
    }
workspaces-older-than-days = Plus anciennes que (jours) :
workspaces-merge-status = État de fusion :
workspaces-any = Toutes
workspaces-merged = Fusionnées
workspaces-not-merged = Non fusionnées
workspaces-remote-status = État distant :
workspaces-has-upstream = A un upstream
workspaces-doesnt-have-upstream = N’a pas d’upstream
workspaces-upstream-gone = Upstream disparu
workspaces-compare-patches-against-the-default-branch = Comparent les patches à la branche par défaut. Des patches équivalents peuvent avoir des commits différents.
workspaces-include-squash-and-rebase-merged-changes = Inclure les modifications fusionnées par squash et rebase
workspaces-enter-the-age-in-whole-days = Saisissez l’âge en jours entiers.
workspaces-eligible-branches-shown =
    { $shown ->
        [one] { $shown } branche admissible sur { $total }
       *[other] { $shown } branches admissibles sur { $total }
    }
workspaces-select-all-branches = Sélectionner toutes les branches
# A link that shows or hides the repositories left out of a review. $action is show or hide.
workspaces-show-excluded =
    { $action ->
        [hide] Masquer les exclus ({ $count })
       *[show] Afficher les exclus ({ $count })
    }
workspaces-default-branch = Branche par défaut
workspaces-checked-out-at = Extraite à { $worktree }
workspaces-loading = Chargement…
workspaces-no-branches-match-the-current-filters = Aucune branche ne correspond aux filtres actuels
workspaces-equivalent-patch = patch équivalent
workspaces-not-merged-2 = non fusionnée
# A branch whose upstream branch was deleted on the remote.
workspaces-upstream-branch-gone = { $upstream } (disparu)
workspaces-none = Aucun
workspaces-upstream = Upstream
# A check box beside a branch to delete. When checked, its remote branch is deleted too.
workspaces-delete-remote-option = distante
workspaces-also-delete-remote-branch = Supprimer aussi la branche distante { $upstream }
workspaces-delete-branches =
    { $count ->
        [one] Supprimer { $count } branche
       *[other] Supprimer { $count } branches
    }
workspaces-clean-up-local-branches = Nettoyer les branches locales
workspaces-sparse-checkout = Extraction partielle
workspaces-turn-on = Activer
workspaces-update = Mettre à jour
workspaces-turn-off = Désactiver
workspaces-only-files-matching-these-patterns-stay = Seuls les fichiers correspondant à ces motifs restent dans le dossier de travail (un par ligne, style .gitignore). Le reste demeure dans le dépôt.
workspaces-favorites = Favoris
workspaces-open = Ouvrir
workspaces-recent = Récents
workspaces-search-repositories = Rechercher des dépôts
workspaces-scan-folder = Analyser un dossier
workspaces-choose-a-folder-to-scan-for = Choisissez un dossier à analyser à la recherche de dépôts Git
workspaces-read-the-working-copy-and-branch = Relire l’état de la copie de travail et des branches
workspaces-refresh-status = Actualiser l’état
workspaces-fetch-all = Tout récupérer
workspaces-fetch-all-repositories = Récupérer tous les dépôts
workspaces-pull-all = Tout tirer
workspaces-pull-all-repositories = Tirer tous les dépôts
workspaces-location = Emplacement
workspaces-repository = Dépôt
workspaces-resize-column = Redimensionner la colonne { $title }
workspaces-branch = Branche
workspaces-remove-all = Tout retirer
# A link that fetches the { $count } repositories listed in the group.
workspaces-fetch = Récupérer { $count }
workspaces-open-repositories =
    { $count ->
        [one] Ouvrir { $count } dépôt
       *[other] Ouvrir { $count } dépôts
    }
workspaces-no-results-found = Aucun résultat
workspaces-none-yet = Aucun pour l’instant
workspaces-git-operation-running = Opération Git en cours
workspaces-add-repository-to-favorites = Ajouter le dépôt aux favoris
workspaces-remove-repository-from-favorites = Retirer le dépôt des favoris
workspaces-worktree-of = worktree de { $repository }
workspaces-fetch-repository = Récupérer le dépôt
workspaces-open-in-file-manager = Ouvrir dans le gestionnaire de fichiers
workspaces-pull-repository = Tirer le dépôt
workspaces-remove-repository = Retirer le dépôt
workspaces-checked = Vérifié { $age }
workspaces-checking = Vérification…
workspaces-the-repository-is-unavailable = Le dépôt est indisponible.
workspaces-conflicts = Conflits
workspaces-clean = Propre
# How many uncommitted changes a repository has.
workspaces-change-count =
    { $count ->
        [one] { $count } modification
       *[other] { $count } modifications
    }
workspaces-repository-management = Gestion des dépôts
workspaces-no-repositories-to-fetch = Aucun dépôt à récupérer
workspaces-no-repositories-to-pull = Aucun dépôt à tirer
workspaces-wait-for-the-repositories-being-pulled = Attendez la fin du pull ou de la récupération des dépôts en cours
workspaces-wait-for-the-current-repository-operation = Attendez la fin de l’opération de dépôt en cours avant de tirer ou de récupérer cette sélection
# While pulling or fetching every repository in a workspace. $action is pull or fetch.
workspaces-bulk-progress =
    { $action ->
        [pull] Pull des dépôts (terminés : { $done } sur { $total })…
       *[fetch] Récupération des dépôts (terminés : { $done } sur { $total })…
    }
workspaces-skipped-the-folder-no-longer-contains = { $path } ignoré. Le dossier ne contient plus le dépôt de l’espace de travail.
# After pulling or fetching every repository in a workspace. $action is pull or fetch; $failed is how many failed.
workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $done ->
                        [one] { $done } dépôt tiré sur { $total }
                       *[other] { $done } dépôts tirés sur { $total }
                    }
               *[fetch]
                    { $done ->
                        [one] { $done } dépôt récupéré sur { $total }
                       *[other] { $done } dépôts récupérés sur { $total }
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $done ->
                        [one] { $done } dépôt tiré sur { $total } ; { $failed } en échec
                       *[other] { $done } dépôts tirés sur { $total } ; { $failed } en échec
                    }
               *[fetch]
                    { $done ->
                        [one] { $done } dépôt récupéré sur { $total } ; { $failed } en échec
                       *[other] { $done } dépôts récupérés sur { $total } ; { $failed } en échec
                    }
            }
    }
workspaces-all-repositories = Tous les dépôts
workspaces-all-operations = Toutes les opérations
workspaces-any-result = Tout résultat
workspaces-copy-summary = Copier le résumé
workspaces-copy-the-time-operation-and-result = Copier l’heure, l’opération et le résultat de chaque entrée correspondante. Les commandes, la sortie et les chemins des dépôts sont omis.
# How many log entries the filter shows.
workspaces-entries-shown =
    { $shown ->
        [one] { $shown } entrée sur { $count }
       *[other] { $shown } entrées sur { $count }
    }
workspaces-no-activity-matches-these-filters = Aucune activité ne correspond à ces filtres.
workspaces-no-git-activity-yet = Aucune activité Git pour l’instant.
workspaces-command-duration = Durée de la commande
workspaces-command-took-at-least-2-seconds = La commande a pris au moins 2 secondes
workspaces-open-conflict = Ouvrir le conflit
workspaces-review-stash = Vérifier le stash
workspaces-activity-log = Journal d’activité
workspaces-plan-main-window = Fenêtre principale et Git du quotidien
workspaces-stage-1 = Étape 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Onglets, barre d’outils, panneaux, graphe des commits · Indexer, valider, amender, abandonner · Branches, étiquettes, stashes · Récupérer, tirer, pousser · Annuler / refaire, rechercher, journal d’activité
workspaces-plan-deeper-graph-and-diffs = Graphe et diffs plus poussés
workspaces-hunk-inline-split-diffs-line-staging = Diffs par blocs / en ligne / côte à côte, indexation par ligne, modification et enregistrement · Historique et blame des fichiers · Plus de colonnes de graphe, isoler / masquer des branches · Comparer des commits, charger plus d’historique, diffs d’images
workspaces-stage-2 = Étape 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interactif · Outil de conflits de fusion · Reformuler, squasher, abandonner
workspaces-rewriting-history-and-conflicts = Réécriture de l’historique et conflits
workspaces-stage-3 = Étape 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Distants, worktrees, sous-modules · Gitflow, LFS · Gestionnaire d’identifiants, SSH, GPG · File de tâches avec progression
workspaces-repository-management-and-accounts = Gestion des dépôts et comptes
workspaces-stage-4 = Étape 4
workspaces-command-palette-built-in-terminal-workspaces = Palette de commandes · Terminal intégré · Espaces de travail, profils, préférences · Thèmes
workspaces-productivity = Productivité
workspaces-stage-5 = Étape 5
workspaces-online-services-ai-and-shipping = Services en ligne, IA et distribution
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, tickets, Launchpad · Patches cloud, équipes · Assistants IA, vue Agents · Programmes d’installation et mises à jour
workspaces-stage-6 = Étape 6
workspaces-gitcraft-feature-plan = Plan des fonctionnalités GitCraft
workspaces-plan-done = Terminé
workspaces-plan-in-progress = En cours
workspaces-plan-planned = Prévu

## workspace.rs

# A small heading above a workspace’s name.
workspaces-workspace-heading = ESPACE DE TRAVAIL
# How many repositories the filter shows.
workspaces-repositories-shown = { $shown } sur { $total } affichés

## workspaces.rs

workspaces-workspaces = Espaces de travail
workspaces-workspace = Espace de travail
workspaces-deleted-the-workspace = Espace de travail supprimé
# A small heading above the Workspaces title.
workspaces-workspaces-heading = ESPACES DE TRAVAIL
workspaces-new-workspace = Nouvel espace de travail
workspaces-import = Importer
workspaces-editor-workspace-file = Fichier d’espace de travail d’éditeur…
workspaces-gitcraft-workspace-file = Fichier d’espace de travail GitCraft…
workspaces-all-workspaces = ← Tous les espaces de travail
workspaces-choose-a-code-workspace-file = Choisissez un fichier .code-workspace
workspaces-editor-workspace = Espace de travail d’éditeur
workspaces-created-the-workspace = Espace de travail { $name } créé
workspaces-search-workspaces = Rechercher des espaces de travail
workspaces-no-workspaces-yet-create-one-to = Aucun espace de travail pour l’instant. Créez-en un pour regrouper des dépôts.
workspaces-no-workspaces-match-this-search = Aucun espace de travail ne correspond à cette recherche.
# How many repositories a workspace has.
workspaces-repository-count =
    { $count ->
        [one] { $count } dépôt
       *[other] { $count } dépôts
    }
# How many repositories a workspace has, and how many of their folders are missing.
workspaces-repository-count-missing =
    { $count ->
        [one] { $count } dépôt
       *[other] { $count } dépôts
    } · { $missing ->
        [one] { $missing } manquant
       *[other] { $missing } manquants
    }
workspaces-delete-workspace = Supprimer l’espace de travail
workspaces-export-workspace = Exporter l’espace de travail
workspaces-edit-workspace = Modifier l’espace de travail
workspaces-edit-the-workspace-name-and = Changer le nom et la couleur de l’espace de travail
workspaces-save-changes = Enregistrer les modifications
workspaces-concurrent-edit = Le profil ou la liste des espaces de travail a changé dans une autre fenêtre. Vérifiez l’espace de travail actuel et réessayez.
workspaces-updated-the-workspace = Espace de travail { $name } mis à jour
workspaces-this-workspace = cet espace de travail
workspaces-delete-the-workspace = Supprimer l’espace de travail { $name } ?
workspaces-its-repositories-stay-on-disk-only = Ses dépôts restent sur le disque. Seul l’espace de travail est supprimé.
workspaces-cancel = Annuler
workspaces-select-a-workspace-to-see-its = Sélectionnez un espace de travail pour voir ses dépôts et ses actions.
workspaces-workspace-name = Nom de l’espace de travail
workspaces-open-or-clone-some-repositories-first = Ouvrez ou clonez d’abord quelques dépôts, ou ajoutez-les depuis le tableau de bord de l’espace de travail.
workspaces-repositories = Dépôts
workspaces-clear = Effacer
workspaces-select-all = Tout sélectionner
workspaces-create-workspace = Créer l’espace de travail
