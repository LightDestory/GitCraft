graph-filter-branches-and-tags = Filtrovat větve a značky
graph-no-matching-branches-or-tags = Žádné odpovídající větve nebo značky.
graph-check-out = Přepnout
graph-check-out-detached = Check Out Oddělené
graph-check-out-2 = Přepnout na { $name }
graph-preset-name = Název přednastavení
graph-save-graph-preset = Uložit přednastavení grafu
graph-save-preset = Uložit přednastavení
graph-a-graph-preset-already-uses-that = Předvolba grafu již tento název používá.
graph-the-checked-out-commit-is-outside = Zkontrolovaný commit je mimo načtenou historii.
graph-go-to-checked-out-commit = Přejít na stránku Checked-out Commit

graph-column-width =
    { $column ->
        [refs] Šířka sloupce Větev / Tag
        [graph] Šířka sloupce grafu
        [message] Šířka sloupce Popis commitu
        [author] Šířka sloupce autora
        [date] Šířka sloupce Datum / Čas commitu
        [sha] Šířka sloupce Sha
       *[changes] Šířka sloupce změn
    }

graph-drag-or-use-the-left-and = Tah, nebo použijte klávesy Slevý a Pravý šipku, k změně velikosti. Dvojklik nebo stisknutí Delete pro reset.
graph-column-branch-tag = VĚTEV / ŠTÍTEK
graph-go-to-the-pinned-branch = Přechod na připnutou větev
graph-column-commit-message = Zpráva commitu
graph-column-settings = Nastavení sloupců
graph-columns = Sloupce
graph-author = Autor
graph-branch-tag = Větev / Štítek
graph-changes = Změny
graph-commit-date-time = Datum / Čas commitu
graph-commit-description = Popis commitu
graph-graph = Graf
graph-sha = Ša
graph-reset-column-widths = Resetovat šířky sloupců
graph-reset-columns-to-default-layout = Resetovat sloupce na výchozí rozložení
graph-reset-columns-to-compact-layout = Resetovat sloupce na kompaktní rozložení
graph-customize-this-repository = Přizpůsobit tento repozitář
graph-smart-branch-visibility-2 = Inteligentní viditelnost pobočky
graph-save-current-layout = Uložit aktuální rozvržení…
graph-use-profile-defaults = Použít výchozí profily
graph-repository-graph-presets = Přednastavení grafu úložiště
graph-lazy-load-commits = Lazy Load commity v grafu
graph-show-commit-description-in-graph = Zobrazit popis commitu v grafu
graph-hidden-branches-tags = Skryté větve / Štítky
graph-show = Zobrazit { $name }
graph-show-all = Zobrazit vše »
graph-column-author = Autor
graph-column-commit-date-time = DATUM / ČAS COMMITU
graph-column-sha = Ša
graph-column-changes = Změny
graph-clear-filters = Vymazat filtry
graph-edit = Úpravy
graph-committer-dates-through-utc = Datum komise { $from } až { $through } UTC
graph-committer-date-from-utc = Datum commitu od { $from } UTC
graph-committer-date-through-utc = Datum commitu do { $through } UTC
graph-filtered-history = Filtrovaná historie
graph-filtered-history-2 = Filtrovaná historie· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } větev: { $names }
        [few] Soloing { $count } větví: { $names }
       *[other] Soloing { $count } větví: { $names }
    }

graph-stop-soloing = Přestaňte sólovat
graph-first-bad-commit = První špatný commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect v průběhu · { $count } označeno · testování { $sha }
graph-reset-bisect = Ukončit půlení
graph-no-commits-yet-make-the-first = Zatím žádné revize — proveďte první revizi vpravo.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Nelze načíst historii.
graph-load-more-commits = Načítat více commitů
graph-loading-more-commits = Načítání více commitů…
graph-browse-branches-and-tags-on-this = Prohlédněte větve a tagy na tomto commitu
graph-search-branches-and-tags-on-this = Hledejte větve a tagy na tomto commitu
graph-remote-branch = Vzdálená pobočka: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } nekomitovaná změna v pracovním prostoru v { $path }. Klikněte pro otevření.
        [few] { $count } nekomitované změny v pracovním prostoru v { $path }. Klikněte pro otevření.
       *[other] { $count } nekomitovaných změn v pracovním prostoru v { $path }. Klikněte pro otevření.
    }

graph-file-count =
    { $count ->
        [one] { $count } soubor
        [few] { $count } soubory
       *[other] { $count } souborů
    }

graph-search-commits-by-message-author-or = Hledejte commity podle zprávy, autora nebo sha
graph-previous-shift-enter = Předchozí (Shift+Enter)
graph-next-enter = Další (Enter)
graph-close-esc = Zavřít (Esc)
graph-history-filters = Filtry historie

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } načtená shoda
                [few] { $count } načtené shody
               *[other] { $count } načtených shod
            }
       *[all]
            { $count ->
                [one] { $count } shoda
                [few] { $count } shody
               *[other] { $count } shod
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } z { $count } načtených zápasů
       *[all] { $position } z { $count } výsledků
    }

graph-searching-older-commits = Hledání starších commitů…
graph-search-older-commits = Hledat starší commity
graph-could-not-load-older-commits = Nelze načíst starší commity

graph-pull-request =
    { "" }
    Žádost o sloučení #{ $number }

graph-tag = Štítek
graph-remote-branch-2 = Vzdálená pobočka
graph-current-branch = Aktuální pobočka
graph-local-branch = Místní pobočka
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } chybí lokálně. Stáhněte s pruningem nebo nastavte nový upstream.
graph-no-upstream-branch-configured = Není nakonfigurována žádná větev proti proudu.
graph-up-to-date-with-upstream = Aktualizováno s lokálním referencí pro { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit před lokálním referencem pro { $upstream }.
        [few] { $count } commity před lokálním referencem pro { $upstream }.
       *[other] { $count } commity před lokálním referencem pro { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit za místní ref pro { $upstream }.
        [few] { $count } commity za místní ref pro { $upstream }.
       *[other] { $count } commitů za místním referenčním číslem pro { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } vpředu a { $behind } za místním referenčním číslem { $upstream }.
graph-merging-into = Sloučení { $incoming } do { $current }
graph-rebasing-onto = Přeřazení { $incoming } na { $current }
graph-merge-in-progress = Sloučení v chodu
graph-rebase-in-progress = Rebase v průběhu

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick v chodu
        [reverting] Revert v chodu
        [applying-mailbox] Import patch v chodu
       *[other] Git operace v chodu
    }

graph-with-merge-conflicts = { $status } — zjištěny konflikty sloučení
graph-abort-merge = Zrušit sloučení

graph-abort-operation =
    { $operation ->
        [cherry-pick] Zrušit Cherry-pick
        [revert] Zrušit Revert
        [am] Zrušit import patch
       *[other] Zrušit Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Pokračovat v Cherry-pick
        [revert] Pokračovat v Revert
        [am] Pokračovat v import patch
       *[other] Pokračovat v Rebase
    }

graph-recovery = Obnova
graph-skip-commit = Přeskočit Commit
graph-git-could-not-verify-the-merge = Git nemohl ověřit sloučení. Obnovte úložiště a zkuste to znovu.
graph-git-could-not-verify-the-operation = Git nemohl ověřit operaci. Obnovte úložiště a zkuste to znovu.
graph-git-will-try-to-restore-the = Git se pokusí obnovit index a pracovní strom tak, jak byly před sloučením, a poté zkontrolujte pracovní změny, zejména pokud sloučení začalo lokálním úpravami.
graph-git-will-return-the-branch-to = Git vrátí větev do stavu před přebasem. Úpravy provedené během přebase mohou být ztraceny, proto si poté zkontrolujte pracovní změny, zda nebyly znovu použity.
graph-git-will-stop-this-operation-and = Git tuto operaci zastaví a pokusí se obnovit původní stav, přičemž může dojít ke ztrátě řešení konfliktů, která byla během operace provedena.
graph-the-git-operation-changed-review-the = Operace Git se změnila. Před přerušením zkontrolujte aktuální stav.
