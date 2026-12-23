core-git-the-branch-commit-or-push-destination = Zmieniono cel gałęzi, commita lub pushu podczas sprawdzania repozytorium zdalnego.
core-git-force-push-requires-a-local-branch = Force push wymaga lokalnej gałęzi.
core-git-the-current-branch-is-no-longer = Obecna gałąź nie jest już dostępna.
core-git-set-a-single-push-destination-for = Ustaw jeden cel pushu dla tej gałęzi przed wymuszeniem pushu.
core-git-this-push-mapping-requires-an-explicit = To mapowanie push wymaga jawnego celu przed force push.
core-git-the-push-destination-could-not-be = Nie można ustalić celu pushu.
core-git-force-push-requires-a-branch-destination = Force push wymaga docelowej gałęzi.
core-git-force-push-requires-one-explicitly-reviewed = Force push wymaga jednego jawnie zatwierdzonego URL push.

core-git-enter-a-name =
    { $kind ->
        [branch] Wprowadź nazwę oddziału.
       *[tag] Wprowadź nazwę znacznika.
    }

core-git-unknown-git-reference-type = Nieznany typ odniesienia Git.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Wprowadź poprawną nazwę gałęzi. Git rezerwuje myślniki i niektóre znaki.
       *[tag] Wprowadź poprawną nazwę znacznika. Git rezerwuje myślniki i niektóre znaki.
    }

core-git-no-local-changes-to-save = Brak lokalnych zmian do zapisania
core-git-there-are-no-changes-to-discard = Nie ma zmian do odrzucenia.
core-git-resolve-the-conflicts-in-working-changes = Rozwiąż konflikty w Zmianach Roboczych. Stasz został zachowany.
core-git-pulled-successfully-but-reapplying-your-local = Poprawnie wyciągnięto, ale ponowne zastosowanie lokalnych zmian spowodowało konflikty.
core-git-checkout-and-restore-stashed-changes = checkout { $to } i przywróć zmiany z staszu
core-git-undo-checkout = Przełącz na { $to }
core-git-create-branch = Utworzyć oddział { $name }
core-git-delete-branch = usuń gałąź { $name }
core-git-undo-rename-branch = Zmień nazwę z { $from } na { $to }
core-git-create-tag = utwórz tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = usuń tag { $name }
core-git-discard-changes = Odrzuć zmiany
core-git-undo-history-exceeds-the-storage-limit = Historia undo przekracza limit pamięci.
core-git-undo-history-is-not-a-regular-file = Historia cofania nie jest zwykłym plikiem.
core-git-invalid-undo-storage-path = Nieprawidłowa ścieżka do przechowywania undo.
core-git-operation-branch = Gałąź
core-git-operation-checkout = Przełącz
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Konfiguracja
core-git-operation-fetch = Pobierz
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspekcja
core-git-operation-merge = Scal
core-git-operation-other = Inne
core-git-operation-patch = Patch
core-git-operation-pull = Pobierz i scal
core-git-operation-push = Wyślij
core-git-operation-rebase = Rebase
core-git-operation-remote = Zdalne
core-git-operation-repository-setup = Konfiguracja repozytorium
core-git-operation-revert = Cofnij
core-git-operation-stage = Dodaj do indeksu
core-git-operation-stash = Odłóż
core-git-operation-submodule = Podmoduł
core-git-operation-tag = Tag
core-git-operation-undo = Cofnij
core-git-operation-working-changes = Zmiany robocze
core-git-operation-worktree = Drzewo robocze
core-git-save-undo-history = Zapisz historię cofania
core-git-cancelled = Anulowane
core-git-finish-or-abort-the-current-merge = Zakończ lub anuluj bieżące scalanie, rebase lub odtwórz przed odłożeniem. Zachowano stan konfliktu.
core-git-choose-how-to-handle-your-uncommitted = Wybierz, jak obsłużyć swoje niezatwierdzone zmiany przed checkoutem.

core-git-could-not-save-local-changes-in =
    Nie udało się zapisać lokalnych zmian w staszu.

    { $message }

core-git-could-not-verify-the-stash-git = Nie udało się zweryfikować staszu stworzonego przez Git. Przejrzyj Stasz przed przełączeniem.
core-git-your-local-changes-are-saved-in = Twoje lokalne zmiany zostały zapisane w staszu { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } nie jest już dostępny. Odśwież repozytorium i spróbuj ponownie.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; przejrzyj i zcommituj pliki w indeksie
core-git-merged = Scal. { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Cel checkoutu jest niedostępny. Odśwież repozytorium i spróbuj ponownie.
core-git-already-checked-out = Już sprawdzone { $target }
core-git-changes-before-checking-out = Zmiany przed wymeldowaniem { $target }
core-git-checked-out = Wymeldował się { $target }

core-git-local-changes-block-this-checkout =
    Lokalna zmiana blokuje ten checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Ta zdalna gałąź nie jest już dostępna. Odśwież repozytorium i spróbuj ponownie.
core-git-local-branch-does-not-track-create = Lokalna gałąź '{ $local }' nie śledzi '{ $remote_branch }'. Stwórz lokalną gałąź o innej nazwie z wybranego commitu zdalnego lub jawnie zmień jej upstream przed checkoutem.
core-git-changes-before-checking-out-2 = Zmiany przed wymeldowaniem { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Lokalna gałąź zmieniła się podczas checkoutu. Odśwież i spróbuj ponownie.

core-git-the-local-branch-is-checked-out =
    { $error }

    Wybrana gałąź lokalna { $local } jest aktualnie otwarta.

core-git-the-local-branch-changed-during-the = Lokalna gałąź zmieniła się podczas szybkiego przewijania do przodu. Odśwież i przejrzyj jej bieżący stan.
core-git-checked-out-and-fast-forwarded-it = Checkout { $local } i fast-forward do { $remote_branch }
core-git-fast-forwarded-to = Fast-forward { $local } do { $remote_branch }
core-git-undo-fast-forward = Przesuń { $branch } do przodu
core-git-checked-out-2 = Wymeldował się { $local }
core-git-is-already-up-to-date-with = { $local } jest już na bieżąco z { $remote_branch }.
core-git-is-ahead-of = { $local } wyprzedza { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } rozbieżne jest z { $remote_branch }. Scal lub rebase, aby je połączyć.
core-git-checked-out-3 = Wymeldowałem się { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } zmieniło się podczas checkoutu, więc { $local } nie jest powiązane z nim. Wykonaj checkout ponownie, aby to powiązać.
core-git-could-not-be-linked-to = { $message } { $local } nie można powiązać z { $remote_branch }: { $detail }
core-git-linked-to = Połączono { $local } z { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Wybierz rodzica tego commita scalenia (1–{ $count }).
core-git-cherry-picked-commit = Cherry-picked commit
core-git-reverted-commit = Odwrócony commit
core-git-the-selected-stash-no-longer-exists = Wybrany stash nie istnieje. Odśwież listę stashy i spróbuj ponownie.
core-git-staged = W indeksie
core-git-unstaged = Poza indeksem
core-git-staged-all-changes = Staged wszystkie zmiany
core-git-unstaged-all-changes = Unstaged wszystkie zmiany
core-git-the-file-has-no-containing-folder = Plik nie ma folderu.
core-git-only-regular-files-inside-the-current = Tylko zwykłe pliki w bieżącym katalogu roboczym mogą być usunięte.
core-git-this-file-is-no-longer-in = Ten plik nie jest już w pracy zmian. Odśwież przed usunięciem.
core-git-could-not-delete = Nie można usunąć { $file }: { $error }
core-git-deleted-from-the-working-directory = Usunięto { $file } z katalogu roboczego
core-git-the-working-changes-no-longer-match = Zmiany robocze nie pasują już do tego podglądu. Przejrzyj je ponownie przed odrzuceniem.
core-git-restored-discarded-changes = Przywrócono odrzucone zmiany
core-git-resolve-and-stage-every-conflicted-file = Rozwiąż i umieść w indeksie każdy konfliktowy plik przed commitem. Commit All nie rozwiązuje konfliktów automatycznie.
core-git-type-a-commit-summary-first = Najpierw wpisz podsumowanie commitu
core-git-amend-commit = Popraw commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Zmodyfikowany poprzedni commit
core-git-committed = Zcommitowano
core-git-the-pull-request-has-an-invalid = Prośba o scalenie ma nieprawidłowy commit źródłowy.
core-git-the-pull-request-changed-during-checkout = Prośba o scalenie zmieniła się podczas checkoutu. Odśwież ją i spróbuj ponownie.
core-git-checked-out-the-pull-requests-source = Wyszukiwanie źródła zatwierdzenia żądania pull

core-git-created-branch-but-could-not-check =
    Utworzono gałąź { $name }, ale nie można było jej wycheckować.

    { $message }

core-git-created-and-checked-out = Utworzone i wycheckowane { $name }
core-git-created-branch = Utwórz gałąź { $name }
core-git-the-local-branch-is-protected-or = Lokalna gałąź jest chroniona lub nie pasuje już do scalonego commita.
core-git-deleted = Usunięto { $name }
core-git-the-remote-branch-is-no-longer = Zdalna gałąź nie jest już skonfigurowana.
core-git-the-remote-branch-name-is-invalid = Nazwa zdalnej gałęzi jest nieprawidłowa.
core-git-deleted-2 = Usunięto { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Gałąź upstream została zmieniona. Odśwież i spróbuj ponownie.
core-git-the-branchs-upstream-configuration-has-several = Konfiguracja gałęzi ma kilka wpisów. Napraw je przed usunięciem zdalnej gałęzia.
core-git-the-branchs-upstream-isnt-a-remote = Gałąź upstream nie jest gałęzią zdalną.
core-git-pushes-to-several-or-no-addresses = { $remote } wysyła do kilku lub żadnych adresów. Usuń { $remote_branch } osobno.
core-git-could-not-check-s-default-branch = Nie można sprawdzić domyślnej gałęzi { $remote }, więc nic nie zostało usunięte: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } nie zgłasza domyślnej gałęzi, więc nic nie zostało usunięte. Usuń { $remote_branch } osobno.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } jest domyślną gałęzią zdalnego serwera, usuń tylko { $name } lub najpierw zmień domyślną na serwerze.
core-git-deleted-locally-could-not-delete = Usunięto { $name } lokalnie. Nie można usunąć { $remote_branch }: { $message }
core-git-deleted-and = Usunięto { $name } i { $remote_branch }
core-git-renamed-to = Zmieniono nazwę z { $old } na { $new }
core-git-created-tag = Utworzony tag { $name }
core-git-deleted-tag = Usunięty tag { $name }
core-git-choose-a-valid-tag-name = Wybierz prawidłową nazwę tagu.
core-git-the-selected-remote-no-longer-exists = Wybrany pilot nie istnieje już.
core-git-local-tag-no-longer-exists = Lokalny tag { $name } już nie istnieje.

core-git-pushed-tag =
    { $action ->
        [delete] Usunięto tag { $name } z { $remote }
       *[push] Wyślij tag { $name } do { $remote }
    }

core-git-fetched-all-remotes = Pobrałem wszystkie piloty
core-git-check-out-a-local-branch-before = Sprawdź lokalny oddział przed wyciągnięciem.
core-git-set-an-upstream-branch-before-pulling = Ustaw gałąź upstream przed pociągnięciem.
core-git-pulled-fast-forward-only = Pobierz (tylko fast-forward)
core-git-pulled-rebase = Pobierz (rebase)
core-git-pulled = Pobierz
core-git-pull-local-branch = pull (gałąź lokalna)
core-git-review-the-branch-and-destination-again = Przeanalizuj gałąź i cel ponownie przed wymuszeniem pushu.
core-git-the-branch-commit-push-destination-or = Zmieniono gałąź, commit, miejsce docelowe push lub zdalną wskazówkę po potwierdzeniu. Przejrzyj push ponownie.
core-git-pushed-the-reviewed-commit = Wysłano przejrzany commit
core-git-push-is-not-available-when-in = Push nie jest dostępny w odłączonym stanie HEAD
core-git-this-repository-has-no-remote-to = To repozytorium nie ma zdalnego repozytorium do wysłania. Dodaj jedno najpierw.
core-git-pushed-2 = Wyślij { $branch }
core-git-force-pushed = Siła popchnięta { $name }
core-git-local-branch-no-longer-exists = Lokalny oddział { $branch } już nie istnieje.
core-git-choose-a-server-remote-for-this = Wybierz zdalny serwer dla tej gałęzi przed wypchnięciem.
core-git-the-branch-upstream-must-point-to = Gałąź upstream musi wskazywać na zdalną gałąź.
core-git-the-branch-no-longer-exists = Gałąź nie istnieje.
core-git-the-branchs-upstream-changed-during-the = Upstream gałęzi zmienił się podczas pobierania. Spróbuj ponownie.
core-git-the-branch-or-its-upstream-no = Gałąź lub jej źródło już nie istnieje.
core-git-is-up-to-date-with = { $branch } jest na bieżąco z { $ref_name }
core-git-stashed-changes = Odłożone zmiany
core-git-finish-or-abort-the-current-git = Zakończ lub anuluj bieżącą operację Git przed odłożeniem hunków.
core-git-stashed-the-selected-changes = Odłóż wybrane zmiany
core-git-popped-stash = Wyciągnij odłóż
core-git-applied-stash = Zastosowano odłożenie
core-git-created-from-stash = Utworzono { $name } z odłożenia
core-git-resolve-the-unmerged-files-before-deleting = Rozwiąż nie scalone pliki przed usunięciem stashu.
core-git-deleted-stash = Usunięto odłożenie
core-git-choose-a-soft-mixed-or-hard = Wybierz miękkie, mieszane lub twarde resetowanie.
core-git-reset-branch = Reset gałęzi
core-git-rebase-onto = rebase na { $ref_name }
core-git-rebased-onto = Rebase na { $ref_name }
core-git-the-git-operation-changed-review-the = Operacja Git zmieniła się. Przejrzyj bieżący stan przed przerwaniem.
core-git-merge-aborted = Scalenie przerwane
core-git-unsupported-recovery-command = Nieobsługiwane polecenie odzyskiwania.
core-git-git-operation-updated = Operacja Git zaktualizowana
core-git-rebase-aborted = Rebase przerwany
core-git-rebase-paused-amend-or-split-the = Zmień lub podziel zatwierdzenie, a następnie wybierz opcję Continue Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase kontynuowany
core-git-skipped-commit = Pominięto commit
core-git-remote-refs-changed = Zmieniono zdalne referencje
core-git-reset-the-current-bisect-before-starting = Resetuj bieżący dwuprzekrój przed rozpoczęciem innego.
core-git-no-bisect-is-in-progress = Brak przecięcia w toku.
core-git-finish-the-current-git-operation-and = Ukończ bieżącą operację Git i zcommituj lub odłóż śledzone zmiany.
core-git-choose-a-commit-for-this-bisect = Wybierz commit dla tego kroku bisect.
core-git-git-could-not-resolve-the-selected = Git nie mógł rozwiązać wybranego zatwierdzenia.
core-git-choose-a-known-good-ancestor-of = Wybierz znanego dobrego przodka złego commita.
core-git-the-first-bad-commit-is-known = Pierwszy zły commit jest znany. Resetuj ten bisect, aby zakończyć.
core-git-unknown-bisect-action = Nieznane działanie dwudzielne.
core-git-bisect-reset = Reset bisect
core-git-bisect-updated = Bisect został zaktualizowany
core-git-repository-maintenance-completed = Konserwacja repozytorium zakończona
core-git-commit-graph-updated = Aktualizowany graf commitów
core-git-choose-a-supported-maintenance-task = Wybierz obsługiwane zadanie konserwacyjne.
core-git-choose-an-existing-remote = Wybierz istniejący pilot.
core-git-this-fetch-option-is-no-longer = Ta opcja fetchu nie jest już dostępna dla wybranego repozytorium zdalnego.
core-git-fetched-repository-history = Pobrano historię repozytorium
core-git-fetched = Pobrano { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] Zaktualizowano { $count } gałąź
                [few] Zaktualizowano { $count } gałęzie
                [many] Zaktualizowano { $count } gałęzi
               *[other] Zaktualizowano { $count } gałęzi
            }
        [added]
            { $count ->
                [one] Dodano { $count } gałąź
                [few] Dodano { $count } gałęzie
                [many] Dodano { $count } gałęzi
               *[other] Dodano { $count } gałęzi
            }
       *[deleted]
            { $count ->
                [one] Usunięto { $count } gałąź
                [few] Usunięto { $count } gałęzie
                [many] Usunięto { $count } gałęzi
               *[other] Usunięto { $count } gałęzi
            }
    }

core-git-fetched-remote-branches-already-up-to = Pobrany { $remote }: zdalne gałęzie już na bieżąco
core-git-fetched-2 = Pobierz { $remote }
core-git-remote-updated = Zmiana w remocie
core-git-removed-remote = Usunięto remote { $name }
core-git-worktree-created-at = Worktree utworzone w { $path }
core-git-worktree-locked = Worktree zablokowany
core-git-worktree-unlocked = Worktree odblokowane
core-git-submodule-added = Dodano podmoduł
core-git-submodules-updated = Zaktualizowane submoduły
core-git-updated-the-submodule-url = Zaktualizowano adres URL podmodułu
core-git-the-submodule-has-local-work-commit = Podsubmodul ma lokalne drzewo robocze. Zcommituj, odłóż lub zrób kopię zapasową przed usunięciem.
core-git-the-submodule-folder-contains-local-files = Folder podmodułu zawiera lokalne pliki. Przed usunięciem wykonaj ich kopię zapasową.
core-git-removed-submodule = Usunięto podmoduł { $path }
core-git-its-upstream-changed = { $branch } (jego upstream zmienił)

core-git-deleted-branches =
    { $count ->
        [one] Usunięto { $count } gałąź
        [few] Usunięto { $count } gałęzie
        [many] Usunięto { $count } gałęzi
       *[other] Usunięto { $count } gałęzi
    }

core-git-could-not-delete-2 = Nie można usunąć: { $failed }
core-git-opening-in-the-diff-tool = Otwieranie { $file } w narzędziu porównania
core-git-opening-in-the-merge-tool = Otwieranie { $file } w narzędziu scalania
core-git-the-branch-changed-while-recompose-was = Gałąź została zmieniona, gdy Recompose był otwarty. Przejrzyj zmiany ponownie.
core-git-the-staged-files-changed-while-recompose = Pliki w indeksie zostały zmienione, gdy Recompose był otwarty. Przeanalizuj zmiany ponownie.
core-git-the-proposed-commits-no-longer-cover = Proponowane zatwierdzenia nie obejmują już plików do ponownego skomponowania.
core-git-partially-composed-commits = Częściowo złożone commity
core-git-commit-of-completed-commits-remain-and = Zatwierdzenie { $number } z { $total }: { $message }. Zakończone zatwierdzenia pozostają i mogą być cofnięte.
core-git-the-recomposed-tree-differs-from-the = Zrekomponowany drzewo różni się od oryginalnego.

core-git-composed-commits =
    { $count ->
        [one] { $count } składany commit
        [few] { $count } składane commity
        [many] { $count } składających się commitów
       *[other] { $count } składających się commitów
    }

core-git-created-commits =
    { $count ->
        [one] Utworzono { $count } commit
        [few] Utworzono { $count } commity
        [many] Utworzono { $count } commitów
       *[other] Utworzono { $count } commitów
    }

core-git-stash-the-selected-rename-by-itself = Zapisz wyłącznie wybraną zmianę nazwy w osobnym schowku stash.
core-git-discard-the-selected-rename-by-itself = Odrzuć wybraną zmianę nazwy sama w sobie.
core-git-stashed-rename-to = Odłóż rename do { $destination }
core-git-stashed-1-file = Odłóż 1 plik
core-git-cannot-stash-changes-one-of-the = nie można odłożyć zmian - jeden z plików nie ma żadnych zmian do odłożenia.

core-git-stashed-files =
    { $count ->
        [one] Odłóż { $count } plik
        [few] Odłóż { $count } pliki
        [many] Odłóż { $count } plików
       *[other] Odłóż { $count } plików
    }

core-git-commit-or-unstage-your-staged-changes = Zcommituj lub odindeksuj swoje pliki w indeksie przed zastosowaniem odłożonego pliku.
core-git-stash-or-commit-the-current-changes = Odłóż lub zcommituj bieżące zmiany w { $path } przed zastosowaniem jego wersji odłożonej.
core-git-took-from-the-stash = Przywrócono { $path } z odłożonego
core-git-that-change-could-not-be-found = Ta zmiana nie mogła zostać znaleziona w commit.
core-git-could-not-revert-the-hunk-has = Nie można przywrócić fragmentu: { $error } ({ $file } zmieniło się od tego zatwierdzenia)
core-git-revert-hunk-in = Wyniki wyszukiwania - revert hunk in { $file }
core-git-reverted-the-change-in-it-is = Przywrócono zmianę w { $file }; jest to teraz niezatwierdzona zmiana
core-git-the-hunk-could-not-be-reverted = Nie można było przywrócić fragmentu, ponieważ { $file } zmieniło się od tego czasu: { $error }
core-git-patch-applied = Zastosowano poprawkę
core-git-git-lfs-enabled-for-this-repository = Git LFS włączony dla tego repozytorium
core-git-lfs-now-tracks = LFS teraz śledzi { $pattern }
core-git-lfs-no-longer-tracks = LFS nie śledzi już { $pattern }
core-git-lfs-files-downloaded = Pobrane pliki LFS
core-git-download-lfs-object = Pobierz LFS object
core-git-lfs-object-downloaded-to-the-local = Obiekt LFS pobrany do lokalnej pamięci podręcznej
core-git-restore-lfs-file = Przywróć plik LFS
core-git-restored-the-lfs-working-file = Przywrócono plik roboczy LFS
core-git-cache-cleanup-requires-a-remote-that = Czyszczenie pamięci podręcznej wymaga zdalnego urządzenia, które obsługuje weryfikację wsadową Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Zmieniono pamięć podręczną LFS. Przed przycinaniem ponownie wyczyść podgląd.
core-git-git-lfs-cache-cleaned-up = Wyczyść pamięć podręczną Git LFS
core-git-locked = Zablokowane { $path }
core-git-unlocked = Odblokuj { $path }
core-git-added-to-gitignore = Dodano { $pattern } do .gitignore
core-git-sparse-checkout-updated = Sparse checkout zaktualizowano
core-git-sparse-checkout-turned-off = Sparse checkout wyłączony
core-git-gitflow-has-been-initialized = Gitflow został zainicjalizowany.

core-git-started =
    { $kind ->
        [feature] Rozpoczęta funkcja '{ $name }'
        [release] Rozpoczęte wydanie '{ $name }'
       *[hotfix] Rozpoczęty hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Gałąź lub tag zmienił się po przejrzeniu. Otwórz ponownie podgląd zakończenia Gitflow.

core-git-finished =
    { $kind ->
        [feature] Zakończono funkcję '{ $name }'
        [release] Zakończono wydanie '{ $name }'
       *[hotfix] Zakończono hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Wybierz commit na aktualnie otwartej gałęzi do naprawienia.
core-git-finish-the-current-git-operation-before = Zakończ bieżącą operację Git przed utworzeniem zatwierdzenia poprawki.
core-git-fixup-commit = commit fixup
core-git-created-fixup-commit-from-staged-changes = Utworzono commit fixup z plików w indeksie
core-git-the-branch-tip-or-base-changed = Gałąź, szczyt lub baza zmieniły się po przygotowaniu tego planu. Otwórz ponownie planista i przejrzyj aktualną historię.
core-git-interactive-rebase = interaktywny rebase
core-git-rebase-complete = Rebase zakończony
core-git-the-rebase-paused-check-conflicts-or = Sprawdź konflikty lub dziennik aktywności Git, a następnie kontynuuj, pomiń lub anuluj rebase.
core-git-the-cherry-pick-target-changed-review = Zmieniono cel cherry-pick. Przejrzyj ponownie wybrane zatwierdzenia.
core-git-interactive-cherry-pick = Interaktywny cherry pick
core-git-cherry-pick-complete = Cherry pick kompletny
core-git-choose-the-files-to-restore = Wybierz pliki do przywrócenia.
core-git-none-of-these-files-exist-in = Żaden z tych plików nie istnieje w tym commitie.
core-git-the-changes-were-kept-in-stashes = Zmiany zostały zachowane w Stashes. Nie można było zapisać kopii zapasowej przywracania: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Przywrócono { $count } plik z { $commit }
        [few] Przywrócono { $count } pliki z { $commit }
        [many] Przywrócono { $count } plików z { $commit }
       *[other] Przywrócono { $count } plików z { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Wybierz bieżącą lub przychodzącą zawartość konfliktu.
core-git-is-no-longer-an-unresolved-file = { $path } nie jest już plikiem nierozwiązanym. Najpierw odśwież jego zmiany.
core-git-could-not-back-up = Nie można zarchiwizować { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Nie można przywrócić { $path }: { $error }. Oryginalne zawartości zachowane są w { $recovery }

core-git-took-current = Pobrano aktualny
core-git-took-incoming = Zabrałem przychodzące
core-git-marked-resolved = Oznaczono jako rozwiązane
core-git-marked-conflicted = Oznaczono konflikt
core-git-conflict-content-cannot-be-decoded = Treść konfliktu zawiera bajty, których nie można zdekodować. Wybierz kodowanie repozytorium lub jawnie przekonwertuj sprawdzony wynik na UTF-8.
core-git-saved-and-resolved = Zapisane i rozwiązane { $file }
core-git-the-branch-or-target-no-longer = Gałąź lub cel nie istnieje już. Odśwież repozytorium i spróbuj ponownie.
core-git-fast-forwarded-to-2 = Fast-forwarded { $ref_name } do { $target }
core-git-open-the-worktree-that-has-checked = Otwórz drzewo robocze z { $ref_name } włączone przed fast-forwardingiem.
core-git-cannot-be-fast-forwarded-to = { $ref_name } nie może być szybko przekierowany do { $target }.
core-git-upstream-removed = Usunięto z upstreamu
core-git-now-tracks = { $branch } teraz śledzi { $upstream }
core-git-stash-message-updated = Zaktualizowano wiadomość Stash
core-git-remote-added = Dodano zdalne sterowanie

core-git-undo-discard =
    { $what ->
        [lines] Usuń linie w { $file }
       *[hunk] Usuń hunk w { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Linie dodane do indeksu
               *[hunk] Hunk dodany do indeksu
            }
        [unstage]
            { $what ->
                [lines] Linie usunięte z indeksu
               *[hunk] Hunk usunięty z indeksu
            }
       *[discard]
            { $what ->
                [lines] Linie odrzucone
               *[hunk] Hunk odrzucony
            }
    }
core-git-select-commits-to-cherry-pick = Wybierz zobowiązuje się do cherry-pick.
core-git-this-selection-includes-a-merge-commit = Wybór ten obejmuje commit merge. Cherry-pick go indywidualnie, aby wybrać jego głównego rodzica.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry pick { $count } commit
        [few] Cherry pick { $count } commity
        [many] Cherry pick { $count } commity
       *[other] Cherry pick { $count } commity
    }

core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch wygasł. Pobierz ręcznie, aby spróbować ponownie.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch nie powiódł się. Pobierz ręcznie dla więcej informacji.
core-git-removed-stale-worktree-registration = Usunięto przestarzałą rejestrację worktree.
core-git-this-worktree-is-no-longer-stale = To drzewo robocze nie jest już nieaktualne lub jego link Git się zmienił. Odśwież i ponownie przeanalizuj usunięcie.
core-git-worktree-removed = Worktree usunięte.
core-git-this-worktree-or-its-branch-changed = Zmieniło się to drzewo robocze lub jego gałąź. Odśwież i ponownie przeanalizuj usunięcie.
core-git-the-branchs-upstream-changed-refresh-and-2 = Zmieniono gałąź upstream. Odśwież i ponownie przejrzyj usunięcie.
core-git-could-not-delete-3 = { $message } Nie można usunąć { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Usunięto { $branch } lokalnie. Nie można usunąć zdalnej gałęzi: { $detail }
core-git-deleted-4 = { $message } Usunięto { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Nierozwiązane zmiany nadal wymagają uwagi w Working Changes.
core-git-working-tree-is-clean = { $operation }. Drzewo robocze jest czyste.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Przegląd zmian roboczych. Pozostaje { $staged_count } plików w indeksie i { $unstaged_count } plików poza indeksem.
core-git-refresh-working-changes-to-verify-what = { $operation }. Odśwież Zmiany robocze, aby zweryfikować, co pozostało.
core-git-stash-git-saved-the-local-tracked = Odłóż · Git tymczasowo zapisał lokalne zmiany śledzonych.
core-git-pull-integration-stopped-on-conflicts = Pull · Integracja zatrzymana na konflikty.
core-git-pull-the-command-stopped-see-the = Pull · Polecenie zostało zatrzymane. Zobacz wyniki Git poniżej.
core-git-pull-the-branch-tip-stayed-the = Pull · Końcówka gałęzi pozostała taka sama.
core-git-pull-updated-the-checked-out-branch = Pull · Zaktualizowano wycheckowaną gałąź.
core-git-reapply-git-hit-conflicts-and-kept = · Git trafił konflikty i zachował kopię w Stashes.
core-git-reapply-git-hit-conflicts-look-in = · Git trafił konflikty. Spójrz w Stashes dla zachowania kopii.
core-git-reapply-git-restored-the-local-changes = · Git przywrócił lokalne zmiany.
core-git-reapply-git-did-not-report-a = · Git nie zgłosił zakończenia przywracania.
core-git-pull = Pobierz i scal· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Zcommituj lub odindeksuj swoje pliki w indeksie przed przywróceniem tej nazwy z Odłóż.
core-git-resolve-the-existing-conflicts-before-restoring = Rozwiąż istniejące konflikty przed przywróceniem kolejnego Odłóż.
core-git-the-stash-list-changed-select-the = Zmiana w liście Odłóż. Wybierz Odłóż ponownie przed przywróceniem.
core-git-git-could-not-restore-the-original = { $success }. Git nie mógł przywrócić oryginalnego stanu indeksu.
core-git-cannot-discard-changes-while-is-in = Nie można odrzucić zmian, gdy "{ $path }" jest w użyciu. Zamknij program, używając go, a następnie spróbuj ponownie.

core-git-git-saved-a-backup-in-stashes =
    Git zapisał kopię zapasową w Stashes przed niepowodzeniem czyszczenia. Niektóre zmiany mogły już zostać usunięte.
    { $message }

core-git-discarded-changes-a-backup-is-available = Odrzucone zmiany. Kopia zapasowa jest dostępna w sekcji Akcje.
core-git-discarded-changes-the-backup-was-kept = Zmiany odrzucone. Kopie zostały zachowane w Odłóżach.
core-git-return-to-the-original-branch-and = Wróć do oryginalnej gałęzi i zatwierdzić przed cofnięciem lub powtórzeniem tej akcji; repozytorium zostało zmienione.
core-git-this-branch-or-its-settings-changed = Ta gałąź lub jej ustawienia zmieniły się po Anulowaniu; odmawiamy jej usunięcia.
core-git-the-deleted-branch-or-its-settings = Usunięta gałąź lub jej ustawienia zostały odtworzone zewnętrznie. Odmowa nadpisania ich.
core-git-the-renamed-branch-moved-or-no = Przeprowadzona zmiana nazwy gałęzi została przeniesiona lub nie istnieje już.
core-git-this-branch-has-changed-since-the = Ta gałąź zmieniła się od czasu zarejestrowanej akcji; odmawia usunięcia nowych zatwierdzeń.
core-git-return-to-the-created-branch-before = Wróć do utworzonej gałęzi przed cofnięciem jej utworzenia.
core-git-return-to-the-original-checkout-before = Powrót do oryginalnego checkoutu przed powtórzeniem tworzenia gałęzi.
core-git-return-to-the-branch-and-commit = Powróć do gałęzi i commitu, w którym wykonano ten reset, zanim go odwołasz lub powtórzysz.
core-git-stash-or-commit-your-changes-before = Odłóż lub zcommituj swoje zmiany przed anulowaniem lub powtórzeniem hard resetu. Zmiany w indeksie zostały zachowane.
core-git-the-working-tree-changed-after-undo = Drzewo robocze zmieniło się po cofnięciu. Odrzuć zamierzone pliki ponownie zamiast powtarzać tę akcję.
core-git-check-out-another-branch-before-undoing = Sprawdź inną gałąź przed cofnięciem lub powtórzeniem tego szybkiego przewijania.
core-git-the-branch-moved-after-this-fast = Gałąź przeniosła się po tym szybkim przewijaniu do przodu; odmawiając cofnięcia lub powtórzenia.
core-git-the-checkout-stash-is-no-longer = Odłóż checkout nie znajduje się już w Odłóżach.
core-git-could-not-find-the-checkout-stash = Nie znaleziono odłożonego checkoutu: { $error }
core-git-the-working-tree-has-changes-or = Drzewo robocze ma zmiany lub nie można go sprawdzić. Odłóż został zachowany.
core-git-could-not-restore-the-checkout-stash = Nie można przywrócić odłożonego checkoutu. Został zachowany. { $message }
core-git-restored-the-stashed-changes = Przywrócono zmiany z odłożonego
core-git-restored-the-stashed-changes-review-stashes = Przywrócono ukryte zmiany. Przejrzyj Stashes dla zapisanej kopii.
core-git-nothing-to-undo = Nic do anulowania
core-git-undo-successful = Anulowanie zakończone pomyślnie: { $label }
core-git-undo-failed = Cofanie nie powiodło się: { $message }
core-git-nothing-to-redo = Nic do poprawienia
core-git-redo-successful = Powtórzenie pomyślne: { $label }
core-git-redo-failed = Ponowne wykonanie nie powiodło się: { $message }
core-git-cannot-safely-verify-a-non-utf = Nie można bezpiecznie zweryfikować nazwy pliku innej niż UTF-8 dla funkcji Ponowne wykonanie.
core-git-saved-tag-target-invalid = Zapisany cel tagu jest nieprawidłowy. Tag nie został zmieniony.
core-git-persistent-undo-unavailable = Nie można załadować trwałego Undo w { $path }: { $error }. Istniejące pliki są zachowane. Napraw pamięć i uruchom GitCraft ponownie przed zapisaniem historii.
core-git-show-whitespace-changes-to-change-parts = Pokaż wszystkie zmiany białych znaków do stage, discard, stash lub cofnięcia części tego diffu.
core-git-select-paths-first = Wybierz co najmniej jeden plik.
core-git-resolution-saved-not-staged = Zapisano { $file } do drzewa roboczego, ale GitCraft nie mógł zstagedować rozwiązania. Przeanalizuj plik roboczy i indeks. { $message }
core-git-keep-one-commit = Podczas przepisywania całej gałęzi zachowaj co najmniej jeden commit.
core-git-empty-pick = Nie ma już zmian do zatwierdzenia w ramach tej operacji cherry-pick. Wybierz Pomiń commit, aby przejść dalej.
core-git-revert-side = Cofnięcie { $subject }
core-git-pick-paused = Wstrzymano cherry-pick. Rozwiąż konflikty i kontynuuj lub pomiń ten commit.
core-git-stash-path-collision = Przed przywróceniem schowka przenieś plik { $file } lub zmień jego nazwę. Nieśledzony plik ze schowka nadpisałby istniejącą ścieżkę.
core-git-discard-needs-history = GitCraft potrzebuje pierwszego commitu, aby utworzyć kopię zapasową plików przed odrzuceniem zmian. Najpierw utwórz commit.
core-git-push-reset-upstreams = Ta gałąź śledzi kilka gałęzi. Usuń bieżące ustawienia śledzenia, ustaw jedną śledzoną gałąź i ponownie wypchnij zmiany.
core-git-pull-upstream-gone = Brakuje śledzonej gałęzi { $upstream }. Pobierz dane, aby odświeżyć gałęzie zdalne, lub wybierz inną za pomocą opcji Ustaw Upstream.
