repo-base-version = Wersja bazowa
repo-common-ancestor = Wspólny przodek
repo-copy-base-version = Kopiuj wersję bazową
repo-the-base-file-is-empty = Plik bazowy jest pusty.
repo-review-this-encoding-before-saving = Przejrzyj to kodowanie przed zapisaniem
repo-some-original-bytes-could-not-be = Nie można odszyfrować niektórych oryginalnych bajtów. Wybierz odpowiednie kodowanie repozytorium, aby je zachować. Konwersja tego wyjścia na UTF-8 zachowuje wyświetlany tekst i może zastąpić nieodszyfrowane bajty.
repo-convert-output-to-utf-8 = Konwersja wyjścia do UTF-8
repo-saved-conflict-markers-remain-to-resolve = Zapisano { $file }; pozostają do rozwiązania znaczniki konfliktu
repo-save-this-file-as-utf-8 = Zapisać ten plik jako UTF-8?
repo-the-current-encoding-cannot-preserve-all = Aktualne kodowanie nie może zachować wszystkich znaków. Oryginalny plik pozostaje niezmieniony. Konwertuj go na UTF-8 z oznaczeniem kolejności bajtów?
repo-save-as-utf-8 = Zapisz jako UTF-8
repo-loading-conflict = Konflikt ładowania…
repo-keep-deletion = Zachowaj usunięcie
repo-keep-modified-file = Zachowaj zmodyfikowany plik
repo-take-current = Użyj bieżącej wersji ({ $branch })
repo-take-incoming = Użyj nadchodzącej wersji ({ $branch })
repo-keep-current = Zachowaj bieżącą
repo-keep-incoming = Zachowaj nadchodzącą
repo-previous-conflict = Poprzedni konflikt
repo-next-conflict = Następny konflikt
repo-conflict-of = Konflikt { $current } z { $total }
repo-next-unresolved-file = Następny nierozwiązany plik
repo-hide-base = Ukryj bazę
repo-show-base = Pokaż bazę
repo-inspect-the-common-ancestor-from-gits = Sprawdzanie wspólnego przodka z indeksu konfliktów Git
repo-no-base-added-on-both-sides = Bez podstawy · Dodano po obu stronach
repo-no-base-version = Brak wersji podstawowej
repo-base-preview-unavailable-for-binary-conflicts = Podgląd bazowy niedostępny w przypadku konfliktów binarnych

repo-files-left =
    { $count ->
        [one] { $count } plik pozostał
        [few] { $count } pliki pozostałe
        [many] { $count } plików pozostało
       *[other] { $count } plików pozostało
    }

repo-deleted-in-modified-in = Usunięte w { $deleted }, zmodyfikowane w { $modified }.
repo-this-is-a-binary-file-so = To plik binarny, więc nie można tutaj scalić jego wierszy. Wybierz „Użyj bieżącej wersji” lub „Użyj nadchodzącej wersji”, aby wskazać wersję do zachowania.
repo-this-file-has-no-conflict-markers = Ten plik nie ma żadnych znaczników konfliktów. Wybierz wersję do zachowania lub zaznacz ją jako rozwiązaną z listy plików.
repo-take-all = Weź wszystko
repo-no-lines-on-this-side = (brak linii po tej stronie)
repo-take-this-line = Weź tę linię
repo-conflict-markers-remain = Znaczniki konfliktu pozostają

repo-conflicts-left =
    { $count ->
        [one] { $count } konflikt pozostał
        [few] { $count } konflikty pozostały
        [many] { $count } konfliktów pozostało
       *[other] { $count } konfliktów pozostało
    }

repo-edited-by-hand = Edytowane ręcznie
repo-all-conflicts-decided = Wszystkie konflikty rozstrzygnięte
repo-output = Wyjście
repo-create-conflict-chunks = Utwórz fragmenty konfliktu
repo-save-output = Zapisz wyjście
repo-type-in-the-output-directly = Wpisz bezpośrednio w wyjściu
repo-auto-resolve-with-ai = Automatyczne rozwiązanie z AI
repo-resolving = Rozwiązywanie…
repo-ask-the-ai-preferences-ai-to = Poproś AI ({ core-ai-settings }) o scalenie obu stron; sprawdź wynik przed zapisaniem

repo-ai-confidence =
    { $confidence ->
        [high] Wysokie prawdopodobieństwo
        [medium] Średnie prawdopodobieństwo
       *[low] Niskie prawdopodobieństwo
    }

repo-the-conflict-or-your-output-changed = Konflikt lub dane wyjściowe uległy zmianie. Nieaktualna sugestia AI nie została zastosowana.
repo-the-output-was-being-saved-so = Wyjście było zapisywane, więc sugestia AI nie została zastosowana. Poproś ponownie po zakończeniu zapisu.
repo-the-update-is-installing-so-the-ai = GitCraft instaluje aktualizację, więc sugestia AI nie została zastosowana.
repo-ai-suggestion-is-in-the-output = Sugerowanie AI jest w wyjściu - przejrzyj je, a następnie zapisz wyjście
repo-file-history = Historia plików
repo-close-esc = Zamknij (Esc)
repo-apply-gits-blame-ignore-lists-including = Zastosuj listy ignorowania winy Git, w tym .git-blame-ignore-revs, gdy są obecne
repo-ignore-revisions = Ignoruj rewizje
repo-blame = Blame
repo-history = Historia
repo-could-not-load-file-history = Nie można załadować historii pliku: { $error }
repo-retry = Spróbuj ponownie
repo-loading-history = Ładowanie historii…
repo-no-commits-touch-this-file = Żadne zatwierdzenia nie dotykają tego pliku.
repo-working-folder-current = Folder roboczy (current)
repo-copied-from = Skopiowane z
repo-renamed-from = Przeprzepisane z
repo-path-then = Ścieżka wtedy: { $path }
repo-double-click-to-view-on-the = Kliknij dwukrotnie, aby wyświetlić na grafie

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Kliknij dwukrotnie, aby wyświetlić na grafie

repo-load-older-history = Załaduj starszą historię
repo-loading-older-history = Ładuję starszą historię…
repo-retry-older-history = Spróbuj starszej historii
repo-view-on-graph = Wyświetl na grafie
repo-loading-blame = Ładowanie blame…
repo-loading-file-history = Ładowanie historii plików…
repo-select-a-revision-from-this-files = Wybierz wersję z historii załadowanego pliku, aby zobaczyć jego blame.
repo-this-commit-is-outside-the-loaded = To zatwierdzenie znajduje się poza załadowanym wykresem lub jego bieżącymi filtrami. Historia plików jest nadal otwarta.
repo-loading = Ładowanie…
repo-this-file-exceeds-the-preview-limit = Ten plik przekracza limit podglądu. Otwórz go w zewnętrznym edytorze, aby go sprawdzić.
repo-binary-file = Plik binarny

repo-blame-line-count =
    { $count ->
        [one] { $count } linia
        [few] { $count } linie
        [many] { $count } linii
       *[other] { $count } linii
    }

repo-copy-file-text = Kopiowanie tekstu pliku
repo-you = Ty
repo-blame-uncommitted = Niezalegane

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Kliknij, aby wyświetlić na grafie

repo-not-committed-yet = Nie zaangażowany jeszcze
repo-blame-revision-actions = Akcje blame
repo-view-previous-revision = Wyświetl poprzednią rewizję
repo-no-previous-revision = Brak poprzedniej wersji
repo-view-originating-commit = Wyświetl oryginalny commit
repo-copy-commit-sha = Kopiuj commit SHA
repo-detached = Rozłączone { $sha }
repo-no-remote = Brak zdalnego
repo-last-fetch-failed = Ostatni fetch nie powiódł się
repo-auto-fetch-off = Auto-fetch wyłączony
repo-fetch-pending = Fetch w toku
repo-fetch-overdue = Fetch przeterminowany
repo-fetched-recently = Pobrano niedawno
repo-local-work = Lokalna praca
repo-reviews = Recenzje
repo-open-a-repository-to-see-its = Otwórz repozytorium, aby zobaczyć jego zmiany robocze, drzewa robocze i status fetch.
repo-open-a-repository = Otwórz repozytorium
repo-filter-repositories-or-branches = Filtrowanie repozytoriów lub gałęzi
repo-no-open-repositories-match-this-filter = Brak otwartych repozytoriów pasujących do tego filtra.
repo-open-a-git-repository = Otwórz repozytorium Git
repo-merge-in-progress = W trakcie scalania
repo-rebase-in-progress = Rebase w toku
repo-cherry-pick-in-progress = Cherry-pick w toku
repo-revert-in-progress = W trakcie cofania
repo-git-operation-in-progress = Operacja Git w toku
repo-repository-unavailable = Repozytorium niedostępne
repo-repository-unavailable-showing-last-known-detail = Repozytorium niedostępne. Pokazuje ostatnie znane szczegóły.
repo-working-tree-clean = Praca drzewo czyste
repo-staged-and-unstaged = W indeksie { $staged } · Poza indeksem { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } powiązane drzewo robocze
        [few] { $count } powiązane drzewa robocze
        [many] { $count } powiązanych drzew roboczych
       *[other] { $count } drzew roboczych
    }

repo-last-successful-fetch = Ostatni udany fetch { $time }
repo-repository-details-pending = Szczegóły repozytorium w toku
repo-open-working-changes = Otwarte zmiany robocze
repo-open-working-changes-for = Otwórz zmiany robocze dla { $repository }
repo-there-are-no-commits-to-rebase = Brak commitów do rebase'a.
repo-some-selected-commits-are-no-longer = Niektóre wybrane commity nie znajdują się już na grafie. Wybierz je ponownie.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick pojedynczy commit scalający, aby wybrać rodzica do porównania.
repo-no-commits-to-review = Brak commitów do przeglądania
repo-and-more = I { $count } więcej.

repo-merge-commits-excluded =
    Commit scalające wymagają indywidualnego cherry-picka, aby wybrać rodzica. Przeanalizuj inne wybrane commity?

    Wyłączony z planu
    { $names }

repo-review-commits =
    { $count ->
        [one] Przeglądaj { $count } Commit
        [few] Przeglądaj { $count } Commity
        [many] Przeglądaj { $count } Commitów
       *[other] Przeglądaj { $count } Commitów
    }

repo-review-selected-commits = Przejrzyj wybrane commity

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Zmiana nazwy zmienia ID tego commita. Przejrzyj wiadomość przed zapisaniem. Możesz to cofnąć za pomocą { app-undo }.
        [one] Zmiana nazwy zmienia ID tego commita i ID { $newer } nowszego commita. Przejrzyj wiadomość przed zapisaniem. Możesz to cofnąć za pomocą { app-undo }.
        [few] Zmiana nazwy zmienia ID tego Commitu oraz ID { $newer } nowszych Commitów. Przejrzyj wiadomość przed zapisaniem. Możesz to cofnąć za pomocą { app-undo }.
        [many] Zmiana nazwy zmienia ID tego Commitu oraz ID { $newer } nowszych Commitów. Przejrzyj wiadomość przed zapisaniem. Możesz to cofnąć za pomocą { app-undo }.
       *[other] Zmiana nazwy zmienia ID tego Commitu oraz ID { $newer } nowszych Commitów. Przejrzyj wiadomość przed zapisaniem. Możesz to cofnąć za pomocą { app-undo }.
    }

repo-commit-message-first-line-is-the = Wiadomość Commitu (pierwszy wiersz to podsumowanie)
repo-rename-commit = Zmień nazwę commitu

repo-drop-commits-confirm =
    { $count ->
        [one] Czy na pewno chcesz usunąć { $count } commit?
        [few] Czy na pewno chcesz usunąć { $count } commity?
        [many] Czy na pewno chcesz usunąć { $count } commitów?
       *[other] Czy na pewno chcesz usunąć { $count } commitów?
    }

repo-pick-commits-next-to-each-other = Wybierz commity obok siebie na wycheckowanej gałęzi, aby je zgnieść.
repo-pick-commits-next-to-each-other-2 = Pick zobowiązuje się obok siebie, aby je zmiażdżyć.
repo-there-is-no-older-commit-to = Nie ma starszego commita do squasha.
repo-pick = Wybierz
repo-reword = Przeredaguj
repo-squash = Squash
repo-fixup = Popraw
repo-edit = Edycja
repo-drop = Usuń
repo-interactive-cherry-pick = Interaktywne Cherry Pick
repo-interactive-rebase = Interaktywny Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit na { $onto }
        [few] Cherry picking { $count } commity na { $onto }
        [many] Cherry picking { $count } commitów na { $onto }
       *[other] Cherry picking { $count } commitów na { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Przenoszenie { $count } commita na { $onto }
        [few] Przenoszenie { $count } commitów na { $onto }
        [many] Przenoszenie { $count } commitów na { $onto }
       *[other] Przenoszenie { $count } commitów na { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebase { $count } Commit na początek historii
        [few] Rebase { $count } Commitów na początek historii
        [many] Rebase { $count } Commitów na początek historii
       *[other] Rebase { $count } Commitów na początek historii
    }

repo-cancel-esc = Anuluj (Esc)
repo-newest-at-the-top-drag-rows = Przeciągnij wiersze lub użyj Ctrl+↑ ↓, aby zmienić kolejność. Squash łączy wiadomości, Fixup zachowuje wcześniejszą wiadomość, a Edit zatrzymuje się na zmiany.
repo-skip-checks-that-git-allows-rewording = Pomiń kontrole, które Git pozwala pominąć przy zmianie opisu commitu
repo-move-down-ctrl = Przesuń w dół (Ctrl+↓)
repo-move-up-ctrl = Przesuń się w górę (Ctrl+↑)
repo-finish-editing-the-message-first = Najpierw zakończ edytowanie wiadomości
repo-run-after-this-commit = Uruchom po tym commitie
repo-optional-shell-command = Opcjonalne polecenie powłoki
repo-run = Uruchom { $command }
repo-update-message = Zaktualizuj wiadomość
repo-cancel = Anuluj
repo-start-cherry-pick = Rozpocznij Cherry Pick
repo-start-rebase = Rozpocznij Rebase
repo-cancel-cherry-pick = Anuluj Cherry Pick
repo-cancel-rebase = Anuluj Rebase
repo-reset = Reset
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } z { $total } commit zachowanych
        [few] { $kept } z { $total } commitów zachowanych
        [many] { $kept } z { $total } commitów zachowanych
       *[other] { $kept } z { $total } commitów zachowanych
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } z { $total } zatwierdzeń zachowanych · pierwsze zatwierdzenie zostanie wybrane, ponieważ nie ma wcześniejszego zatwierdzenia, z którym można by je połączyć
        [few] { $kept } z { $total } zatwierdzeń zachowanych · pierwsze zatwierdzenie zostanie wybrane, ponieważ nie ma wcześniejszego zatwierdzenia, z którym można by je połączyć
        [many] { $kept } z { $total } zatwierdzeń zachowanych · pierwsze zatwierdzenie zostanie wybrane, ponieważ nie ma wcześniejszego zatwierdzenia, z którym można by je połączyć
       *[other] { $kept } z { $total } zatwierdzeń zachowanych · pierwsze zatwierdzenie zostanie wybrane, ponieważ nie ma wcześniejszego zatwierdzenia, z którym można by je połączyć
    }

repo-failed-at = { $name } nie powiodło się na { $time }.
repo-last-succeeded-at = { $name } ostatni raz odniósł sukces w { $time }.
repo-fetch = Pobierz { $remote }
repo-fetch-all = Pobierz wszystko
repo-no-matching-fetch-recorded-in-this = Nie odnotowano pasującego fetch w tej sesji GitCraft.
repo-create-branch = Utwórz gałąź
repo-rename-branch = Zmień nazwę gałęzi
repo-delete-branch = Usuń gałąź
repo-checkout = Przełącz
repo-set-upstream = Ustaw upstream
repo-fetch-2 = Pobierz
repo-pull = Pobierz i scal
repo-push = Wyślij
repo-merge = Scal
repo-abort-merge = Przerwij scalanie
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Zastosuj stash
repo-create-branch-from-stash = Tworzenie gałęzi ze stash
repo-discard-changes = Odrzuć zmiany
repo-delete-file = Usuń plik
repo-download-lfs-object = Pobierz LFS object
repo-restore-lfs-working-file = Przywróć plik roboczy LFS
repo-update-submodule-url = Aktualizacja adresu URL podmodułu
repo-git-operation = Operacja Git
repo-staging = Staging…
repo-staging-all-changes = Dodawanie wszystkich zmian do indeksu…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Odrzucanie wszystkich zmian…
repo-updating = Aktualizacja…
repo-fetching = Pobieranie…
repo-fetching-history = Pobieranie historii…
repo-pulling = Pulling…
repo-pushing = Pushing…
repo-pushing-tag = Wyślij tag…
repo-deleting-remote-tag = Usuwanie zdalnego znacznika…
repo-committing = Committing…
repo-checking-out = Przełącz…
repo-checking-out-remote-branch = Wymeldowanie z oddziału zdalnego…
repo-merging = Scalanie…
repo-rebasing = Rebase…
repo-downloading-lfs-object = Pobieranie obiektu LFS…
repo-restoring-lfs-working-file = Przywracanie pliku roboczego LFS…
repo-stashing = Stashing…
repo-working = Praca…
repo-the-repository-read-stopped-unexpectedly = Odczyt repozytorium zatrzymał się nieoczekiwanie.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft przestał odbierać zdarzenia zmiany pliku z systemu, więc zmiany dokonane poza nim mogą nie być widoczne do czasu odświeżenia: { $error }
repo-changes-made-outside-gitcraft-wont-show = Zmiany dokonane poza GitCraft nie będą widoczne do czasu odświeżenia: { $error }
repo-the-repository-is-no-longer-open = Repozytorium nie jest już otwarte.
repo-choose-what-to-do-with-your = Wybierz, co zrobić z niezatwierdzonymi zmianami przed przełączeniem na { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Przenieś zmiany: przenoś kompatybilne edycje i pozostaw pliki w indeksie w indeksie.

repo-checkout-stash-and-commit =
    { "" }

    Odłóż: zapisz pliki w indeksie, poza indeksem i nieśledzone zmiany w nazwanym odłożeniu.

    Pierwszy Commit: zostań na bieżącej gałęzi i otwórz panel Commitów.

repo-checkout-discard-details =
    { "" }

    Odrzuć: wyczyść niezatwierdzone zmiany po potwierdzeniu.

repo-local-changes-block-checkout = Blokada checkoutu zmian lokalnych
repo-switch-with-uncommitted-changes = Przełączanie z niezatwierdzonymi zmianami?
repo-bring-changes = Przynieś zmiany
repo-stash-and-continue = Odłóż i kontynuuj
repo-stash-and-switch = Stash i przełącznik
repo-commit-first = Commit najpierw
repo-discard-and-switch = Odrzuć i przełącz
repo-discard-changes-and-switch = Odrzucić zmiany i przełączyć?
repo-staged-unstaged-and-untracked-changes-will = Zmiany w indeksie, poza indeksem i nieśledzone zostaną odrzucone przed przejściem do { $target }. GitCraft zachowuje kopię zapasową do odzyskania.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integruje zmiany z skonfigurowanego upstream i może poprosić Cię najpierw o odłożenie lokalnych edycji.

repo-the-remote-branch-has-commits-you =
    Odległa gałąź ma commity, których nie masz. Pobierz { $remote }, aby przejrzeć najnowsze odnośniki.{ $pull }

    Force Push wysyła { $branch } do { $remote }/{ $destination }, zastępując przeglądany wskaźnik zdalny. Git odmawia aktualizacji, jeśli zdalny ponownie się zmieni.

repo-push-rejected = Push odrzucony
repo-fetch-remote = Pobierz Remote
repo-force-push = Wymuś wysłanie
repo-no-remote-to-push-to = Brak Remote do wysłania
repo-this-repository-has-no-remote-to = Ten repozytorium nie ma zdalnego repozytorium do wysłania. Czy chcesz dodać jedno? Połącz istniejący URL lub utwórz repozytorium na powiązanym koncie hostingu.
repo-add-remote = Dodaj zdalne repozytorium
repo-update-push-destination = Zaktualizuj cel pushu
repo-the-remote-or-push-destination-needs = Zdalny lub cel wysyłki wymaga ponownej weryfikacji. Pobierz remoty, sprawdź cel i jego najnowsze commity, a następnie spróbuj Push, aby zweryfikować nowy stan. Pull może poprowadzić Cię przez tymczasowe odłożenie lokalnych zmian, jeśli blokują one integrację.
repo-fetch-remotes = Pobierz Remoty
repo-remote-rejected-the-push = Zdalny odrzucił push

repo-review-the-servers-reason-and-use =
    Przejrzyj powód serwera i użyj dozwolonego miejsca docelowego lub rozwiąż określone wymaganie przed ponowną próbą.

    { $details }

repo-open-terminal = Otwórz terminal
repo-local-changes-block-the-pull = Zmiany lokalne blokują pull
repo-stash-and-pull = Odłóż i Pobierz i scal
repo-ssh-found-a-different-key-than = SSH znalazł inny klucz niż ten zapisany dla tego hosta. Poproś administratora serwera o potwierdzenie nowego odcisków palca. Po weryfikacji zaktualizuj wpis hosta w pliku known_hosts SSH i spróbuj ponownie polecenia Git.
repo-ssh-could-not-verify-the-servers = SSH nie mógł zweryfikować tożsamości serwera. Sprawdź oczekiwany odcisk palca z swoim hostem lub administratorem serwera. Spróbuj ponownie polecenia Git w terminalu i zaakceptuj klucz tylko wtedy, gdy wyświetlony odcisk palca się zgadza.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Odcisk palca zgłoszony przez SSH: { $fingerprint }

repo-ssh-host-key-changed = Zmieniono klucz hosta SSH
repo-ssh-host-key-needs-verification = Klucz hosta SSH wymaga weryfikacji

repo-working-in-repositories =
    { $count ->
        [one] Praca w { $count } repozytorium…
        [few] Praca w { $count } repozytoriach…
        [many] Praca w { $count } repozytoriach…
       *[other] Praca w { $count } repozytoriach…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Usunięto { $count } plik kopii zapasowej .orig
        [few] Usunięto { $count } pliki kopii zapasowych .orig
        [many] Usunięto { $count } plików kopii zapasowych .orig
       *[other] Usunięto { $count } plików kopii zapasowych .orig
    }

repo-squash-merge-into = Scal. squash { $branch } do { $into }
repo-all = Wszystkie
repo-changes = Zmiany
repo-behind = W tyle
repo-missing = Brak
repo-workspace = Obszar roboczy
repo-add-from-hosting-services = Dodaj z usług hostingowych
repo-close = Zamknij
repo-search-repositories = Szukaj repozytoriów
repo-clone-with = Klonuj z
repo-for-newly-added-repositories = Dla nowo dodanych repozytoriów
repo-no-hosting-account-is-connected-connect = Nie jest podłączone żadne konto hostingu. Połącz GitHub, GitLab, Bitbucket lub Azure DevOps w Preferencjach, aby wyświetlić jego repozytoria.
repo-loading-repositories = Ładowanie repozytoriów…
repo-no-repositories = Brak repozytoriów.
repo-private = Prywatne

repo-add-count-repositories =
    { $count ->
        [one] Dodaj { $count } repozytorium
        [few] Dodaj { $count } repozytoria
        [many] Dodaj { $count } repozytoriów
       *[other] Dodaj { $count } repozytoriów
    }

repo-clone-after-adding = Klonuj po dodaniu
repo-open-integrations = Otwarte integracje
repo-select-at-least-one-repository = Wybierz co najmniej jedno repozytorium

repo-added-repositories-to-workspace =
    { $count ->
        [one] Dodano { $count } repozytorium do obszaru roboczego
        [few] Dodano { $count } repozytoria do obszaru roboczego
        [many] Dodano { $count } repozytoriów do obszaru roboczego
       *[other] Dodano { $count } repozytoriów do obszaru roboczego
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] To repozytorium jest już w obszarze roboczym
        [few] Te repozytoria są już w obszarze roboczym
        [many] Te repozytoria są już w obszarze roboczym
       *[other] Te repozytoria są już w obszarze roboczym
    }

repo-choose-where-to-clone-the-new = Wybierz miejsce, w którym chcesz sklonować nowe repozytoria
repo-this-workspace-no-longer-exists = Ta strona już nie istnieje.
repo-change-workspace-colour = Zmień kolor przestrzeni roboczej
repo-workspace-colour = Kolor przestrzeni roboczej
repo-colour = Kolor { $number }
repo-export = Eksport
repo-save-this-workspace-as-a-file = Zapisz ten obszar roboczy jako plik do udostępnienia lub utworzenia kopii zapasowej
repo-add-a-folder-a-remote-url = Dodawanie folderu, zdalnego adresu URL lub hostowanego repozytorium
repo-add-repositories = Dodaj repozytoria

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } konflikt
                [few] { $count } konflikty
                [many] { $count } konfliktów
               *[other] { $count } konfliktów
            }
        [changes] { $count } z zmianami
        [behind] { $count } w tyle
       *[missing] { $count } brakujących
    }

repo-read-branch-and-working-copy-status = Odczytywanie gałęzi i statusu kopii roboczej ponownie
repo-refresh = Odśwież
repo-fetch-every-cloned-repository = Pobierz każdy klonowany repozytorium
repo-pull-all = Wykonaj pull dla wszystkich
repo-pull-every-cloned-repository = Wykonaj pull dla każdego sklonowanego repozytorium
repo-open-all = Otwórz wszystkie
repo-open-every-cloned-repository-in-tabs = Otwórz każde sklonowane repozytorium w zakładkach
repo-clone-missing = Brakujący klon
repo-clone-the-missing-repositories-that-have = Klonuj brakujące repozytoria, które mają zapisane zdalne repozytorium.
repo-this-workspace-has-no-repositories-yet = W tym obszarze roboczym jeszcze nie ma repozytoriów. Dodaj folder lub URL zdalnego repozytorium.
repo-no-repositories-to-show = Brak repozytoriów do wyświetlenia.
repo-no-repositories-match-this-search-or = Nie ma repozytoriów pasujących do tego wyszukiwania lub filtra.
repo-choose-where-to-clone-the-missing = Wybierz miejsce, w którym chcesz sklonować brakujące repozytoria
repo-removed-the-repository-from-the-workspace = Usunięto repozytorium z obszaru roboczego
repo-choose-where-to-clone-the-repository = Wybierz miejsce do sklonowania repozytorium
repo-choose-the-repository-folder = Wybierz folder repozytorium
repo-export-workspace = Eksportuj przestrzeń roboczą
repo-gitcraft-workspace = Przestrzeń robocza GitCraft
repo-could-not-write-the-workspace = Nie udało się zapisać obszaru roboczego: { $error }
repo-exported-the-workspace-to = Eksportowano obszar roboczy do { $file }
repo-choose-a-gitcraft-workspace-file = Wybierz plik przestrzeni roboczej GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Importowane { $count } repozytorium do { $name }
        [few] Import { $count } repozytoriów do { $name }
        [many] Importowano { $count } repozytoriów do { $name }
       *[other] Importowano { $count } repozytoriów do { $name }
    }

repo-remote-url = Zdalny adres URL
repo-local-folder = Folder lokalny
repo-add-a-local-folder-a-remote = Dodaj lokalną folder, adres URL do klonowania później lub repozytoria już otwarte w GitCraft.
repo-browse-hosted-repositories = Przeglądaj hosted repozytoria…
repo-add = Dodaj
repo-enter-a-repository-url-or-path = Wprowadź adres URL lub ścieżkę repozytorium, bez opcji poleceń
repo-is-not-a-git-repository = { $folder } nie jest repozytorium Git
repo-choose-a-folder-enter-a-remote = Wybierz folder, wprowadź zdalne lub wybierz repozytorium
repo-choose-a-repository-to-add = Wybierz repozytorium do dodania
repo-no-missing-repository-has-a-saved = Żadne brakujące repozytorium nie ma zapisanego zdalne. Użyj Znajdź… aby połączyć istniejący folder.
repo-every-repository-in-this-workspace-is = Każde repozytorium w tym obszarze roboczym jest już na tej maszynie

repo-cloning-repositories =
    { $count ->
        [one] Klonowanie { $count } repozytorium…
        [few] Klonowanie { $count } repozytoriów…
        [many] Klonowanie { $count } repozytoriów…
       *[other] Klonowanie { $count } repozytoriów…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Sklonowano { $count } z { $total } repozytorium, ale przestrzeń robocza się zmieniła. Sklonowane: { $locations }
        [few] Sklonowano { $count } z { $total } repozytoriów, ale przestrzeń robocza się zmieniła. Sklonowane: { $locations }
        [many] Klonowano { $count } z { $total } repozytoriów, ale podczas tego czasu workspace się zmienił. Klonowane: { $locations }
       *[other] Klonowano { $count } z { $total } repozytoriów, ale podczas tego czasu workspace się zmienił. Klonowane: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Klonowane { $count } z { $total } repozytorium
        [few] Klonowane { $count } z { $total } repozytoriów
        [many] Klonowane { $count } z { $total } repozytoriów
       *[other] Klonowane { $count } z { $total } repozytoriów
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Sklonowano { $count } z { $total } repozytoriów. { $errors }
        [few] Sklonowano { $count } z { $total } repozytoriów. { $errors }
        [many] Sklonowano { $count } z { $total } repozytoriów. { $errors }
       *[other] Sklonowano { $count } z { $total } repozytoriów. { $errors }
    }

repo-has-a-different-origin = { $folder } ma inne pochodzenie ({ $remote })
repo-linked = Powiązane { $name }
repo-not-cloned = Nie sklonowane
repo-folder-not-found = Nie znaleziono strony
repo-checking = Sprawdzanie…

repo-double-click-to-open =
    { $remote }
    { $path }
    Kliknij dwukrotnie, aby otworzyć

repo-double-click-to-open-2 =
    { $subtitle }
    Kliknij dwukrotnie, aby otworzyć

repo-open-repository = Otwórz repozytorium
repo-fetch-repository = Pobierz repozytorium
repo-pull-repository = Pobierz repozytorium
repo-open-in-file-manager = Otwórz w menedżerze plików
repo-remove-from-workspace = Usuń z przestrzeni roboczej
repo-clone-this-repository = Klonuj to repozytorium
repo-clone = Klonuj
repo-use-a-folder-that-already-has = Użyj folderu, który już zawiera to repozytorium
repo-locate = Znajdź…
repo-unavailable = Niedostępny
repo-conflicts = Konflikty
repo-clean = Bez zmian
repo-undo-pick = Cofnij rozwiązanie
repo-redo-pick = Ponów rozwiązanie
repo-next-unpicked = Następny nierozwiązany blok
repo-search-output = Znajdź w Output
repo-confirm-output-link = Otwórz ten link z wyjścia konfliktu w przeglądarce?
