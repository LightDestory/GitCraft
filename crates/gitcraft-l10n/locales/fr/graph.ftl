# Le graphe des commits et ses colonnes, filtres et libellés.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## graph.rs

graph-filter-branches-and-tags = Filtrer les branches et les étiquettes
graph-no-matching-branches-or-tags = Aucune branche ni étiquette correspondante.
graph-check-out = Extraire
graph-check-out-detached = Extraire en mode détaché
graph-check-out-2 = Extraire { $name }
graph-preset-name = Nom du préréglage
graph-save-graph-preset = Enregistrer le préréglage du graphe
graph-save-preset = Enregistrer le préréglage
graph-a-graph-preset-already-uses-that = Un préréglage du graphe utilise déjà ce nom.
graph-the-checked-out-commit-is-outside = Le commit extrait est en dehors de l’historique chargé.
graph-go-to-checked-out-commit = Aller au commit extrait
# Read by screen readers for the column resize handles; the names match the column titles.
graph-column-width =
    { $column ->
        [refs] Largeur de la colonne Branche / Étiquette
        [graph] Largeur de la colonne Graphe
        [message] Largeur de la colonne Description du commit
        [author] Largeur de la colonne Auteur
        [date] Largeur de la colonne Date / heure du commit
        [sha] Largeur de la colonne SHA
       *[changes] Largeur de la colonne Modifications
    }
graph-drag-or-use-the-left-and = Faites glisser, ou utilisez les flèches gauche et droite, pour redimensionner. Double-cliquez ou appuyez sur Suppr pour réinitialiser.
# A column heading above the commit graph, in capitals where the language has them.
graph-column-branch-tag = BRANCHE / ÉTIQUETTE
graph-go-to-the-pinned-branch = Aller à la branche épinglée
# A column heading above the commit graph.
graph-column-commit-message = MESSAGE DU COMMIT
graph-column-settings = Réglages des colonnes
graph-columns = Colonnes
graph-author = Auteur
graph-branch-tag = Branche / Étiquette
graph-changes = Modifications
graph-commit-date-time = Date / heure du commit
graph-commit-description = Description du commit
graph-graph = Graphe
graph-sha = SHA
graph-reset-column-widths = Réinitialiser la largeur des colonnes
graph-reset-columns-to-default-layout = Réinitialiser les colonnes à la disposition par défaut
graph-reset-columns-to-compact-layout = Réinitialiser les colonnes à la disposition compacte
graph-customize-this-repository = Personnaliser ce dépôt
graph-smart-branch-visibility-2 = Visibilité intelligente des branches
graph-save-current-layout = Enregistrer la disposition actuelle…
graph-use-profile-defaults = Utiliser les valeurs par défaut du profil
graph-repository-graph-presets = Préréglages du graphe du dépôt
graph-lazy-load-commits = Charger les commits à la demande dans le graphe
graph-show-commit-description-in-graph = Afficher la description du commit dans le graphe
graph-hidden-branches-tags = Branches / étiquettes masquées
graph-show = Afficher { $name }
graph-show-all = Tout afficher
# A column heading above the commit graph.
graph-column-author = AUTEUR
# A column heading above the commit graph.
graph-column-commit-date-time = DATE / HEURE DU COMMIT
# A column heading above the commit graph: the commit ID.
graph-column-sha = SHA
# A column heading above the commit graph: lines added and removed.
graph-column-changes = MODIFICATIONS
graph-clear-filters = Effacer les filtres
graph-edit = Modifier
graph-committer-dates-through-utc = Dates de commit de { $from } à { $through } UTC
graph-committer-date-from-utc = Date de commit à partir de { $from } UTC
graph-committer-date-through-utc = Date de commit jusqu’à { $through } UTC
graph-filtered-history = Historique filtré
graph-filtered-history-2 = Historique filtré · { $detail }
graph-soloing-branches =
    { $count ->
        [one] Isolation de { $count } branche : { $names }
       *[other] Isolation de { $count } branches : { $names }
    }
graph-stop-soloing = Arrêter l’isolation
graph-first-bad-commit = Premier mauvais commit { $sha }
graph-bisect-in-progress-marked-testing = Recherche dichotomique en cours · { $count } marqués · test de { $sha }
graph-reset-bisect = Réinitialiser la recherche dichotomique
graph-no-commits-yet-make-the-first = Aucun commit pour l’instant — créez le premier à droite.
# Placeholder in the summary box of the uncommitted changes row. WIP means work in progress.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Impossible de charger l’historique. Réessayer
graph-load-more-commits = Charger plus de commits
graph-loading-more-commits = Chargement de plus de commits…
graph-browse-branches-and-tags-on-this = Parcourir les branches et étiquettes de ce commit
graph-search-branches-and-tags-on-this = Rechercher les branches et étiquettes de ce commit
graph-remote-branch = Branche distante : { $name }
graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } modification non validée dans le worktree { $path }. Cliquez pour l’ouvrir.
       *[other] { $count } modifications non validées dans le worktree { $path }. Cliquez pour l’ouvrir.
    }
# How many files a commit changes, beside it in the graph.
graph-file-count =
    { $count ->
        [one] { $count } fichier
       *[other] { $count } fichiers
    }
graph-search-commits-by-message-author-or = Rechercher des commits par message, auteur ou SHA
graph-previous-shift-enter = Précédent (Maj+Entrée)
graph-next-enter = Suivant (Entrée)
graph-close-esc = Fermer (Échap)
graph-history-filters = Filtres d’historique
# How many commits match the search in the graph. $scope is loaded while older history can still be searched, otherwise all.
graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } résultat chargé
               *[other] { $count } résultats chargés
            }
       *[all]
            { $count ->
                [one] { $count } résultat
               *[other] { $count } résultats
            }
    }
# The selected search result and how many commits match. $scope is loaded or all, as above.
graph-search-match-position =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $position } sur { $count } résultat chargé
               *[other] { $position } sur { $count } résultats chargés
            }
       *[all]
            { $count ->
                [one] { $position } sur { $count } résultat
               *[other] { $position } sur { $count } résultats
            }
    }
graph-searching-older-commits = Recherche dans les commits plus anciens…
graph-search-older-commits = Rechercher dans les commits plus anciens
graph-could-not-load-older-commits = Impossible de charger les commits plus anciens
graph-pull-request =
    { "" }
    Pull request #{ $number }
graph-tag = Étiquette
graph-remote-branch-2 = Branche distante
graph-current-branch = Branche actuelle
graph-local-branch = Branche locale
graph-upstream-is-missing-locally-fetch-with = L’upstream { $upstream } est absent localement. Récupérez avec élagage ou définissez un nouvel upstream.
graph-no-upstream-branch-configured = Aucune branche upstream configurée.
graph-up-to-date-with-upstream = À jour par rapport à la référence locale de { $upstream }.
graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit en avance sur la référence locale de { $upstream }.
       *[other] { $count } commits en avance sur la référence locale de { $upstream }.
    }
graph-behind-upstream =
    { $count ->
        [one] { $count } commit en retard sur la référence locale de { $upstream }.
       *[other] { $count } commits en retard sur la référence locale de { $upstream }.
    }
graph-ahead-and-behind-upstream = { $ahead } en avance et { $behind } en retard sur la référence locale de { $upstream }.
graph-merging-into = Fusion de { $incoming } dans { $current }
graph-rebasing-onto = Rebasage de { $incoming } sur { $current }
graph-merge-in-progress = Fusion en cours
graph-rebase-in-progress = Rebase en cours
# $state is the Git operation: cherry-picking, reverting or applying-mailbox (git am).
graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick en cours
        [reverting] Inversion en cours
        [applying-mailbox] Import de patch en cours
       *[other] Opération Git en cours
    }
# $status is one of the in-progress messages above.
graph-with-merge-conflicts = { $status } — conflits de fusion détectés
graph-abort-merge = Abandonner la fusion
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-abort-operation =
    { $operation ->
        [cherry-pick] Abandonner le cherry-pick
        [revert] Abandonner l’inversion
        [am] Abandonner l’import de patch
       *[other] Abandonner le rebase
    }
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-continue-operation =
    { $operation ->
        [cherry-pick] Poursuivre le cherry-pick
        [revert] Poursuivre l’inversion
        [am] Poursuivre l’import de patch
       *[other] Poursuivre le rebase
    }
graph-recovery = Récupération
graph-skip-commit = Ignorer le commit
graph-git-could-not-verify-the-merge = Git n’a pas pu vérifier la fusion. Actualisez le dépôt et réessayez.
graph-git-could-not-verify-the-operation = Git n’a pas pu vérifier l’opération. Actualisez le dépôt et réessayez.
graph-git-will-try-to-restore-the = Git tentera de restaurer l’index et l’arbre de travail d’avant la fusion. Vérifiez ensuite les modifications en cours, surtout si la fusion a commencé avec des modifications locales.
graph-git-will-return-the-branch-to = Git ramènera la branche à son extrémité d’avant le rebase. Les modifications faites pendant le rebase peuvent être perdues. Vérifiez ensuite les modifications en cours pour un éventuel autostash réappliqué.
graph-git-will-stop-this-operation-and = Git arrêtera cette opération et tentera de restaurer son état initial. Les résolutions de conflits faites pendant l’opération peuvent être perdues.
graph-the-git-operation-changed-review-the = L’opération Git a changé. Vérifiez l’état actuel avant d’abandonner.
