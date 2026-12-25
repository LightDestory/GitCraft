graph-filter-branches-and-tags = Filtrează ramuri și etichete
graph-no-matching-branches-or-tags = Nu există ramuri sau etichete care să se potrivească.
graph-check-out = Comută
graph-check-out-detached = Check Out Detașat
graph-check-out-2 = Comută la { $name }
graph-preset-name = Nume presetat
graph-save-graph-preset = Salvați presetarea graficului
graph-save-preset = Salvare presetare
graph-a-graph-preset-already-uses-that = O presetare de grafic utilizează deja acest nume.
graph-the-checked-out-commit-is-outside = Commiterea verificată este în afara istoricului încărcat.
graph-go-to-checked-out-commit = Mergi la Commiterea extrasă

graph-column-width =
    { $column ->
        [refs] Lățimea coloanei Branch / Tag
        [graph] Lățimea coloanei Grafic
        [message] Lățimea coloanei Descriere Commit
        [author] Lățimea coloanei Autor
        [date] Lățimea coloanei Dată / Timp Commit
        [sha] Lățimea coloanei Sha
       *[changes] Lățimea coloanei Modificări
    }

graph-drag-or-use-the-left-and = Trage, sau folosește tastele săgeți Stânga și Dreapta, pentru a redimenționa. Dă click dublu sau apasă Delete pentru a reseta.
graph-column-branch-tag = RAMURĂ / ETICHETĂ
graph-go-to-the-pinned-branch = Mergeți la ramura fixată
graph-column-commit-message = Mesaj de commit
graph-column-settings = Setări de coloană
graph-columns = Coloane
graph-author = Autor
graph-branch-tag = Branch / Tag-ul
graph-changes = Modificări
graph-commit-date-time = Dată / Timp Commit
graph-commit-description = Descrierea de Commit
graph-graph = Grafic
graph-sha = Sha
graph-reset-column-widths = Resetarea lățimii coloanelor
graph-reset-columns-to-default-layout = Reinițializați coloanele la aspectul implicit
graph-reset-columns-to-compact-layout = Reinițializați coloanele la aspect compact
graph-customize-this-repository = Personalizați acest depozit
graph-smart-branch-visibility-2 = Vizibilitate inteligentă a sucursalelor
graph-save-current-layout = Salvați aspectul curent…
graph-use-profile-defaults = Utilizarea valorilor implicite ale profilului
graph-repository-graph-presets = Preseturi grafic Depozit
graph-lazy-load-commits = Lazy Load Commits în grafic
graph-show-commit-description-in-graph = Afișează descrierea commit-ului în grafic
graph-hidden-branches-tags = Ramuri ascunse / Etichete
graph-show = Arată { $name }
graph-show-all = Afișează tot
graph-column-author = Autor
graph-column-commit-date-time = DATĂ / TIMP COMMIT
graph-column-sha = SHA
graph-column-changes = SCHIMBURI
graph-clear-filters = Ștergeți filtrele
graph-edit = Editare
graph-committer-dates-through-utc = Date de commit de la { $from } până la { $through } UTC
graph-committer-date-from-utc = Data de la { $from } UTC
graph-committer-date-through-utc = Dată commitorului prin { $through } UTC
graph-filtered-history = Istoricul filtrat
graph-filtered-history-2 = Istorie filtrată· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } sucursală: { $names }
        [few] Soloing { $count } ramuri: { $names }
       *[other] Soloing { $count } sucursale: { $names }
    }

graph-stop-soloing = Opriți soloarea
graph-first-bad-commit = Primul commit greșit { $sha }
graph-bisect-in-progress-marked-testing = Bisect în curs · { $count } marcate · testare { $sha }
graph-reset-bisect = Încheie bisecția
graph-no-commits-yet-make-the-first = Nu există încă Commit-uri — fă primul pe dreapta.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Nu s-a putut încărca istoricul.
graph-load-more-commits = Încarcă mai multe commituri
graph-loading-more-commits = Se încarcă mai multe commituri…
graph-browse-branches-and-tags-on-this = Răsfoiește ramificațiile și etichetele din această commit
graph-search-branches-and-tags-on-this = Caută ramuri și etichete pe această commit
graph-remote-branch = Sucursală la distanță: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } modificare necomitetată în worktree-ul la { $path }. Dă click pentru a deschide.
        [few] { $count } modificări necomitate în worktree-ul la { $path }. Dă click pentru a deschide.
       *[other] { $count } modificări necomitate în worktree-ul la { $path }. Dă click pentru a deschide.
    }

graph-file-count =
    { $count ->
        [one] { $count } fișier
        [few] { $count } fișiere
       *[other] { $count } de fișiere
    }

graph-search-commits-by-message-author-or = Caută commit-uri după mesaj, autor sau sha
graph-previous-shift-enter = Anterior (Shift+Enter)
graph-next-enter = Următorul (Enter)
graph-close-esc = Închidere (Esc)
graph-history-filters = Filtre de istorie

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } meci încărcat
                [few] { $count } meciuri încărcate
               *[other] { $count } de meciuri încărcate
            }
       *[all]
            { $count ->
                [one] { $count } meci
                [few] { $count } meciuri jucate
               *[other] { $count } de meciuri
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } din { $count } meciuri încărcate
       *[all] { $position } din { $count } meciuri
    }

graph-searching-older-commits = Căutarea commit-urilor mai vechi…
graph-search-older-commits = Caută commit-uri mai vechi
graph-could-not-load-older-commits = Nu s-au putut încărca commit-uri mai vechi

graph-pull-request =
    { "" }
    Cerere de integrare #{ $number }

graph-tag = Etichetă
graph-remote-branch-2 = Sucursala la distanță
graph-current-branch = Sucursala curentă
graph-local-branch = Sucursala locală
graph-upstream-is-missing-locally-fetch-with = { $upstream } upstream este lipsă local. Fetch cu pruning sau setează un upstream nou.
graph-no-upstream-branch-configured = Nici o ramură ascendentă configurată.
graph-up-to-date-with-upstream = Actualizat cu referința locală pentru { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit înaintea referinței locale pentru { $upstream }.
        [few] { $count } commits înaintea referinței locale pentru { $upstream }.
       *[other] { $count } commits înaintea referinței locale pentru { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit în urmă față de referința locală pentru { $upstream }.
        [few] { $count } commits în urmă față de referința locală pentru { $upstream }.
       *[other] { $count } commits în urmă față de referința locală pentru { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } înainte şi { $behind } în spatele ref-ului local pentru { $upstream }.
graph-merging-into = Îmbinarea { $incoming } în { $current }
graph-rebasing-onto = Rearanjarea { $incoming } pe { $current }
graph-merge-in-progress = Îmbinare în curs
graph-rebase-in-progress = Rebase în curs de desfășurare

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick în curs
        [reverting] Revert în curs
        [applying-mailbox] Import Patch în curs
       *[other] Operațiune Git în curs
    }

graph-with-merge-conflicts = { $status } — au fost detectate conflicte de îmbinare
graph-abort-merge = Aborte Îmbinare

graph-abort-operation =
    { $operation ->
        [cherry-pick] Aborte Cherry-pick
        [revert] Aborte Revert
        [am] Aborte Import Patch
       *[other] Aborte Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Continuă Cherry-pick
        [revert] Continuă Revert
        [am] Continuă Import Patch
       *[other] Continuă Rebase
    }

graph-recovery = Recuperare
graph-skip-commit = Sări peste Commit
graph-git-could-not-verify-the-merge = Git nu a putut verifica îmbinarea. Reîmprospătați depozitul și încercați din nou.
graph-git-could-not-verify-the-operation = Git nu a putut verifica operațiunea. Reîmprospătați depozitul și încercați din nou.
graph-git-will-try-to-restore-the = Git va încerca să restoreze indexul și arborul de lucru dinainte de Îmbină. Revizuiește Modificările Arborelui de lucru ulterior, în special dacă Îmbinarea a început cu modificări locale.
graph-git-will-return-the-branch-to = Git va readuce ramificația la starea de dinainte de rebase. Modificările făcute în timpul rebase-ului pot fi pierdute, dar revizuiește Working Changes după aceea pentru orice autostash reaplicat.
graph-git-will-stop-this-operation-and = Git va opri această operațiune și va încerca să-și restabilească starea inițială, dar orice rezolvare a conflictelor făcută în timpul operațiunii se poate pierde.
graph-the-git-operation-changed-review-the = Operațiunea Git s-a schimbat. Revizuiți starea curentă înainte de a întrerupe.
