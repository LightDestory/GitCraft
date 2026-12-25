workspaces-failed = Hibás
workspaces-succeeded = Sikeres
workspaces-scan-for-repositories = Tárolók átnézése

workspaces-checked-folders =
    { $count ->
        [one] Ellenőrzött { $count } mappa
       *[other] { $count } mappát ellenőriztem
    }

workspaces-close = Bezárás

workspaces-repositories-found =
    { $count ->
        [one] { $count } repository található
       *[other] { $count } repository található
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } összekapcsolt munkafak csoportosítva
       *[other] { $count } összekapcsolt munkafak csoportosítva
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } mappát nem lehetett olvasható
       *[other] { $count } mappát nem olvashattam
    }

workspaces-filter-discovered-repositories = Szűrje felhasznált tárolókat
workspaces-select-visible = Látható elemek kijelölése
workspaces-clear-visible = Tiszta látható
workspaces-selected-count = { $count } kiválasztott
workspaces-no-git-working-directories-found = Nem található Git munkakönyvtár.
workspaces-no-repositories-match-the-filter = Nincs mege matching tároló a szűrő szerint.
workspaces-already-in-favorites = Már a kedvencek között
workspaces-review-discovered-repositories = Tekintse át a felfedezett tárolókat
workspaces-add-to-favorites = Hozzáadás a kedvencekhez

workspaces-added-to-favorites =
    { $count ->
        [one] { $count } tárolót adtam a Kedvencekhez
       *[other] { $count } tárolót adtam a Kedvencekhez
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Figyelem: { $count } távoli ág törlődik, ezt a műveletet nem lehet visszavonni.
       *[other] Figyelem: { $count } távoli ág törlődik, ezt a műveletet nem lehet visszavonni.
    }

workspaces-older-than-days = Régebbi, mint (nap):
workspaces-merge-status = Egyesítés állapota:
workspaces-any = Bármely
workspaces-merged = Összevonva
workspaces-not-merged = Nem összevonva
workspaces-remote-status = Távoli állapot:
workspaces-has-upstream = Upstream
workspaces-doesnt-have-upstream = Nincs upstream
workspaces-upstream-gone = Upstream elment
workspaces-compare-patches-against-the-default-branch = Hasonlítsd össze a javításokat az alapértelmezett ággal. Az egyenértékű javítások különböző véglegesítésekkel rendelkezhetnek.
workspaces-include-squash-and-rebase-merged-changes = Squash- és rebase-merged változások beillesztése
workspaces-enter-the-age-in-whole-days = Adja meg a kor teljes napokban.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } / { $total } elegendő ág
       *[other] { $shown } / { $total } elegendő ág
    }

workspaces-select-all-branches = Összes ág kiválasztása

workspaces-show-excluded =
    { $action ->
        [hide] Kizárt termékek elrejtése ({ $count })
       *[show] Kizárt termékek ({ $count })
    }

workspaces-default-branch = Az alapértelmezett ág
workspaces-checked-out-at = Kijelentkezés: { $worktree }
workspaces-loading = Betöltés…
workspaces-no-branches-match-the-current-filters = Nincsenek az aktuális szűrőknek megfelelő ágak
workspaces-equivalent-patch = egyenértékű tapasz
workspaces-not-merged-2 = nem összevonva
workspaces-upstream-branch-gone = { $upstream } (azonnal eltűnt)
workspaces-none = Semmi
workspaces-upstream = Upstream
workspaces-delete-remote-option = Távoli
workspaces-also-delete-remote-branch = Törölje a távoli ágat is { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Törölj { $count } ágat
       *[other] Törölj { $count } ágat
    }

workspaces-clean-up-local-branches = Lokális ágak tisztítása
workspaces-sparse-checkout = Sparse Checkout vásárlása
workspaces-turn-on = Kapcsolja be
workspaces-update = Frissítés
workspaces-turn-off = Kapcsolja ki
workspaces-only-files-matching-these-patterns-stay = Csak azok a fájlok maradnak a munkaföldben, amelyek mege ezekkel a mintákkal mege vannak (egy perjel a soron, .gitignore stílusban). A többi továbbra is a tárolóban van.
workspaces-favorites = Kedvencek
workspaces-open = Megnyitás
workspaces-recent = Legutóbbiak
workspaces-search-repositories = Tárolók keresése
workspaces-scan-folder = Mappa beolvasása
workspaces-choose-a-folder-to-scan-for = Válasszon ki egy mappát, amelyben keresni szeretné a Git-tárolókat
workspaces-read-the-working-copy-and-branch = Olvasd újra a munkamásolatot és az ág állapotát
workspaces-refresh-status = Állapot frissítése
workspaces-fetch-all = Összes lekérése
workspaces-fetch-all-repositories = Fetch all tárolókat
workspaces-pull-all = Minden pull
workspaces-pull-all-repositories = Pull all tárolókat
workspaces-location = Helyszín
workspaces-repository = Tároló
workspaces-resize-column = { $title } oszlop átméretezése
workspaces-branch = Ág
workspaces-remove-all = Az összes eltávolítása
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] { $count } tároló nyitása
       *[other] { $count } tároló nyitása
    }

workspaces-no-results-found = Nincs találat
workspaces-none-yet = Még nincs
workspaces-git-operation-running = Futó Git művelet
workspaces-add-repository-to-favorites = Tároló hozzáadása a kedvencekhez
workspaces-remove-repository-from-favorites = Törölje a tárolót a Kedvencek közül
workspaces-worktree-of = Munkafak { $repository }
workspaces-fetch-repository = Fetch tárolót
workspaces-open-in-file-manager = Megnyitás a Fájlkezelőben
workspaces-pull-repository = Pull tárolót
workspaces-remove-repository = Tároló eltávolítása
workspaces-checked = Ellenőrzött { $age }
workspaces-checking = Ellenőrzés…
workspaces-the-repository-is-unavailable = A tároló elérhetősége nincs.
workspaces-conflicts = Konfliktus
workspaces-clean = Nincsenek módosítások

workspaces-change-count =
    { $count ->
        [one] { $count } változás
       *[other] { $count } változtatás
    }

workspaces-repository-management = Tárolók kezelése
workspaces-no-repositories-to-fetch = Nincs tároló a fetchelésre
workspaces-no-repositories-to-pull = Nincs tároló a pullelésre
workspaces-wait-for-the-repositories-being-pulled = Várjon, amíg a pull vagy fetch folyamatok befejeződnek
workspaces-wait-for-the-current-repository-operation = Várjon, amíg a jelenlegi tároló művelet befejeződik, mielőtt fetch vagy pull-t vélelné.

workspaces-bulk-progress =
    { $action ->
        [pull] Tárolók beolvasva ({ $done } / { $total } lefolytatva)…
       *[fetch] Tárolók fetch-je ({ $done } / { $total } lefolytatva)…
    }

workspaces-skipped-the-folder-no-longer-contains = Kiugorva { $path }. A mappában már nincs a munkaterület tárolója.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } / { $total } tároló pullolva
                       *[other] { $done } / { $total } tároló pullolva
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } / { $total } tároló fetcholva
                       *[other] { $done } / { $total } tároló fetcholva
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } / { $total } tárolót pull-olt; { $failed } hibás
                       *[other] { $done } / { $total } tárolót pull-olt; { $failed } hibás
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } / { $total } tárolót fetch-je; { $failed } hibás
                       *[other] { $done } / { $total } tárolót fetch-je; { $failed } hibás
                    }
            }
    }

workspaces-all-repositories = Minden tároló
workspaces-all-operations = Minden művelet
workspaces-any-result = Bármely eredmény
workspaces-copy-summary = Összefoglaló másolása
workspaces-copy-the-time-operation-and-result = Minden egyező bejegyzés idejének, műveletének és eredményének másolása a parancsok, kimenetek és tárolóútvonalak nélkül.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } of { $count } bejegyzés
       *[other] { $shown } a { $count } bejegyzésből
    }

workspaces-no-activity-matches-these-filters = Nincs aktív tevékenység, amely megfelel ezeknek szűrőknek.
workspaces-no-git-activity-yet = Még nincs Git aktivitás.
workspaces-command-duration = Parancs tartama
workspaces-command-took-at-least-2-seconds = A parancs legalább 2 másodpercet vett igénybe
workspaces-open-conflict = Nyílt konfliktus
workspaces-review-stash = Stash áttekintése
workspaces-activity-log = A tevékenység naplója
workspaces-plan-main-window = Főablak és mindennapi Git
workspaces-stage-1 = 1. szakasz
workspaces-tabs-toolbar-panels-commit-graph-stage = Tabok, jobbmenü, panelok, commit grafikon · Stage, commit, amend, discard · Ágak, címkék, stashok · Fetch, pull, push · Undo / redo, keresés, aktivitáslog
workspaces-plan-deeper-graph-and-diffs = Mélyebb grafikonok és különbségek
workspaces-hunk-inline-split-diffs-line-staging = Hunk / soros / szétválasztott diffek, soros előkészítés, szerkesztés és mentés · Fájlfejlesztés és blame · További grafikon oszlopok, egyedül / rejtés ágak · Commitok összehasonlítása, több előzmény betöltése, kép diffek
workspaces-stage-2 = 2. szakasz
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktív rebase · Összevonási konfliktus eszköz · Megnevezés, squash, törlés
workspaces-rewriting-history-and-conflicts = Történelem és konfliktusok újraírása
workspaces-stage-3 = 3. szakasz
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotok, munkafák, submódulok · Gitflow, LFS · Kredenciáliskezelő, SSH, GPG · Progresszivel ellátott feladatsor
workspaces-repository-management-and-accounts = Adattárkezelés és fiókok
workspaces-stage-4 = 4. szakasz
workspaces-command-palette-built-in-terminal-workspaces = Parancs paletta · Beépített terminál · Munkaterületek, profilok, beállítások · Témák
workspaces-productivity = Termelékenység
workspaces-stage-5 = 5. szakasz
workspaces-online-services-ai-and-shipping = Online szolgáltatások, AI és szállítás
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull kérések, problémák, Launchpad · Felhő javítások, csapatok · AI segítők, ügynökök nézet · Telepítők és frissítések
workspaces-stage-6 = 6. szakasz
workspaces-gitcraft-feature-plan = GitCraft funkció terv
workspaces-plan-done = Kész
workspaces-plan-in-progress = Folyamatban
workspaces-plan-planned = Tervezett
workspaces-workspace-heading = MUNKATERÜLET
workspaces-repositories-shown = { $shown } a { $total } megjelenített
workspaces-workspaces = Munkaterületek
workspaces-workspace = Munkaterület
workspaces-deleted-the-workspace = Elpusztítottam a workspace-et
workspaces-workspaces-heading = Munkaterületek
workspaces-new-workspace = Új munkaterület
workspaces-import = Importálás
workspaces-editor-workspace-file = Szerkesztő munkaterület fájl…
workspaces-gitcraft-workspace-file = GitCraft munkaterület fájl…
workspaces-all-workspaces = ← Minden workspace
workspaces-choose-a-code-workspace-file = Válasszon ki egy .code-workspace fájlt
workspaces-editor-workspace = Szerkesztő workspace
workspaces-created-the-workspace = Létrehozta a { $name }-es munkaterületet
workspaces-search-workspaces = Munkaterületek keresése
workspaces-no-workspaces-yet-create-one-to = Nincs munkafak. Hozzon létre egyet a tárolók csoportosításához.
workspaces-no-workspaces-match-this-search = Nincs a keresésnek megfelelő munkaterület.

workspaces-repository-count =
    { $count ->
        [one] { $count } tároló
       *[other] { $count } tároló
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } tároló · { $missing } hiányzik
       *[other] { $count } tároló · { $missing } hiányzik
    }

workspaces-delete-workspace = Munkaterület törlése
workspaces-export-workspace = Munkaterület exportálása
workspaces-edit-workspace = Munkaterület szerkesztése
workspaces-edit-the-workspace-name-and = A munkaterület nevének és színének módosítása
workspaces-save-changes = A változtatások mentése
workspaces-concurrent-edit = Egy másik ablakban megváltozott a profil vagy a munkaterületek listája. Ellenőrizze az aktuális munkaterületet, majd próbálja újra.
workspaces-updated-the-workspace = A(z) „{ $name }” nevű munkaterület frissült.
workspaces-this-workspace = E munkaterület megtekintése
workspaces-delete-the-workspace = Törölni a { $name }-es munkaterületet?
workspaces-its-repositories-stay-on-disk-only = A tárolók a meghajtón maradnak. Csak a munkaterület kerül wordt.
workspaces-cancel = Mégse
workspaces-select-a-workspace-to-see-its = Válasszon ki egy munkaterületet a tárhelyeinek és műveleteinek megtekintéséhez.
workspaces-workspace-name = A munkaterület neve
workspaces-open-or-clone-some-repositories-first = Nyissa meg vagy klónozza le néhány tárolót először, vagy adja hozzájuk a munkaterület táblázatból.
workspaces-repositories = Tárolók
workspaces-clear = Tiszta.
workspaces-select-all = Az összes kijelölése
workspaces-create-workspace = Munkaterület létrehozása
