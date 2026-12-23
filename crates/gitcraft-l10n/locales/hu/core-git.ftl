core-git-the-branch-commit-or-push-destination = A tábla, commit vagy push célja változott a távoli ellenőrzés során.
core-git-force-push-requires-a-local-branch = A kényszerített push-nak helyi ág kell.
core-git-the-current-branch-is-no-longer = A jelenlegi ág már nem érhető el.
core-git-set-a-single-push-destination-for = Állítsa be egyetlen push célpontot ezen az ágnak, mielőtt erőltetett push-t vélelné.
core-git-this-push-mapping-requires-an-explicit = Ez a push leképezés explicit célt igényel a push erő előtt.
core-git-the-push-destination-could-not-be = A push célja nem tudta megoldani.
core-git-force-push-requires-a-branch-destination = A force push-nak egy ág célja kell.
core-git-force-push-requires-one-explicitly-reviewed = A force push-nak egy kifejezetten átvizsgált push URL-nak kell.

core-git-enter-a-name =
    { $kind ->
        [branch] Adja meg a fióktelep nevét.
       *[tag] Írja be a címke nevét.
    }

core-git-unknown-git-reference-type = Ismeretlen Git hivatkozás típus.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Adja meg egy érvényes ágnevét. Git fenntartja a kezdeti csatorcokat és néhány karaktert.
       *[tag] Adja meg egy érvényes címnevét. Git fenntartja a kezdeti csatorcokat és néhány karaktert.
    }

core-git-no-local-changes-to-save = Nincsenek helyi módosítások, amelyeket menteni kell
core-git-there-are-no-changes-to-discard = Nincsenek elvetendő változtatások.
core-git-resolve-the-conflicts-in-working-changes = Oldd meg a konfliktusokat a Working Changes-ben. A stash megmaradt.
core-git-pulled-successfully-but-reapplying-your-local = Sikeresen vonult le, de a helyi változtatások újraalkotása konfliktusokat okozott.
core-git-checkout-and-restore-stashed-changes = checkout { $to } és állítsd vissza a stash-t mentett változásokat.
core-git-undo-checkout = A pénztárhoz { $to }
core-git-create-branch = Létrehozni ágat { $name }
core-git-delete-branch = törlés fióktelep { $name }
core-git-undo-rename-branch = { $from }-től { $to }-ig átnevezve
core-git-create-tag = Címke létrehozása { $name }
core-git-undo-reset = visszaállítás
core-git-delete-tag = Címke törlése { $name }
core-git-discard-changes = Változások elvetése
core-git-undo-history-exceeds-the-storage-limit = A visszavonási előzmények meghaladják a tárhelykorlátot.
core-git-undo-history-is-not-a-regular-file = A visszavonási előzmények nem normál fájlok.
core-git-invalid-undo-storage-path = Érvénytelen undo tárolási út.
core-git-operation-branch = Ág
core-git-operation-checkout = Átváltás
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Konfiguráció
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Vizsgálat
core-git-operation-merge = Összevonás
core-git-operation-other = Egyéb
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Távoli
core-git-operation-repository-setup = Tároló beállítása
core-git-operation-revert = Revert
core-git-operation-stage = Előkészítés
core-git-operation-stash = Stash
core-git-operation-submodule = Alfeje
core-git-operation-tag = Címke
core-git-operation-undo = Visszavonás
core-git-operation-working-changes = Munka változások
core-git-operation-worktree = Munkafa
core-git-save-undo-history = Visszavonási előzmények mentése
core-git-cancelled = Lemondva
core-git-finish-or-abort-the-current-merge = Vezéd el vagy töröld a jelenlegi összevonást, rebase-t vagy ismételd meg, mielőtt stasheld. Megőrizte a konfliktus állapotát.
core-git-choose-how-to-handle-your-uncommitted = Válassz, hogyan kezelned a nem commitelt változásaidat a checkout előtt.

core-git-could-not-save-local-changes-in =
    Nem sikerült menteni a helyi változásokat egy stash-ban.

    { $message }

core-git-could-not-verify-the-stash-git = Nem tudtam ellenőrizni a Git által létrehozott stash-t. Nézd át a Stash-okat a váltás előtt.
core-git-your-local-changes-are-saved-in = A helyi változások mentve vannak a stash-ban { $name }.
core-git-is-no-longer-available-refresh-the = A { $ref_name }-es már nem érhető el. Frissítse a tárolót, és próbálkozzon újra.
core-git-squashed-review-and-commit-the-staged = Összevonja és commitelje az előkészített változtatásokat { $ref_name }
core-git-merged = Összevonott { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = A kihelyezési cél nem elérhető. Frissítse a tárolót és próbálja újra.
core-git-already-checked-out = Már kijelentkezett { $target }
core-git-changes-before-checking-out = Változások a kijelentkezés előtt { $target }
core-git-checked-out = Kijelentkezés { $target }

core-git-local-changes-block-this-checkout =
    A helyi változtatások blokkolják ezt a kiolvasást.

    { $message }

core-git-that-remote-branch-is-no-longer = Ez a távoli ág már nem érhető el. Frissítse a tároló és próbálja újra.
core-git-local-branch-does-not-track-create = A helyi ág '{ $local }' nem követi a '{ $remote_branch }'. Kretjünk más névenű helyi ágat a kiválasztott távoli commitről, vagy változtassuk meg kifejezetten az upstream-et, mielőtt kiállítanánk.
core-git-changes-before-checking-out-2 = Változások a kijelentkezés előtt { $remote_branch }
core-git-the-local-branch-changed-during-checkout = A helyi ág megváltozott a fizetési folyamat során. Frissítés és próbálkozzon újra.

core-git-the-local-branch-is-checked-out =
    { $error }

    A { $local }-es helyi ágat kivették.

core-git-the-local-branch-changed-during-the = A helyi ág a gyors előretekerés közben megváltozott. Frissítés és az aktuális állapotának ellenőrzése.
core-git-checked-out-and-fast-forwarded-it = Kiállítva { $local } és gyors-futtatva { $remote_branch }-re
core-git-fast-forwarded-to = Gyors-futtatva { $local }-t { $remote_branch }-re
core-git-undo-fast-forward = Gyors előretekerés { $branch }
core-git-checked-out-2 = Kijelentkezés { $local }
core-git-is-already-up-to-date-with = A { $local }-es már naprakész a { $remote_branch }-es verzióval.
core-git-is-ahead-of = { $local } előtt { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = A { $local } eltért a { $remote_branch }-től. Merge vagy rebase a kombinálásukhoz.
core-git-checked-out-3 = Kiállítva { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } megváltozott a fizetési folyamat során, így a { $local } nem volt hozzá kapcsolva, ezért kérjük, hogy a kapcsoláshoz ellenőrizze újra.
core-git-could-not-be-linked-to = { $message } { $local } nem lehetett összekapcsolni a { $remote_branch }-mal: { $detail }
core-git-linked-to = A { $local }-es összekapcsolva a { $remote_branch }-essel. { $message }
core-git-choose-a-parent-of-this-merge = Válassza ki a szülőjét ennek a merge commit-nak (1–{ $count }).
core-git-cherry-picked-commit = Cherry-pickelt Commit
core-git-reverted-commit = Visszaforgatott Commit
core-git-the-selected-stash-no-longer-exists = A kiválasztott stash nem létezik többé. Frissítse a stash listát és próbálja újra.
core-git-staged = Előkészítve
core-git-unstaged = Nincs előkészítve
core-git-staged-all-changes = Minden változtatást előkészítettem
core-git-unstaged-all-changes = Minden változtatást előkészítetlen
core-git-the-file-has-no-containing-folder = A fájl nincs tartó mappájával.
core-git-only-regular-files-inside-the-current = Csak az aktuális munkakönyvtáron belüli normál fájlok törölhetők.
core-git-this-file-is-no-longer-in = Ez a fájl már nem szerepel a munkaváltozatokban. Törölés előtt frissítsd.
core-git-could-not-delete = Nem sikerült törölni { $file }: { $error }
core-git-deleted-from-the-working-directory = Össökelt { $file } a munkaterületből
core-git-the-working-changes-no-longer-match = A működő változtatások már nem egyeznek meg az előnézettel. Ellenőrizze őket újra, mielőtt elveti őket.
core-git-restored-discarded-changes = Visszaállított elvetett változtatások
core-git-resolve-and-stage-every-conflicted-file = Oldalja és előkészítse minden konfliktusú fájlt a commit előtt. Az All Commit nem oldja fel automatikusan a konfliktusokat.
core-git-type-a-commit-summary-first = Adja meg először egy Commit összefoglalót
core-git-amend-commit = Commit módosítása
core-git-undo-commit = commit
core-git-amended-previous-commit = Módosított előző commit
core-git-committed = Commitolt
core-git-the-pull-request-has-an-invalid = A pull kérésnek érvénytelen forrás commitje van.
core-git-the-pull-request-changed-during-checkout = A pull kérés megváltozott a fizetési folyamat során. Frissítse, és próbálkozzon újra.
core-git-checked-out-the-pull-requests-source = Kiállított ki a pull request forrás commit-jét

core-git-created-branch-but-could-not-check =
    Létrehozta a { $name }-es ágat, de nem tudta kivenni.

    { $message }

core-git-created-and-checked-out = Létrehozva és lefoglalva { $name }
core-git-created-branch = Létrehozott ág { $name }
core-git-the-local-branch-is-protected-or = A helyi ág védett, vagy már nem egyezik meg a beolvasott véglegesítéssel.
core-git-deleted = Törölt { $name }
core-git-the-remote-branch-is-no-longer = A távoli ág már nincs konfigurálva.
core-git-the-remote-branch-name-is-invalid = A távoli ág neve érvénytelen.
core-git-deleted-2 = Törölt { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = A feltöltő ág megváltozott. Frissítés és próbálja újra.
core-git-the-branchs-upstream-configuration-has-several = Az ág felfelé irányuló konfigurációja több bejegyzést tartalmaz. Javítsuk ki, mielőtt törölnénk a távoli ágat.
core-git-the-branchs-upstream-isnt-a-remote = Az ág upstream-je nem egy távoli ág.
core-git-pushes-to-several-or-no-addresses = A { $remote } pusholhat néhány vagy semmilyen címre. Törölje külön { $remote_branch }-et.
core-git-could-not-check-s-default-branch = Nem lehetett ellenőrizni a { $remote } alapértelmezett ágát, így semmi sem lett törölve: { $message }
core-git-doesnt-report-a-default-branch-so = A { $remote } nem jelent vissza egy alapágat, ezért nem törölt nulla. Törölje külön { $remote_branch }-et.
core-git-is-the-remotes-default-branch-delete = A { $remote_branch } a tároló alapága. Törölje csak a { $name }-et, vagy változtassa meg az alapágat a host szolgáltatónál először.
core-git-deleted-locally-could-not-delete = A { $name }-es helyileg törölve. Nem sikerült törölni a { $remote_branch }-es: { $message }
core-git-deleted-and = Törölt { $name } és { $remote_branch }
core-git-renamed-to = Átnevezés { $old }-ről { $new }-re
core-git-created-tag = Létrehozt tag { $name }
core-git-deleted-tag = Össökelt tag { $name }
core-git-choose-a-valid-tag-name = Válasszon egy érvényes címke nevet.
core-git-the-selected-remote-no-longer-exists = A kiválasztott távvezérlő már nem létezik.
core-git-local-tag-no-longer-exists = A { $name }-es helyi címke már nem létezik.

core-git-pushed-tag =
    { $action ->
        [delete] Össökelt tag { $name } { $remote }-ről
       *[push] Pusholt tag { $name } { $remote }-re
    }

core-git-fetched-all-remotes = Minden tároló feldolgozva
core-git-check-out-a-local-branch-before = Nézze meg a helyi ágat, mielőtt húzza.
core-git-set-an-upstream-branch-before-pulling = Állítson be egy upstream ágat húzás előtt.
core-git-pulled-fast-forward-only = Húzott (csak gyors előretekerés)
core-git-pulled-rebase = Pullolt (rebase)
core-git-pulled = Pullolt
core-git-pull-local-branch = pull (helyi ág)
core-git-review-the-branch-and-destination-again = Nézze át az ágat és a célpontot újra, mielőtt erőltetett push-ot végez.
core-git-the-branch-commit-push-destination-or = A branch, commit, push cél vagy távoli tipp megváltozott a megerősítés után. Ellenőrizze újra a push-t.
core-git-pushed-the-reviewed-commit = A felülvizsgált commitot tolta
core-git-push-is-not-available-when-in = A Push nem elérhető, ha elválasztott HEAD állapotban van
core-git-this-repository-has-no-remote-to = Ez a tároló nincs távoli helyre push-olható. Adjon hozzá egyet először.
core-git-pushed-2 = Pusholt { $branch }
core-git-force-pushed = Erő nyomta { $name }
core-git-local-branch-no-longer-exists = A { $branch }-es helyi ág már nem létezik.
core-git-choose-a-server-remote-for-this = A beküldés előtt válasszunk ki egy távoli szervert ehhez az ághoz.
core-git-the-branch-upstream-must-point-to = A felfelé irányuló ágnak egy távoli ágra kell mutatnia.
core-git-the-branch-no-longer-exists = Az ág nem létezik többé.
core-git-the-branchs-upstream-changed-during-the = Az ág upstream-je változott a fetch során. Próbálja újra.
core-git-the-branch-or-its-upstream-no = Az ág vagy az upstream-je nem létezik többé.
core-git-is-up-to-date-with = A { $branch } naprakész a { $ref_name }-vel
core-git-stashed-changes = Félretett módosítások
core-git-finish-or-abort-the-current-git = Végezz fel vagy törölje le a jelenlegi Git műveletet a hunk stashing előtt.
core-git-stashed-the-selected-changes = Stasholt a kiválasztott változtatásokat
core-git-popped-stash = Popped stash játék
core-git-applied-stash = Alkalmazott stash-t
core-git-created-from-stash = Létrehozt { $name } stash-ból
core-git-resolve-the-unmerged-files-before-deleting = Oldja meg a szétválasztott fájlokat a stash törlése előtt.
core-git-deleted-stash = Törölt stash
core-git-choose-a-soft-mixed-or-hard = Válasszon a lágy, a vegyes vagy a kemény alaphelyzetbe állítás közül.
core-git-reset-branch = Visszajelzőt (branchet) visszaállított
core-git-rebase-onto = Rebase-elés { $ref_name }-re
core-git-rebased-onto = Rebaseve { $ref_name }-re
core-git-the-git-operation-changed-review-the = A Git művelet változott. Ellenőrizze a jelenlegi állapotot az abortus előtt.
core-git-merge-aborted = Összevonás lemondva
core-git-unsupported-recovery-command = Nem támogatott helyreállítási parancs.
core-git-git-operation-updated = Git művelet frissítve
core-git-rebase-aborted = Rebase lemondva
core-git-rebase-paused-amend-or-split-the = A rebase leállítva. Módosítsa vagy bontsa le a commit-et, majd válassza ki a Rebase folytatását.
core-git-undo-rebase = Rebase
core-git-rebase-continued = A rebase folytatódott
core-git-skipped-commit = Commit kihinség
core-git-remote-refs-changed = Távoli refs megváltozott
core-git-reset-the-current-bisect-before-starting = Az aktuális kettős szakasz visszaállítása egy másik megkezdése előtt.
core-git-no-bisect-is-in-progress = Nincs folyamatban a kettéosztás.
core-git-finish-the-current-git-operation-and = Végezz be a jelenlegi Git műveletet, commit-el vagy stash-el a követett változásokat először.
core-git-choose-a-commit-for-this-bisect = Válassz egy commitet ehhez a bisect lépéshez.
core-git-git-could-not-resolve-the-selected = A Git nem tudta feloldani a kiválasztott véglegesítést.
core-git-choose-a-known-good-ancestor-of = Válassza ki egy ismert jó elődöt a rossz commit-hez.
core-git-the-first-bad-commit-is-known = A pertama rossz commit ismert. Állítsa vissza ezt a bisect-et a befejezéshez.
core-git-unknown-bisect-action = Lezárás nem ismert művelet.
core-git-bisect-reset = Bisect visszaállítása
core-git-bisect-updated = Bisect frissítve lett
core-git-repository-maintenance-completed = A tároló karbantartása befejeződött
core-git-commit-graph-updated = A commit grafikon frissítve
core-git-choose-a-supported-maintenance-task = Válasszon egy támogatott karbantartási feladatot.
core-git-choose-an-existing-remote = Válasszon ki egy meglévő távvezérlőt.
core-git-this-fetch-option-is-no-longer = Ez a fetch opció nem áll rendelkezésre a kiválasztott távoli számára.
core-git-fetched-repository-history = Tároló előzményének betöltése
core-git-fetched = { $remote } betöltve: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } ág frissítve
               *[other] { $count } ág frissítve
            }
        [added]
            { $count ->
                [one] { $count } ág hozzáadva
               *[other] { $count } ág hozzáadva
            }
       *[deleted]
            { $count ->
                [one] { $count } ág törölve
               *[other] { $count } ág törölve
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote }-es lekérés: a távoli ágak már naprakészek
core-git-fetched-2 = { $remote } betöltve
core-git-remote-updated = Remote frissítve
core-git-removed-remote = Eltávolított távoli { $name }
core-git-worktree-created-at = Worktree létrehozva { $path }-ben
core-git-worktree-locked = Munkafak lezárva
core-git-worktree-unlocked = Munkafak feloldva
core-git-submodule-added = Almodul hozzáadva
core-git-submodules-updated = Frissített almodulok
core-git-updated-the-submodule-url = Frissítette az almodul URL-jét
core-git-the-submodule-has-local-work-commit = A submodule-nak helyi munka van. Commit-el, stash-el vagy mentd fel avantul, mielőtt eltávolítanád.
core-git-the-submodule-folder-contains-local-files = A submodule mappában lévő helyi fájlok találhatóak. Összetételés előtt biztonságra tegye őket.
core-git-removed-submodule = Eltávolított almodul { $path }
core-git-its-upstream-changed = { $branch } (a felfelé megváltozott)

core-git-deleted-branches =
    { $count ->
        [one] Törölt { $count } ág
       *[other] Törölt { $count } ág
    }

core-git-could-not-delete-2 = Nem sikerült törölni: { $failed }
core-git-opening-in-the-diff-tool = A { $file } megnyitása a diff eszközben
core-git-opening-in-the-merge-tool = A { $file } megnyitása az egyesítési eszközben
core-git-the-branch-changed-while-recompose-was = Az ág megváltozott, miközben a Recompose parancs meg volt nyitva.
core-git-the-staged-files-changed-while-recompose = A staged fájlok változtak, miközben a Recompose nyitva volt. Ellenőrizd újra a változásokat.
core-git-the-proposed-commits-no-longer-cover = A javasolt Commit-ek nem fedik le a fájlokat a újraépítéshez.
core-git-partially-composed-commits = Részben összeállított commit-ok
core-git-commit-of-completed-commits-remain-and = Commit { $number } / { $total }: { $message }. A befejezett commit-ek maradnak és vissza lehet venni.
core-git-the-recomposed-tree-differs-from-the = Az újra összeállított fa eltér az eredetitől

core-git-composed-commits =
    { $count ->
        [one] { $count } összetett commit
       *[other] { $count } összetett commit
    }

core-git-created-commits =
    { $count ->
        [one] Létrehozott { $count } commit
       *[other] Létrehozott { $count } commit
    }

core-git-stash-the-selected-rename-by-itself = A kiválasztott átnevezést stash-el.
core-git-discard-the-selected-rename-by-itself = A kijelölt átnevezés elvetése.
core-git-stashed-rename-to = Stashed átnevezése { $destination }-re
core-git-stashed-1-file = 1 fájl stash-elve
core-git-cannot-stash-changes-one-of-the = nem lehet stash-olni változásokat - egy fájl nincs változtatása a stash-olásra.

core-git-stashed-files =
    { $count ->
        [one] { $count } fájl stash-elve
       *[other] { $count } fájl stash-elve
    }

core-git-commit-or-unstage-your-staged-changes = Commit-el vagy descommit-el a staged változásaidat, mielőtt alkalmaznád egy stash-olt fájlt.
core-git-stash-or-commit-the-current-changes = Stash-olj vagy commit-el a jelenlegi változásokat { $path }-re, mielőtt alkalmaznád a stash-olt verzióját.
core-git-took-from-the-stash = { $path }-t a stash-ból vettem
core-git-that-change-could-not-be-found = Ez a változás nem található meg a Commitben.
core-git-could-not-revert-the-hunk-has = Nem sikerült visszaállítani a darabot: { $error } ({ $file } megváltozott azóta, hogy elkötelezett)
core-git-revert-hunk-in = Visszaállítani hunk { $file }-ben
core-git-reverted-the-change-in-it-is = Visszatartottam a változást { $file }-ben; ez most egy nem commitelt változás.
core-git-the-hunk-could-not-be-reverted = A hunk nem lehet visszavonni, mert { $file } változott seit: { $error }
core-git-patch-applied = Patch alkalmazva
core-git-git-lfs-enabled-for-this-repository = Git LFS engedélyezve ehhez a tárolóhoz
core-git-lfs-now-tracks = Az LFS most { $pattern } nyomvonalat követ
core-git-lfs-no-longer-tracks = Az LFS már nem követi a { $pattern }-et
core-git-lfs-files-downloaded = Letöltött LFS fájlok
core-git-download-lfs-object = LFS objektum letöltése
core-git-lfs-object-downloaded-to-the-local = LFS objektum letöltve a helyi gyorsítótárba
core-git-restore-lfs-file = LFS fájl visszaállítása
core-git-restored-the-lfs-working-file = Visszaállította az LFS munkafájlt
core-git-cache-cleanup-requires-a-remote-that = A gyorsítótár tisztításához olyan távoli eszköz szükséges, amely támogatja a Git LFS kötegelt ellenőrzését.
core-git-the-lfs-cache-changed-preview-cleanup = A LFS cache változott. Pruning előtt újra nézze meg a előzetes tisztítást.
core-git-git-lfs-cache-cleaned-up = Git LFS cache tisztítva
core-git-locked = Lezárva { $path }
core-git-unlocked = Feloldott { $path }
core-git-added-to-gitignore = Hozzáadta a { $pattern }-et a .gitignore-hoz
core-git-sparse-checkout-updated = Sparse checkout frissítve
core-git-sparse-checkout-turned-off = Sparse checkout kikapcsolva
core-git-gitflow-has-been-initialized = A Gitflow inicializálva lett

core-git-started =
    { $kind ->
        [feature] Feature '{ $name }' indulása
        [release] Release '{ $name }' indulása
       *[hotfix] Hotfix '{ $name }' indulása
    }

core-git-a-branch-or-tag-changed-after = Egy ág vagy címke megváltozott az ellenőrzés után. Nyissa meg újra a Gitflow befejezési előnézetét.

core-git-finished =
    { $kind ->
        [feature] Feature '{ $name }' befejezése
        [release] Release '{ $name }' befejezése
       *[hotfix] Hotfix '{ $name }' befejezése
    }

core-git-choose-a-commit-on-the-checked = Válassza ki egy Commit-et a megnyitott Ágon, hogy javítsa.
core-git-finish-the-current-git-operation-before = Fejezze be az aktuális Git műveletet, mielőtt létrehozna egy javító commitet.
core-git-fixup-commit = Commit javítása
core-git-created-fixup-commit-from-staged-changes = Készült fixup commit a staged változásokból
core-git-the-branch-tip-or-base-changed = Az Ág, a tip vagy a alap változott ezen terv előkészítését követően. Nyissa újra a planner-t és nézze át a jelenlegi előzményt.
core-git-interactive-rebase = Interaktív rebase szolgáltatás
core-git-rebase-complete = Rebase lezárva
core-git-the-rebase-paused-check-conflicts-or = Ellenőrizd az ütközéseket vagy a Git tevékenységnaplót, majd folytasd, hagyd ki vagy szakítsd meg a rebase-t.
core-git-the-cherry-pick-target-changed-review = A cherry-pick cél megváltozott. Nézd át újra a kiválasztott commiteket.
core-git-interactive-cherry-pick = interaktív cherry pick
core-git-cherry-pick-complete = Cherry pick teljes
core-git-choose-the-files-to-restore = Válassza ki a visszaállítani kívánt fájlokat.
core-git-none-of-these-files-exist-in = Ezek közül a fájlok közül egyik sem létezik ebben a commit-ban.
core-git-the-changes-were-kept-in-stashes = A változások a Stash-okban vannak. Nem sikerült menteni a visszaállító biztonsági mentést.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Visszaállított { $count } fájl { $commit }-ből
       *[other] Visszaállított { $count } fájl { $commit }-ből
    }

core-git-choose-current-or-incoming-conflict-contents = Válassza ki a jelenlegi vagy érkező konfliktus tartalmat.
core-git-is-no-longer-an-unresolved-file = A { $path } már nem feloldatlan fájl. Először frissítse a változásokat.
core-git-could-not-back-up = Nem lehet biztonsági mentést { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Nem sikerült visszaállítani { $path }: { $error }. Az eredeti tartalom megmarad a { $recovery }-n.

core-git-took-current = Váró
core-git-took-incoming = Beolvasva
core-git-marked-resolved = Megoldást jelöltem
core-git-marked-conflicted = Konfliktus jelölve
core-git-conflict-content-cannot-be-decoded = A konfliktus tartalom nem dekódolható bajt tartalmaz. Válassza ki a tároló kódolását vagy alakítsa át kifejezetten a nézett ki outputot UTF-8-ra.
core-git-saved-and-resolved = Mentett és megoldott { $file }
core-git-the-branch-or-target-no-longer = Az Ág vagy a cél nem létezik többé. Frissítse fel a tárolót és próbálja újra.
core-git-fast-forwarded-to-2 = Gyors-futtatva { $ref_name }-t { $target }-re
core-git-open-the-worktree-that-has-checked = Nyisd meg a worktree-t, amelyben { $ref_name } van kiállítva, mielőtt fast-forward-olnád.
core-git-cannot-be-fast-forwarded-to = A { $ref_name }-es nem gyorsítható előre a { $target }-esre.
core-git-upstream-removed = Upstream eltávolítva
core-git-now-tracks = { $branch } most követi { $upstream }
core-git-stash-message-updated = Stash üzenet frissítve
core-git-remote-added = Távoli hozzáadva

core-git-undo-discard =
    { $what ->
        [lines] Előző sorokat töröltem { $file }-ben
       *[hunk] Hunkot töröltem { $file }-ben
    }

core-git-select-commits-to-cherry-pick = Kiválaszd a cherry-pick-hez.
core-git-this-selection-includes-a-merge-commit = Ez a kiválasztás egy merge commit-ot is tartalmaz. Cherry-pick-eld ki egyenként, hogy kiválaszd a fő szülőjét.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry kiválasztva { $count } commit
       *[other] Cherry kiválasztott { $count } commitot
    }

core-git-auto-fetch-timed-out-fetch-manually = Automata-fetch időszakaig leállt. Próbálja manuálisan Fetch-et.
core-git-auto-fetch-failed-fetch-manually-for = Automata-fetch kudarcot kapott. Manuálisan Fetch-el több információt kaphat.
core-git-removed-stale-worktree-registration = Elavult worktree regisztráció eltávolítása.
core-git-this-worktree-is-no-longer-stale = Ez a worktree nem érvényes vagy változott a Git linkje. Frissítsd fel és ellenőrizd újra a törlést.
core-git-worktree-removed = Worktree eltávolítva.
core-git-this-worktree-or-its-branch-changed = Ez a worktree vagy ága változott. Frissítsd fel és ellenőrizd újra a törlést.
core-git-the-branchs-upstream-changed-refresh-and-2 = A ág upstream-je változott. Frissítse fel és ellenőrizze újra a törlést.
core-git-could-not-delete-3 = { $message } Nem sikerült törölni { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Helyileg törölve { $branch } Nem sikerült törölni a távoli ágat: { $detail }
core-git-deleted-4 = { $message } A(z) { $branch } ág törölve.
core-git-unresolved-changes-still-need-attention-in = { $operation }. A megoldatlan változásoknak még mindig figyelmet kell szentelni a Munkaváltozásokban.
core-git-working-tree-is-clean = { $operation }. A munkafa tiszta.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Ellenőrizze a Munka-változásokat. { $staged_count } előkészített és { $unstaged_count } előkészítetlen bejegyzés marad.
core-git-refresh-working-changes-to-verify-what = { $operation }. Frissítse fel a Munkaingatokat, hogy ellenőrizze, mi marad.
core-git-stash-git-saved-the-local-tracked = Stash · A Git tạmra mentette a helyi követett változásokat.
core-git-pull-integration-stopped-on-conflicts = Pull · Az integráció ütközések miatt leállt.
core-git-pull-the-command-stopped-see-the = Pull · A parancs leállt. Lásd a Git kimenetet alább.
core-git-pull-the-branch-tip-stayed-the = Pull · Az ág csúcsát változatlan maradt.
core-git-pull-updated-the-checked-out-branch = Pull · Frissítette a kivett ágat.
core-git-reapply-git-hit-conflicts-and-kept = · A Git ütközéseket talált, és egy másolatot tartott a Stashes-ben.
core-git-reapply-git-hit-conflicts-look-in = · Git találati ütközések. Nézd meg a Stashes-ben a megtartott példányt.
core-git-reapply-git-restored-the-local-changes = · A Git visszaállította a helyi módosításokat.
core-git-reapply-git-did-not-report-a = Reapply · A Git nem jelentett befejezett visszaállítást.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Az eltett átnevezés visszaállítása előtt véglegesítse az előkészített módosításokat, vagy vegye ki őket az indexből.
core-git-resolve-the-existing-conflicts-before-restoring = Oldalmazza a létező konfliktusokat, mielőtt egy másik stash-t visszaállítaná.
core-git-the-stash-list-changed-select-the = Megváltozott a stash lista. Válassza újra a stash-t, mielőtt visszaállítaná.
core-git-git-could-not-restore-the-original = { $success }. A Git nem tudta visszaállítani az eredeti előkészítési állapotot.
core-git-cannot-discard-changes-while-is-in = Nem lehet elhagyni a változásokat, ha "{ $path }" használatban van. Bezárja a programot, és próbálja újra.

core-git-git-saved-a-backup-in-stashes =
    A Git mentett biztonsági másolatot a Stash-okban, amikor a tisztítás kudarcot vallott. Egyes változások már eltávolítva lehetnek.
    { $message }

core-git-discarded-changes-a-backup-is-available = Elvett módosítások. A biztonsági másolat a Műveletek alatt érhető el.
core-git-discarded-changes-the-backup-was-kept = Elhagyott változások. A biztonsági másolatot a Stash-okban tartották.
core-git-return-to-the-original-branch-and = A tároló megváltozott. A művelet visszavonása vagy megismétlése előtt térjen vissza az eredeti ágra és az eredeti commithoz.
core-git-this-branch-or-its-settings-changed = Ez az ág vagy beállítása változott az Undo után; elutasítom a törlést.
core-git-the-deleted-branch-or-its-settings = A törölt ág vagy annak beállításai külsőleg újra létrejöttek. Nem hajlandó felülírni őket.
core-git-the-renamed-branch-moved-or-no = A átnevezett ág elmoved vagy nem létezik.
core-git-this-branch-has-changed-since-the = Ez az ág megváltozott a rögzített művelet óta; nem hajlandó törölni az új commiteket.
core-git-return-to-the-created-branch-before = Az ág létrehozásának visszavonása előtt váltson vissza a létrehozott ágra.
core-git-return-to-the-original-checkout-before = Az ág létrehozásának megismétlése előtt váltson vissza az eredeti munkapéldány-állapotra.
core-git-return-to-the-branch-and-commit = A visszaállítás visszavonása vagy megismétlése előtt térjen vissza arra az ágra és ahhoz a commithoz, ahol a visszaállítást végezte.
core-git-stash-or-commit-your-changes-before = Stasholj vagy commiteld a változtatásaidat az undo vagy a hard reset előtt.
core-git-the-working-tree-changed-after-undo = A Visszavonás után a munkafa megváltozott. A művelet újbóli végrehajtása helyett ismét eldobja a kívánt fájlokat.
core-git-check-out-another-branch-before-undoing = Válasszon ki egy másik ágat, mielőtt visszafogja vagy megteszi újra ezt a fast-forward-ot.
core-git-the-branch-moved-after-this-fast = Az ág e gyors előreléptetés után mozdult el, nem volt hajlandó visszavonni vagy újra végrehajtani.
core-git-the-checkout-stash-is-no-longer = A checkout stash nem található többé a Stashokban.
core-git-could-not-find-the-checkout-stash = Nem találtuk a checkout stash-t: { $error }
core-git-the-working-tree-has-changes-or = A munkafákban változtatások vannak vagy nem lehet ellenőrizni. A stash megmaradt.
core-git-could-not-restore-the-checkout-stash = Nem lehet visszaállítani a checkout stash-t. Megmaradt. { $message }
core-git-restored-the-stashed-changes = Átállítottuk vissza a stash-t mentett változásokat.
core-git-restored-the-stashed-changes-review-stashes = Visszaállítottam a stasholt változtatásokat. Ellenőrizd a Stashokat a mentett másolatért.
core-git-nothing-to-undo = Nem van mit visszaállítani
core-git-undo-successful = Visszavonás sikeres: { $label }
core-git-undo-failed = Visszavonás sikertelen: { $message }
core-git-nothing-to-redo = Nem van mit újrabuatni
core-git-redo-successful = Sikeres újraindítás: { $label }
core-git-redo-failed = Újrafolyamítás kudarcban: { $message }
core-git-cannot-safely-verify-a-non-utf = Nem lehet biztonságosan ellenőrizni a nem UTF-8 fájlnevet az Ismétléshez.
core-git-saved-tag-target-invalid = A mentett címke célja érvénytelen. A címke nem változott.
core-git-persistent-undo-unavailable = Nem sikerült betölteni a perzisztens visszavonást a { $path }: { $error }-nél. A meglévő fájlok megmaradnak. Javítsa ki a tárolást, és indítsa újra a GitCraftot az előzmények mentése előtt.
core-git-show-whitespace-changes-to-change-parts = A különbség egy részének előkészítéséhez, elvetéséhez, stashbe helyezéséhez vagy visszaállításához jelenítse meg az összes üres karaktert érintő módosítást.
core-git-select-paths-first = Válasszon ki legalább egy fájlt.
core-git-resolution-saved-not-staged = Mentettem { $file }-t a munkafákba, de a GitCraft nem tudta stage-elni a megoldást. Ellenőrizd a munkanömet és az indexet. { $message }
core-git-keep-one-commit = A teljes ág átírásakor tartson meg legalább egy véglegesítést.
core-git-empty-pick = Ehhez a cherry-pick művelethez nem maradt véglegesíthető változás. A továbblépéshez válassza a Commit kihagyása lehetőséget.
core-git-revert-side = A(z) { $subject } visszavonása
core-git-pick-paused = A cherry-pick szünetel. Oldja fel az ütközéseket és folytassa, vagy hagyja ki ezt a véglegesítést.
core-git-stash-path-collision = A félretett változtatások visszaállítása előtt helyezze át vagy nevezze át a következőt: { $file }. Egy félretett, nem követett fájl felülírna egy meglévő elérési utat.
core-git-discard-needs-history = A módosítások elvetése előtt a GitCraft csak egy kezdeti véglegesítés után tudja menteni a fájlokat. Először hozzon létre egy véglegesítést.
core-git-push-reset-upstreams = Ehhez az ághoz több követett ág tartozik. Törölje a jelenlegi követési beállításokat, állítson be egyetlen követett ágat, majd próbálja újra a feltöltést.
core-git-pull-upstream-gone = Hiányzik a követett ág ({ $upstream }). Frissítse a távoli ágakat lekéréssel, vagy válasszon másikat az Upstream beállítása paranccsal.
