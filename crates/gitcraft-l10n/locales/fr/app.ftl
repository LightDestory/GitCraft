# Cadre de la fenêtre, menus, barre d’outils, onglets, écran de démarrage, notifications et mises à jour.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.
#
# Glossaire. Conservez ces choix dans tous les fichiers. Adressez-vous au lecteur
# avec « vous » et mettez les impératifs à cette forme (Choisissez, Ouvrez). Les
# noms Git que les développeurs francophones emploient tels quels restent en
# anglais, avec le genre indiqué.
#
#   amend            amender
#   blame            blame (m.)
#   branch           branche
#   checkout (v.)    extraire ; basculer sur (une branche)
#   cherry-pick      cherry-pick (m.), appliquer avec cherry-pick
#   clone            cloner
#   commit (n.)      commit (m.), commits
#   commit (v.)      valider
#   conflict         conflit
#   detached HEAD    HEAD détachée
#   diff             diff (m.)
#   discard          abandonner
#   fast-forward     avance rapide
#   fetch            récupérer
#   fork             fork (m.)
#   hook             hook (m.)
#   hunk             bloc
#   issue            ticket
#   merge            fusionner, fusion
#   pull (n.)        pull (m.) ; pull (v.) tirer
#   pull request     pull request (f.) ; merge request (f.) pour GitLab
#   push             pousser, push (m.)
#   rebase           rebase (m.), rebaser
#   remote           distant (m.)
#   repository       dépôt
#   reset            réinitialiser
#   revert           inverser
#   squash           squash (m.), squasher
#   stage / unstage  indexer / désindexer ; staged = indexé, unstaged = non indexé
#   stage (roadmap)  étape
#   stash (n.)       stash (m.), stashes
#   stash (v.)       remiser ; the toolbar button is Stash, Pop is Réappliquer
#   submodule        sous-module
#   tag              étiquette
#   untracked        non suivi
#   upstream         upstream (m.)
#   worktree         worktree (m.)
#
# Les noms de produits et de services restent tels quels : Git, Gitflow, LFS,
# SSH, GPG, HEAD, SHA, Launchpad, GitHub, GitLab, Copilot, Codex, Claude…



## chrome.rs

app-connect-github-gitlab-bitbucket-and-more = Connectez GitHub, GitLab, Bitbucket et plus
app-open-the-launchpad = Ouvrir le Launchpad
app-ready = Prêt
app-waiting-for-ai = En attente de l’IA…
app-stop-ai = Arrêter l’IA
app-cancel = Annuler
app-stop-this-job = Arrêter cette tâche
app-report-a-problem-or-ask-for = Signaler un problème ou demander de l’aide
app-support = Assistance
app-zoom = Zoom
app-reset-zoom = Réinitialiser le zoom
app-whats-new-release-notes = Nouveautés (notes de version)
app-feature-plan = Plan des fonctionnalités
app-keyboard-shortcuts = Raccourcis clavier
app-activity-log = Journal d’activité
app-install-gitcraft-and-restart = Installer GitCraft { $version } et redémarrer
app-update-to-version = Mettre à jour vers la v{ $version }
app-checking-update = Recherche de mises à jour…
app-update-retry-when-idle = GitCraft est occupé. Cliquez à nouveau sur le bouton de mise à jour à la fin de l’opération en cours.
app-update-unconfirmed = Impossible de confirmer la dernière version. Réessayez avant de redémarrer.
app-downloading-update = Téléchargement de la mise à jour…
app-downloading-update-2 = Téléchargement de la mise à jour { $percent } %
app-installing-gitcraft-update = Installation de la mise à jour de GitCraft…
app-wait-for-the-update-to-finish = Attendez la fin de la mise à jour avant de lancer une autre opération.
app-repositories = Dépôts
app-open = Ouvrir
app-drop-a-folder-or-file-to-open-its-repository = Déposez un dossier ou un fichier pour ouvrir son dépôt Git
app-drop-a-folder-or-file-to-add-to-the-workspace = Déposez un dossier ou un fichier pour ajouter son dépôt Git à l’espace de travail
app-clone = Cloner
app-create = Créer
app-search-repositories = Rechercher des dépôts
app-favorites = Favoris
app-recent = Récents
app-repository-management = Gestion des dépôts
app-no-recent-repositories-yet = Aucun dépôt récent pour l’instant.
app-no-repositories-match = Aucun dépôt ne correspond à « { $filter } ».
app-preparing-the-sample-project = Préparation du projet d’exemple…
app-try-the-sample-project = Essayer le projet d’exemple
app-connect-more-integrations = Connecter d’autres intégrations
app-connect-a-hosting-or-issue-tracking = Connectez un compte d’hébergement ou de suivi de tickets pour voir ses pull requests et ses tickets dans le panneau de gauche et le Launchpad.
app-connect-integrations = Connecter des intégrations
app-resources = Ressources
app-preparing = Préparation…
app-intro-tutorials = Tutoriels d’introduction
app-release-notes = Notes de version
app-documentation = Documentation
app-keyboard-shortcuts-2 = Raccourcis clavier
app-feature-plan-2 = Plan des fonctionnalités
app-about-gitcraft = À propos de GitCraft
app-preparing-a-sample-repository = Préparation d’un dépôt d’exemple…
app-guided-sample-workflows = Parcours d’exemple guidés
app-practice-in-a-disposable-local-repository = Entraînez-vous dans un dépôt local jetable avec ses propres fichiers et son historique. Chaque parcours commence par un nouvel exemple.
app-close = Fermer
app-resume-last-sample = Reprendre le dernier exemple
app-resolve-a-conflict = Résoudre un conflit
app-recover-a-stash = Récupérer un stash
app-review-a-commit = Vérifier un commit
app-review-the-merge-sample = Vérifier l’exemple de fusion
app-the-sample-has-no-active-merge = L’exemple n’a aucune fusion active. Vérifiez le résultat dans le graphe ou démarrez un nouveau conflit depuis Aide.
app-resolve-a-merge-conflict = Résoudre un conflit de fusion
app-the-sample-is-paused-in-a =
    L’exemple est en pause dans une fusion. Ouvrez settings.txt dans la liste des fichiers en conflit.

    Choisissez les modifications à conserver ou modifiez directement le résultat. Après avoir résolu le fichier, choisissez Valider et fusionner dans le panneau de commit.
app-recover-changes-from-a-stash = Récupérer des modifications depuis un stash
app-expand-stashes-and-select-draft-release =
    Dépliez les stashes et sélectionnez « Draft release note edits » pour voir la modification enregistrée. Ouvrez son menu et choisissez Réappliquer le stash.

    La branche actuelle modifie la même ligne. Résolvez notes.txt dans la liste des fichiers en conflit. Vérifiez que les modifications récupérées sont présentes avant de supprimer le stash enregistré.
app-select-document-the-release-checks-in =
    Sélectionnez « Document the release checks » dans le graphe. Ouvrez guide.md dans la liste des fichiers modifiés pour vérifier le diff.

    Activez Inclure les fichiers inchangés et ouvrez checklist.md pour lire la version enregistrée dans ce commit.
app-start-practicing = Commencer à s’entraîner
app-close-sample-tab = Fermer l’onglet d’exemple
app-dismiss-notification = Ignorer la notification
app-copy-error-message = Copier le message d’erreur

## frame.rs

app-minimize = Réduire
app-restore = Restaurer
app-maximize = Agrandir

## guard.rs

app-save-or-discard-the-changes-to = Enregistrez ou abandonnez d’abord les modifications de { $file }.
app-wait-for-the-file-to-finish = Attendez la fin de l’enregistrement du fichier.
app-save-changes-before-closing = Enregistrer les modifications avant de fermer ?
app-save-changes-before-leaving = Enregistrer les modifications avant de quitter ?
app-your-changes-are-lost-if-you =
    { $files }

    Vos modifications seront perdues si vous ne les enregistrez pas.
app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Impossible d’enregistrer pendant que GitCraft installe une mise à jour. Abandonnez ces modifications ou annulez et réessayez une fois l’installation terminée.
app-discard = Abandonner
app-save = Enregistrer

## history.rs

# How long ago something happened, as short as possible: in file history, blame, agents and pull requests. $unit is year, month, week, day, hour, minute or second.
app-age-short =
    { $unit ->
        [year] { $count }a
        [month] { $count }M
        [week] { $count }sem
        [day] { $count }j
        [hour] { $count }h
        [minute] { $count }min
       *[second] { $count }s
    }

## menu.rs

app-check-for-updates-checked-just-now = Rechercher des mises à jour · vérifié à l’instant
app-check-for-updates-checked-minutes-ago = Rechercher des mises à jour · vérifié il y a { $minutes } min
app-check-for-updates = Rechercher des mises à jour
app-new-tab = Nouvel onglet
app-close-tab = Fermer l’onglet
app-reopen-closed-tab = Rouvrir l’onglet fermé
app-clone-repo = Cloner un dépôt…
app-init-repo = Initialiser un dépôt…
app-open-repo = Ouvrir un dépôt…
app-open-repo-in-new-window = Ouvrir le dépôt dans une nouvelle fenêtre…
app-open-repo-management = Ouvrir la gestion des dépôts
app-manage-workspaces = Gérer les espaces de travail…
app-open-repo-in = Ouvrir le dépôt dans { $editor }
app-open-external-terminal = Ouvrir un terminal externe
app-open-in-file-manager = Ouvrir dans le gestionnaire de fichiers
app-file-history-blame = Historique du fichier / blame…
app-preferences = Préférences…
app-sign-out = Se déconnecter
app-exit = Quitter
app-quit = Quitter
app-redo = Refaire
app-undo = Annuler
app-show-left-panel = Afficher le panneau de gauche
app-show-commit-details-panel = Afficher le panneau des détails du commit
app-commit-details-below-graph = Détails du commit sous le graphe
app-show-toolbar-labels = Afficher les libellés de la barre d’outils
app-show-menus-in-title-bar = Afficher les menus dans la barre de titre
app-show-terminal-panel = Afficher le panneau du terminal
app-increase-zoom = Zoom avant
app-decrease-zoom = Zoom arrière
app-reset-zoom-2 = Réinitialiser le zoom
app-toggle-full-screen = Basculer en plein écran
app-activity-log-2 = Journal d’activité
app-command-palette = Palette de commandes
app-guided-sample-workflows-2 = Parcours d’exemple guidés
app-copy-diagnostics = Copier les diagnostics
app-view-activity-logs = Voir les journaux d’activité
app-view-release-notes = Voir les notes de version
app-join-discord = Rejoindre Discord
app-file = Fichier
app-edit = Édition
app-view = Affichage
app-help = Aide
app-diagnostics-copied = Diagnostics copiés
app-version-stage-6 = Version { $version } · Étape 6
app-a-graphical-git-client-built-with = Un client Git graphique écrit en Rust. Chaque action exécute la véritable ligne de commande Git.

## mod.rs

app-could-not-save-preferences = Impossible d’enregistrer les préférences : { $error }

## screen.rs

app-rebased = { $branch } rebasée
app-rebased-detached-head = HEAD détachée rebasée
app-dismiss-rebase-result = Ignorer le résultat du rebase
app-compare = Comparer
app-compare-the-tips-before-and-after = Comparer les extrémités avant et après le rebase
app-history-filters-could-not-be-applied = Les filtres d’historique n’ont pas pu être appliqués
app-this-repository-could-not-be-opened = Ce dépôt n’a pas pu être ouvert
app-clear-history-filters = Effacer les filtres d’historique
app-try-again = Réessayer
app-locate-folder = Localiser le dossier…
app-locate-the-repository-folder = Localiser le dossier du dépôt
app-loading-repository = Chargement du dépôt…

## settings.rs

app-default-profile = Profil par défaut

## tabs.rs

app-repositories-start-screen = Dépôts (écran de démarrage)
app-launchpad = Launchpad
app-workspaces = Espaces de travail
app-new-tab-2 = Nouvel onglet ({ $shortcut })
app-preferences-2 = Préférences
app-notifications = Notifications
# The title of a notification about a failed Git operation. $action is the operation, such as "Pushing…".
app-action-in-repository = { $action } dans { $repository }
app-notifications-unread = Notifications ({ $badge } à lire)
app-tabs-list = Liste des onglets
app-tabs-list-2 = Liste des onglets ({ $shortcut })
app-close-2 = Fermer { $title }
# A line in a repository tab’s tooltip. $names lists the workspaces the repository belongs to.
app-tab-workspaces =
    { $count ->
        [one] Espace de travail : { $names }
       *[other] Espaces de travail : { $names }
    }
app-close-tab-2 = Fermer l’onglet
app-close-other-tabs = Fermer les autres onglets
app-close-tabs-to-the-right = Fermer les onglets à droite
app-rename-tab = Renommer l’onglet
app-move-tab-left = Déplacer l’onglet vers la gauche
app-move-tab-right = Déplacer l’onglet vers la droite
app-drag-to-resize-the-tab-escape = Faites glisser pour redimensionner l’onglet { $title }. Échap annule. Double-cliquez pour ajuster au titre.
app-tab-name = Nom de l’onglet
app-rename = Renommer
app-open-tabs = Onglets ouverts
app-closed-recently = Fermés récemment
# The heading of the profile menu in the tab bar.
app-profiles-heading = PROFILS
app-manage-profiles = Gérer les profils…
app-accounts = Comptes…

## theme.rs

app-follow-system = Suivre le système
app-dark = Sombre
app-light = Clair
app-dark-high-contrast = Sombre (contraste élevé)
app-light-high-contrast = Clair (contraste élevé)

## toolbar.rs

app-fetch-all = Tout récupérer
app-pull-fast-forward-if-possible = Tirer (avance rapide si possible)
app-pull-fast-forward-only = Tirer (avance rapide uniquement)
app-pull-rebase = Tirer (rebase)
# A small label above the repository name in the toolbar.
app-toolbar-repository = dépôt
app-open-repositories = Ouvrir des dépôts
# A small label above the branch name in the toolbar.
app-toolbar-branch = branche
# In the toolbar in place of the branch name when no branch is checked out. $sha is a short commit SHA.
app-toolbar-detached = { $sha } (détachée)
app-filter-branches = Filtrer les branches
app-checkout-a-local-branch = Extraire une branche locale
app-open-worktree = { $name } (ouvrir le worktree)
app-no-matching-branches = Aucune branche correspondante
app-create-branch-b = Créer une branche…    { $menu }+B
app-nothing-to-undo = Rien à annuler
app-undo-2 = Annuler { $action }
app-nothing-to-redo = Rien à refaire
app-redo-2 = Refaire { $action }
app-pull = Tirer
app-pull-is-not-available-when-in = Le pull n’est pas disponible lorsque HEAD est détachée
app-fetch = Récupérer
app-pull-options = Options de pull
app-select-the-default-pull-fetch-operation = Sélectionnez l’opération de pull/récupération par défaut à exécuter en cliquant sur ce bouton
app-set-as-default = Définir par défaut
app-push = Pousser
app-push-is-not-available-when-in = Le push n’est pas disponible lorsque HEAD est détachée
app-branch = Branche
app-create-branch-b-2 = Créer une branche ({ $menu }+B)
app-stash = Stash
app-stash-changes = Remiser les modifications
app-stash-options = Options de stash
app-stash-with-a-title = Remiser avec un titre
app-stash-and-keep-staged-changes = Remiser et conserver les modifications indexées
app-stash-untracked-files-only = Remiser uniquement les fichiers non suivis
app-pop = Réappliquer
app-pop-the-latest-stash = Réappliquer le dernier stash
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Afficher ou masquer le panneau du terminal (Ctrl+`)
app-actions = Actions
app-search = Rechercher
app-search-commits-f = Rechercher des commits ({ $menu }+F)
app-fetch-all-remotes-l = Récupérer tous les distants    { $menu }+L
app-fetch-more-history = Récupérer plus d’historique…
app-add-remote = Ajouter un distant…
app-repository-maintenance = Maintenance du dépôt…
app-compare-commit-ranges = Comparer des plages de commits…
app-recover-commits-from-reflog = Récupérer des commits depuis le reflog…
app-recover-discarded-changes = Récupérer les modifications abandonnées…
app-initialize-edit-gitflow = Initialiser / modifier Gitflow…
app-add-submodule = Ajouter un sous-module…
app-add-a-new-worktree = Ajouter un nouveau worktree…
app-clean-up-local-branches = Nettoyer les branches locales…
app-sparse-checkout = Extraction partielle…
app-git-lfs-enable-for-this-repository = Git LFS : activer pour ce dépôt
app-git-lfs-track-a-pattern = Git LFS : suivre un motif…
app-git-lfs-pull-lfs-files = Git LFS : tirer les fichiers LFS
app-git-lfs-review-cache-cleanup = Git LFS : vérifier le nettoyage du cache…
app-save-or-cancel-the-changes-to = Enregistrez ou annulez les modifications de ce fichier pour rechercher des commits.

## updater.rs

app-an-update-is-ready-restart-gitcraft = Une mise à jour est prête. Redémarrez GitCraft pour l’installer.
app-gitcraft-is-the-newest-version = GitCraft { $version } est la version la plus récente.
app-could-not-check-for-updates = Impossible de rechercher des mises à jour : { $error }
app-the-update-could-not-be-downloaded = La mise à jour n’a pas pu être téléchargée : { $error }
app-could-not-save-preferences-before-restarting = Impossible d’enregistrer les préférences avant le redémarrage : { $error }
app-the-update-could-not-be-installed = La mise à jour n’a pas pu être installée : { $error }

## weblinks.rs

app-isnt-on-a-website-gitcraft-can = { $remote } n’est pas sur un site vers lequel GitCraft peut créer un lien.
app-on-remote = { $link } sur le distant : { $remote }
app-on-remote-2 = Sur le distant : { $remote }

## widgets.rs

# A month in a date, for the MMMM token of the date formats in Preferences. $month is 1 for January through 12 for December.
app-month-name =
    { $month ->
        [1] janvier
        [2] février
        [3] mars
        [4] avril
        [5] mai
        [6] juin
        [7] juillet
        [8] août
        [9] septembre
        [10] octobre
        [11] novembre
       *[12] décembre
    }
# A short month in a date, for the MMM token. $month is 1 for January through 12 for December.
app-month-short =
    { $month ->
        [1] janv.
        [2] févr.
        [3] mars
        [4] avr.
        [5] mai
        [6] juin
        [7] juil.
        [8] août
        [9] sept.
        [10] oct.
        [11] nov.
       *[12] déc.
    }
# A weekday in a date, for the dddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-name =
    { $day ->
        [1] lundi
        [2] mardi
        [3] mercredi
        [4] jeudi
        [5] vendredi
        [6] samedi
       *[7] dimanche
    }
# A short weekday in a date, for the ddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-short =
    { $day ->
        [1] lun.
        [2] mar.
        [3] mer.
        [4] jeu.
        [5] ven.
        [6] sam.
       *[7] dim.
    }
app-time-hours-ago =
    { $count ->
        [one] il y a { $count } heure
       *[other] il y a { $count } heures
    }
app-time-days-ago =
    { $count ->
        [1] hier
        [one] il y a { $count } jour
       *[other] il y a { $count } jours
    }
app-time-weeks-ago =
    { $count ->
        [1] il y a une semaine
        [one] il y a { $count } semaine
       *[other] il y a { $count } semaines
    }
app-time-months-ago =
    { $count ->
        [1] il y a un mois
       *[other] il y a { $count } mois
    }
app-time-years-ago =
    { $count ->
        [1] il y a un an
        [one] il y a { $count } an
       *[other] il y a { $count } ans
    }
app-time-years-or-more-ago = il y a { $count } ans ou plus
