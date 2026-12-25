workspaces-failed = Niepowodzenie
workspaces-succeeded = Sukces
workspaces-scan-for-repositories = Skanuj repozytoria

workspaces-checked-folders =
    { $count ->
        [one] Sprawdzono { $count } folder
        [few] Sprawdzono { $count } foldery
        [many] Sprawdzono { $count } folderów
       *[other] Sprawdzono { $count } folderów
    }

workspaces-close = Zamknij

workspaces-repositories-found =
    { $count ->
        [one] Znaleziono { $count } repozytorium
        [few] Znaleziono { $count } repozytoria
        [many] Znaleziono { $count } repozytoriów
       *[other] Znaleziono { $count } repozytoriów
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } pogrupowane drzewo robocze
        [few] { $count } pogrupowane drzewa robocze
        [many] { $count } pogrupowanych drzew roboczych
       *[other] { $count } pogrupowanych drzew roboczych
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } folder nie mógł zostać odczytany
        [few] { $count } foldery nie mogły być odczytane
        [many] { $count } folderów nie mogło zostać odczytanych
       *[other] { $count } folderów nie mogło zostać odczytanych
    }

workspaces-filter-discovered-repositories = Filtrowanie odkrytych repozytoriów
workspaces-select-visible = Wybierz widoczne
workspaces-clear-visible = Usuń zaznaczenie widocznych elementów
workspaces-selected-count = { $count } wybrane
workspaces-no-git-working-directories-found = Nie znaleziono katalogów roboczych Git.
workspaces-no-repositories-match-the-filter = Żadne repozytoria nie pasują do filtra.
workspaces-already-in-favorites = Już w Ulubionych
workspaces-review-discovered-repositories = Przejrzyj odkryte repozytoria
workspaces-add-to-favorites = Dodaj do ulubionych

workspaces-added-to-favorites =
    { $count ->
        [one] Dodano { $count } repozytorium do Ulubionych
        [few] Dodano { $count } repozytoria do Ulubionych
        [many] Dodano { $count } repozytoriów do Ulubionych
       *[other] Dodano { $count } repozytoriów do Ulubionych
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Uwaga: { $count } zdalna gałąź zostanie usunięta. Nie można tego cofnąć.
        [few] Ostrzeżenie: { $count } zdalne gałęzie zostaną usunięte. Nie można tego cofnąć.
        [many] Ostrzeżenie: { $count } zdalnych gałęzi zostanie usuniętych. Nie można tego cofnąć.
       *[other] Ostrzeżenie: { $count } zdalnych gałęzi zostanie usuniętych. Nie można tego cofnąć.
    }

workspaces-older-than-days = Starsze niż (dni):
workspaces-merge-status = Status scalania:
workspaces-any = Wszystkie
workspaces-merged = Scalono
workspaces-not-merged = Nie scalone
workspaces-remote-status = Zdalny status:
workspaces-has-upstream = Ma upstream
workspaces-doesnt-have-upstream = Nie ma upstreama
workspaces-upstream-gone = Upstream zniknął
workspaces-compare-patches-against-the-default-branch = Porównaj łatki z domyślną gałęzią. Równoważne łatki mogą mieć różne commity.
workspaces-include-squash-and-rebase-merged-changes = Dołącz zmiany scalone przez squash i rebase
workspaces-enter-the-age-in-whole-days = Wprowadź wiek w pełnych dniach.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } z { $total } kwalifikującego się oddziału
        [few] { $shown } z { $total } kwalifikujących się oddziałów
        [many] { $shown } z { $total } kwalifikujących się oddziałów
       *[other] { $shown } z { $total } kwalifikujących się oddziałów
    }

workspaces-select-all-branches = Wybierz wszystkie oddziały

workspaces-show-excluded =
    { $action ->
        [hide] Ukryj wykluczone ({ $count })
       *[show] Pokaż wyłączone ({ $count })
    }

workspaces-default-branch = Domyślna gałąź
workspaces-checked-out-at = Wymeldowanie o godzinie { $worktree }
workspaces-loading = Ładowanie…
workspaces-no-branches-match-the-current-filters = Żadne gałęzie nie pasują do bieżących filtrów
workspaces-equivalent-patch = równoważna łatka
workspaces-not-merged-2 = nie scalone
workspaces-upstream-branch-gone = { $upstream } (zniknięty)
workspaces-none = Brak
workspaces-upstream = Upstream
workspaces-delete-remote-option = Zdalne
workspaces-also-delete-remote-branch = Usuń również zdalny oddział { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Usuń { $count } gałąź
        [few] Usuń { $count } gałęzie
        [many] Usuń { $count } gałęzi
       *[other] Usuń { $count } gałęzi
    }

workspaces-clean-up-local-branches = Oczyść lokalne oddziały
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Włącz
workspaces-update = Aktualizacja
workspaces-turn-off = Wyłącz
workspaces-only-files-matching-these-patterns-stay = Tylko pliki pasujące do tych wzorców pozostają w folderze roboczym (jeden na linię, styl .gitignore), a wszystko inne jest nadal w repozytorium.
workspaces-favorites = Ulubione
workspaces-open = Otwórz
workspaces-recent = Ostatnie
workspaces-search-repositories = Szukaj repozytoriów
workspaces-scan-folder = Skanuj folder
workspaces-choose-a-folder-to-scan-for = Wybierz folder do skanowania w poszukiwaniu repozytoriów Git
workspaces-read-the-working-copy-and-branch = Przeczytaj kopię roboczą i status gałęzi ponownie
workspaces-refresh-status = Odśwież status
workspaces-fetch-all = Pobierz wszystko
workspaces-fetch-all-repositories = Pobierz wszystkie repozytoria
workspaces-pull-all = Pobierz wszystko
workspaces-pull-all-repositories = Pobierz wszystkie repozytoria
workspaces-location = Lokalizacja
workspaces-repository = Repozytorium
workspaces-resize-column = Zmień rozmiar kolumny { $title }
workspaces-branch = Gałąź
workspaces-remove-all = Usuń wszystkie
workspaces-fetch = Pobierz { $count }

workspaces-open-repositories =
    { $count ->
        [one] Otwórz { $count } repozytorium
        [few] Otwórz { $count } repozytoria
        [many] Otwórz { $count } repozytoriów
       *[other] Otwórz { $count } repozytoriów
    }

workspaces-no-results-found = Nie znaleziono wyników
workspaces-none-yet = Jeszcze nic
workspaces-git-operation-running = Uruchomiona operacja Git
workspaces-add-repository-to-favorites = Dodaj repozytorium do ulubionych
workspaces-remove-repository-from-favorites = Usuń repozytorium z ulubionych
workspaces-worktree-of = Drzewo robocze { $repository }
workspaces-fetch-repository = Pobierz repozytorium
workspaces-open-in-file-manager = Otwórz w Menedżerze plików
workspaces-pull-repository = Pobierz repozytorium
workspaces-remove-repository = Usuń repozytorium
workspaces-checked = Sprawdzono { $age }
workspaces-checking = Sprawdzanie…
workspaces-the-repository-is-unavailable = Repozytorium jest niedostępne.
workspaces-conflicts = Konflikty
workspaces-clean = Bez zmian

workspaces-change-count =
    { $count ->
        [one] { $count } zmiana
        [few] { $count } zmiany
        [many] { $count } zmian
       *[other] { $count } zmian
    }

workspaces-repository-management = Zarządzanie repozytoriami
workspaces-no-repositories-to-fetch = Brak repozytoriów do pobrania
workspaces-no-repositories-to-pull = Brak repozytoriów do scalenia
workspaces-wait-for-the-repositories-being-pulled = Poczekaj na zakończenie pobierania lub pobierania repozytoriów
workspaces-wait-for-the-current-repository-operation = Poczekaj na zakończenie bieżącej operacji repozytorium przed pobraniem lub wyciągnięciem tego wyboru

workspaces-bulk-progress =
    { $action ->
        [pull] Pobieranie repozytoriów ({ $done } z { $total } zakończonych)…
       *[fetch] Pobieranie repozytoriów ({ $done } z { $total } zakończonych)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. Folder nie zawiera już repozytorium obszaru roboczego.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pobrano { $done } z { $total } repozytorium
                        [few] Pobrano { $done } z { $total } repozytoriów
                        [many] Pobrano { $done } z { $total } repozytoriów
                       *[other] Pobrano { $done } z { $total } repozytoriów
                    }
               *[fetch]
                    { $total ->
                        [one] Pobrano { $done } z { $total } repozytorium
                        [few] Pobrano { $done } z { $total } repozytoriów
                        [many] Pobrano { $done } z { $total } repozytoriów
                       *[other] Pobrano { $done } z { $total } repozytoriów
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pobrano { $done } z { $total } repozytorium; { $failed } nie powiodło się
                        [few] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                        [many] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                       *[other] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                    }
               *[fetch]
                    { $total ->
                        [one] Pobrano { $done } z { $total } repozytorium; { $failed } nie powiodło się
                        [few] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                        [many] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                       *[other] Pobrano { $done } z { $total } repozytoriów; { $failed } nie powiodło się
                    }
            }
    }

workspaces-all-repositories = Wszystkie repozytoria
workspaces-all-operations = Wszystkie operacje
workspaces-any-result = Dowolny wynik
workspaces-copy-summary = Kopiuj podsumowanie
workspaces-copy-the-time-operation-and-result = Kopiuje czas, operację i wynik dla każdego pasującego wpisu, pominięto polecenia, wyjście i ścieżki repozytorium.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } z { $count } wpisu
        [few] { $shown } z { $count } wpisów
        [many] { $shown } z { $count } wpisów
       *[other] { $shown } z { $count } wpisów
    }

workspaces-no-activity-matches-these-filters = Brak aktywności odpowiadających tym filtrom.
workspaces-no-git-activity-yet = Brak aktywności Git jeszcze.
workspaces-command-duration = Czas trwania polecenia
workspaces-command-took-at-least-2-seconds = Polecenie zajęło co najmniej 2 sekundy
workspaces-open-conflict = Otwórz konflikt
workspaces-review-stash = Recenzja gry Stash
workspaces-activity-log = Dziennik aktywności
workspaces-plan-main-window = Okno główne i codzienne Git
workspaces-stage-1 = Etap 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Zakładki, pasek narzędzi, panele, graf commitów · Stage, commit, amend, discard · Gałąź, tagi, stashes · Fetch, pull, push · Undo / redo, wyszukiwanie, log aktywności
workspaces-plan-deeper-graph-and-diffs = Głębszy graf i diffy
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inline / split diffy, staging linii, edytuj i zapisz · Historia plików i blame · Więcej kolumn grafu, gałęzie solo / ukryj · Porównaj commity, załaduj więcej historii, różnice obrazów
workspaces-stage-2 = Etap 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktywny rebase · Narzędzie do rozwiązywania konfliktów scalania · Zmień słowa, squash, usuń
workspaces-rewriting-history-and-conflicts = Przepisywanie historii i konfliktów
workspaces-stage-3 = Etap 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remoty, worktrees, submoduły · Gitflow, LFS · Manager uwierzytelnień, SSH, GPG · Kolejka zadań z postępem
workspaces-repository-management-and-accounts = Zarządzanie repozytorium i konta
workspaces-stage-4 = Etap 4
workspaces-command-palette-built-in-terminal-workspaces = Paleta poleceń · Wbudowany terminal · Przestrzenie robocze, profile, preferencje · Motywy
workspaces-productivity = Produktywność
workspaces-stage-5 = Etap 5
workspaces-online-services-ai-and-shipping = Usługi online, sztuczna inteligencja i wysyłka
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, issues, Launchpad · Poprawki w chmurze, zespoły · Pomocnicy AI, widok Agentów · Instalatory i aktualizacje
workspaces-stage-6 = Etap 6
workspaces-gitcraft-feature-plan = Plan funkcji GitCraft
workspaces-plan-done = Gotowe
workspaces-plan-in-progress = W toku
workspaces-plan-planned = Planowane
workspaces-workspace-heading = OBSZAR ROBOCZY
workspaces-repositories-shown = { $shown } z { $total } wyświetleń
workspaces-workspaces = Obszary robocze
workspaces-workspace = Obszar roboczy
workspaces-deleted-the-workspace = Usunięto drzewo robocze
workspaces-workspaces-heading = Obszary robocze
workspaces-new-workspace = Nowa przestrzeń robocza
workspaces-import = Import
workspaces-editor-workspace-file = Plik przestrzeni roboczej edytora…
workspaces-gitcraft-workspace-file = Plik przestrzeni roboczej GitCraft…
workspaces-all-workspaces = ← Wszystkie przestrzenie robocze
workspaces-choose-a-code-workspace-file = Wybierz plik .code-workspace
workspaces-editor-workspace = Przestrzeń robocza edytora
workspaces-created-the-workspace = Stworzono przestrzeń roboczą { $name }
workspaces-search-workspaces = Wyszukaj przestrzenie robocze
workspaces-no-workspaces-yet-create-one-to = Brak jeszcze obszarów roboczych. Utwórz jeden, aby zgrupować repozytoria.
workspaces-no-workspaces-match-this-search = Nie ma obszarów roboczych pasujących do tego wyszukiwania.

workspaces-repository-count =
    { $count ->
        [one] { $count } repozytorium
        [few] { $count } repozytoria
        [many] { $count } repozytoriów
       *[other] { $count } repozytoriów
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repozytorium · brakuje { $missing }
        [few] { $count } repozytoria · brakuje { $missing }
        [many] { $count } repozytoriów · brakuje { $missing }
       *[other] { $count } repozytoriów · brakuje { $missing }
    }

workspaces-delete-workspace = Usuń przestrzeń roboczą
workspaces-export-workspace = Eksportuj przestrzeń roboczą
workspaces-edit-workspace = Edytuj przestrzeń roboczą
workspaces-edit-the-workspace-name-and = Zmień nazwę i kolor przestrzeni roboczej
workspaces-save-changes = Zapisz zmiany
workspaces-concurrent-edit = W innym oknie zmieniono profil lub listę obszarów roboczych. Sprawdź bieżący obszar roboczy i spróbuj ponownie.
workspaces-updated-the-workspace = Zaktualizowano przestrzeń roboczą { $name }
workspaces-this-workspace = Zaloguj się do tego workspace'a
workspaces-delete-the-workspace = Usuń obszar roboczy { $name }?
workspaces-its-repositories-stay-on-disk-only = Jego repozytoria pozostają na dysku. Tylko przestrzeń robocza jest usuwana.
workspaces-cancel = Anuluj
workspaces-select-a-workspace-to-see-its = Wybierz obszar roboczy, aby zobaczyć jego repozytoria i działania.
workspaces-workspace-name = Nazwa obszaru roboczego
workspaces-open-or-clone-some-repositories-first = Otwórz lub sklonuj najpierw niektóre repozytoria lub dodaj je z pulpitu nawigacyjnego obszaru roboczego.
workspaces-repositories = Repozytoria
workspaces-clear = Wyczyść
workspaces-select-all = Zaznacz wszystko
workspaces-create-workspace = Utwórz przestrzeń roboczą
