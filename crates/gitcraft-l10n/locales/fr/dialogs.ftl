# Boîtes de dialogue partagées : clonage, création, ouverture, patches.
#
# Le français est une traduction de l’anglais. Voir docs/TRANSLATING.md avant de
# modifier un message : un sens différent demande un nouvel identifiant.


## dialogs.rs

dialogs-cancel = Annuler
dialogs-close = Fermer
dialogs-the-file-dialog-couldnt-be-shown = La boîte de dialogue de fichiers n’a pas pu être affichée. { $reason }
dialogs-is-not-a-git-repository = { $path } n’est pas un dépôt Git
dialogs-open-a-git-repository = Ouvrir un dépôt Git
dialogs-where-to-clone-to = Où cloner
# The label of the field for the address of the repository to clone.
dialogs-url = URL
dialogs-folder-name = Nom du dossier
dialogs-suggested-from-the-repository-url = Suggéré depuis l’URL du dépôt
dialogs-destination = Destination
dialogs-initialize-submodules = Initialiser les sous-modules
dialogs-shallow-clone = Clone superficiel
dialogs-commit-depth = Profondeur de commits
dialogs-limit-history-by = Limiter l’historique par
dialogs-since-date = Date de début
dialogs-depth = Profondeur
dialogs-how-many-commits-to-clone-from = Combien de commits cloner depuis la branche cible.
dialogs-commits-older-than-this-date-will = Les commits plus anciens que cette date ne seront pas clonés.
dialogs-branch-to-clone = Branche à cloner
dialogs-default-branch = branche par défaut
dialogs-the-default-branch-is-usually-main = La branche par défaut est généralement main ou master, mais vous pouvez en indiquer une autre.
dialogs-any-additional-flags-for-git-clone = Options supplémentaires pour git clone, saisies exactement comme sur la ligne de commande.
dialogs-custom-flags = Options personnalisées
dialogs-blobless-clone = Clone sans blobs
dialogs-fetch-file-contents-as-git-needs = Récupérer le contenu des fichiers au fur et à mesure des besoins de Git.
dialogs-sparse-checkout = Extraction partielle
dialogs-one-path-per-line-only-these = Un chemin par ligne. Seuls ces chemins sont extraits ; si aucun n’est indiqué, seuls les fichiers du dossier racine sont extraits.
dialogs-paths-to-include = Chemins à inclure
# Placeholder in the box for the paths a sparse checkout includes, one per line. Translate only "e.g.".
dialogs-sparse-paths-example =
    par ex.
    src/
    docs/
    README.md
dialogs-clone-with-url = Cloner par URL
dialogs-clone-a-repo = Cloner un dépôt
dialogs-clone-a-repository = Cloner un dépôt
dialogs-enter-a-single-folder-name-inside = Saisissez un seul nom de dossier dans le répertoire sélectionné.
dialogs-enter-a-valid-date-in-yyyy = Saisissez une date valide au format « AAAA-MM-JJ »
dialogs-date-cannot-be-in-the-future = La date ne peut pas être dans le futur
dialogs-enter-a-commit-depth-of-at = Saisissez une profondeur de commits d’au moins 1.
dialogs-clone-repository = Cloner le dépôt
dialogs-cloning = Clonage…
dialogs-clone-finished = Clonage terminé
dialogs-ssh-host-key-changed-verify-the =
    La clé d’hôte SSH a changé. Vérifiez la nouvelle empreinte avec l’administrateur du serveur avant de mettre à jour votre fichier known_hosts SSH.
    { "" }
dialogs-ssh-could-not-verify-the-host =
    SSH n’a pas pu vérifier l’hôte. Réessayez dans un terminal et acceptez sa clé seulement après avoir confirmé l’empreinte avec l’administrateur du serveur.
    { "" }
dialogs-select = Sélectionner…
dialogs-name = Nom
dialogs-initialize-in = Initialiser dans
dialogs-full-path = Chemin complet
dialogs-default-branch-name = Nom de la branche par défaut
dialogs-gitignore-template-optional = Modèle de .gitignore (facultatif)
dialogs-license-optional = Licence (facultative)
dialogs-initialize-with-lfs = Initialiser avec LFS
dialogs-add-a-readme = Ajouter un README
dialogs-local-only = Local uniquement
dialogs-initialize-a-repo = Initialiser un dépôt
dialogs-initialize-a-repository = Initialiser un dépôt
dialogs-create-repository = Créer le dépôt
dialogs-creating = Création…
dialogs-remote-name = Nom du distant
dialogs-remote-url = URL du distant
dialogs-existing-url = URL existante
dialogs-add-a-remote = Ajouter un distant
dialogs-choose-a-remote-name-that-is = Choisissez un nom de distant inutilisé dans ce dépôt.
dialogs-check-out-a-local-branch-before = Extrayez une branche locale avant de publier.
dialogs-attach-remote = Attacher le distant
dialogs-branch-initial-push-will-be-available =
    Branche  { $reference }
    Le push initial sera disponible après le premier commit.
dialogs-local-branch-commit-destination-branch =
    Branche locale  { $reference }
    Commit  { $commit }
    Branche de destination  { $reference }
dialogs-service-destination-repository-visibility-local =
    Service  { $service }
    Destination  { $destination }
    Dépôt  { $name }
    Visibilité  { $visibility }
    Nom du distant local  { $remote }

    { $branch }
dialogs-create-and-attach = Créer et attacher
dialogs-create-and-push = Créer et pousser
dialogs-review-hosted-publishing = Vérifier la publication hébergée
dialogs-back = Retour
dialogs-connecting-remote = Connexion du distant…
dialogs-creating-repository = Création du dépôt…
dialogs-retry-connection-and-push = Réessayer la connexion et le push
dialogs-repository-created-and-branch-pushed = Dépôt créé et branche poussée
dialogs-repository-created-and-remote-attached = Dépôt créé et distant attaché
dialogs-review-publishing = Vérifier la publication
dialogs-repository-created = Dépôt créé
dialogs-loading-destinations = Chargement des destinations…
dialogs-connect-your-account-to-create-a = Connectez votre compte { $service } pour y créer un dépôt.
dialogs-no-destinations-are-available-for-this = Aucune destination n’est disponible pour cette connexion.
dialogs-connect-account = Connecter un compte
dialogs-manage-connection = Gérer la connexion
dialogs-retry = Réessayer
dialogs-no-matching-entries = Aucune entrée correspondante.
dialogs-attach-an-existing-repository = Attacher un dépôt existant
dialogs-repository-name = Nom du dépôt
dialogs-create-a-hosted-repository = Créer un dépôt hébergé
dialogs-workspace = Espace de travail
dialogs-project = Projet
dialogs-owner = Propriétaire
dialogs-select-2 = Sélectionner…
dialogs-visibility = Visibilité
dialogs-description-optional = Description (facultative)
dialogs-browse = Parcourir
dialogs-checking-destination = Vérification de la destination…
dialogs-choose-a-parent-folder = Choisissez un dossier parent

## patches.rs

dialogs-could-not-save-the-patch = Impossible d’enregistrer le patch : { $error }
dialogs-patch = Patch
dialogs-save-patch = Enregistrer le patch
dialogs-patch-saved-to = Patch enregistré dans { $file }
dialogs-save-file-patch = Enregistrer le patch du fichier
dialogs-choose-a-patch-to-preview = Choisissez un patch à prévisualiser
dialogs-private-github-repository = Dépôt GitHub privé
dialogs-destination-branch = Branche de destination
dialogs-patch-filename = Nom du fichier de patch
dialogs-choose-a-private-repository-that-you = Choisissez un dépôt privé dont vous êtes propriétaire ou administrateur. Le patch sera ajouté sous gitcraft-patches sur la branche sélectionnée.
dialogs-share-a-private-patch = Partager un patch privé
dialogs-review-patch = Vérifier le patch
dialogs-checking-the-destination-and-preparing-the = Vérification de la destination et préparation du patch…
# The first four lines are a table: keep the values lined up in one column.
dialogs-private-patch-summary =
    Compte GitHub      { $account }
    Dépôt privé        { $repository }
    Branche            { $branch } ({ $commit }…)
    Nouveau fichier    gitcraft-patches/{ $file }

    Les personnes ayant accès à ce dépôt peuvent lire le patch. Le téléversement crée un commit sur la branche de destination.

    { $paths ->
        [one] { $paths } chemin concerné
       *[other] { $paths } chemins concernés
    } · { $bytes ->
        [one] { $bytes } octet
       *[other] { $bytes } octets
    }
dialogs-patch-preview =
    { "" }
    Aperçu du patch

    { "" }
dialogs-invalid-utf-8-bytes-are-shown =
    { "" }

    Les octets UTF-8 non valides sont affichés comme des caractères de remplacement.
dialogs-preview-ends-here-local-patch-export =
    { "" }

    L’aperçu s’arrête ici. L’export local du patch contient toutes les modifications.
dialogs-review-private-patch-upload = Vérifier le téléversement du patch privé
dialogs-upload-patch = Téléverser le patch
dialogs-uploading-the-reviewed-patch = Téléversement du patch relu…
dialogs-patch-uploaded-to = Patch téléversé vers { $link }
dialogs-patch-uploaded = Patch téléversé
dialogs-copy-link = Copier le lien
dialogs-open-on-github = Ouvrir sur GitHub
dialogs-preview-patch = Prévisualiser le patch
dialogs-reading-the-patch-and-checking-its = Lecture du patch et vérification de ses modifications…
dialogs-could-not-preview-patch = Impossible de prévisualiser le patch
dialogs-apply-patch = Appliquer le patch
dialogs-import-commits = Importer les commits
dialogs-mailbox-patch-git-checks-each-commit = Patch de boîte aux lettres. Git vérifie chaque commit dans l’ordre pendant l’importation de la série.
dialogs-some-changes-do-not-apply-directly = Certaines modifications ne s’appliquent pas directement.
dialogs-git-can-try-a-three-way = Git peut tenter une application à trois voies, qui peut laisser des conflits à résoudre.
dialogs-the-direct-apply-check-passed = La vérification d’application directe a réussi.
dialogs-git-checks-again-when-you-apply = Git vérifie à nouveau lorsque vous appliquez le patch.
dialogs-affected-files = Fichiers concernés
dialogs-patch-contents = Contenu du patch
dialogs-patch-excerpt-first-24-kib = Extrait du patch · 24 premiers Kio
dialogs-recheck = Revérifier
dialogs-ssh-verify-host = Vérifier la clé de l’hôte SSH
dialogs-git-username = Nom d’utilisateur Git
dialogs-git-password = Mot de passe ou jeton d’accès Git
dialogs-ssh-server-response = Authentification auprès du serveur SSH
dialogs-ssh-remote-answer = Votre réponse est envoyée au serveur SSH. Ne saisissez jamais ici la phrase secrète d’une clé privée.
dialogs-ssh-check-fingerprint = Comparez l’empreinte à une source fiable avant d’enregistrer cette clé.
dialogs-check-request = Répondez uniquement si vous avez lancé cette opération et reconnaissez la destination.
dialogs-ssh-trust = Faire confiance à l’hôte
dialogs-send-response = Continuer
