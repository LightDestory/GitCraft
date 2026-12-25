graph-filter-branches-and-tags = Ágak és címkék szűrése
graph-no-matching-branches-or-tags = Nincsenek egyező ágak vagy címkék.
graph-check-out = Átváltás
graph-check-out-detached = Check Out Különálló
graph-check-out-2 = Átváltás erre: { $name }
graph-preset-name = Előbeállítás neve
graph-save-graph-preset = Grafikus beállítás mentése
graph-save-preset = Preset mentése
graph-a-graph-preset-already-uses-that = Egy grafikonkészlet már használja ezt a nevet.
graph-the-checked-out-commit-is-outside = A kivett commit a betöltött történelmen kívül van.
graph-go-to-checked-out-commit = Mennyiségű Commitre menés

graph-column-width =
    { $column ->
        [refs] Ág / Tag oszlop szélessége
        [graph] Grafikus oszlop szélesség
        [message] Commit Leírás oszlop szélessége
        [author] Főfizető oszlop szélesség
        [date] Commit Dátum / Idő oszlop szélessége
        [sha] Sha oszlop szélesség
       *[changes] Módosítások oszlop szélesség
    }

graph-drag-or-use-the-left-and = Keresztelt, vagy használja a Balmas és Jobb nyílakkal a méretének beállítása. Kétkattintás vagy Delete nyomása visszaállítja.
graph-column-branch-tag = ÁG / CÍMKE
graph-go-to-the-pinned-branch = A fiksált ágra menés
graph-column-commit-message = Commitüzenet
graph-column-settings = Az oszlop beállításai
graph-columns = Oszlopok
graph-author = Szerző
graph-branch-tag = Ág / Címke
graph-changes = Változások
graph-commit-date-time = Commit Dátum / Idő
graph-commit-description = Commit Leírás
graph-graph = Grafikon
graph-sha = Sha
graph-reset-column-widths = Oszlopszélességek visszaállítása
graph-reset-columns-to-default-layout = Oszlopok visszaállítása az alapértelmezett elrendezésre
graph-reset-columns-to-compact-layout = Visszatartasd a oszlopokat kompakt elrendezésre
graph-customize-this-repository = Szabályozás ezen a tárolóval
graph-smart-branch-visibility-2 = Smart Branch láthatóság
graph-save-current-layout = Aktuális elrendezés mentése…
graph-use-profile-defaults = Profil alapértelmezett értékeinek használata
graph-repository-graph-presets = Repository graph előbeállítások
graph-lazy-load-commits = Lazy Load commit-ok a grafikonon
graph-show-commit-description-in-graph = Mutasd a commit leírást a grafikonon
graph-hidden-branches-tags = Rejtett ágak / Címkék
graph-show = { $name } megjelenítése
graph-show-all = Az összes megjelenítése
graph-column-author = Szerző
graph-column-commit-date-time = COMMIT DÁTUM / IDŐ
graph-column-sha = SHA
graph-column-changes = Változások
graph-clear-filters = Szűrők törlése
graph-edit = Szerkesztés
graph-committer-dates-through-utc = { $from }-től { $through }-ig UTC
graph-committer-date-from-utc = Végrehajtó dátum { $from } UTC-től
graph-committer-date-through-utc = Végrehajtó dátum { $through } UTC-ig
graph-filtered-history = A szűrt előzmények
graph-filtered-history-2 = Szűrt előzmények · { $detail }

graph-soloing-branches =
    { $count ->
        [one] Csak { $count } ág megjelenítése: { $names }
       *[other] { $count } ág kiválasztása: { $names }
    }

graph-stop-soloing = Személyes munkát állíts le
graph-first-bad-commit = Első rossz commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect folyamatban · { $count } megjelölve · tesztelés alatt { $sha }
graph-reset-bisect = Felezés befejezése
graph-no-commits-yet-make-the-first = Még nincs commit — hozzon létre a pertama a jobb oldalon.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Nem sikerült betölteni az előzményeket.
graph-load-more-commits = További commit-ok betöltése
graph-loading-more-commits = Több commit betöltése…
graph-browse-branches-and-tags-on-this = Ágak és címkék böngészése ezen a commit-on
graph-search-branches-and-tags-on-this = Keresés ágakban és címkékben ezen a commit-on
graph-remote-branch = Távoli fióktelep: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } elnemezett változás a { $path } worktree-ben. Kattintson, hogy megnyitje.
       *[other] { $count } elnemezett változás a { $path } worktree-ben. Kattintson, hogy megnyitje.
    }

graph-file-count = { $count } fájl
graph-search-commits-by-message-author-or = Keresés a commitek között üzenet, szerző vagy sha szerint
graph-previous-shift-enter = Előző (Shift+Enter)
graph-next-enter = Tovább (Enter billentyű)
graph-close-esc = Bezárás (Esc)
graph-history-filters = Az előzmények szűrői

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } betöltött mérkőzés
               *[other] { $count } betöltött mérkőzés
            }
       *[all]
            { $count ->
                [one] { $count } mérkőzés
               *[other] { $count } mérkőzés
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } a { $count } betöltött találatból
       *[all] { $position } a { $count } találatból
    }

graph-searching-older-commits = Régebbi commitek keresése…
graph-search-older-commits = Régebbi commitek keresése
graph-could-not-load-older-commits = Nem sikerült betölteni a régebbi commiteket

graph-pull-request =
    { "" }
    Pull kérés #{ $number }

graph-tag = Címke
graph-remote-branch-2 = Távoli ág
graph-current-branch = Jelenlegi ág
graph-local-branch = A helyi fióktelep
graph-upstream-is-missing-locally-fetch-with = Az upstream { $upstream } hiányzik a helyi példányból. Fetch-el vagy állítson be új upstream-et.
graph-no-upstream-branch-configured = Nincs konfigurálva felfelé irányuló ág.
graph-up-to-date-with-upstream = A { $upstream }-es helyi hivatkozással naprakész.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit előre a helyi ref-hez képest { $upstream }-nél.
       *[other] { $count } commit előre a helyi ref-hez képest { $upstream }-nél.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit a helyi hivatkozás mögött a { $upstream }-hez.
       *[other] { $count } commit a helyi referencia mögött a { $upstream }-hez.
    }

graph-ahead-and-behind-upstream = { $ahead } előre és { $behind } mögött a helyi ref-hez képest { $upstream }-nél.
graph-merging-into = { $incoming } összevonása { $current }-be
graph-rebasing-onto = { $incoming }-es áthelyezése { $current }-re
graph-merge-in-progress = Összevonás folyamatban
graph-rebase-in-progress = Rebase folyamatban

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick folyamatban
        [reverting] Revert folyamatban
        [applying-mailbox] Patch import folyamatban
       *[other] Git művelet folyamatban van
    }

graph-with-merge-conflicts = { $status } — egyesítési ütközéseket észlelt
graph-abort-merge = Összevonás megszüntetése

graph-abort-operation =
    { $operation ->
        [cherry-pick] Cherry-pick megszüntetése
        [revert] Revert megszüntetése
        [am] Patch import megszakítása
       *[other] Rebase megszakítása
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Cherry-pick folytatása
        [revert] Revert folytatása
        [am] Patch import folytatása
       *[other] Rebase folytatása
    }

graph-recovery = Megőrzés
graph-skip-commit = Commit kihagyása
graph-git-could-not-verify-the-merge = A Git nem tudta ellenőrizni az egyesítést. Frissítse a tárolót, és próbálkozzon újra.
graph-git-could-not-verify-the-operation = A Git nem tudta ellenőrizni a műveletet. Frissítse a tárolót, és próbálkozzon újra.
graph-git-will-try-to-restore-the = A Git megpróbálja visszaállítani az indexet és a munkafát az egyesítés előtti állapotra. Utána ellenőrizze a munkapéldány módosításait, különösen, ha az egyesítés helyi módosításokkal indult.
graph-git-will-return-the-branch-to = A Git visszaállítja az ágat a rebase előtti állapotába, de a rebase közben végzett módosítások elveszhetnek. Ezután nézd át a Working Changes-t, hogy észrevedd az újra alkalmazott autostash-ot.
graph-git-will-stop-this-operation-and = A Git leállítja a műveletet, és megpróbálja visszaállítani a kezdeti állapotát, de a művelet során feloldott konfliktusok elveszhetnek.
graph-the-git-operation-changed-review-the = A Git művelet változott. Ellenőrizze a jelenlegi állapotot az abortus előtt.
