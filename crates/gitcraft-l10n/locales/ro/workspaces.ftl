workspaces-failed = Eșuat
workspaces-succeeded = Succes
workspaces-scan-for-repositories = Scan pentru depozite

workspaces-checked-folders =
    { $count ->
        [one] Verificat { $count } folder
        [few] Verificat { $count } foldere
       *[other] Verificat { $count } de foldere
    }

workspaces-close = Închide

workspaces-repositories-found =
    { $count ->
        [one] Găsit { $count } depozit
        [few] Găsit { $count } depozite
       *[other] Găsit { $count } de depozite
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } arbore de lucru legat grupat
        [few] { $count } arbori de lucru legați grupati
       *[other] { $count } arbori de lucru legați grupati
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } dosar nu a putut fi citit
        [few] { $count } foldere nu au putut fi citite
       *[other] { $count } de dosare nu au putut fi citite
    }

workspaces-filter-discovered-repositories = Filtrează depozitele descoperite
workspaces-select-visible = Selectează vizibil
workspaces-clear-visible = Deselectează elementele vizibile
workspaces-selected-count = { $count } selectate
workspaces-no-git-working-directories-found = Nu au fost găsite directoare de lucru Git.
workspaces-no-repositories-match-the-filter = Nu există depozite care se potrivesc filtrului.
workspaces-already-in-favorites = Deja în Favorite
workspaces-review-discovered-repositories = Revizuiește depozitele descoperite
workspaces-add-to-favorites = Adauga la favorite

workspaces-added-to-favorites =
    { $count ->
        [one] Adăugat { $count } depozit la Favorite
        [few] Adăugat { $count } depozite la Favorite
       *[other] Adăugat { $count } de depozite la Favorite
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Atenție: { $count } ramură la distanță va fi ștearsă. Acest lucru nu poate fi anulat.
        [few] Atenție: { $count } ramuri la distanță vor fi șterse, iar această acțiune nu poate fi anulată.
       *[other] Atenție: { $count } de ramuri la distanță vor fi șterse. Această acțiune nu poate fi anulată.
    }

workspaces-older-than-days = Mai vechi de (zile):
workspaces-merge-status = Status îmbinare:
workspaces-any = Orice
workspaces-merged = Îmbinat
workspaces-not-merged = Nu a fost fuzionat
workspaces-remote-status = Starea de la distanță:
workspaces-has-upstream = Are în amonte
workspaces-doesnt-have-upstream = Nu are upstream
workspaces-upstream-gone = Upstream eliminat
workspaces-compare-patches-against-the-default-branch = Compară patch-urile cu ramificația implicită. Patch-urile echivalente pot avea commit-uri diferite.
workspaces-include-squash-and-rebase-merged-changes = Includeți modificările îmbinate cu squash și rebase
workspaces-enter-the-age-in-whole-days = Introduceți vârsta în zile întregi.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } din { $total } sucursală eligibilă
        [few] { $shown } din { $total } sucursale eligibile
       *[other] { $shown } din { $total } sucursale eligibile
    }

workspaces-select-all-branches = Selectează toate sucursalele

workspaces-show-excluded =
    { $action ->
        [hide] Ascunde excluse ({ $count })
       *[show] Arată excluse ({ $count })
    }

workspaces-default-branch = Ramura implicită
workspaces-checked-out-at = Check-out la ora { $worktree }
workspaces-loading = Se încarcă…
workspaces-no-branches-match-the-current-filters = Nicio ramură nu corespunde filtrelor curente
workspaces-equivalent-patch = Plasturele echivalent
workspaces-not-merged-2 = Nu a fost fuzionat
workspaces-upstream-branch-gone = { $upstream } (eliminat)
workspaces-none = Niciuna
workspaces-upstream = În amonte
workspaces-delete-remote-option = La distanță
workspaces-also-delete-remote-branch = De asemenea, ștergeți sucursala la distanță { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Șterge { $count } ramură
        [few] Șterge { $count } ramuri
       *[other] Șterge { $count } ramuri
    }

workspaces-clean-up-local-branches = Curățați sucursalele locale
workspaces-sparse-checkout = Checkout dispersat
workspaces-turn-on = Pornește
workspaces-update = Actualizare
workspaces-turn-off = Oprește
workspaces-only-files-matching-these-patterns-stay = Doar fișierele care se potrivesc cu aceste modele rămân în directorul de lucru (unul pe linie, stil .gitignore), restul rămânând în depozit.
workspaces-favorites = Favorite
workspaces-open = Deschide
workspaces-recent = Recente
workspaces-search-repositories = Caută depozite
workspaces-scan-folder = Scanare folder
workspaces-choose-a-folder-to-scan-for = Alege un folder pentru a scana pentru depozite Git
workspaces-read-the-working-copy-and-branch = Citește din nou copia de lucru și starea ramurii
workspaces-refresh-status = Reîmprospătește starea
workspaces-fetch-all = Preia tot
workspaces-fetch-all-repositories = Fetch toate depozitele
workspaces-pull-all = Pull toate
workspaces-pull-all-repositories = Pull toate depozitele
workspaces-location = Locație
workspaces-repository = Depozit
workspaces-resize-column = Redimensionează coloana { $title }
workspaces-branch = Ramură
workspaces-remove-all = Eliminați toate
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] Deschide { $count } depozit
        [few] Deschide { $count } depozite
       *[other] Deschide { $count } de depozite
    }

workspaces-no-results-found = Nu s-au găsit rezultate
workspaces-none-yet = Nici unul încă
workspaces-git-operation-running = Operația Git în curs de desfășurare
workspaces-add-repository-to-favorites = Adaugă depozit la favorite
workspaces-remove-repository-from-favorites = Eliminați depozitul din favorite
workspaces-worktree-of = worktree de { $repository }
workspaces-fetch-repository = Fetch depozit
workspaces-open-in-file-manager = Deschide în Managerul de fișiere
workspaces-pull-repository = Pull depozit
workspaces-remove-repository = Elimină depozit
workspaces-checked = Verificat { $age }
workspaces-checking = Verificare…
workspaces-the-repository-is-unavailable = Depozitul nu este disponibil.
workspaces-conflicts = Conflicte
workspaces-clean = Curat

workspaces-change-count =
    { $count ->
        [one] { $count } schimbare
        [few] { $count } schimbări
       *[other] { $count } de modificări
    }

workspaces-repository-management = Gestionarea depozitelor
workspaces-no-repositories-to-fetch = Nu există depozite de fetchat
workspaces-no-repositories-to-pull = Nu există depozite de pull
workspaces-wait-for-the-repositories-being-pulled = Așteaptă ca operațiunile de pull sau fetch a depozitelor să se termine
workspaces-wait-for-the-current-repository-operation = Așteaptă ca operațiunea curentă a depozitului să se termine înainte de a face fetch sau pull al acestui selectați

workspaces-bulk-progress =
    { $action ->
        [pull] Pull-ul depozitelor ({ $done } din { $total } finalizat)…
       *[fetch] Fetch-ul depozitelor ({ $done } din { $total } finalizat)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. Folderul nu mai conține depozitul spațiului de lucru.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pullate { $done } din { $total } depozit
                        [few] Pullate { $done } din { $total } depozite
                       *[other] Pullate { $done } din { $total } de depozite
                    }
               *[fetch]
                    { $total ->
                        [one] Fetchate { $done } din { $total } depozit
                        [few] Fetchate { $done } din { $total } depozite
                       *[other] Fetchate { $done } din { $total } de depozite
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pull-ul { $done } din { $total } depozit; { $failed } eșuate
                        [few] Pull-ul { $done } din { $total } depozite; { $failed } eșuate
                       *[other] { $done } din { $total } de depozite; { $failed } eșuate
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } din { $total } depozit; { $failed } eșuate
                        [few] { $done } din { $total } depozite; { $failed } eșuate
                       *[other] { $done } din { $total } de depozite; { $failed } eșuate
                    }
            }
    }

workspaces-all-repositories = Toate depozitele
workspaces-all-operations = Toate operațiunile
workspaces-any-result = Orice rezultat
workspaces-copy-summary = Copiază rezumatul
workspaces-copy-the-time-operation-and-result = Copiază timpul, operația și rezultatul pentru fiecare intrare care se potrivește, iar comenzile, ieșirea și căile spre depozite sunt omise.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } din { $count } intrare
        [few] { $shown } din { $count } intrări
       *[other] { $shown } din { $count } intrări
    }

workspaces-no-activity-matches-these-filters = Nicio activitate nu corespunde acestor filtre.
workspaces-no-git-activity-yet = Nici o activitate Git încă.
workspaces-command-duration = Durata comenzii
workspaces-command-took-at-least-2-seconds = Comanda a durat cel puțin 2 secunde
workspaces-open-conflict = Conflict deschis
workspaces-review-stash = Recenzie despre Stash
workspaces-activity-log = Jurnal de activitate
workspaces-plan-main-window = Fereastra principală și Git-ul de zi cu zi
workspaces-stage-1 = Etapa 1
workspaces-tabs-toolbar-panels-commit-graph-stage = File, bara de instrumente, panouri, grafic de commit · Etapa, commit, amend, discard · Ramuri, etichete, stashes · Fetch, trage, împinge · Undo / redo, căutare, jurnal de activitate
workspaces-plan-deeper-graph-and-diffs = Grafic mai profund și diferențe
workspaces-hunk-inline-split-diffs-line-staging = Diffuri Hunk / inline / split, staging de linii, editare și salvare · Istoric fișierelor și blame · Mai multe coloane grafic, ramuri individuale / ascunde ramuri · Compară commituri, încarcă mai mult istoric, diffuri imagini
workspaces-stage-2 = Etapa 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interactiv · Unealtă de îmbinare a conflictelor · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = Rescrierea istoriei și a conflictelor
workspaces-stage-3 = Etapa 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remote, arbori de lucru, submodule · Gitflow, LFS · Manager de credențiale, SSH, GPG · Coadă de joburi cu progres
workspaces-repository-management-and-accounts = Managementul depozitelor și conturi
workspaces-stage-4 = Etapa 4
workspaces-command-palette-built-in-terminal-workspaces = Paleta de comenzi · Terminal încorporat · Spații de lucru, profiluri, preferințe · Teme
workspaces-productivity = Productivitate
workspaces-stage-5 = Etapa 5
workspaces-online-services-ai-and-shipping = Servicii online, AI și expediere
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, issues, Launchpad · Patch-uri cloud, echipe · Ajutoare AI, vizualizare Agenti · Instalatori și actualizări
workspaces-stage-6 = Etapa 6
workspaces-gitcraft-feature-plan = Planul de caracteristici GitCraft
workspaces-plan-done = Terminat
workspaces-plan-in-progress = În desfășurare
workspaces-plan-planned = Planificat
workspaces-workspace-heading = SPAȚIU DE LUCRU
workspaces-repositories-shown = { $shown } din { $total } afișate
workspaces-workspaces = Spații de lucru
workspaces-workspace = Spațiu de lucru
workspaces-deleted-the-workspace = A șters spațiul de lucru
workspaces-workspaces-heading = Spații de lucru
workspaces-new-workspace = Spațiu de lucru nou
workspaces-import = Import
workspaces-editor-workspace-file = Fișier spațiu de lucru editor…
workspaces-gitcraft-workspace-file = Fișierul spațiului de lucru GitCraft…
workspaces-all-workspaces = ← Toate spațiile de lucru
workspaces-choose-a-code-workspace-file = Alege un fișier .code-workspace
workspaces-editor-workspace = Spațiul de lucru Editor
workspaces-created-the-workspace = A creat spațiul de lucru { $name }
workspaces-search-workspaces = Căutați spații de lucru
workspaces-no-workspaces-yet-create-one-to = Nu există încă spații de lucru. Creați una pentru a grupa depozitele.
workspaces-no-workspaces-match-this-search = Nu există spații de lucru care să corespundă acestei căutări.

workspaces-repository-count =
    { $count ->
        [one] { $count } Depozit
        [few] { $count } Depozite
       *[other] { $count } de depozite
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } depozit · { $missing } lipsesc
        [few] { $count } depozite · { $missing } lipsesc
       *[other] { $count } de depozite · { $missing } lipsesc
    }

workspaces-delete-workspace = Ștergerea spațiului de lucru
workspaces-export-workspace = Exportarea spațiului de lucru
workspaces-edit-workspace = Editează spațiul de lucru
workspaces-edit-the-workspace-name-and = Schimbă numele și culoarea spațiului de lucru
workspaces-save-changes = Salvează modificările
workspaces-concurrent-edit = Profilul sau lista spațiilor de lucru s-a modificat în altă fereastră. Verifică spațiul de lucru curent și încearcă din nou.
workspaces-updated-the-workspace = A actualizat spațiul de lucru { $name }
workspaces-this-workspace = În acest spațiu de lucru
workspaces-delete-the-workspace = Ștergeți spațiul de lucru { $name }?
workspaces-its-repositories-stay-on-disk-only = Repozitoriile sale rămân pe disc, doar spațiul de lucru este eliminat.
workspaces-cancel = Anulează
workspaces-select-a-workspace-to-see-its = Selectați un spațiu de lucru pentru a vedea depozitele și acțiunile sale.
workspaces-workspace-name = Numele spațiului de lucru
workspaces-open-or-clone-some-repositories-first = Deschideți sau clonați mai întâi unele depozite sau adăugați-le din tabloul de bord al spațiului de lucru.
workspaces-repositories = Depozite
workspaces-clear = Clar
workspaces-select-all = Selectează tot
workspaces-create-workspace = Creați un spațiu de lucru
