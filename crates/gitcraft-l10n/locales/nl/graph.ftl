graph-filter-branches-and-tags = Filter takken en tags
graph-no-matching-branches-or-tags = Geen overeenkomende takken of tags.
graph-check-out = Uitchecken
graph-check-out-detached = Check out Vrijstaand
graph-check-out-2 = { $name } uitchecken
graph-preset-name = Naam van voorinstelling
graph-save-graph-preset = Grafiekvoorinstelling opslaan
graph-save-preset = Voorinstelling opslaan
graph-a-graph-preset-already-uses-that = Een grafiekvoorinstelling gebruikt al die naam.
graph-the-checked-out-commit-is-outside = De uitgecheckte commit bevindt zich buiten de geladen geschiedenis.
graph-go-to-checked-out-commit = Ga naar Uitgecheckt Commit

graph-column-width =
    { $column ->
        [refs] Branch / Tag kolombreedte
        [graph] Grafiekkolombreedte
        [message] Commit Beschrijving kolombreedte
        [author] Auteur kolombreedte
        [date] Commit Datum / Tijd kolom breedte
        [sha] Sha kolombreedte
       *[changes] Wijzigt de kolombreedte
    }

graph-drag-or-use-the-left-and = Sleep, of gebruik de linker- en rechterpijltjestoetsen, om te vergroten. Dubbelklikken of op Delete drukken om te resetten.
graph-column-branch-tag = BRANCH / TAG
graph-go-to-the-pinned-branch = Ga naar de vastgemaakte tak
graph-column-commit-message = Commitbericht
graph-column-settings = Kolominstellingen wijzigen
graph-columns = Kolommen
graph-author = Auteur
graph-branch-tag = Branch / Tag
graph-changes = Veranderingen
graph-commit-date-time = Commit Datum / Tijd
graph-commit-description = Beschrijving van commit
graph-graph = Grafiek
graph-sha = Sha
graph-reset-column-widths = Kolombreedtes opnieuw instellen
graph-reset-columns-to-default-layout = Kolommen opnieuw instellen op de standaardindeling
graph-reset-columns-to-compact-layout = Kolommen opnieuw instellen op compacte indeling
graph-customize-this-repository = Deze repository aanpassen
graph-smart-branch-visibility-2 = Slimme zichtbaarheid van filialen
graph-save-current-layout = Huidige lay-out opslaan…
graph-use-profile-defaults = Gebruik profielstandaarden
graph-repository-graph-presets = Voorinstellingen voor opslagplaatsgrafiek
graph-lazy-load-commits = Lazy Load commits in grafiek
graph-show-commit-description-in-graph = Toon commit beschrijving in grafiek
graph-hidden-branches-tags = Verborgen takken / Tags
graph-show = Toon { $name }
graph-show-all = Alles weergeven
graph-column-author = Auteur
graph-column-commit-date-time = Commit datum / tijd
graph-column-sha = SHA
graph-column-changes = Veranderingen
graph-clear-filters = Filters wissen
graph-edit = Bewerken
graph-committer-dates-through-utc = Committer data { $from } tot { $through } UTC
graph-committer-date-from-utc = Committer datum vanaf { $from } UTC
graph-committer-date-through-utc = Committer datum tot { $through } UTC
graph-filtered-history = Gefilterde geschiedenis
graph-filtered-history-2 = Gefilterde geschiedenis · { $detail }

graph-soloing-branches =
    { $count ->
        [one] Alleen { $count } branch tonen: { $names }
       *[other] { $count } branches isoleren: { $names }
    }

graph-stop-soloing = Solo stoppen
graph-first-bad-commit = Eerste slechte commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect in uitvoering · { $count } gemarkeerd · testen { $sha }
graph-reset-bisect = Bisect beëindigen
graph-no-commits-yet-make-the-first = Nog geen commits — maak de eerste aan de rechterkant.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Geschiedenis kon niet worden geladen. Probeer opnieuw
graph-load-more-commits = Meer commits laden
graph-loading-more-commits = Meer commits laden…
graph-browse-branches-and-tags-on-this = Blader door branches en tags op deze commit
graph-search-branches-and-tags-on-this = Zoek branches en tags op deze commit
graph-remote-branch = Filiaal op afstand: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } niet-gecommitteerde wijziging in de werkboom op { $path }. Klik om deze te openen.
       *[other] { $count } niet-gecommitteerde wijzigingen in de werkboom op { $path }. Klik om deze te openen.
    }

graph-file-count =
    { $count ->
        [one] { $count } bestand
       *[other] { $count } bestanden
    }

graph-search-commits-by-message-author-or = Zoek commits op bericht, auteur of sha
graph-previous-shift-enter = Vorige (Shift+Enter)
graph-next-enter = Volgende (Enter)
graph-close-esc = Sluiten (Esc)
graph-history-filters = Geschiedenis filters

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } geladen match
               *[other] { $count } geladen wedstrijden
            }
       *[all]
            { $count ->
                [one] { $count } wedstrijd
               *[other] { $count } wedstrijden
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } van { $count } geladen overeenkomsten
       *[all] { $position } van { $count } resultaten
    }

graph-searching-older-commits = Oudere commits doorzoeken…
graph-search-older-commits = Zoek oudere commits
graph-could-not-load-older-commits = Kon oudere commits niet laden

graph-pull-request =
    { "" }
    Pull verzoek #{ $number }

graph-tag = Tag
graph-remote-branch-2 = Externe tak op afstand
graph-current-branch = Huidige tak
graph-local-branch = Lokale vestiging
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } ontbreekt lokaal. Fetch met pruning of stel een nieuwe upstream in.
graph-no-upstream-branch-configured = Geen upstream branch geconfigureerd.
graph-up-to-date-with-upstream = Up-to-date met de lokale ref voor { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit voor de lokale ref voor { $upstream }.
       *[other] { $count } commits voor de lokale referentie voor { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit achter de lokale ref voor { $upstream }.
       *[other] { $count } commits achter de lokale ref voor { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } voor en { $behind } achter de lokale ref voor { $upstream }.
graph-merging-into = Samenvoegen van { $incoming } naar { $current }
graph-rebasing-onto = { $incoming } op { $current } omzetten
graph-merge-in-progress = Samenvoegen in uitvoering
graph-rebase-in-progress = Rebase in uitvoering

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick in uitvoering
        [reverting] Revert in uitvoering
        [applying-mailbox] Patch import in uitvoering
       *[other] Git-operatie bezig
    }

graph-with-merge-conflicts = { $status } — samenvoegconflicten gedetecteerd
graph-abort-merge = Samenvoegen afbreken

graph-abort-operation =
    { $operation ->
        [cherry-pick] Cherry-pick annuleren
        [revert] Revert annuleren
        [am] Patch import annuleren
       *[other] Rebase annuleren
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Cherry-pick voortzetten
        [revert] Revert voortzetten
        [am] Patch import voortzetten
       *[other] Rebase voortzetten
    }

graph-recovery = Herstel
graph-skip-commit = Commit overslaan
graph-git-could-not-verify-the-merge = Git kon de samenvoeging niet verifiëren. Vernieuw de opslagplaats en probeer het opnieuw.
graph-git-could-not-verify-the-operation = Git kon de bewerking niet verifiëren. Vernieuw de opslagplaats en probeer het opnieuw.
graph-git-will-try-to-restore-the = Git zal proberen de index en de werkboom te herstellen van voor de merge, maar bekijk daarna de werkwijzigingen, vooral als de merge begon met lokale wijzigingen.
graph-git-will-return-the-branch-to = Git brengt de branch terug naar de tip vóór de rebase. Wijzigingen die tijdens de rebase zijn gemaakt, kunnen verloren gaan. Bekijk de Werkwijzigingen daarna voor eventuele hertoegepaste autostash.
graph-git-will-stop-this-operation-and = Git zal deze bewerking stoppen en proberen de begintoestand te herstellen, maar conflictoplossingen die tijdens de bewerking zijn gemaakt kunnen verloren gaan.
graph-the-git-operation-changed-review-the = De Git-bewerking is gewijzigd. Bekijk de huidige status voordat u afbreekt.
