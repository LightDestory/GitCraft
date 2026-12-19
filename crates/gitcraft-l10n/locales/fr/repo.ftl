# Un onglet de dépôt : chargement, actions et résultats, historique et blame d’un fichier, rebase interactif et outil de fusion.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## conflict.rs

repo-base-version = Version de base
repo-common-ancestor = Ancêtre commun
repo-copy-base-version = Copier la version de base
repo-the-base-file-is-empty = Le fichier de base est vide.
repo-review-this-encoding-before-saving = Vérifiez cet encodage avant d’enregistrer
repo-some-original-bytes-could-not-be = Certains octets d’origine n’ont pas pu être décodés. Choisissez l’encodage correct du dépôt pour les préserver. Convertir cette sortie en UTF-8 enregistre le texte affiché et peut remplacer les octets non décodables.
repo-convert-output-to-utf-8 = Convertir la sortie en UTF-8
repo-saved-conflict-markers-remain-to-resolve = { $file } enregistré ; des marqueurs de conflit restent à résoudre
repo-save-this-file-as-utf-8 = Enregistrer ce fichier en UTF-8 ?
repo-the-current-encoding-cannot-preserve-all = L’encodage actuel ne peut pas préserver tous les caractères. Le fichier d’origine est inchangé. Le convertir en UTF-8 avec une marque d’ordre des octets ?
repo-save-as-utf-8 = Enregistrer en UTF-8
repo-loading-conflict = Chargement du conflit…
repo-keep-deletion = Conserver la suppression
repo-keep-modified-file = Conserver le fichier modifié
repo-take-current = Prendre l’actuel ({ $branch })
repo-take-incoming = Prendre l’entrant ({ $branch })
repo-keep-current = Conserver l’actuel
repo-keep-incoming = Conserver l’entrant
repo-previous-conflict = Conflit précédent
repo-next-conflict = Conflit suivant
repo-conflict-of = Conflit { $current } sur { $total }
repo-next-unresolved-file = Fichier non résolu suivant
repo-hide-base = Masquer la base
repo-show-base = Afficher la base
repo-inspect-the-common-ancestor-from-gits = Inspecter l’ancêtre commun depuis l’index de conflit de Git
repo-no-base-added-on-both-sides = Aucune base · Ajouté des deux côtés
repo-no-base-version = Aucune version de base
repo-base-preview-unavailable-for-binary-conflicts = Aperçu de la base indisponible pour les conflits binaires
repo-files-left =
    { $count ->
        [one] { $count } fichier restant
       *[other] { $count } fichiers restants
    }
repo-deleted-in-modified-in = Supprimé dans { $deleted }, modifié dans { $modified }.
repo-this-is-a-binary-file-so = C’est un fichier binaire, ses lignes ne peuvent donc pas être fusionnées ici. Choisissez la version à conserver avec Prendre l’actuel ou Prendre l’entrant.
repo-this-file-has-no-conflict-markers = Ce fichier n’a pas de marqueurs de conflit. Choisissez la version à conserver, ou marquez-le comme résolu depuis la liste des fichiers.
repo-take-all = Tout prendre
repo-no-lines-on-this-side = (aucune ligne de ce côté)
repo-take-this-line = Prendre cette ligne
repo-conflict-markers-remain = des marqueurs de conflit restent
# In the merge tool, how many conflicts in the file still need a choice.
repo-conflicts-left =
    { $count ->
        [one] { $count } conflit restant
       *[other] { $count } conflits restants
    }
repo-edited-by-hand = modifié à la main
repo-all-conflicts-decided = tous les conflits tranchés
repo-output = Sortie
repo-create-conflict-chunks = Créer des blocs de conflit
repo-save-output = Enregistrer la sortie
repo-type-in-the-output-directly = Saisissez directement dans la sortie
repo-auto-resolve-with-ai = Résoudre automatiquement avec l’IA
repo-resolving = Résolution…
repo-ask-the-ai-preferences-ai-to = Demandez à l’IA ({ core-ai-settings }) de fusionner les deux côtés ; vérifiez le résultat avant d’enregistrer
# How sure the AI is about a conflict resolution it suggests. $confidence is high, medium or low.
repo-ai-confidence =
    { $confidence ->
        [high] Confiance élevée
        [medium] Confiance moyenne
       *[low] Confiance faible
    }
repo-the-conflict-or-your-output-changed = Le conflit ou votre sortie a changé. La suggestion obsolète de l’IA n’a pas été appliquée.
repo-the-output-was-being-saved-so = La sortie était en cours d’enregistrement, la suggestion de l’IA n’a donc pas été appliquée. Redemandez une fois l’enregistrement terminé.
repo-the-update-is-installing-so-the-ai = GitCraft installe une mise à jour, la suggestion de l’IA n’a donc pas été appliquée.
repo-ai-suggestion-is-in-the-output = La suggestion de l’IA est dans la sortie - vérifiez-la, puis Enregistrer la sortie

## history.rs

repo-file-history = Historique du fichier
repo-close-esc = Fermer (Échap)
repo-apply-gits-blame-ignore-lists-including = Appliquer les listes d’ignorance de blame de Git, y compris .git-blame-ignore-revs lorsqu’il est présent
repo-ignore-revisions = Ignorer des révisions
repo-blame = Blame
repo-history = Historique
repo-could-not-load-file-history = Impossible de charger l’historique du fichier : { $error }
repo-retry = Réessayer
repo-loading-history = Chargement de l’historique…
repo-no-commits-touch-this-file = Aucun commit ne touche ce fichier.
repo-working-folder-current = Dossier de travail (actuel)
repo-copied-from = Copié depuis
repo-renamed-from = Renommé depuis
repo-path-then = Chemin à l’époque : { $path }
repo-double-click-to-view-on-the = Double-cliquez pour afficher dans le graphe
repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Double-cliquez pour afficher dans le graphe
repo-load-older-history = Charger l’historique plus ancien
repo-loading-older-history = Chargement de l’historique plus ancien…
repo-retry-older-history = Réessayer l’historique plus ancien
repo-view-on-graph = Afficher dans le graphe
repo-loading-blame = Chargement du blame…
repo-loading-file-history = Chargement de l’historique du fichier…
repo-select-a-revision-from-this-files = Sélectionnez une révision dans l’historique chargé de ce fichier pour voir son blame.
repo-this-commit-is-outside-the-loaded = Ce commit est en dehors du graphe chargé ou de ses filtres actuels. L’historique du fichier reste ouvert.
repo-loading = Chargement…
repo-this-file-exceeds-the-preview-limit = Ce fichier dépasse la limite d’aperçu. Ouvrez-le dans un éditeur externe pour l’inspecter.
repo-binary-file = Fichier binaire
# Above blame, before a link to copy the file text. $count is how many lines the file has.
repo-blame-line-count =
    { $count ->
        [one] { $count } ligne
       *[other] { $count } lignes
    }
repo-copy-file-text = Copier le texte du fichier
repo-you = Vous
# In blame, in place of the age of a line that is not committed yet.
repo-blame-uncommitted = non validé
repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Cliquez pour afficher dans le graphe
repo-not-committed-yet = Pas encore validé
repo-blame-revision-actions = Actions sur la révision du blame
repo-view-previous-revision = Voir la révision précédente
repo-no-previous-revision = Aucune révision précédente
repo-view-originating-commit = Voir le commit d’origine
repo-copy-commit-sha = Copier le SHA du commit

## local_work.rs

repo-detached = HEAD détachée { $sha }
repo-no-remote = Aucun distant
repo-last-fetch-failed = La dernière récupération a échoué
repo-auto-fetch-off = Récupération automatique désactivée
repo-fetch-pending = Récupération en attente
repo-fetch-overdue = Récupération en retard
repo-fetched-recently = Récupéré récemment
repo-local-work = Travail local
repo-reviews = Revues
repo-open-a-repository-to-see-its = Ouvrez un dépôt pour voir ses modifications en cours, ses worktrees et l’état de récupération.
repo-open-a-repository = Ouvrir un dépôt
repo-filter-repositories-or-branches = Filtrer les dépôts ou les branches
repo-no-open-repositories-match-this-filter = Aucun dépôt ouvert ne correspond à ce filtre.
repo-open-a-git-repository = Ouvrir un dépôt Git
repo-merge-in-progress = Fusion en cours
repo-rebase-in-progress = Rebase en cours
repo-cherry-pick-in-progress = Cherry-pick en cours
repo-revert-in-progress = Inversion en cours
repo-git-operation-in-progress = Opération Git en cours
repo-repository-unavailable = Dépôt indisponible
repo-repository-unavailable-showing-last-known-detail = Dépôt indisponible. Affichage des derniers détails connus.
repo-working-tree-clean = Arbre de travail propre
# How many changes are staged and not staged in a repository.
repo-staged-and-unstaged =
    { $staged ->
        [one] { $staged } indexé
       *[other] { $staged } indexés
    } · { $unstaged ->
        [one] { $unstaged } non indexé
       *[other] { $unstaged } non indexés
    }
repo-linked-worktrees =
    { $count ->
        [one] { $count } worktree lié
       *[other] { $count } worktrees liés
    }
repo-last-successful-fetch = Dernière récupération réussie { $time }
repo-repository-details-pending = Détails du dépôt en attente
repo-open-working-changes = Ouvrir les modifications en cours
repo-open-working-changes-for = Ouvrir les modifications en cours de { $repository }

## rebase.rs

repo-there-are-no-commits-to-rebase = Aucun commit à rebaser.
repo-some-selected-commits-are-no-longer = Certains commits sélectionnés ne sont plus dans le graphe. Sélectionnez-les à nouveau.
repo-cherry-pick-a-merge-commit-individually = Appliquez un commit de fusion individuellement avec cherry-pick pour choisir le parent avec lequel le comparer.
repo-no-commits-to-review = Aucun commit à vérifier
repo-and-more = Et { $count } de plus.
# $names is a list of commits, one per line.
repo-merge-commits-excluded =
    Les commits de fusion nécessitent un cherry-pick individuel pour choisir un parent. Vérifier les autres commits sélectionnés ?

    Exclus du plan
    { $names }
repo-review-commits =
    { $count ->
        [one] Vérifier { $count } commit
       *[other] Vérifier { $count } commits
    }
repo-review-selected-commits = Vérifier les commits sélectionnés
# $newer is how many newer commits get new IDs too.
repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Le renommage change l’identifiant de ce commit. Vérifiez le message avant d’enregistrer. Vous pouvez annuler avec Annuler.
        [one] Le renommage change l’identifiant de ce commit et celui de { $newer } commit plus récent. Vérifiez le message avant d’enregistrer. Vous pouvez annuler avec Annuler.
       *[other] Le renommage change l’identifiant de ce commit et ceux de { $newer } commits plus récents. Vérifiez le message avant d’enregistrer. Vous pouvez annuler avec Annuler.
    }
repo-commit-message-first-line-is-the = Message de commit (la première ligne est le résumé)
repo-rename-commit = Renommer le commit
repo-drop-commits-confirm =
    { $count ->
        [one] Voulez-vous vraiment abandonner { $count } commit ?
       *[other] Voulez-vous vraiment abandonner { $count } commits ?
    }
repo-pick-commits-next-to-each-other = Choisissez des commits consécutifs sur la branche extraite pour les squasher ensemble.
repo-pick-commits-next-to-each-other-2 = Choisissez des commits consécutifs pour les squasher ensemble.
repo-there-is-no-older-commit-to = Il n’y a pas de commit plus ancien dans lequel squasher.
repo-pick = Choisir
repo-reword = Reformuler
repo-squash = Squasher
repo-fixup = Corriger
repo-edit = Modifier
repo-drop = Abandonner
repo-interactive-cherry-pick = Cherry-pick interactif
repo-interactive-rebase = Rebase interactif
repo-cherry-picking-commits-onto =
    { $count ->
        [one] Application de { $count } commit sur { $onto } avec cherry-pick
       *[other] Application de { $count } commits sur { $onto } avec cherry-pick
    }
repo-rebasing-commits-onto =
    { $count ->
        [one] Rebasage de { $count } commit sur { $onto }
       *[other] Rebasage de { $count } commits sur { $onto }
    }
repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasage de { $count } commit sur le début de l’historique
       *[other] Rebasage de { $count } commits sur le début de l’historique
    }
repo-cancel-esc = Annuler (Échap)
repo-newest-at-the-top-drag-rows = Le plus récent en haut. Faites glisser les lignes ou utilisez Ctrl+↑ ↓ pour les réordonner. Squash combine les messages, Corriger conserve le message précédent et Modifier met en pause pour modifier.
repo-skip-checks-that-git-allows-rewording = Ignorer les vérifications que Git permet de contourner en reformulant
repo-move-down-ctrl = Descendre (Ctrl+↓)
repo-move-up-ctrl = Monter (Ctrl+↑)
repo-finish-editing-the-message-first = Terminez d’abord la modification du message
repo-run-after-this-commit = Exécuter après ce commit
repo-optional-shell-command = Commande shell facultative
repo-run = Exécuter { $command }
repo-update-message = Mettre à jour le message
repo-cancel = Annuler
repo-start-cherry-pick = Démarrer le cherry-pick
repo-start-rebase = Démarrer le rebase
repo-cancel-cherry-pick = Annuler le cherry-pick
repo-cancel-rebase = Annuler le rebase
repo-reset = Réinitialiser
repo-autosquash = Autosquash
repo-commits-kept =
    { $kept ->
        [one] { $kept } commit conservé sur { $total }
       *[other] { $kept } commits conservés sur { $total }
    }
repo-commits-kept-first-picked =
    { $kept ->
        [one] { $kept } commit conservé sur { $total } · le premier commit sera choisi car il n’a pas de commit antérieur avec lequel le combiner
       *[other] { $kept } commits conservés sur { $total } · le premier commit sera choisi car il n’a pas de commit antérieur avec lequel le combiner
    }

## repo.rs

repo-failed-at = { $name } a échoué à { $time }.
repo-last-succeeded-at = { $name } a réussi pour la dernière fois à { $time }.
repo-fetch = Récupérer { $remote }
repo-fetch-all = Tout récupérer
repo-no-matching-fetch-recorded-in-this = Aucune récupération correspondante enregistrée dans cette session GitCraft.
repo-create-branch = Créer une branche
repo-rename-branch = Renommer la branche
repo-delete-branch = Supprimer la branche
repo-checkout = Extraire
repo-set-upstream = Définir l’upstream
repo-fetch-2 = Récupérer
repo-pull = Tirer
repo-push = Pousser
repo-merge = Fusionner
repo-abort-merge = Abandonner la fusion
repo-rebase = Rebaser
repo-commit = Valider
repo-pop-stash = Réappliquer le stash
repo-apply-stash = Appliquer le stash
repo-create-branch-from-stash = Créer une branche depuis le stash
repo-discard-changes = Abandonner les modifications
repo-delete-file = Supprimer le fichier
repo-download-lfs-object = Télécharger l’objet LFS
repo-restore-lfs-working-file = Restaurer le fichier LFS de travail
repo-update-submodule-url = Mettre à jour l’URL du sous-module
repo-git-operation = Opération Git
repo-staging = Indexation…
repo-staging-all-changes = Indexation de toutes les modifications…
repo-unstaging = Désindexation…
repo-unstaging-all-changes = Désindexation de toutes les modifications…
repo-updating = Mise à jour…
repo-fetching = Récupération…
repo-fetching-history = Récupération de l’historique…
repo-pulling = Pull en cours…
repo-pushing = Push en cours…
repo-pushing-tag = Push de l’étiquette…
repo-deleting-remote-tag = Suppression de l’étiquette distante…
repo-committing = Validation…
repo-checking-out = Extraction…
repo-checking-out-remote-branch = Extraction de la branche distante…
repo-merging = Fusion…
repo-rebasing = Rebasage…
repo-downloading-lfs-object = Téléchargement de l’objet LFS…
repo-restoring-lfs-working-file = Restauration du fichier LFS de travail…
repo-stashing = Remisage…
repo-working = Travail en cours…
repo-the-repository-read-stopped-unexpectedly = La lecture du dépôt s’est arrêtée de façon inattendue.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft a cessé de recevoir les événements de modification de fichiers du système, les modifications faites à l’extérieur peuvent donc ne pas apparaître tant que vous n’actualisez pas : { $error }
repo-changes-made-outside-gitcraft-wont-show = Les modifications faites en dehors de GitCraft n’apparaîtront qu’après actualisation : { $error }
repo-the-repository-is-no-longer-open = Le dépôt n’est plus ouvert.
repo-choose-what-to-do-with-your = Choisissez quoi faire de vos modifications non validées avant d’extraire { $target }.
repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Conserver les modifications : reporter les modifications compatibles et laisser les fichiers indexés tels quels.
repo-checkout-stash-and-commit =
    { "" }

    Remiser : enregistrer le travail indexé, non indexé et non suivi dans un stash nommé.

    Valider d’abord : rester sur la branche actuelle et ouvrir le panneau de commit.
repo-checkout-discard-details =
    { "" }

    Abandonner : effacer les modifications non validées après confirmation.
repo-local-changes-block-checkout = Les modifications locales bloquent l’extraction
repo-switch-with-uncommitted-changes = Changer de branche avec des modifications non validées ?
repo-bring-changes = Conserver les modifications
repo-stash-and-continue = Remiser et continuer
repo-stash-and-switch = Remiser et changer
repo-commit-first = Valider d’abord
repo-discard-and-switch = Abandonner et changer
repo-discard-changes-and-switch = Abandonner les modifications et changer ?
repo-staged-unstaged-and-untracked-changes-will = Les modifications indexées, non indexées et non suivies seront abandonnées avant d’extraire { $target }. GitCraft conserve une sauvegarde de récupération.
repo-pull-integrates-changes-from-your-configured = { " " }Tirer intègre les modifications de votre upstream configuré et peut vous demander de remiser d’abord les modifications locales.
repo-the-remote-branch-has-commits-you =
    La branche distante a des commits que vous n’avez pas. Récupérez { $remote } pour vérifier les dernières références.{ $pull }

    Le push forcé envoie { $branch } vers { $remote }/{ $destination }, en remplaçant l’extrémité distante vérifiée. Git refuse la mise à jour si le distant change encore.
repo-push-rejected = Push refusé
repo-fetch-remote = Récupérer le distant
repo-force-push = Forcer le push
repo-no-remote-to-push-to = Aucun distant vers lequel pousser
repo-this-repository-has-no-remote-to = Ce dépôt n’a aucun distant vers lequel pousser. Voulez-vous en ajouter un ? Connectez une URL existante ou créez un dépôt sur un compte d’hébergement connecté.
repo-add-remote = Ajouter un distant
repo-update-push-destination = Mettre à jour la destination de push
repo-the-remote-or-push-destination-needs = Le distant ou la destination de push doit être revérifié. Récupérez les distants, vérifiez la destination et ses derniers commits, puis relancez Pousser pour vérifier le nouvel état. Tirer peut vous guider pour remiser temporairement les modifications locales si elles bloquent l’intégration.
repo-fetch-remotes = Récupérer les distants
repo-remote-rejected-the-push = Le distant a refusé le push
repo-review-the-servers-reason-and-use =
    Vérifiez la raison du serveur et utilisez une destination autorisée ou résolvez l’exigence indiquée avant de réessayer.

    { $details }
repo-open-terminal = Ouvrir un terminal
repo-local-changes-block-the-pull = Les modifications locales bloquent le pull
repo-stash-and-pull = Remiser et tirer
repo-ssh-found-a-different-key-than = SSH a trouvé une clé différente de celle enregistrée pour cet hôte. Demandez à l’administrateur du serveur de confirmer la nouvelle empreinte. Une fois vérifiée, mettez à jour l’entrée de l’hôte dans votre fichier known_hosts SSH et relancez la commande Git.
repo-ssh-could-not-verify-the-servers = SSH n’a pas pu vérifier l’identité du serveur. Vérifiez l’empreinte attendue auprès de votre hôte ou de l’administrateur du serveur. Relancez la commande Git dans un terminal et acceptez la clé seulement si l’empreinte affichée correspond.
repo-fingerprint-reported-by-ssh =
    { $instructions }

    Empreinte signalée par SSH : { $fingerprint }
repo-ssh-host-key-changed = La clé d’hôte SSH a changé
repo-ssh-host-key-needs-verification = La clé d’hôte SSH doit être vérifiée
repo-working-in-repositories =
    { $count ->
        [one] Travail dans { $count } dépôt…
       *[other] Travail dans { $count } dépôts…
    }
repo-removed-orig-backup-files =
    { $count ->
        [one] { $count } fichier de sauvegarde .orig supprimé
       *[other] { $count } fichiers de sauvegarde .orig supprimés
    }
repo-squash-merge-into = Squasher et fusionner { $branch } dans { $into }

## workspace.rs

repo-all = Tout
repo-changes = Modifications
repo-behind = En retard
repo-missing = Manquants
repo-workspace = Espace de travail
repo-add-from-hosting-services = Ajouter depuis les services d’hébergement
repo-close = Fermer
repo-search-repositories = Rechercher des dépôts
repo-clone-with = Cloner avec
repo-for-newly-added-repositories = pour les dépôts nouvellement ajoutés
repo-no-hosting-account-is-connected-connect = Aucun compte d’hébergement n’est connecté. Connectez GitHub, GitLab, Bitbucket ou Azure DevOps dans Préférences pour lister ses dépôts.
repo-loading-repositories = Chargement des dépôts…
repo-no-repositories = Aucun dépôt.
repo-private = Privé
repo-add-count-repositories =
    { $count ->
        [one] Ajouter { $count } dépôt
       *[other] Ajouter { $count } dépôts
    }
repo-clone-after-adding = Cloner après l’ajout
repo-open-integrations = Ouvrir les intégrations
repo-select-at-least-one-repository = Sélectionnez au moins un dépôt
repo-added-repositories-to-workspace =
    { $count ->
        [one] { $count } dépôt ajouté à l’espace de travail
       *[other] { $count } dépôts ajoutés à l’espace de travail
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Ce dépôt est déjà dans l’espace de travail
       *[other] Ces dépôts sont déjà dans l’espace de travail
    }
repo-choose-where-to-clone-the-new = Choisissez où cloner les nouveaux dépôts
repo-this-workspace-no-longer-exists = Cet espace de travail n’existe plus.
repo-change-workspace-colour = Changer la couleur de l’espace de travail
repo-workspace-colour = Couleur de l’espace de travail
repo-colour = Couleur { $number }
repo-export = Exporter
repo-save-this-workspace-as-a-file = Enregistrer cet espace de travail dans un fichier à partager ou sauvegarder
repo-add-a-folder-a-remote-url = Ajouter un dossier, une URL distante ou un dépôt hébergé
repo-add-repositories = Ajouter des dépôts
# Beside the repository count of a workspace. $status is conflicts, changes, behind or missing.
repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflit
               *[other] { $count } conflits
            }
        [changes] { $count } avec des modifications
        [behind] { $count } en retard
       *[missing] { $count } manquants
    }
repo-read-branch-and-working-copy-status = Relire l’état des branches et de la copie de travail
repo-refresh = Actualiser
repo-fetch-every-cloned-repository = Récupérer chaque dépôt cloné
repo-pull-all = Tout tirer
repo-pull-every-cloned-repository = Tirer chaque dépôt cloné
repo-open-all = Tout ouvrir
repo-open-every-cloned-repository-in-tabs = Ouvrir chaque dépôt cloné dans des onglets
repo-clone-missing = Cloner les manquants
repo-clone-the-missing-repositories-that-have = Cloner les dépôts manquants qui ont un distant enregistré
repo-this-workspace-has-no-repositories-yet = Cet espace de travail n’a encore aucun dépôt. Ajoutez un dossier ou une URL distante.
repo-no-repositories-to-show = Aucun dépôt à afficher.
repo-no-repositories-match-this-search-or = Aucun dépôt ne correspond à cette recherche ou à ce filtre.
repo-choose-where-to-clone-the-missing = Choisissez où cloner les dépôts manquants
repo-removed-the-repository-from-the-workspace = Dépôt retiré de l’espace de travail
repo-choose-where-to-clone-the-repository = Choisissez où cloner le dépôt
repo-choose-the-repository-folder = Choisissez le dossier du dépôt
repo-export-workspace = Exporter l’espace de travail
repo-gitcraft-workspace = Espace de travail GitCraft
repo-could-not-write-the-workspace = Impossible d’écrire l’espace de travail : { $error }
repo-exported-the-workspace-to = Espace de travail exporté vers { $file }
repo-choose-a-gitcraft-workspace-file = Choisissez un fichier d’espace de travail GitCraft
repo-imported-repositories-into =
    { $count ->
        [one] { $count } dépôt importé dans { $name }
       *[other] { $count } dépôts importés dans { $name }
    }
repo-remote-url = URL distante
repo-local-folder = Dossier local
repo-add-a-local-folder-a-remote = Ajoutez un dossier local, une URL distante à cloner plus tard, ou des dépôts déjà ouverts dans GitCraft.
repo-browse-hosted-repositories = Parcourir les dépôts hébergés…
repo-add = Ajouter
repo-enter-a-repository-url-or-path = Saisissez une URL ou un chemin de dépôt, sans options de commande
repo-is-not-a-git-repository = { $folder } n’est pas un dépôt Git
repo-choose-a-folder-enter-a-remote = Choisissez un dossier, saisissez un distant ou sélectionnez un dépôt
repo-choose-a-repository-to-add = Choisissez un dépôt à ajouter
repo-no-missing-repository-has-a-saved = Aucun dépôt manquant n’a de distant enregistré. Utilisez Localiser… pour lier un dossier existant.
repo-every-repository-in-this-workspace-is = Tous les dépôts de cet espace de travail sont déjà sur cette machine
repo-cloning-repositories =
    { $count ->
        [one] Clonage de { $count } dépôt…
       *[other] Clonage de { $count } dépôts…
    }
repo-cloned-but-workspace-changed =
    { $count ->
        [one] { $count } dépôt cloné sur { $total }, mais l’espace de travail a changé entre-temps. Clones : { $locations }
       *[other] { $count } dépôts clonés sur { $total }, mais l’espace de travail a changé entre-temps. Clones : { $locations }
    }
repo-cloned-of-total =
    { $count ->
        [one] { $count } dépôt cloné sur { $total }
       *[other] { $count } dépôts clonés sur { $total }
    }
repo-cloned-of-total-with-errors =
    { $count ->
        [one] { $count } dépôt cloné sur { $total }. { $errors }
       *[other] { $count } dépôts clonés sur { $total }. { $errors }
    }
repo-has-a-different-origin = { $folder } a une origine différente ({ $remote })
repo-linked = { $name } lié
repo-not-cloned = Non cloné
repo-folder-not-found = Dossier introuvable
repo-checking = Vérification…
repo-double-click-to-open =
    { $remote }
    { $path }
    Double-cliquez pour ouvrir
repo-double-click-to-open-2 =
    { $subtitle }
    Double-cliquez pour ouvrir
repo-open-repository = Ouvrir le dépôt
repo-fetch-repository = Récupérer le dépôt
repo-pull-repository = Tirer le dépôt
repo-open-in-file-manager = Ouvrir dans le gestionnaire de fichiers
repo-remove-from-workspace = Retirer de l’espace de travail
repo-clone-this-repository = Cloner ce dépôt
repo-clone = Cloner
repo-use-a-folder-that-already-has = Utiliser un dossier qui contient déjà ce dépôt
repo-locate = Localiser…
repo-unavailable = Indisponible
repo-conflicts = Conflits
repo-clean = Propre
repo-undo-pick = Annuler la résolution
repo-redo-pick = Rétablir la résolution
repo-next-unpicked = Bloc non résolu suivant
repo-search-output = Rechercher dans la sortie
repo-confirm-output-link = Ouvrir ce lien du résultat du conflit dans le navigateur ?
