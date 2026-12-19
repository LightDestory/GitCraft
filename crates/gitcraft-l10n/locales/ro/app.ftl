# Git terminology: repository = Depozit, branch = Ramură, commit = Commit, staged files = Fișiere pregătite.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Conectează GitHub, GitLab, Bitbucket și multe altele
app-open-the-launchpad = Deschide Launchpad-ul
app-ready = Gata
app-waiting-for-ai = Așteptând AI…
app-stop-ai = Oprește IA
app-cancel = Anulează
app-stop-this-job = Opriți acest loc de muncă
app-report-a-problem-or-ask-for = Raportează o problemă sau cere ajutor
app-support = Asistență
app-zoom = Zoom
app-reset-zoom = Resetează zoomul
app-whats-new-release-notes = Ce este nou (note de lansare)
app-feature-plan = Funcții planificate
app-keyboard-shortcuts = Comenzi rapide de la tastatură
app-activity-log = Jurnal de activitate
app-install-gitcraft-and-restart = Instalați GitCraft { $version } și reporniți
app-update-to-version = Actualizare la v{ $version }
app-checking-update = Verificarea actualizărilor…
app-update-retry-when-idle = GitCraft este ocupat. Faceți clic din nou pe butonul de actualizare când operația curentă se termină.
app-update-unconfirmed = Nu s-a putut confirma cea mai recentă versiune. Încercați din nou înainte de a reporni.
app-downloading-update = Se descarcă actualizarea…
app-downloading-update-2 = Se descarcă actualizarea { $percent }%
app-installing-gitcraft-update = Instalarea actualizării GitCraft…
app-wait-for-the-update-to-finish = Aşteptaţi finalizarea actualizării înainte de a începe o altă operaţiune.
app-repositories = Depozite
app-open = Deschide
app-drop-a-folder-or-file-to-open-its-repository = Plasați un folder sau un fișier pentru a deschide depozitul Git
app-drop-a-folder-or-file-to-add-to-the-workspace = Plasați un folder sau un fișier pentru a adăuga depozitul Git în spațiul de lucru
app-clone = Clonează
app-create = Creează
app-search-repositories = Caută depozite
app-favorites = Favorite
app-recent = Recente
app-repository-management = Gestionarea depozitelor
app-no-recent-repositories-yet = Nu există depozite recente.
app-no-repositories-match = Nu se potrivesc depozite cu „{ $filter }”.
app-preparing-the-sample-project = Pregătirea proiectului de probă…
app-try-the-sample-project = Încearcă proiectul demonstrativ
app-connect-more-integrations = Conectează alte servicii
app-connect-a-hosting-or-issue-tracking = Conectează un cont de găzduire a codului sau de urmărire a problemelor pentru a vedea cererile de integrare și problemele în panoul din stânga și în Launchpad.
app-connect-integrations = Conectează integrări
app-resources = Resurse
app-preparing = Pregătire…
app-intro-tutorials = Tutoriale introductive
app-release-notes = Note de versiune
app-documentation = Documentație
app-keyboard-shortcuts-2 = Comenzi rapide de la tastatură
app-feature-plan-2 = Funcții planificate
app-about-gitcraft = Despre GitCraft
app-preparing-a-sample-repository = Pregătirea unui depozit de exemplu…
app-guided-sample-workflows = Fluxuri de lucru de probă ghidate
app-practice-in-a-disposable-local-repository = Exersați într-un depozit local de unică folosință, cu propriile fișiere și istoric, fiecare flux de lucru începând cu un nou eșantion.
app-close = Închide
app-resume-last-sample = Reluarea ultimei mostre
app-resolve-a-conflict = Rezolvă un conflict
app-recover-a-stash = Recuperează un stash
app-review-a-commit = Revizuiește un Commit
app-review-the-merge-sample = Revizuiește exemplul de Îmbinare
app-the-sample-has-no-active-merge = Exemplul nu are o îmbinare activă. Vizualizează rezultatul în grafic sau începe un conflict nou din Ajutor.
app-resolve-a-merge-conflict = Rezolvarea unui conflict de îmbinare

app-the-sample-is-paused-in-a =
    Exemplul este blocat într-o îmbinare. Deschide settings.txt în lista fișierelor conflictate.

    Alege modificările de păstrat sau editează direct rezultatul. După rezolvarea conflictului, alege „{ panels-commit-and-merge }” în panoul de commit.

app-recover-changes-from-a-stash = Recuperează modificările dintr-un stash

app-expand-stashes-and-select-draft-release =
    Extinde „{ panels-stashes-heading }” și selectează „Draft release note edits” pentru a vedea modificarea salvată. Deschide meniul intrării și alege „{ commands-pop-stash }”.

    Ramura curentă editează aceeași linie. Rezolvă notes.txt din lista fișierelor conflictate. Verifică că modificările recuperate sunt prezente înainte de a elimina stash-ul salvat.

app-select-document-the-release-checks-in =
    Selectează „Document the release checks” în graf. Deschide guide.md din lista fișierelor modificate pentru a examina diferențele.

    Activează „{ panels-include-unchanged-files }” și deschide checklist.md pentru a citi versiunea înregistrată în acest commit.

app-start-practicing = Începe să exersezi
app-close-sample-tab = Închide fila de mostre
app-dismiss-notification = Închide notificare
app-copy-error-message = Copiază mesajul de eroare
app-minimize = Minimizare
app-restore = Restaurare
app-maximize = Maximizează
app-save-or-discard-the-changes-to = Salvați sau eliminați modificările la { $file } mai întâi.
app-wait-for-the-file-to-finish = Așteptați ca fișierul să termine salvarea.
app-save-changes-before-closing = Salvați modificările înainte de închidere?
app-save-changes-before-leaving = Salvați modificările înainte de a pleca?

app-your-changes-are-lost-if-you =
    { $files }

    Modificările se pierd dacă nu le salvați.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Salvarea nu este disponibilă în timp ce GitCraft instalează actualizarea. Discardează aceste modificări sau anulează și reîncearcă când instalarea se termină.

app-discard = Renunță la modificări
app-save = Salvează

app-age-short =
    { $unit ->
        [year] { $count } a
        [month] { $count } l
        [week] { $count } săpt.
        [day] { $count } z
        [hour] { $count } h
        [minute] { $count } m
       *[second] { $count } s
    }

app-check-for-updates-checked-just-now = Verifică dacă există actualizări · verificat acum
app-check-for-updates-checked-minutes-ago = Verificați actualizările · verificat acum { $minutes }m
app-check-for-updates = Verificați dacă există actualizări
app-new-tab = Filă nouă
app-close-tab = Închide fila
app-reopen-closed-tab = Redeschide fila închisă
app-clone-repo = Clonează depozitul…
app-init-repo = Creează un depozit…
app-open-repo = Deschide depozitul…
app-open-repo-in-new-window = Deschide depozitul într-o fereastră nouă…
app-open-repo-management = Gestionarea depozitelor
app-manage-workspaces = Gestionați spațiile de lucru…
app-open-repo-in = Deschide Depozit în { $editor }
app-open-external-terminal = Deschide terminalul extern
app-open-in-file-manager = Deschide în Managerul de fișiere
app-file-history-blame = Istoric Fișiere / Blame…
app-preferences = Preferințe…
app-sign-out = Dezconectare
app-exit = Ieșire
app-quit = Ieșire
app-redo = Refă
app-undo = Anulează acțiunea
app-show-left-panel = Afișează panoul din stânga
app-show-commit-details-panel = Afișează Panoul de Detalii Commit
app-commit-details-below-graph = Detalii Commit Sub Grafic
app-show-toolbar-labels = Afișează etichetele barei de instrumente
app-show-menus-in-title-bar = Afișează meniurile în bara de titlu
app-show-terminal-panel = Afișează panoul Terminal
app-increase-zoom = Crește zoom-ul
app-decrease-zoom = Redu Zoom
app-reset-zoom-2 = Resetează mărirea imaginii
app-toggle-full-screen = Comutare pe ecran complet
app-activity-log-2 = Jurnal de activitate
app-command-palette = Paleta de comenzi
app-guided-sample-workflows-2 = Exemple de fluxuri de lucru ghidate
app-copy-diagnostics = Copiază diagnoze
app-view-activity-logs = Vizualizaţi jurnalele de activitate
app-view-release-notes = Vezi notele de lansare
app-join-discord = Alătură-te Discord
app-file = Fișier
app-edit = Editare
app-view = Vizualizare
app-help = Ajutor
app-diagnostics-copied = Diagnoze copiate
app-version-stage-6 = Versiunea { $version } · Stage 6
app-a-graphical-git-client-built-with = Un client grafic Git construit cu Rust. Fiecare acțiune rulează linia de comandă Git reală.
app-could-not-save-preferences = Nu am putut salva preferințele: { $error }
app-rebased = Rebase-ul { $branch }
app-rebased-detached-head = Rebase Detached HEAD
app-dismiss-rebase-result = Ignorează rezultatul rebase-ului
app-compare = Compară
app-compare-the-tips-before-and-after = Comparați sfaturile înainte și după rebase
app-history-filters-could-not-be-applied = Filtrele de istoric nu au putut fi aplicate
app-this-repository-could-not-be-opened = Acest depozit nu a putut fi deschis
app-clear-history-filters = Goliți filtrele de istoric
app-try-again = Încearcă din nou
app-locate-folder = Localizați folderul…
app-locate-the-repository-folder = Localizează folderul Depozit
app-loading-repository = Se încarcă depozitul…
app-default-profile = Profil implicit
app-repositories-start-screen = Repozitoare (ecranul de start)
app-launchpad = Launchpad
app-workspaces = Spații de lucru
app-new-tab-2 = Filă nouă ({ $shortcut })
app-preferences-2 = Preferințe
app-notifications = Notificări
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Notificări ({ $badge } necitite)
app-tabs-list = Listă de taburi
app-tabs-list-2 = Listă de taburi ({ $shortcut })
app-close-2 = Închide { $title }

app-tab-workspaces =
    { $count ->
        [one] Spațiu de lucru: { $names }
        [few] Spații de lucru: { $names }
       *[other] Spații de lucru: { $names }
    }

app-close-tab-2 = Închide fila
app-close-other-tabs = Închideți alte file
app-close-tabs-to-the-right = Închide filele în dreapta
app-rename-tab = Redenumire filă
app-move-tab-left = Mută fila la stânga
app-move-tab-right = Mută fila la dreapta
app-drag-to-resize-the-tab-escape = Trageți pentru a redimensiona fila { $title }. Apăsați Escape pentru a anula. Faceți dublu clic pentru a potrivi titlul.
app-tab-name = Nume tab
app-rename = Redenumește
app-open-tabs = Deschide filele
app-closed-recently = Închis recent
app-profiles-heading = Profiluri
app-manage-profiles = Administrează profilele…
app-accounts = Conturi…
app-follow-system = Urmează sistemul
app-dark = Întunecat
app-light = Luminos
app-dark-high-contrast = Întunecat (contrast ridicat)
app-light-high-contrast = Lumină (contrast ridicat)
app-fetch-all = Preia tot
app-pull-fast-forward-if-possible = Pull (fast-forward dacă se poate)
app-pull-fast-forward-only = Pull (doar fast-forward)
app-pull-rebase = Pull (rebase)
app-toolbar-repository = depozit
app-open-repositories = Depozite deschise
app-toolbar-branch = ramură
app-toolbar-detached = { $sha } (detașat)
app-filter-branches = Filtrează ramurile
app-checkout-a-local-branch = Checkout o sucursală locală
app-open-worktree = { $name } (deschide worktree)
app-no-matching-branches = Nu există ramuri potrivite
app-create-branch-b = Creează o ramură…    { $menu }+B
app-nothing-to-undo = Nimic de anulat
app-undo-2 = Anulează { $action }
app-nothing-to-redo = Nu mai există nimic de refăcut
app-redo-2 = Refă { $action }
app-pull = Pull
app-pull-is-not-available-when-in = Tragerea nu este disponibilă atunci când este într-o stare HEAD detașată
app-fetch = Fetch
app-pull-options = Opțiuni Pull
app-select-the-default-pull-fetch-operation = Selectează operațiunea implicită pull/fetch de executat când dai click pe acest buton
app-set-as-default = Setați ca implicit
app-push = Push
app-push-is-not-available-when-in = Push nu este disponibil atunci când este într-o stare detașată HEAD
app-branch = Ramură
app-create-branch-b-2 = Creează o ramură ({ $menu }+B)
app-stash = Stash
app-stash-changes = Stash modificări
app-stash-options = Opțiuni Stash
app-stash-with-a-title = Stash cu un titlu
app-stash-and-keep-staged-changes = Creează un stash și păstrează modificările pregătite
app-stash-untracked-files-only = Salvează în stash doar fișierele neurmărite
app-pop = Pop
app-pop-the-latest-stash = Pop cea mai recentă stash
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Comutarea panoului terminalului (Ctrl+`)
app-actions = Acțiuni
app-search = Caută
app-search-commits-f = Caută commituri ({ $menu }+F)
app-fetch-all-remotes-l = Preia din toate depozitele la distanță    { $menu }+L
app-fetch-more-history = Preia mai mult istoric…
app-add-remote = Adaugă depozit la distanță…
app-repository-maintenance = Mentenanță Depozit…
app-compare-commit-ranges = Compară intervalele de commit…
app-recover-commits-from-reflog = Recuperarea commit-urilor din reflog…
app-recover-discarded-changes = Recuperare modificări arse…
app-initialize-edit-gitflow = Inițializare / editare Gitflow…
app-add-submodule = Adaugă submodul…
app-add-a-new-worktree = Adaugă un arbore de lucru nou…
app-clean-up-local-branches = Curățați sucursalele locale…
app-sparse-checkout = Checkout dispersat…
app-git-lfs-enable-for-this-repository = Git LFS: activați pentru acest depozit
app-git-lfs-track-a-pattern = Git LFS: urmăriți un model…
app-git-lfs-pull-lfs-files = Git LFS: pull fișiere LFS
app-git-lfs-review-cache-cleanup = Git LFS: curățarea cache-ului de revizuire…
app-save-or-cancel-the-changes-to = Salvează sau anulează modificările din acest fișier pentru a căuta Commit-uri.
app-an-update-is-ready-restart-gitcraft = O actualizare este gata. Reporniți GitCraft pentru a o instala.
app-gitcraft-is-the-newest-version = GitCraft { $version } este cea mai nouă versiune.
app-could-not-check-for-updates = Nu s-au putut verifica actualizările: { $error }
app-the-update-could-not-be-downloaded = Actualizarea nu a putut fi descărcată: { $error }
app-could-not-save-preferences-before-restarting = Nu a putut salva preferințele înainte de repornire: { $error }
app-the-update-could-not-be-installed = Actualizarea nu a putut fi instalată: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } nu este pe un site web la care GitCraft poate trimite.
app-on-remote = { $link } pe telecomandă: { $remote }
app-on-remote-2 = Pe telecomandă: { $remote }

app-month-name =
    { $month ->
        [1] ianuarie
        [2] februarie
        [3] martie
        [4] aprilie
        [5] mai
        [6] iunie
        [7] iulie
        [8] august
        [9] septembrie
        [10] octombrie
        [11] noiembrie
       *[12] decembrie
    }

app-month-short =
    { $month ->
        [1] ian.
        [2] feb.
        [3] mar.
        [4] apr.
        [5] mai
        [6] iun.
        [7] iul.
        [8] aug.
        [9] sept.
        [10] oct.
        [11] nov.
       *[12] dec.
    }

app-weekday-name =
    { $day ->
        [1] luni
        [2] marți
        [3] miercuri
        [4] joi
        [5] vineri
        [6] sâmbătă
       *[7] duminică
    }

app-weekday-short =
    { $day ->
        [1] lun.
        [2] mar.
        [3] mie.
        [4] joi
        [5] vin.
        [6] sâm.
       *[7] dum.
    }

app-time-hours-ago =
    { $count ->
        [one] acum { $count } oră
        [few] acum { $count } ore
       *[other] acum { $count } de ore
    }

app-time-days-ago =
    { $count ->
        [one] acum { $count } zi
        [few] acum { $count } zile
       *[other] acum { $count } de zile
    }

app-time-weeks-ago =
    { $count ->
        [one] acum { $count } săptămână
        [few] acum { $count } săptămâni
       *[other] acum { $count } de săptămâni
    }

app-time-months-ago =
    { $count ->
        [one] acum { $count } lună
        [few] acum { $count } luni
       *[other] acum { $count } de luni
    }

app-time-years-ago =
    { $count ->
        [one] acum { $count } an
        [few] acum { $count } ani
       *[other] acum { $count } de ani
    }

app-time-years-or-more-ago = acum { $count }+ de ani
