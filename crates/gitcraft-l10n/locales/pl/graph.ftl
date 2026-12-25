graph-filter-branches-and-tags = Filtrowanie gałęzi i tagów
graph-no-matching-branches-or-tags = Brak pasujących gałęzi lub tagów.
graph-check-out = Przełącz
graph-check-out-detached = Przełącz w trybie odłączonego HEAD
graph-check-out-2 = Sprawdź { $name }
graph-preset-name = Nazwa ustawienia
graph-save-graph-preset = Zapisz preset wykresu
graph-save-preset = Zapisz preset
graph-a-graph-preset-already-uses-that = Ustawienie wstępne wykresu już używa tej nazwy.
graph-the-checked-out-commit-is-outside = Wyewidencjonowany commit znajduje się poza załadowaną historią.
graph-go-to-checked-out-commit = Przejdź do Checked-out Commit

graph-column-width =
    { $column ->
        [refs] Szerokość kolumny Branch / Tag
        [graph] Szerokość kolumny grafu
        [message] Szerokość kolumny Opisu Commitu
        [author] Szerokość kolumny autora
        [date] Szerokość kolumny Daty / Czasu Commitu
        [sha] Szerokość kolumny Sha
       *[changes] Szerokość kolumny zmian
    }

graph-drag-or-use-the-left-and = Przeciągnij lub użyj klawiszy strzałek Lewa i Prawa, aby zmienić rozmiar. Kliknij dwukrotnie lub naciśnij Delete, aby zresetować.
graph-column-branch-tag = GAŁĄŹ / TAG
graph-go-to-the-pinned-branch = Przejdź do przypiętej gałęzi
graph-column-commit-message = Opis commita
graph-column-settings = Ustawienia kolumn
graph-columns = Kolumny
graph-author = Autor
graph-branch-tag = Gałąź / Tag
graph-changes = Zmiany
graph-commit-date-time = Data / Czas Commitu
graph-commit-description = Opis Commitu
graph-graph = Wykres
graph-sha = Sha
graph-reset-column-widths = Resetowanie szerokości kolumn
graph-reset-columns-to-default-layout = Przywróć kolumny do domyślnego układu
graph-reset-columns-to-compact-layout = Zresetuj kolumny do układu kompaktowego
graph-customize-this-repository = Dostosuj to repozytorium
graph-smart-branch-visibility-2 = Widoczność inteligentnego oddziału
graph-save-current-layout = Zapisz bieżący układ…
graph-use-profile-defaults = Użyj domyślnych profili
graph-repository-graph-presets = Presets wykresu repozytorium
graph-lazy-load-commits = Ładowanie commity na żądanie w grafie
graph-show-commit-description-in-graph = Pokaż opis commita w wykresie
graph-hidden-branches-tags = Ukryte gałęzie / tagi
graph-show = Pokaż { $name }
graph-show-all = Pokaż wszystkie
graph-column-author = Autor
graph-column-commit-date-time = DATA / CZAS COMMITU
graph-column-sha = SHA
graph-column-changes = Zmiany
graph-clear-filters = Wyczyść filtry
graph-edit = Edycja
graph-committer-dates-through-utc = Daty zatwierdzenia { $from } do { $through } UTC
graph-committer-date-from-utc = Data zatwierdzenia od { $from } UTC
graph-committer-date-through-utc = Data zatwierdzenia do { $through } UTC
graph-filtered-history = Filtrowana historia
graph-filtered-history-2 = Filtered history· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Izolowanie { $count } gałęzi: { $names }
        [few] Izolowanie { $count } gałęzi: { $names }
        [many] Izolowanie { $count } gałęzi: { $names }
       *[other] Izolowanie { $count } gałęzi: { $names }
    }

graph-stop-soloing = Przestań soloować
graph-first-bad-commit = Pierwszy zły commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect w toku · { $count } zaznaczonych · testowanie { $sha }
graph-reset-bisect = Zakończ bisekcję
graph-no-commits-yet-make-the-first = Nie ma jeszcze zatwierdzeń — wykonaj pierwsze po prawej stronie.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Nie można było załadować historii.
graph-load-more-commits = Załaduj więcej commitów
graph-loading-more-commits = Ładowanie więcej commitów…
graph-browse-branches-and-tags-on-this = Przeglądaj gałęzie i tagi na tym commitie
graph-search-branches-and-tags-on-this = Szukaj gałęzi i tagów na tym commitie
graph-remote-branch = Odległa gałąź: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } niezatwierdzona zmiana w worktree w { $path }. Kliknij, aby ją otworzyć.
        [few] { $count } niezatwierdzone zmiany w worktree w { $path }. Kliknij, aby ją otworzyć.
        [many] { $count } niezatwierdzonych zmian w worktree w { $path }. Kliknij, aby ją otworzyć.
       *[other] { $count } niezamkniętych zmian w drzewie roboczym w { $path }. Kliknij, aby go otworzyć.
    }

graph-file-count =
    { $count ->
        [one] { $count } plik
        [few] { $count } pliki
        [many] { $count } plików
       *[other] { $count } plików
    }

graph-search-commits-by-message-author-or = Wyszukiwanie commitów według wiadomości, autora lub sha
graph-previous-shift-enter = Poprzednie (Shift+Enter)
graph-next-enter = Dalej (Enter)
graph-close-esc = Zamknij (Esc)
graph-history-filters = Filtry historii

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } załadowane dopasowanie
                [few] { $count } załadowane dopasowania
                [many] { $count } załadowanych dopasowań
               *[other] { $count } załadowanych dopasowań
            }
       *[all]
            { $count ->
                [one] { $count } dopasowanie
                [few] { $count } dopasowania
                [many] { $count } dopasowań
               *[other] { $count } pasujących
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } z { $count } załadowanych meczów
       *[all] { $position } z { $count } meczów
    }

graph-searching-older-commits = Szukanie starszych commitów…
graph-search-older-commits = Szukaj starszych commitów
graph-could-not-load-older-commits = Nie można załadować starszych commitów

graph-pull-request =
    { "" }
    Prośba o scalenie #{ $number }

graph-tag = Tag
graph-remote-branch-2 = Odległa Gałąź
graph-current-branch = Aktualna Gałąź
graph-local-branch = Lokalny oddział
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } jest brakujący lokalnie. Pobierz z pruningiem lub ustaw nowy upstream.
graph-no-upstream-branch-configured = Brak skonfigurowanej gałęzi upstream.
graph-up-to-date-with-upstream = Zaktualizowane z lokalną referencją dla { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit przed lokalną referencją dla { $upstream }.
        [few] { $count } commity przed lokalną referencją dla { $upstream }.
        [many] { $count } commity przed lokalną referencją dla { $upstream }.
       *[other] { $count } commity przed lokalną referencją dla { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit za lokalną referencją dla { $upstream }.
        [few] { $count } commity za lokalną referencją dla { $upstream }.
        [many] { $count } commity za lokalną referencją dla { $upstream }.
       *[other] { $count } commity za lokalną referencją dla { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } przed i { $behind } za lokalnym odnośnikiem dla { $upstream }.
graph-merging-into = Połączenie { $incoming } z { $current }
graph-rebasing-onto = Przeniesienie { $incoming } na { $current }
graph-merge-in-progress = W trakcie scalania
graph-rebase-in-progress = Rebase w toku

graph-operation-in-progress =
    { $state ->
        [cherry-picking] W trakcie cherry-picka
        [reverting] W trakcie cofania
        [applying-mailbox] W trakcie importu patcha
       *[other] Trwa operacja Git
    }

graph-with-merge-conflicts = { $status } — wykryto konflikty scalania
graph-abort-merge = Przerwij scalanie

graph-abort-operation =
    { $operation ->
        [cherry-pick] Anuluj cherry-pick
        [revert] Anuluj cofanie
        [am] Anuluj import patcha
       *[other] Anuluj rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Kontynuuj cherry-pick
        [revert] Kontynuuj cofanie
        [am] Kontynuuj import patcha
       *[other] Kontynuuj rebase
    }

graph-recovery = Odzyskiwanie
graph-skip-commit = Pomiń commit
graph-git-could-not-verify-the-merge = Git nie mógł zweryfikować scalenia. Odśwież repozytorium i spróbuj ponownie.
graph-git-could-not-verify-the-operation = Git nie mógł zweryfikować operacji. Odśwież repozytorium i spróbuj ponownie.
graph-git-will-try-to-restore-the = Git spróbuje przywrócić indeks i drzewo robocze do stanu sprzed scalenia, a następnie przejrzyj zmiany robocze, zwłaszcza jeśli scalenie rozpoczęło się od lokalnych zmian.
graph-git-will-return-the-branch-to = Git zwróci gałąź do jej stanu przed rebase'em. Zmiany wprowadzone podczas rebase'u mogą zostać utracone. Przejrzyj Zmiany robocze po rebase'ie pod kątem ewentualnego ponownego zastosowania autostash'a.
graph-git-will-stop-this-operation-and = Git zatrzyma tę operację i spróbuje przywrócić swój stan początkowy, a rozwiązania konfliktów dokonane podczas operacji mogą zostać utracone.
graph-the-git-operation-changed-review-the = Operacja Git zmieniła się. Przejrzyj bieżący stan przed przerwaniem.
