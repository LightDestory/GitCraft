graph-filter-branches-and-tags = Filtrera grenar och taggar
graph-no-matching-branches-or-tags = Inga matchande grenar eller taggar.
graph-check-out = Checka ut
graph-check-out-detached = Checka ut med frikopplad HEAD
graph-check-out-2 = Checka ut { $name }
graph-preset-name = Förinställt namn
graph-save-graph-preset = Spara grafförinställning
graph-save-preset = Spara förinställning
graph-a-graph-preset-already-uses-that = En diagramförinställning använder redan det namnet.
graph-the-checked-out-commit-is-outside = Den utcheckade commiten är utanför den inlästa historien.
graph-go-to-checked-out-commit = Gå till utcheckad commit

graph-column-width =
    { $column ->
        [refs] Kolumnbredd för gren/tagg
        [graph] Diagramkolumnbredd
        [message] Kolumnbredd för commitbeskrivning
        [author] Författarkolumnbredd
        [date] Kolumnbredd för datum/tid för commit
        [sha] Sha kolumnbredd
       *[changes] Ändra kolumnbredd
    }

graph-drag-or-use-the-left-and = Dra, eller använd Piltangenterna Vänster och Höger för att ändra storlek. Dubbelklicka eller tryck Delete för att återställa.
graph-column-branch-tag = GREN / TAGG
graph-go-to-the-pinned-branch = Gå till den fästa grenen
graph-column-commit-message = Incheckningsmeddelande
graph-column-settings = Kolumninställningar för filer
graph-columns = Kolumner
graph-author = Författare
graph-branch-tag = Gren / Tagg
graph-changes = Ändringar
graph-commit-date-time = Incheckningsdatum / Tid
graph-commit-description = Beskrivning av commit
graph-graph = Graf
graph-sha = Sha
graph-reset-column-widths = Återställ kolumnbredd
graph-reset-columns-to-default-layout = Återställ kolumner till standardlayout
graph-reset-columns-to-compact-layout = Återställ kolumner till kompaktlayout
graph-customize-this-repository = Anpassa detta arkiv
graph-smart-branch-visibility-2 = Smart filialsynlighet
graph-save-current-layout = Spara aktuell layout…
graph-use-profile-defaults = Använd profilstandarder
graph-repository-graph-presets = Repositorygrafinställningar
graph-lazy-load-commits = Ladda in incheckningar lat (Lazy Load) i grafen
graph-show-commit-description-in-graph = Visa commit beskrivning i graf
graph-hidden-branches-tags = Dolda grenar / Taggar
graph-show = Visa { $name }
graph-show-all = Visa alla modeller
graph-column-author = Författare
graph-column-commit-date-time = INCHECKNINGSDATUM / TID
graph-column-sha = SHA
graph-column-changes = ÄNDRINGAR
graph-clear-filters = Rensa filter
graph-edit = Redigera
graph-committer-dates-through-utc = Datum för commit { $from } till { $through } UTC
graph-committer-date-from-utc = Datum från { $from } UTC
graph-committer-date-through-utc = Kommitterdatum till och med { $through } UTC
graph-filtered-history = Filtrerad historik
graph-filtered-history-2 = Filtrerad historik· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } gren: { $names }
       *[other] Soloing { $count } filialer: { $names }
    }

graph-stop-soloing = Stoppa ensamarbete
graph-first-bad-commit = Första dåliga commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect pågår · { $count } markerade · testar { $sha }
graph-reset-bisect = Avsluta bisect
graph-no-commits-yet-make-the-first = Inga commits ännu — gör den första till höger.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Det gick inte att läsa in historiken.
graph-load-more-commits = Ladda fler commits
graph-loading-more-commits = Läser in fler commits…
graph-browse-branches-and-tags-on-this = Bläddra bland grenar och taggar på denna commit
graph-search-branches-and-tags-on-this = Sök i grenar och taggar på denna commit
graph-remote-branch = Distansgren: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } oincheckad ändring i arbetsträdet vid { $path }. Klicka för att öppna den.
       *[other] { $count } oincheckade ändringar i arbetsträdet vid { $path }. Klicka för att öppna den.
    }

graph-file-count =
    { $count ->
        [one] { $count } fil
       *[other] { $count } filer
    }

graph-search-commits-by-message-author-or = Sök commits efter meddelande, författare eller sha
graph-previous-shift-enter = Föregående (Shift+Enter)
graph-next-enter = Gå till nästa (Enter)
graph-close-esc = Stäng (Esc)
graph-history-filters = Historikfilter

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } match laddad
               *[other] { $count } matchningar laddade
            }
       *[all]
            { $count ->
                [one] { $count } träff
               *[other] { $count } matchningar
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } av { $count } laddade träffar
       *[all] { $position } av { $count } träffar
    }

graph-searching-older-commits = Söka i äldre commits…
graph-search-older-commits = Sök äldre commits
graph-could-not-load-older-commits = Kunde inte läsa in äldre commits

graph-pull-request =
    { "" }
    Pull-förfrågan #{ $number }

graph-tag = Tagg
graph-remote-branch-2 = Fjärrförgrening
graph-current-branch = Aktuell gren
graph-local-branch = Lokala filialen
graph-upstream-is-missing-locally-fetch-with = Uppströms { $upstream } saknas lokalt. Hämta med pruning eller sätt ett nytt uppströms.
graph-no-upstream-branch-configured = Ingen uppströmsgren konfigurerad.
graph-up-to-date-with-upstream = Uppdaterad med den lokala referensen för { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } incheckning före den lokala referensen för { $upstream }.
       *[other] { $count } incheckningar före den lokala referensen för { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit bakom den lokala referensen för { $upstream }.
       *[other] { $count } commits bakom den lokala referensen för { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } framför och { $behind } bakom den lokala referensen för { $upstream }.
graph-merging-into = Slå ihop { $incoming } till { $current }
graph-rebasing-onto = Omplacering { $incoming } till { $current }
graph-merge-in-progress = Slå ihop pågår
graph-rebase-in-progress = Rebase pågår

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick pågår
        [reverting] Revert pågår
        [applying-mailbox] Patchimport pågår
       *[other] Git-operation pågår
    }

graph-with-merge-conflicts = { $status } — sammanslagningskonflikter upptäckta
graph-abort-merge = Avbryt sammanslagning

graph-abort-operation =
    { $operation ->
        [cherry-pick] Avbryt Cherry-pick
        [revert] Avbryt Revert
        [am] Avbryt Patchimport
       *[other] Avbryt Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Fortsätt Cherry-pick
        [revert] Fortsätt Revert
        [am] Fortsätt Patchimport
       *[other] Fortsätt Rebase
    }

graph-recovery = Återställning
graph-skip-commit = Hoppa över Incheckning
graph-git-could-not-verify-the-merge = Git kunde inte verifiera sammanslagningen. Uppdatera förrådet och försök igen.
graph-git-could-not-verify-the-operation = Git kunde inte verifiera åtgärden. Uppdatera lagringsplatsen och försök igen.
graph-git-will-try-to-restore-the = Git försöker återställa indexet och arbetsträdet från innan sammanfogningen. Granska Arbetsändringar därefter, särskilt om sammanfogningen började med lokala ändringar.
graph-git-will-return-the-branch-to = Git kommer att återställa grenen till dess pre-rebase spets. Ändringar gjorda under rebasen kan gå förlorade. Granska Arbetsändringar efteråt för eventuella återapplicerade autostash.
graph-git-will-stop-this-operation-and = Git kommer att stoppa denna operation och försöka återställa sitt ursprungliga tillstånd, men konfliktlösningar som gjorts under operationen kan gå förlorade.
graph-the-git-operation-changed-review-the = Git-åtgärden ändrades. Granska det aktuella läget innan du avbryter.
