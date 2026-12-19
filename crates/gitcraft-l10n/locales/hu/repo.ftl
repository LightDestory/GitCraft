repo-base-version = Alapversión
repo-common-ancestor = Közös ős
repo-copy-base-version = Másolás alapverzió
repo-the-base-file-is-empty = Az alapfájl üres.
repo-review-this-encoding-before-saving = Mentés előtt ellenőrizze ezt a kódolást
repo-some-original-bytes-could-not-be = Néhány eredeti bajt nem lehetett dekódolni. Válassza ki a megfelelő tárolók kódolását, hogy megőrizze. Ez a kiírt eredmény átalakítása UTF-8-ra menti meg a megjelenített szöveget, és lehetséges a dekódolhatatlan bajtok helyettesítése.
repo-convert-output-to-utf-8 = Kimenet konvertálása UTF-8-ra
repo-saved-conflict-markers-remain-to-resolve = { $file } megmentett; a konfliktusjelölők még megoldatlanok
repo-save-this-file-as-utf-8 = Mentse ezt a fájlt UTF-8-ként?
repo-the-current-encoding-cannot-preserve-all = A jelenlegi kódolás nem tudja megőrizni az összes karaktert. Az eredeti fájl változatlan. Átalakítsa át UTF-8-ra bajtrendjelzettel?
repo-save-as-utf-8 = Mentés UTF-8 formátumban
repo-loading-conflict = Konfliktus betöltése…
repo-keep-deletion = Tartsd a törlést
repo-keep-modified-file = Módosított fájl megtartása
repo-take-current = Jelenlegi verzió használata ({ $branch })
repo-take-incoming = Beérkező verzió használata ({ $branch })
repo-keep-current = Jelenlegi megtartása
repo-keep-incoming = Beérkező megtartása
repo-previous-conflict = Előző konfliktus
repo-next-conflict = A következő konfliktus
repo-conflict-of = Konfliktus { $current } a { $total }
repo-next-unresolved-file = Következő fel nem oldott fájl
repo-hide-base = Alap elrejtése
repo-show-base = Bázis megjelenítése
repo-inspect-the-common-ancestor-from-gits = A közös ős ellenőrzése a Git konfliktusindexéből
repo-no-base-added-on-both-sides = Nincs alap · Mindkét oldalon hozzáadva
repo-no-base-version = Nincs alapváltozat
repo-base-preview-unavailable-for-binary-conflicts = A alap előnézet nem elérhető bináris konfliktus esetén

repo-files-left =
    { $count ->
        [one] { $count } fájl maradt
       *[other] { $count } fájl maradt
    }

repo-deleted-in-modified-in = Törölve itt: { $deleted }, módosítva itt: { $modified }.
repo-this-is-a-binary-file-so = Ez egy bináris fájl, így a sorai nem egyesíthetõk itt. Válassza ki, melyik verziót kívánja megtartani a Take current vagy a Take incoming.
repo-this-file-has-no-conflict-markers = A fájlnak nincsenek ütközésjelzői. Válaszd ki, melyik verziót szeretnéd megtartani, vagy jelöld meg megoldva a fájllistából.
repo-take-all = Vedd el az összeset
repo-no-lines-on-this-side = (nincsenek vonalak ezen az oldalon)
repo-take-this-line = Fogd ezt a vonalat
repo-conflict-markers-remain = A konfliktusjelzők megmaradnak

repo-conflicts-left =
    { $count ->
        [one] { $count } konfliktus maradt
       *[other] { $count } konfliktus maradt
    }

repo-edited-by-hand = Kézzel szerkesztett
repo-all-conflicts-decided = Minden konfliktus megoldva
repo-output = Kimenet
repo-create-conflict-chunks = Konfliktcsomagok létrehozása
repo-save-output = Kimenet mentése
repo-type-in-the-output-directly = Írja be a kimenetet közvetlenül
repo-auto-resolve-with-ai = AI-val automatikus megoldás
repo-resolving = Megoldás…
repo-ask-the-ai-preferences-ai-to = Kérd meg a MI-t ({ core-ai-settings }), hogy egyesítse a két oldalt; ellenőrizd az eredményt mentés előtt

repo-ai-confidence =
    { $confidence ->
        [high] Magas hitelesség
        [medium] Közepes hitelesség
       *[low] Alacsony hitelesség
    }

repo-the-conflict-or-your-output-changed = A konfliktus vagy az Ön kimenete változott. A régdélt AI javaslat nem alkalmazva.
repo-the-output-was-being-saved-so = A kimenetet mentve volt, ezért az AI javaslat nem alkalmazva. Kérje újra, amint a mentés befejeződik.
repo-the-update-is-installing-so-the-ai = A GitCraft frissítést telepít, így az AI javaslat nem lett alkalmazva.
repo-ai-suggestion-is-in-the-output = AI javaslat a kimenetben - ellenőrizze, majd mentse a kimenetet
repo-file-history = Fájl előzmények
repo-close-esc = Bezárás (Esc)
repo-apply-gits-blame-ignore-lists-including = Alkalmazza a Git hibáztatási figyelmen kívül hagyását, beleértve a .git-blame-ignore-revs-t is, ha jelen van
repo-ignore-revisions = Revíziók figyelmen kívül hagyása
repo-blame = Blame
repo-history = Előzmények
repo-could-not-load-file-history = Nem sikerült betölteni a fájl előzményeit: { $error }
repo-retry = Újrapróbázás
repo-loading-history = A betöltési előzmények…
repo-no-commits-touch-this-file = Nincsenek véglegesítések, amelyek érintenék ezt a fájlt.
repo-working-folder-current = Munkamappa (current)
repo-copied-from = Másolva
repo-renamed-from = Átnevezve innen:
repo-path-then = Út és: { $path }
repo-double-click-to-view-on-the = Kattintson duplán a grafikonon való megtekintéshez

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Kattintson duplán a grafikonon való megtekintéshez

repo-load-older-history = Régebbi előzmények betöltése
repo-loading-older-history = Régebbi előzmények betöltése…
repo-retry-older-history = Próbálja újra a régebbi előzményeket
repo-view-on-graph = Nézz a grafikonon
repo-loading-blame = Blame betöltése…
repo-loading-file-history = Fájltörténet betöltése…
repo-select-a-revision-from-this-files = Válasszon egy verziót a fájl tảiott előzménye közül, hogy megtekintse a blame-t.
repo-this-commit-is-outside-the-loaded = Ez a Commit nincs a betöltött grafikonon vagy aktuális szűrőin. A Fájlfejlesztés még nyitva van.
repo-loading = Betöltés…
repo-this-file-exceeds-the-preview-limit = Ez a fájl meghaladja az előnézeti korlátot. Nyissa meg egy külső szerkesztőben a megtekintéshez.
repo-binary-file = Bináris fájl

repo-blame-line-count =
    { $count ->
        [one] { $count } sor
       *[other] { $count } sor
    }

repo-copy-file-text = Fájlszöveg másolása
repo-you = Te...
repo-blame-uncommitted = Nem elcommittelve

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Kattintson a grafikonra a megtekintéshez

repo-not-committed-yet = Még nem elkötelezett
repo-blame-revision-actions = Blame revízió műveletek
repo-view-previous-revision = Előző verzió megtekintése
repo-no-previous-revision = Nincs korábbi változat
repo-view-originating-commit = Keresd meg a forgalmazó commitot
repo-copy-commit-sha = Másold a commit SHA-t
repo-detached = Szökőlt { $sha }
repo-no-remote = Nincs távirányító
repo-last-fetch-failed = Az utolsó fetch kudarc
repo-auto-fetch-off = Automata-fetch kikapcsolása
repo-fetch-pending = Pending fetch
repo-fetch-overdue = Lehetőségi fetch
repo-fetched-recently = Rétegesen fetchezve
repo-local-work = Lokális Munka
repo-reviews = Ellenőrzések
repo-open-a-repository-to-see-its = Nyissa meg egy tárolót, hogy lássa a munkavégzéseit, munkafáit és a fetch állapotát.
repo-open-a-repository = Tároló megnyitása
repo-filter-repositories-or-branches = Szűrő tárolókat vagy ágokat
repo-no-open-repositories-match-this-filter = Nincsenek nyitott adattárak, amelyek megfelelnek ennek a szűrőnek.
repo-open-a-git-repository = Git-tár megnyitása
repo-merge-in-progress = Összevonás folyamatban
repo-rebase-in-progress = Rebase folyamatban
repo-cherry-pick-in-progress = Cherry-pick folyamatban
repo-revert-in-progress = Revert folyamatban
repo-git-operation-in-progress = Folyamatban lévő Git művelet
repo-repository-unavailable = Tároló elérhetetlen
repo-repository-unavailable-showing-last-known-detail = Tároló nem elérhető. Megmutatjuk az utóbbi ismert részleteket.
repo-working-tree-clean = Munkaág tiszta
repo-staged-and-unstaged = Előkészítve { $staged } · Nincs előkészítve { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } kapott worktree
       *[other] { $count } kapott worktree
    }

repo-last-successful-fetch = Az utolsó sikeres fetch { $time }
repo-repository-details-pending = Tároló részletei váró
repo-open-working-changes = Nyitott munkaváltozások
repo-open-working-changes-for = Nyitott munkaváltozások { $repository }-hez
repo-there-are-no-commits-to-rebase = Nincsenek commitek a rebase-hez.
repo-some-selected-commits-are-no-longer = Egyes kiválasztott Commitok már nincs a grafikonon. Válassza újra.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick egy összefűzési Commit-et egyedül, hogy válassza ki a forgalomból összehasonlító szülőet.
repo-no-commits-to-review = Nem van commit a megtekintésre
repo-and-more = És még { $count }.

repo-merge-commits-excluded =
    A merge commiteknek egyéni cherry-pick-re van szükségük a szülő kiválasztásához.

    Kizárva a tervből
    { $names }

repo-review-commits =
    { $count ->
        [one] { $count } Commit megtekintése
       *[other] { $count } Commit megtekintése
    }

repo-review-selected-commits = Kiválasztott commit-ok áttekintése

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] A Commit névmezése megváltoztatja ezt a Commit ID-jét. Ellenőrizze a üzenetet a mentés előtt. Meg lehet visszavenni { app-undo }-val.
        [one] A Commit névmezése megváltoztatja ezt a Commit ID-jét és { $newer } újabb Commit ID-jét. Ellenőrizze a üzenetet a mentés előtt. Meg lehet visszavenni { app-undo }-val.
       *[other] A Commit névmezése megváltoztatja ezt a Commit ID-jét és { $newer } újabb Commit ID-jét. Ellenőrizze a üzenetet a mentés előtt. Meg lehet visszavenni { app-undo }-val.
    }

repo-commit-message-first-line-is-the = Commit üzenet (az első sor a összefoglaló)
repo-rename-commit = Átnevezni a commitet

repo-drop-commits-confirm =
    { $count ->
        [one] Eltávolítja a(z) { $count } commitot?
       *[other] Eltávolítja a(z) { $count } commitot?
    }

repo-pick-commits-next-to-each-other = A Pick paranccsal egymás melletti commiteket választhatunk ki a kivett ágon, hogy összenyomjuk őket.
repo-pick-commits-next-to-each-other-2 = Válassza ki egymás mellett lévő Commit-eket, hogy összeteszelje őket.
repo-there-is-no-older-commit-to = Nincs olyan régebbi commit, amibe be tudnánk szorítani.
repo-pick = Válassz!
repo-reword = Megfogalmazás
repo-squash = Squash
repo-fixup = Javítás
repo-edit = Szerkesztés
repo-drop = Commit eltávolítása
repo-interactive-cherry-pick = Interaktív Cherry Pick
repo-interactive-rebase = Interaktív Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit { $onto }
       *[other] Cherry picking { $count } commit { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] { $count } commit áthelyezése a { $onto }-esre
       *[other] { $count } commit áthelyezése { $onto }-re
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebazozás { $count } Commit-ot a történelet elejére
       *[other] Rebazozás { $count } Commit-ot a történelet elejére
    }

repo-cancel-esc = Mégse (Esc)
repo-newest-at-the-top-drag-rows = A legújabbak a tetején. Húzza a sorokat, vagy a Ctrl+↑ ↓ billentyűkombinációval rendezze át őket.A Squash az üzeneteket egyesíti, a Fixup megtartja a korábbi üzenetet, a Edit pedig szünetelteti a módosításokat.
repo-skip-checks-that-git-allows-rewording = Az üzenet átírásakor a Git által kihagyhatónak jelölt ellenőrzések kihagyása
repo-move-down-ctrl = Mozgás lefelé (Ctrl+↓)
repo-move-up-ctrl = Mozgás felfelé (Ctrl+↑)
repo-finish-editing-the-message-first = Először fejezze be az üzenet szerkesztését
repo-run-after-this-commit = Ez a commit után futtasd
repo-optional-shell-command = Opcionális shell parancs
repo-run = Indítson { $command }
repo-update-message = Üzenet frissítése
repo-cancel = Mégse
repo-start-cherry-pick = Cherry Pick indítása
repo-start-rebase = Rebase megindítása
repo-cancel-cherry-pick = Cherry Pick megszüntetése
repo-cancel-rebase = Rebase megszüintése
repo-reset = Visszaállítás
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } of { $total } commit megtartva
       *[other] { $kept } a { $total } megtartott commitből
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } of { $total } commit kept · az első commit lesz kiválasztva, mert nincs korábbi commit, amivel kombinálható
       *[other] { $kept } a { $total } commitből megmarad · az első commit lesz kiválasztva, mert nincs korábbi commit, amivel kombinálható
    }

repo-failed-at = { $name } hibás volt { $time }-kor.
repo-last-succeeded-at = { $name } utoljára sikeresen futott { $time }-kor.
repo-fetch = Fetch { $remote }
repo-fetch-all = Összes lekérése
repo-no-matching-fetch-recorded-in-this = Nincs megegyező fetch rögzítve ebben a GitCraft sesszióban.
repo-create-branch = Ág létrehozása
repo-rename-branch = Ág átnevezése
repo-delete-branch = Ág törlése
repo-checkout = Átváltás
repo-set-upstream = Kialakítás
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Összevonás
repo-abort-merge = Összevonás megszüintése
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Alkalmazza a stash-ot
repo-create-branch-from-stash = Branch létrehozása a stash-ból
repo-discard-changes = Változások elvetése
repo-delete-file = Fájl törlése
repo-download-lfs-object = LFS objektum letöltése
repo-restore-lfs-working-file = LFS munkafájl visszaállítása
repo-update-submodule-url = Almodul URL frissítése
repo-git-operation = A Git művelet
repo-staging = Előkészítés…
repo-staging-all-changes = Minden változtatás előkészítése…
repo-unstaging = Előkészítés megszüintése…
repo-unstaging-all-changes = Minden változtatás előkészítés megszüintése…
repo-updating = Frissítés…
repo-fetching = Fetchelés…
repo-fetching-history = Történet fetch-je…
repo-pulling = Pull…
repo-pushing = Push…
repo-pushing-tag = Pushing tag - játék…
repo-deleting-remote-tag = Távtaggunk törlése…
repo-committing = Commit…
repo-checking-out = Kialakítás…
repo-checking-out-remote-branch = Távágra váltás…
repo-merging = Összevonás…
repo-rebasing = Újrarendezés…
repo-downloading-lfs-object = LFS objektum letöltése…
repo-restoring-lfs-working-file = LFS munkafájl visszaállítása…
repo-stashing = Stash…
repo-working = Munka…
repo-the-repository-read-stopped-unexpectedly = A tároló olvasása hirtelen leállt.
repo-gitcraft-stopped-receiving-file-change-events = A GitCraft leállította a fájlmódosítási eseményeket a rendszerből, így a rajta kívül végzett változtatások nem jelennek meg, amíg frissíti: { $error }
repo-changes-made-outside-gitcraft-wont-show = A GitCrafton kívül végzett módosítások nem jelennek meg, amíg frissít: { $error }
repo-the-repository-is-no-longer-open = A tárhely már nem nyitott.
repo-choose-what-to-do-with-your = Válaszd ki, hogy mit csinálj a nem véglegesített változtatásaiddal, mielőtt kivennéd a { $target }-et.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Hozzon létre a változásokat: vigye át kompatibilitású módosításokat, és tartsa az előkészített fájlokat előkészítve.

repo-checkout-stash-and-commit =
    { "" }

    Stash: mentse el az előkészített, előkészítetlen és nem követett munkát egy nevezett stash-ba.

    Commit először: maradjon az aktuális ágon és nyissa meg a Commit panelt.

repo-checkout-discard-details =
    { "" }

    Elfelejthetet: törölje az elkészülmemiş változásokat a megerősítés után.

repo-local-changes-block-checkout = Lokális változások blokkolják a checkout-ot
repo-switch-with-uncommitted-changes = Váltás nem véglegesített változtatásokkal?
repo-bring-changes = Változások hozzása
repo-stash-and-continue = Stash és folytatás
repo-stash-and-switch = Stash és váltás
repo-commit-first = Először a commit
repo-discard-and-switch = Eldobás és váltás
repo-discard-changes-and-switch = Változtatások elvetése és váltás?
repo-staged-unstaged-and-untracked-changes-will = Az előkészített, előkészítetlen és nem követett változások elpusztulnak, mielőtt kihozná { $target }-et. A GitCraft menti visszavételi biztonsági másolatot.
repo-pull-integrates-changes-from-your-configured = { " " }A Pull integrálja a változásokat a konfigurowott upstream-től, és először kérhet, hogy stash-oljon el a helyi módosításait.

repo-the-remote-branch-has-commits-you =
    A távoli ágon olyan commitok vannak, amelyek helyben hiányoznak. A legfrissebb hivatkozások megtekintéséhez futtassa a fetch műveletet ezen a távoli tárolón: { $remote }.{ $pull }

    A Force Push küldi { $branch }-et { $remote }/{ $destination }-ra, felülírva a megvizsgált távoli csúcsot. A Git elutasítja a frissítést, ha a távoli változtatások újra változnak.

repo-push-rejected = A push elutasítva
repo-fetch-remote = Fetch Remote alkalmazás
repo-force-push = Kényszerített push
repo-no-remote-to-push-to = Nincs tároló a push-hoz
repo-this-repository-has-no-remote-to = Ez a tároló nincs kapcsolva egy távoli helyre. Szeretné add hozzá? Kapcsolja össze egy létező URL-t vagy hozzon létre egy tárolót egy kapcsolódó hosting fiókon.
repo-add-remote = Távoli tároló hozzáadása
repo-update-push-destination = Frissítés push cél
repo-the-remote-or-push-destination-needs = A távoli vagy a push célpontnak friss vizsgálásra van szüksége. Fetch-eld a tárolókat, ellenőrizd a célpontot és a legutóbbi commitjeit, majd próbáld meg újra a Push-t a jobb állapot megvizsgálásához. A Pull segíthet a temporáris stash-olásban a helyi módosítások esetén, ha akadályozzák az integrációt.
repo-fetch-remotes = Távok fetch-je
repo-remote-rejected-the-push = A tároló elutasította a push-t

repo-review-the-servers-reason-and-use =
    Tekintse át a kiszolgáló okát, és használjon engedélyezett célt, vagy oldja meg a megadott követelményt, mielőtt újrapróbálkozik.

    { $details }

repo-open-terminal = Nyissa meg a Terminalt
repo-local-changes-block-the-pull = Lokális változások blokkolják a pull-t
repo-stash-and-pull = Stash és Pull
repo-ssh-found-a-different-key-than = Az SSH talált egy más kulcsot, mint ahogy ez a host számára mentve van. Kérje a szerver adminisztrátort, hogy erősítse meg a jobb új fingerprótot. Megerősítés után frissítse fel a host bejegyzését a SSH known_hosts fájlban ésmételje meg a Git parancsot.
repo-ssh-could-not-verify-the-servers = Az SSH nem tudta ellenőrizni a szerver identitását. Ellenőrizze a várt ujjlenyomatot a gazdagép vagy a szerver rendszergazdájánál. Próbálja meg újra a Git parancsot egy terminálon, és csak akkor fogadja el a kulcsot, ha a megjelenített ujjlenyomat megegyezik.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Ujjlenyomat jelentése SSH által: { $fingerprint }

repo-ssh-host-key-changed = SSH host kulcs megváltozott
repo-ssh-host-key-needs-verification = SSH host kulcs ellenőrzésre szorul

repo-working-in-repositories =
    { $count ->
        [one] { $count } tárolóban munka…
       *[other] { $count } tárolóban munka…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Eltávolított { $count } .orig biztonsági mentési fájl
       *[other] Eltávolított { $count } .orig biztonsági mentési fájl
    }

repo-squash-merge-into = Squash merge { $branch }-et { $into }-ba
repo-all = Minden
repo-changes = Változások
repo-behind = Mögöttük
repo-missing = Hiányzik
repo-workspace = Munkaterület
repo-add-from-hosting-services = Hozzáadás tárhelyszolgáltatásokból
repo-close = Bezárás
repo-search-repositories = Tárolók keresése
repo-clone-with = Klónozás ezzel
repo-for-newly-added-repositories = új tárolók esetén
repo-no-hosting-account-is-connected-connect = Nincs kapcsolva hosting fiók. Kapcsolja össze GitHubot, GitLabot, Bitbucketot vagy Azure DevOps-t a Beállításokban, hogy listázza a tárolóit.
repo-loading-repositories = Tárolók betöltése…
repo-no-repositories = Nincs tároló.
repo-private = Magánszemélyek

repo-add-count-repositories =
    { $count ->
        [one] Ad { $count } tároló
       *[other] Ad { $count } tárolót
    }

repo-clone-after-adding = Klonolás után
repo-open-integrations = Nyílt integrációk (Open Integrations)
repo-select-at-least-one-repository = Válasszon ki legalább egy tárolót

repo-added-repositories-to-workspace =
    { $count ->
        [one] { $count } tárolót adt hozzá a munkafához
       *[other] { $count } tárolót adt hozzá a munkafához
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Ez a tároló már a munkaterületen van
       *[other] Ezek a tárolók már a munkaterületen vannak
    }

repo-choose-where-to-clone-the-new = Válassza ki, hol kloncoljon le a új tárolókat
repo-this-workspace-no-longer-exists = Ez a munkaterület már nem létezik.
repo-change-workspace-colour = Munkaterület színének módosítása
repo-workspace-colour = Munkahely szín
repo-colour = Szín { $number }
repo-export = Exportálás
repo-save-this-workspace-as-a-file = Mentse el ezt a munkafajt egy fájlként, hogy megosszák vagy biztonsági mentést végezzen
repo-add-a-folder-a-remote-url = Ad egy mappát, egy távoli URL-t vagy egy hostolt tárolót
repo-add-repositories = Tárolók hozzáadása

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } konfliktus
               *[other] { $count } konfliktus
            }
        [changes] { $count } változtatásokkal
        [behind] { $count } mögött
       *[missing] { $count } eltűnt
    }

repo-read-branch-and-working-copy-status = Az ág és a munkamásolat állapotának újbóli olvasása
repo-refresh = Frissítés
repo-fetch-every-cloned-repository = Minden klónozott tároló fetch-je
repo-pull-all = Minden pull
repo-pull-every-cloned-repository = Pull minden klónozott tárolót
repo-open-all = Az összes megnyitása
repo-open-every-cloned-repository-in-tabs = Nyissa meg minden klónozott tárolót lapon
repo-clone-missing = Hiányzó klón
repo-clone-the-missing-repositories-that-have = Klónozza az hiányzó tárolókat, amelyeknél mentett távoli van
repo-this-workspace-has-no-repositories-yet = Ez a munkafájkol nincs tárolója még. Adjon hozzá egy mappát vagy egy távoli URL-t.
repo-no-repositories-to-show = Nem kell megjeleníteni tárolókat.
repo-no-repositories-match-this-search-or = Nincs tároló, amely megegyezik ezen a keresésnél vagy szűrőnél.
repo-choose-where-to-clone-the-missing = Válassza ki, hol klónozza az hiányzó tárolókat
repo-removed-the-repository-from-the-workspace = Eltávolította a tárolóhelyet a munkaterületről
repo-choose-where-to-clone-the-repository = Válassza ki, hol klónozza a tárolót
repo-choose-the-repository-folder = Válassza ki a tároló mappát
repo-export-workspace = Munkaterület exportálása
repo-gitcraft-workspace = GitCraft munkaterület
repo-could-not-write-the-workspace = Nem sikerült írni a munkaterületre: { $error }
repo-exported-the-workspace-to = A munkaterületet { $file }-re exportálta
repo-choose-a-gitcraft-workspace-file = Válasszon egy GitCraft munkaterület fájlt

repo-imported-repositories-into =
    { $count ->
        [one] { $count } tárolót importáltam { $name }-be
       *[other] { $count } tárolót importáltam { $name }-be
    }

repo-remote-url = Távoli URL- cím
repo-local-folder = Helyi mappa
repo-add-a-local-folder-a-remote = Adjon hozzá egy helyi mappát, egy távoli URL-t a későbbi klónozáshoz, vagy már nyitva lévő tárolókat GitCraftban.
repo-browse-hosted-repositories = Hozzáadott tárolók böngészése…
repo-add = Hozzáadás
repo-enter-a-repository-url-or-path = Adja meg egy tároló URL-t vagy útvonalat, command opciók nélkül
repo-is-not-a-git-repository = { $folder } nem egy Git repository
repo-choose-a-folder-enter-a-remote = Válasszon ki egy mappát, adjon meg egy távoli helyet, vagy válasszon ki egy tárolóhelyet
repo-choose-a-repository-to-add = Válasszon egy hozzáadni kívánt tárolóhelyet
repo-no-missing-repository-has-a-saved = Nincs hiányzó tárolónak mentett távoli. Használja a Locate… funkciót egy létező mappához való linken.
repo-every-repository-in-this-workspace-is = Minden tároló ezen a munkafájkol már ez a gépen van

repo-cloning-repositories =
    { $count ->
        [one] { $count } tároló klonolása…
       *[other] { $count } tároló klonolása…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $count } tárolót klontáltam { $total }-ből, de a munkahely változott. Klontok: { $locations }
       *[other] { $count } tárolót klontáltam { $total }-ből, de a munkahely változott. Klontok: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] { $count } tárolót klontáltam { $total }-ből
       *[other] { $count } tárolót klontáltam { $total }-ből
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] { $count } tárolót klontáltam { $total }-ből. { $errors }
       *[other] Cloned { $count } { $total } tárolót. { $errors }
    }

repo-has-a-different-origin = A { $folder }-nek más az eredete ({ $remote })
repo-linked = Kapcsolatos { $name }
repo-not-cloned = Nem klónozott
repo-folder-not-found = A cikk nem található
repo-checking = Ellenőrzés…

repo-double-click-to-open =
    { $remote }
    { $path }
    Kattintson duplán a megnyitáshoz

repo-double-click-to-open-2 =
    { $subtitle }
    Kattintson duplán a megnyitáshoz

repo-open-repository = Tároló megnyitása
repo-fetch-repository = Fetch tárolót
repo-pull-repository = Pull tárolót
repo-open-in-file-manager = Megnyitás fájlkezelőben
repo-remove-from-workspace = Eltávolítás a munkaterületről
repo-clone-this-repository = Klónozd ezt a tárolóhelyet
repo-clone = Klónozás
repo-use-a-folder-that-already-has = Használjon egy mappát, amely már tartalmazza ezt a tárolót
repo-locate = Keresés…
repo-unavailable = El nem elérhető
repo-conflicts = Konfliktus
repo-clean = Nincsenek módosítások
repo-undo-pick = Megoldás visszavágása
repo-redo-pick = Megoldás újra
repo-next-unpicked = Következő fel nem oldott blokk
repo-search-output = Keresés a következőben: Kimenet
repo-confirm-output-link = Nyissa meg ezt a linket a konfliktus kimenetből a böngészőben?
