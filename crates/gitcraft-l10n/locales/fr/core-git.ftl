# Messages des opérations Git (le cœur).
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## actions.rs

core-git-the-branch-commit-or-push-destination = La branche, le commit ou la destination de push a changé pendant la vérification du distant.
core-git-force-push-requires-a-local-branch = Le push forcé nécessite une branche locale.
core-git-the-current-branch-is-no-longer = La branche actuelle n’est plus disponible.
core-git-set-a-single-push-destination-for = Définissez une seule destination de push pour cette branche avant de forcer le push.
core-git-this-push-mapping-requires-an-explicit = Cette correspondance de push nécessite une destination explicite avant le push forcé.
core-git-the-push-destination-could-not-be = La destination de push n’a pas pu être résolue.
core-git-force-push-requires-a-branch-destination = Le push forcé nécessite une destination de branche.
core-git-force-push-requires-one-explicitly-reviewed = Le push forcé nécessite une URL de push explicitement relue.
# $kind is the reference type: branch or tag.
core-git-enter-a-name =
    { $kind ->
        [branch] Saisissez un nom de branche.
       *[tag] Saisissez un nom d’étiquette.
    }
core-git-unknown-git-reference-type = Type de référence Git inconnu.
# $kind is the reference type: branch or tag.
core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Saisissez un nom de branche valide. Git réserve les tirets initiaux et certains caractères.
       *[tag] Saisissez un nom d’étiquette valide. Git réserve les tirets initiaux et certains caractères.
    }
core-git-no-local-changes-to-save = Aucune modification locale à enregistrer
core-git-there-are-no-changes-to-discard = Aucune modification à abandonner.
core-git-resolve-the-conflicts-in-working-changes = Résolvez les conflits dans Modifications en cours. Le stash a été conservé.
core-git-pulled-successfully-but-reapplying-your-local = Tiré avec succès, mais la réapplication de vos modifications locales a causé des conflits.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-checkout-and-restore-stashed-changes = extraire { $to } et restaurer les modifications remisées
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-checkout = extraire { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-branch = créer la branche { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-branch = supprimer la branche { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rename-branch = renommer { $from } en { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-tag = créer l’étiquette { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-reset = réinitialiser
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-tag = supprimer l’étiquette { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-discard-changes = abandonner les modifications
core-git-undo-history-exceeds-the-storage-limit = L’historique d’annulation dépasse la limite de stockage.
core-git-undo-history-is-not-a-regular-file = L’historique d’annulation n’est pas un fichier ordinaire.
core-git-invalid-undo-storage-path = Chemin de stockage d’annulation non valide.
core-git-operation-branch = Branche
core-git-operation-checkout = Extraction
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configuration
core-git-operation-fetch = Récupération
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspection
core-git-operation-merge = Fusion
core-git-operation-other = Autre
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Distant
core-git-operation-repository-setup = Configuration du dépôt
core-git-operation-revert = Inversion
# A kind of Git operation, as the Activity Log filters them.
core-git-operation-stage = Indexation
core-git-operation-stash = Stash
core-git-operation-submodule = Sous-module
core-git-operation-tag = Étiquette
core-git-operation-undo = Annulation
core-git-operation-working-changes = Modifications en cours
core-git-operation-worktree = Worktree
core-git-save-undo-history = Enregistrer l’historique d’annulation
# The result of a Git operation that was stopped before it finished.
core-git-cancelled = Annulé
core-git-finish-or-abort-the-current-merge = Terminez ou abandonnez la fusion, le rebase ou le rejeu en cours avant de remiser. Son état de conflit a été conservé.
core-git-choose-how-to-handle-your-uncommitted = Choisissez comment gérer vos modifications non validées avant l’extraction.
core-git-could-not-save-local-changes-in =
    Impossible d’enregistrer les modifications locales dans un stash.

    { $message }
core-git-could-not-verify-the-stash-git = Impossible de vérifier le stash créé par Git. Vérifiez les stashes avant de changer de branche.
core-git-your-local-changes-are-saved-in = Vos modifications locales sont enregistrées dans le stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } n’est plus disponible. Actualisez le dépôt et réessayez.
core-git-squashed-review-and-commit-the-staged = Squash de { $ref_name } ; vérifiez et validez les modifications indexées
core-git-merged = Fusion de { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = La cible de l’extraction est indisponible. Actualisez le dépôt et réessayez.
core-git-already-checked-out = Extraction déjà faite : { $target }
core-git-changes-before-checking-out = Modifications avant l’extraction de { $target }
core-git-checked-out = Extraction de { $target }
core-git-local-changes-block-this-checkout =
    Les modifications locales bloquent cette extraction.

    { $message }
core-git-that-remote-branch-is-no-longer = Cette branche distante n’est plus disponible. Actualisez le dépôt et réessayez.
core-git-local-branch-does-not-track-create = La branche locale « { $local } » ne suit pas « { $remote_branch } ». Créez une branche locale au nom différent à partir du commit distant sélectionné, ou modifiez explicitement son upstream avant de l’extraire.
core-git-changes-before-checking-out-2 = Modifications avant l’extraction de { $remote_branch }
core-git-the-local-branch-changed-during-checkout = La branche locale a changé pendant l’extraction. Actualisez et réessayez.
core-git-the-local-branch-is-checked-out =
    { $error }

    La branche locale { $local } est extraite.
core-git-the-local-branch-changed-during-the = La branche locale a changé pendant l’avance rapide. Actualisez et vérifiez son état actuel.
core-git-checked-out-and-fast-forwarded-it = { $local } extraite et avancée rapidement jusqu’à { $remote_branch }
core-git-fast-forwarded-to = { $local } avancée rapidement jusqu’à { $remote_branch }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-fast-forward = avancer rapidement { $branch }
core-git-checked-out-2 = { $local } extraite
core-git-is-already-up-to-date-with = { $local } est déjà à jour par rapport à { $remote_branch }.
core-git-is-ahead-of = { $local } est en avance sur { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } a divergé de { $remote_branch }. Fusionnez ou rebasez pour les combiner.
core-git-checked-out-3 = { $local } extraite. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } a changé pendant l’extraction, { $local } n’y a donc pas été liée. Extrayez-la à nouveau pour l’y lier.
core-git-could-not-be-linked-to = { $message } { $local } n’a pas pu être liée à { $remote_branch } : { $detail }
core-git-linked-to = { $local } liée à { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Choisissez un parent de ce commit de fusion (1–{ $count }).
core-git-cherry-picked-commit = Commit appliqué avec cherry-pick
core-git-reverted-commit = Commit inversé
core-git-the-selected-stash-no-longer-exists = Le stash sélectionné n’existe plus. Actualisez la liste des stashes et réessayez.
core-git-staged = Indexé
core-git-unstaged = Non indexé
core-git-staged-all-changes = Toutes les modifications indexées
core-git-unstaged-all-changes = Toutes les modifications désindexées
core-git-the-file-has-no-containing-folder = Le fichier n’a pas de dossier parent.
core-git-only-regular-files-inside-the-current = Seuls les fichiers ordinaires du dossier de travail actuel peuvent être supprimés.
core-git-this-file-is-no-longer-in = Ce fichier n’est plus dans les modifications en cours. Actualisez avant de le supprimer.
core-git-could-not-delete = Impossible de supprimer { $file } : { $error }
core-git-deleted-from-the-working-directory = { $file } supprimé du dossier de travail
core-git-the-working-changes-no-longer-match = Les modifications en cours ne correspondent plus à cet aperçu. Revérifiez-les avant d’abandonner.
core-git-restored-discarded-changes = Modifications abandonnées restaurées
core-git-resolve-and-stage-every-conflicted-file = Résolvez et indexez chaque fichier en conflit avant de valider. Tout valider ne peut pas résoudre les conflits automatiquement.
core-git-type-a-commit-summary-first = Saisissez d’abord un résumé de commit
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-amend-commit = amender le commit
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-commit = valider
core-git-amended-previous-commit = Commit précédent amendé
core-git-committed = Validé
core-git-the-pull-request-has-an-invalid = La pull request a un commit source non valide.
core-git-the-pull-request-changed-during-checkout = La pull request a changé pendant l’extraction. Actualisez-la et réessayez.
core-git-checked-out-the-pull-requests-source = Commit source de la pull request extrait
core-git-created-branch-but-could-not-check =
    Branche { $name } créée, mais impossible de l’extraire.

    { $message }
core-git-created-and-checked-out = { $name } créée et extraite
core-git-created-branch = Branche { $name } créée
core-git-the-local-branch-is-protected-or = La branche locale est protégée ou ne correspond plus au commit fusionné.
core-git-deleted = Branche { $name } supprimée
core-git-the-remote-branch-is-no-longer = La branche distante n’est plus configurée.
core-git-the-remote-branch-name-is-invalid = Le nom de la branche distante n’est pas valide.
core-git-deleted-2 = { $remote_branch } supprimée
core-git-the-branchs-upstream-changed-refresh-and = L’upstream de la branche a changé. Actualisez et réessayez.
core-git-the-branchs-upstream-configuration-has-several = La configuration upstream de la branche contient plusieurs entrées. Corrigez-la avant de supprimer la branche distante.
core-git-the-branchs-upstream-isnt-a-remote = L’upstream de la branche n’est pas une branche distante.
core-git-pushes-to-several-or-no-addresses = { $remote } pousse vers plusieurs adresses ou aucune. Supprimez { $remote_branch } séparément.
core-git-could-not-check-s-default-branch = Impossible de vérifier la branche par défaut de { $remote }, rien n’a donc été supprimé : { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } ne signale aucune branche par défaut, rien n’a donc été supprimé. Supprimez { $remote_branch } séparément.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } est la branche par défaut du distant. Supprimez seulement { $name }, ou changez d’abord la branche par défaut sur le service d’hébergement.
core-git-deleted-locally-could-not-delete = Branche { $name } supprimée localement. Impossible de supprimer { $remote_branch } : { $message }
core-git-deleted-and = Branches { $name } et { $remote_branch } supprimées
core-git-renamed-to = Branche { $old } renommée en { $new }
core-git-created-tag = Étiquette { $name } créée
core-git-deleted-tag = Étiquette { $name } supprimée
core-git-choose-a-valid-tag-name = Choisissez un nom d’étiquette valide.
core-git-the-selected-remote-no-longer-exists = Le distant sélectionné n’existe plus.
core-git-local-tag-no-longer-exists = L’étiquette locale { $name } n’existe plus.
# After pushing a tag or deleting it from a remote. $action is push or delete.
core-git-pushed-tag =
    { $action ->
        [delete] Étiquette { $name } supprimée de { $remote }
       *[push] Étiquette { $name } poussée vers { $remote }
    }
core-git-fetched-all-remotes = Tous les distants récupérés
core-git-check-out-a-local-branch-before = Extrayez une branche locale avant de tirer.
core-git-set-an-upstream-branch-before-pulling = Définissez une branche upstream avant de tirer.
core-git-pulled-fast-forward-only = Tiré (avance rapide uniquement)
core-git-pulled-rebase = Tiré (rebase)
core-git-pulled = Tiré
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-pull-local-branch = tirer (branche locale)
core-git-review-the-branch-and-destination-again = Revérifiez la branche et la destination avant de forcer le push.
core-git-the-branch-commit-push-destination-or = La branche, le commit, la destination de push ou l’extrémité distante a changé après confirmation. Revérifiez le push.
core-git-pushed-the-reviewed-commit = Commit relu poussé
core-git-push-is-not-available-when-in = Le push n’est pas disponible lorsque HEAD est détachée
core-git-this-repository-has-no-remote-to = Ce dépôt n’a aucun distant vers lequel pousser. Ajoutez-en un d’abord.
core-git-pushed-2 = Branche { $branch } poussée
core-git-force-pushed = Branche { $name } poussée de force
core-git-local-branch-no-longer-exists = La branche locale { $branch } n’existe plus.
core-git-choose-a-server-remote-for-this = Choisissez un distant serveur pour cette branche avant de pousser.
core-git-the-branch-upstream-must-point-to = L’upstream de la branche doit pointer vers une branche distante.
core-git-the-branch-no-longer-exists = La branche n’existe plus.
core-git-the-branchs-upstream-changed-during-the = L’upstream de la branche a changé pendant la récupération. Réessayez.
core-git-the-branch-or-its-upstream-no = La branche ou son upstream n’existe plus.
core-git-is-up-to-date-with = { $branch } est à jour par rapport à { $ref_name }
core-git-stashed-changes = Modifications remisées
core-git-finish-or-abort-the-current-git = Terminez ou abandonnez l’opération Git en cours avant de remiser un bloc.
core-git-stashed-the-selected-changes = Modifications sélectionnées remisées
core-git-popped-stash = Stash réappliqué
core-git-applied-stash = Stash appliqué
core-git-created-from-stash = Branche { $name } créée depuis le stash
core-git-resolve-the-unmerged-files-before-deleting = Résolvez les fichiers non fusionnés avant de supprimer le stash.
core-git-deleted-stash = Stash supprimé
core-git-choose-a-soft-mixed-or-hard = Choisissez une réinitialisation douce, mixte ou stricte.
core-git-reset-branch = Réinitialiser la branche
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-rebase-onto = rebaser sur { $ref_name }
core-git-rebased-onto = Rebasé sur { $ref_name }
core-git-the-git-operation-changed-review-the = L’opération Git a changé. Vérifiez l’état actuel avant d’abandonner.
core-git-merge-aborted = Fusion abandonnée
core-git-unsupported-recovery-command = Commande de récupération non prise en charge.
core-git-git-operation-updated = Opération Git mise à jour
core-git-rebase-aborted = Rebase abandonné
core-git-rebase-paused-amend-or-split-the = Rebase en pause. Amendez ou scindez le commit, puis choisissez Continuer le rebase.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rebase = rebaser
core-git-rebase-continued = Rebase poursuivi
core-git-skipped-commit = Commit ignoré
core-git-remote-refs-changed = Références distantes modifiées
core-git-reset-the-current-bisect-before-starting = Réinitialisez la recherche dichotomique en cours avant d’en démarrer une autre.
core-git-no-bisect-is-in-progress = Aucune recherche dichotomique en cours.
core-git-finish-the-current-git-operation-and = Terminez l’opération Git en cours et validez ou remisez d’abord les modifications suivies.
core-git-choose-a-commit-for-this-bisect = Choisissez un commit pour cette étape de recherche dichotomique.
core-git-git-could-not-resolve-the-selected = Git n’a pas pu résoudre le commit sélectionné.
core-git-choose-a-known-good-ancestor-of = Choisissez un ancêtre connu comme bon du mauvais commit.
core-git-the-first-bad-commit-is-known = Le premier mauvais commit est connu. Réinitialisez cette recherche pour terminer.
core-git-unknown-bisect-action = Action de recherche dichotomique inconnue.
core-git-bisect-reset = Recherche dichotomique réinitialisée
core-git-bisect-updated = Recherche dichotomique mise à jour
core-git-repository-maintenance-completed = Maintenance du dépôt terminée
core-git-commit-graph-updated = Graphe des commits mis à jour
core-git-choose-a-supported-maintenance-task = Choisissez une tâche de maintenance prise en charge.
core-git-choose-an-existing-remote = Choisissez un distant existant.
core-git-this-fetch-option-is-no-longer = Cette option de récupération n’est plus disponible pour le distant sélectionné.
core-git-fetched-repository-history = Historique du dépôt récupéré
core-git-fetched = { $remote } récupéré : { $changes }
# Part of the result of a fetch, in a list after "Fetched origin:". $change is updated, added or deleted.
core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } branche mise à jour
               *[other] { $count } branches mises à jour
            }
        [added]
            { $count ->
                [one] { $count } branche ajoutée
               *[other] { $count } branches ajoutées
            }
       *[deleted]
            { $count ->
                [one] { $count } branche supprimée
               *[other] { $count } branches supprimées
            }
    }
core-git-fetched-remote-branches-already-up-to = { $remote } récupéré : branches distantes déjà à jour
core-git-fetched-2 = { $remote } récupéré
core-git-remote-updated = Distant mis à jour
core-git-removed-remote = Distant { $name } supprimé
core-git-worktree-created-at = Worktree créé dans { $path }
core-git-worktree-locked = Worktree verrouillé
core-git-worktree-unlocked = Worktree déverrouillé
core-git-submodule-added = Sous-module ajouté
core-git-submodules-updated = Sous-modules mis à jour
core-git-updated-the-submodule-url = URL du sous-module mise à jour
core-git-the-submodule-has-local-work-commit = Le sous-module a du travail local. Validez, remisez ou sauvegardez-le avant de le supprimer.
core-git-the-submodule-folder-contains-local-files = Le dossier du sous-module contient des fichiers locaux. Sauvegardez-les avant de le supprimer.
core-git-removed-submodule = Sous-module { $path } supprimé
core-git-its-upstream-changed = { $branch } (son upstream a changé)
core-git-deleted-branches =
    { $count ->
        [one] { $count } branche supprimée
       *[other] { $count } branches supprimées
    }
core-git-could-not-delete-2 = Impossible de supprimer : { $failed }
core-git-opening-in-the-diff-tool = Ouverture de { $file } dans l’outil de diff
core-git-opening-in-the-merge-tool = Ouverture de { $file } dans l’outil de fusion
core-git-the-branch-changed-while-recompose-was = La branche a changé pendant que Recomposer était ouvert. Revérifiez les modifications.
core-git-the-staged-files-changed-while-recompose = Les fichiers indexés ont changé pendant que Recomposer était ouvert. Revérifiez les modifications.
core-git-the-proposed-commits-no-longer-cover = Les commits proposés ne couvrent plus les fichiers à recomposer.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-partially-composed-commits = commits partiellement composés
core-git-commit-of-completed-commits-remain-and = Commit { $number } sur { $total } : { $message }. Les commits terminés restent et peuvent être annulés.
core-git-the-recomposed-tree-differs-from-the = L’arborescence recomposée diffère de l’originale
# An Undo label: "Undo Successful: 3 composed commits".
core-git-composed-commits =
    { $count ->
        [one] { $count } commit composé
       *[other] { $count } commits composés
    }
core-git-created-commits =
    { $count ->
        [one] { $count } commit créé
       *[other] { $count } commits créés
    }
core-git-stash-the-selected-rename-by-itself = Remisez le renommage sélectionné séparément.
core-git-discard-the-selected-rename-by-itself = Abandonnez le renommage sélectionné séparément.
core-git-stashed-rename-to = Renommage vers { $destination } remisé
core-git-stashed-1-file = 1 fichier remisé
core-git-cannot-stash-changes-one-of-the = impossible de remiser les modifications : l’un des fichiers n’a aucune modification à remiser.
core-git-stashed-files =
    { $count ->
        [one] { $count } fichier remisé
       *[other] { $count } fichiers remisés
    }
core-git-commit-or-unstage-your-staged-changes = Validez ou désindexez vos modifications indexées avant d’appliquer un fichier remisé.
core-git-stash-or-commit-the-current-changes = Remisez ou validez les modifications actuelles de { $path } avant d’appliquer sa version remisée.
core-git-took-from-the-stash = { $path } récupéré depuis le stash
core-git-that-change-could-not-be-found = Cette modification est introuvable dans le commit.
core-git-could-not-revert-the-hunk-has = Impossible d’inverser le bloc : { $error } ({ $file } a changé depuis ce commit)
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-revert-hunk-in = inverser le bloc dans { $file }
core-git-reverted-the-change-in-it-is = Modification de { $file } inversée ; elle est maintenant une modification non validée
core-git-the-hunk-could-not-be-reverted = Le bloc n’a pas pu être inversé car { $file } a changé depuis : { $error }
core-git-patch-applied = Patch appliqué
core-git-git-lfs-enabled-for-this-repository = Git LFS activé pour ce dépôt
core-git-lfs-now-tracks = LFS suit désormais { $pattern }
core-git-lfs-no-longer-tracks = LFS ne suit plus { $pattern }
core-git-lfs-files-downloaded = Fichiers LFS téléchargés
core-git-download-lfs-object = Télécharger l’objet LFS
core-git-lfs-object-downloaded-to-the-local = Objet LFS téléchargé dans le cache local
core-git-restore-lfs-file = Restaurer le fichier LFS
core-git-restored-the-lfs-working-file = Fichier LFS de travail restauré
core-git-cache-cleanup-requires-a-remote-that = Le nettoyage du cache nécessite un distant qui prend en charge la vérification par lots de Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Le cache LFS a changé. Relancez l’aperçu du nettoyage avant de purger.
core-git-git-lfs-cache-cleaned-up = Cache Git LFS nettoyé
core-git-locked = { $path } verrouillé
core-git-unlocked = { $path } déverrouillé
core-git-added-to-gitignore = { $pattern } ajouté à .gitignore
core-git-sparse-checkout-updated = Extraction partielle mise à jour
core-git-sparse-checkout-turned-off = Extraction partielle désactivée
core-git-gitflow-has-been-initialized = Gitflow a été initialisé
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-started =
    { $kind ->
        [feature] Fonctionnalité « { $name } » démarrée
        [release] Version « { $name } » démarrée
       *[hotfix] Correctif « { $name } » démarré
    }
core-git-a-branch-or-tag-changed-after = Une branche ou une étiquette a changé après la relecture. Rouvrez l’aperçu de fin Gitflow.
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-finished =
    { $kind ->
        [feature] Fonctionnalité « { $name } » terminée
        [release] Version « { $name } » terminée
       *[hotfix] Correctif « { $name } » terminé
    }
core-git-choose-a-commit-on-the-checked = Choisissez un commit sur la branche extraite à corriger.
core-git-finish-the-current-git-operation-before = Terminez l’opération Git en cours avant de créer un commit de correction.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-fixup-commit = commit de correction
core-git-created-fixup-commit-from-staged-changes = Commit de correction créé à partir des modifications indexées
core-git-the-branch-tip-or-base-changed = La branche, son extrémité ou sa base a changé après la préparation de ce plan. Rouvrez le planificateur et vérifiez l’historique actuel.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-rebase = rebase interactif
core-git-rebase-complete = Rebase terminé
core-git-the-rebase-paused-check-conflicts-or = Le rebase est en pause. Vérifiez les conflits ou le journal d’activité Git, puis poursuivez, ignorez ou abandonnez le rebase.
core-git-the-cherry-pick-target-changed-review = La cible du cherry-pick a changé. Revérifiez les commits sélectionnés.
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-cherry-pick = cherry-pick interactif
core-git-cherry-pick-complete = Cherry-pick terminé
core-git-choose-the-files-to-restore = Choisissez les fichiers à restaurer.
core-git-none-of-these-files-exist-in = Aucun de ces fichiers n’existe dans ce commit.
core-git-the-changes-were-kept-in-stashes = Les modifications ont été conservées dans les stashes. Impossible d’enregistrer la sauvegarde de restauration : { $message }
core-git-restored-files-from =
    { $count ->
        [one] { $count } fichier restauré depuis { $commit }
       *[other] { $count } fichiers restaurés depuis { $commit }
    }
core-git-choose-current-or-incoming-conflict-contents = Choisissez le contenu actuel ou entrant du conflit.
core-git-is-no-longer-an-unresolved-file = { $path } n’est plus un fichier non résolu. Actualisez d’abord ses modifications.
core-git-could-not-back-up = Impossible de sauvegarder { $path } : { $error }
core-git-could-not-restore-original-contents-are =
    { $message }
    Impossible de restaurer { $path } : { $error }. Le contenu d’origine est conservé dans { $recovery }
core-git-took-current = Contenu actuel pris
core-git-took-incoming = Contenu entrant pris
core-git-marked-resolved = Marqué comme résolu
core-git-marked-conflicted = Marqué comme en conflit
# Shown after the code ENCODING_DECODE_LOSS, which stays in English.
core-git-conflict-content-cannot-be-decoded = Le contenu du conflit contient des octets non décodables. Choisissez son encodage de dépôt ou convertissez explicitement la sortie relue en UTF-8.
core-git-saved-and-resolved = { $file } enregistré et résolu
core-git-the-branch-or-target-no-longer = La branche ou la cible n’existe plus. Actualisez le dépôt et réessayez.
core-git-fast-forwarded-to-2 = { $ref_name } avancée rapidement jusqu’à { $target }
core-git-open-the-worktree-that-has-checked = Ouvrez le worktree où { $ref_name } est extraite avant de faire une avance rapide.
core-git-cannot-be-fast-forwarded-to = { $ref_name } ne peut pas être avancée rapidement jusqu’à { $target }.
core-git-upstream-removed = Upstream supprimé
core-git-now-tracks = { $branch } suit désormais { $upstream }
core-git-stash-message-updated = Message du stash mis à jour
core-git-remote-added = Distant ajouté
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case. $what is lines or hunk.
core-git-undo-discard =
    { $what ->
        [lines] abandonner les lignes dans { $file }
       *[hunk] abandonner le bloc dans { $file }
    }
core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Lignes indexées
               *[hunk] Bloc indexé
            }
        [unstage]
            { $what ->
                [lines] Lignes retirées de l’index
               *[hunk] Bloc retiré de l’index
            }
       *[discard]
            { $what ->
                [lines] Lignes abandonnées
               *[hunk] Bloc abandonné
            }
    }
core-git-select-commits-to-cherry-pick = Sélectionnez les commits à appliquer avec cherry-pick.
core-git-this-selection-includes-a-merge-commit = Cette sélection inclut un commit de fusion. Appliquez-le individuellement avec cherry-pick pour choisir son parent principal.
core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } commit appliqué avec cherry-pick
       *[other] { $count } commits appliqués avec cherry-pick
    }
core-git-auto-fetch-timed-out-fetch-manually = La récupération automatique a expiré. Récupérez manuellement pour réessayer.
core-git-auto-fetch-failed-fetch-manually-for = La récupération automatique a échoué. Récupérez manuellement pour plus d’informations.
core-git-removed-stale-worktree-registration = Enregistrement du worktree obsolète supprimé.
core-git-this-worktree-is-no-longer-stale = Ce worktree n’est plus obsolète ou son lien Git a changé. Actualisez et revérifiez la suppression.
core-git-worktree-removed = Worktree supprimé.
core-git-this-worktree-or-its-branch-changed = Ce worktree ou sa branche a changé. Actualisez et revérifiez la suppression.
core-git-the-branchs-upstream-changed-refresh-and-2 = L’upstream de la branche a changé. Actualisez et revérifiez la suppression.
core-git-could-not-delete-3 = { $message } Impossible de supprimer { $branch } : { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } supprimée localement. Impossible de supprimer la branche distante : { $detail }
core-git-deleted-4 = { $message } { $branch } supprimée.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-unresolved-changes-still-need-attention-in = { $operation }. Les modifications non résolues demandent encore votre attention dans Modifications en cours.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-working-tree-is-clean = { $operation }. L’arbre de travail est propre.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-review-working-changes-staged-and-unstaged = { $operation }. Vérifiez Modifications en cours. Il reste { $staged_count } entrées indexées et { $unstaged_count } non indexées.
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-refresh-working-changes-to-verify-what = { $operation }. Actualisez Modifications en cours pour vérifier ce qui reste.
core-git-stash-git-saved-the-local-tracked = Stash · Git a enregistré temporairement les modifications suivies locales.
core-git-pull-integration-stopped-on-conflicts = Pull · L’intégration s’est arrêtée sur des conflits.
core-git-pull-the-command-stopped-see-the = Pull · La commande s’est arrêtée. Voir la sortie Git ci-dessous.
core-git-pull-the-branch-tip-stayed-the = Pull · L’extrémité de la branche est restée la même.
core-git-pull-updated-the-checked-out-branch = Pull · Branche extraite mise à jour.
core-git-reapply-git-hit-conflicts-and-kept = Réapplication · Git a rencontré des conflits et conservé une copie dans les stashes.
core-git-reapply-git-hit-conflicts-look-in = Réapplication · Git a rencontré des conflits. Cherchez la copie conservée dans les stashes.
core-git-reapply-git-restored-the-local-changes = Réapplication · Git a restauré les modifications locales.
core-git-reapply-git-did-not-report-a = Réapplication · Git n’a signalé aucune restauration terminée.
core-git-pull = Pull · { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Validez ou désindexez vos modifications indexées avant de restaurer ce renommage remisé.
core-git-resolve-the-existing-conflicts-before-restoring = Résolvez les conflits existants avant de restaurer un autre stash.
core-git-the-stash-list-changed-select-the = La liste des stashes a changé. Sélectionnez à nouveau le stash avant de le restaurer.
core-git-git-could-not-restore-the-original = { $success }. Git n’a pas pu restaurer l’état d’indexation d’origine.
core-git-cannot-discard-changes-while-is-in = Impossible d’abandonner les modifications pendant que « { $path } » est utilisé. Fermez le programme qui l’utilise, puis réessayez.
core-git-git-saved-a-backup-in-stashes =
    Git a enregistré une sauvegarde dans les stashes avant l’échec du nettoyage. Certaines modifications ont peut-être déjà été supprimées.
    { $message }
core-git-discarded-changes-a-backup-is-available = Modifications abandonnées. Une sauvegarde est disponible dans Actions.
core-git-discarded-changes-the-backup-was-kept = Modifications abandonnées. La sauvegarde a été conservée dans les stashes.
core-git-return-to-the-original-branch-and = Revenez à la branche et au commit d’origine avant d’annuler ou de refaire cette action ; le dépôt a changé.
core-git-this-branch-or-its-settings-changed = Cette branche ou ses réglages ont changé après l’annulation ; suppression refusée.
core-git-the-deleted-branch-or-its-settings = La branche supprimée ou ses réglages ont été recréés à l’extérieur. Refus de les écraser.
core-git-the-renamed-branch-moved-or-no = La branche renommée a été déplacée ou n’existe plus.
core-git-this-branch-has-changed-since-the = Cette branche a changé depuis l’action enregistrée ; refus de supprimer ses nouveaux commits.
core-git-return-to-the-created-branch-before = Revenez à la branche créée avant d’annuler sa création.
core-git-return-to-the-original-checkout-before = Revenez à l’extraction d’origine avant de refaire la création de la branche.
core-git-return-to-the-branch-and-commit = Revenez à la branche et au commit où cette réinitialisation a eu lieu avant de l’annuler ou de la refaire.
core-git-stash-or-commit-your-changes-before = Remisez ou validez vos modifications avant d’annuler ou de refaire une réinitialisation stricte.
core-git-the-working-tree-changed-after-undo = L’arbre de travail a changé après l’annulation. Abandonnez à nouveau les fichiers concernés au lieu de refaire cette action.
core-git-check-out-another-branch-before-undoing = Extrayez une autre branche avant d’annuler ou de refaire cette avance rapide.
core-git-the-branch-moved-after-this-fast = La branche a bougé après cette avance rapide ; refus de l’annuler ou de la refaire.
core-git-the-checkout-stash-is-no-longer = Le stash d’extraction n’est plus dans les stashes.
core-git-could-not-find-the-checkout-stash = Impossible de trouver le stash d’extraction : { $error }
core-git-the-working-tree-has-changes-or = L’arbre de travail a des modifications ou n’a pas pu être vérifié. Le stash a été conservé.
core-git-could-not-restore-the-checkout-stash = Impossible de restaurer le stash d’extraction. Il a été conservé. { $message }
core-git-restored-the-stashed-changes = Modifications remisées restaurées.
core-git-restored-the-stashed-changes-review-stashes = Modifications remisées restaurées. Consultez les stashes pour la copie enregistrée.
core-git-nothing-to-undo = Rien à annuler
core-git-undo-successful = Annulation réussie : { $label }
core-git-undo-failed = Échec de l’annulation : { $message }
core-git-nothing-to-redo = Rien à refaire
core-git-redo-successful = Répétition réussie : { $label }
core-git-redo-failed = Échec de la répétition : { $message }
core-git-cannot-safely-verify-a-non-utf = Impossible de vérifier en toute sécurité un nom de fichier non UTF-8 pour la répétition.
core-git-saved-tag-target-invalid = La cible enregistrée de l’étiquette est invalide. L’étiquette est restée inchangée.
core-git-persistent-undo-unavailable = Impossible de charger l’historique d’annulation enregistré dans { $path } : { $error }. Les fichiers existants sont conservés. Corrigez le problème de stockage et redémarrez GitCraft avant d’enregistrer l’historique.
core-git-show-whitespace-changes-to-change-parts = Affichez toutes les modifications d’espaces pour indexer, abandonner, remiser ou annuler une partie de ce diff.
core-git-select-paths-first = Sélectionnez au moins un fichier.
core-git-resolution-saved-not-staged = Le fichier { $file } a été enregistré, mais GitCraft n’a pas pu indexer la résolution. Vérifiez le fichier et l’index. { $message }
core-git-keep-one-commit = Conservez au moins un commit lors de la réécriture de toute la branche.
core-git-empty-pick = Il ne reste aucune modification à valider pour ce cherry-pick. Choisissez Ignorer le commit pour avancer.
core-git-revert-side = Inversion de { $subject }
core-git-pick-paused = Cherry-pick en pause. Résolvez les conflits et continuez ou ignorez ce commit.
core-git-stash-path-collision = Déplacez ou renommez { $file } avant de restaurer ce stash. Un fichier non suivi du stash écraserait un chemin existant.
core-git-discard-needs-history = GitCraft a besoin d’un premier commit pour sauvegarder vos fichiers avant d’abandonner les modifications. Créez d’abord un commit.
core-git-push-reset-upstreams = Cette branche a plusieurs branches upstream. Supprimez la configuration upstream actuelle, définissez une seule branche upstream et relancez l’envoi.
core-git-pull-upstream-gone = La branche upstream { $upstream } est introuvable. Récupérez les mises à jour des branches distantes ou utilisez « Définir l’upstream » pour en choisir une autre.
