graph-filter-branches-and-tags = Filtern von Zweigen und Tags
graph-no-matching-branches-or-tags = Keine passenden Zweige oder Tags.
graph-check-out = Auschecken
graph-check-out-detached = Check Out freistehend
graph-check-out-2 = { $name } auschecken
graph-preset-name = Name der Voreinstellung
graph-save-graph-preset = Graphen-Preset speichern
graph-save-preset = Präzesse speichern
graph-a-graph-preset-already-uses-that = Ein Diagramm-Preset verwendet diesen Namen bereits.
graph-the-checked-out-commit-is-outside = Der ausgecheckte Commit befindet sich außerhalb der geladenen Historie.
graph-go-to-checked-out-commit = Gehe zu Checked-out Commit

graph-column-width =
    { $column ->
        [refs] Spaltenbreite Branch / Tag
        [graph] Graphspaltenbreite
        [message] Spaltenbreite Commit-Beschreibung
        [author] Autorenspaltenbreite
        [date] Spaltenbreite Commit-Datum / Uhrzeit
        [sha] Breite der Sha-Spalte
       *[changes] Breite der Änderungen-Spalte
    }

graph-drag-or-use-the-left-and = Ziehen Sie oder verwenden Sie die Pfeiltasten Links und Rechts, um die Größe anzupassen. Doppelklicken oder Drücken Sie Delete, um zurückzusetzen.
graph-column-branch-tag = BRANCH / TAG
graph-go-to-the-pinned-branch = Zum angepinnten Zweig gehen
graph-column-commit-message = Commit-Nachricht
graph-column-settings = Spalteneinstellungen
graph-columns = Spalten
graph-author = Autor
graph-branch-tag = Branch / Tag
graph-changes = Änderungen
graph-commit-date-time = Datum/Uhrzeit des Commits
graph-commit-description = Commit-Beschreibung
graph-graph = Graph
graph-sha = Sha
graph-reset-column-widths = Spaltenbreiten zurücksetzen
graph-reset-columns-to-default-layout = Spalten auf Standardlayout zurücksetzen
graph-reset-columns-to-compact-layout = Spalten auf kompaktes Layout zurücksetzen
graph-customize-this-repository = Dieses Repository anpassen
graph-smart-branch-visibility-2 = Smart Branch Sichtbarkeit
graph-save-current-layout = Aktuelles Layout speichern…
graph-use-profile-defaults = Profilstandarde verwenden
graph-repository-graph-presets = Repository-Graph-Voreinstellungen
graph-lazy-load-commits = Lazy Load-Commits im Graph
graph-show-commit-description-in-graph = Commit-Beschreibung im Graphen anzeigen
graph-hidden-branches-tags = Versteckte Zweige / Tags
graph-show = { $name } anzeigen
graph-show-all = Alle anzeigen »
graph-column-author = Autor
graph-column-commit-date-time = Commit-Datum / -Uhrzeit
graph-column-sha = SHA
graph-column-changes = ÄNDERUNGEN
graph-clear-filters = Filter löschen
graph-edit = Bearbeiten
graph-committer-dates-through-utc = Committer-Daten { $from } bis { $through } UTC
graph-committer-date-from-utc = Committer-Datum ab { $from } UTC
graph-committer-date-through-utc = Committer-Datum bis { $through } UTC
graph-filtered-history = Gefilterte Historie
graph-filtered-history-2 = Filtered History· { $detail }

graph-soloing-branches =
    { $count ->
        [one] { $count } Branch isolieren: { $names }
       *[other] { $count } Branches auswählen: { $names }
    }

graph-stop-soloing = Stopp das Soloing
graph-first-bad-commit = Erster schlechter Commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect in Arbeit · { $count } markiert · Testen { $sha }
graph-reset-bisect = Bisect beenden
graph-no-commits-yet-make-the-first = Noch keine Commits — mach den ersten auf der rechten Seite.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Die Historie konnte nicht geladen werden.
graph-load-more-commits = Mehr Commits laden
graph-loading-more-commits = Mehr Commits laden…
graph-browse-branches-and-tags-on-this = Branches und Tags auf diesem Commit durchsuchen
graph-search-branches-and-tags-on-this = Branches und Tags in diesem Commit durchsuchen
graph-remote-branch = Remote-Branch: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } nicht committede Änderung im Arbeitsverzeichnis an { $path }. Klicken Sie, um es zu öffnen.
       *[other] { $count } nicht committede Änderungen im Arbeitsverzeichnis an { $path }. Klicken Sie, um es zu öffnen.
    }

graph-file-count =
    { $count ->
        [one] { $count } Datei
       *[other] { $count } Dateien
    }

graph-search-commits-by-message-author-or = Suche nach Commits nach Nachricht, Autor oder sha
graph-previous-shift-enter = Vorherige (Shift+Enter)
graph-next-enter = Weiter (Enter)
graph-close-esc = Schließen (Esc)
graph-history-filters = Historiefilter

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } Übereinstimmung geladen
               *[other] { $count } Übereinstimmungen geladen
            }
       *[all]
            { $count ->
                [one] { $count } Übereinstimmung
               *[other] { $count } Übereinstimmungen
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } von { $count } geladenen Treffern
       *[all] { $position } von { $count } Treffern
    }

graph-searching-older-commits = Suche nach älteren Commits…
graph-search-older-commits = Ältere Commits durchsuchen
graph-could-not-load-older-commits = Ältere Commits konnten nicht geladen werden

graph-pull-request =
    { "" }
    Pull-Anfrage #{ $number }

graph-tag = Tag
graph-remote-branch-2 = Remote-Branch
graph-current-branch = Aktueller Branch
graph-local-branch = Lokaler Branch
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } fehlt lokal. Mit Pruning Fetch oder neuen Upstream setzen.
graph-no-upstream-branch-configured = Kein Upstream-Zweig konfiguriert.
graph-up-to-date-with-upstream = Auf dem lokalen Ref für { $upstream } aktuell.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } Commit voraus vom lokalen Ref für { $upstream }.
       *[other] { $count } Commits voraus vom lokalen Ref für { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } Commit hinter der lokalen Referenz für { $upstream }.
       *[other] { $count } Commits hinter der lokalen Referenz für { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } voraus und { $behind } hinter dem lokalen Ref für { $upstream }.
graph-merging-into = Zusammenführung von { $incoming } in { $current }
graph-rebasing-onto = Umstellung von { $incoming } auf { $current }
graph-merge-in-progress = Merge im Gange
graph-rebase-in-progress = Rebase in Bearbeitung

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-Pick im Gange
        [reverting] Revert im Gange
        [applying-mailbox] Patch-Import im Gange
       *[other] Git-Operation läuft
    }

graph-with-merge-conflicts = { $status } — Zusammenführungskonflikte erkannt
graph-abort-merge = Merge abbrechen

graph-abort-operation =
    { $operation ->
        [cherry-pick] Cherry-Pick abbrechen
        [revert] Revert abbrechen
        [am] Patch-Import abbrechen
       *[other] Rebase abbrechen
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Cherry-pick fortsetzen
        [revert] Revert fortsetzen
        [am] Patch Import fortsetzen
       *[other] Rebase fortsetzen
    }

graph-recovery = Wiederherstellung
graph-skip-commit = Commit überspringen
graph-git-could-not-verify-the-merge = Git konnte den Merge nicht überprüfen. Aktualisieren Sie das Repository und versuchen Sie es erneut.
graph-git-could-not-verify-the-operation = Git konnte den Vorgang nicht überprüfen. Aktualisieren Sie das Repository und versuchen Sie es erneut.
graph-git-will-try-to-restore-the = Git wird versuchen, den Index und den Arbeitsbaum vor dem Merge wiederherzustellen, überprüfe danach die Arbeitsänderungen, besonders wenn der Merge mit lokalen Änderungen begonnen hat.
graph-git-will-return-the-branch-to = Git gibt den Branch auf seinen Zustand vor dem Rebase zurück. Änderungen, die während des Rebase durchgeführt wurden, können verloren gehen. Überprüfen Sie danach die Arbeitsänderungen auf wieder angewendete Autostashes.
graph-git-will-stop-this-operation-and = Git wird diese Operation stoppen und versuchen, den Ausgangszustand wiederherzustellen, wobei Konfliktlösungen, die während der Operation gemacht wurden, verloren gehen können.
graph-the-git-operation-changed-review-the = Der Git-Vorgang wurde geändert. Überprüfen Sie den aktuellen Status, bevor Sie abbrechen.
