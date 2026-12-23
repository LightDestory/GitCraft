panels-ai-notes = AI-Notizen ({ $count })
panels-local-branches = Lokale Branches
panels-remotes = Remotes
panels-worktrees = Arbeitsverzeichnisse
panels-stashes = Stashes
panels-patches = Patches
panels-pull-requests = Pull Requests
panels-issues = Issues
panels-teams-and-conflict-prevention = Teams und Konfliktprävention
panels-tags = Tags
panels-submodules = Submodule
panels-sidebar-sections = Seitenleistenabschnitte
panels-choose-which-sections-appear-and-set = Wählen Sie aus, welche Abschnitte angezeigt werden sollen und legen Sie deren Reihenfolge fest.

panels-move-section =
    { $direction ->
        [up] { $section } nach oben bewegen
       *[down] { $section } nach unten verschieben
    }

panels-reset-to-default = Zurücksetzen auf Standard
panels-done = Erledigt
panels-collapse-panel-ctrl-j = Bedienfeld einklappen (Ctrl+J)
panels-agents = Agenten
panels-list = Liste
panels-loading = Laden…
panels-viewing = Anzeigen
panels-customize-sidebar-sections = Seitenleistenabschnitte anpassen
panels-filter-ctrl-alt-f = Filtern (Ctrl + Alt + f)
panels-clean-up-local-branches = Lokale Zweige aufräumen
panels-local-heading = Lokal
panels-add-a-remote = Remote hinzufügen
panels-remote-heading = Remote
panels-fetch = Fetch { $remote }
panels-remote-details-for = Remote-Details für { $remote }
panels-open-remote = Remote öffnen: { $remote }
panels-hide-all-remote-branches = Alle { $remote } Branches ausblenden
panels-show-all-remote-branches = Alle { $remote } Branches anzeigen
panels-remove = Entfernen { $remote }
panels-add-a-new-worktree = Neues Worktree hinzufügen
panels-worktrees-heading = Arbeitsverzeichnisse
panels-main-worktree = Haupt-Worktree
panels-open-worktree = Worktree öffnen
panels-lock-worktree = Worktree sperren
panels-unlock-worktree = Worktree entsperren
panels-remove-worktree = Worktree entfernen
panels-remove-worktree-and-delete-branch = Worktree entfernen und Zweig löschen…
panels-gitflow-settings = Gitflow Einstellungen
panels-start-feature = Feature starten
panels-start-hotfix = Hotfix starten
panels-start-release = Release starten

panels-right-click-to-finish-gitflow =
    { $kind ->
        [feature] Rechtsklick, um diese Funktion abzuschließen
        [release] Rechtsklick, um diese Version abzuschließen
       *[hotfix] Rechtsklick, um diesen Hotfix abzuschließen
    }

panels-finish = { $branch } abschließen
panels-stop-tracking = Tracking beenden { $pattern }
panels-another-user = Ein anderer Benutzer
panels-you = Sie
panels-locked-by = Vom { $owner } gesperrt
panels-unlock = { $file } entsperren
panels-force-unlock = Erzwingen entsperren
panels-force-unlock-2 = Erzwingen entsperren
panels-force-unlock-this-file = Diese Datei erzwingen?
panels-remove-the-git-lfs-lock-on = Entfernen Sie die Git LFS Sperre auf { $file }?
panels-could-not-verify-git-lfs-locks = Git LFS-Sperren konnten nicht überprüft werden.
panels-no-patterns-tracked-yet-right-click = Noch keine Muster verfolgt. Rechtsklick auf eine Datei, um deren Typ mit LFS zu verfolgen.
panels-stashes-heading = Stashes
panels-patches-heading = PATCHES
panels-save-uncommitted-changes-as-a-patch = Speichern von nicht übertragenen Änderungen als Patch…
panels-apply-a-patch-file = Anwenden einer Patch-Datei…
panels-share-a-private-patch = Einen privaten Patch teilen…
panels-teams-heading = TEAMS
panels-checking-for-conflicts = Konflikte prüfen…
panels-conflict-prevention-is-off-for-this = Konfliktvermeidung ist für dieses Repository deaktiviert.
panels-merge-target = Merge-Ziel { $target }
panels-last-checked = Zuletzt geprüft  { $time }
panels-no-conflicts-in-the-committed-changes = Keine Konflikte in den übertragenen Änderungen.
panels-potential-conflicts-in-committed-changes-pick = Mögliche Konflikte in übertragenen Änderungen. Wählen Sie eine Datei aus, um beide Tipps zu vergleichen.
panels-compare = Vergleichen
panels-compare-with = Vergleiche { $file } mit { $target }
panels-compare-2 = Vergleichen { $file }
panels-tags-heading = Tags
panels-add-submodule = Submodul hinzufügen
panels-submodules-heading = Submodule
panels-this-submodule-is-in-sync-with = Dieses Submodul ist mit Ihrem Repository synchronisiert.
panels-this-submodule-is-out-of-sync = Dieses Submodul ist nicht mit Ihrem Repository synchronisiert.
panels-your-submodule-directory-has-not-been = Ihr Submodulverzeichnis wurde nicht initialisiert.
panels-this-submodule-has-a-conflict = Dieses Submodul hat einen Konflikt.
panels-inspect-submodule = Submodul inspizieren
panels-open-submodule = Untermodul öffnen: { $path }
panels-initialize = { $path } initialisieren
panels-update = { $path } aktualisieren
panels-delete-this-submodule = Dieses Submodul löschen
panels-remove-2 = Entfernen
panels-remove-local-changes-must-be-committed = { $path } entfernen? Lokale Änderungen müssen zuerst committet, gestashed oder gesichert werden.
panels-remove-this-submodule = Dieses Submodul entfernen?
panels-upstream-gone = Upstream fehlt
panels-hide-in-the-graph = Im Graphen ausblenden
panels-show-in-the-graph = Im Graphen anzeigen
panels-the-upstream-branch-no-longer-exists = Der Upstream-Branch { $upstream } existiert lokal nicht mehr. Mit Pruning fetchen oder einen neuen Upstream festlegen.
panels-checked-out = Ausgecheckt
panels-double-click-to-open-its-worktree = Doppelklick zum Öffnen des Worktrees
panels-double-click-to-check-out-and = Doppelklicken, um den lokalen Zweig auszuchecken und schnell vorzuwärts zu bewegen, wenn er hinterherhinkt
panels-double-click-to-checkout = Doppelklicken Sie zum Checkout

panels-hide-all =
    { $what ->
        [local] Alle lokalen Branches ausblenden
        [remote] Alle Remotes ausblenden
       *[tag] Alle Tags ausblenden
    }

panels-show-all =
    { $what ->
        [local] Alle lokalen Branches anzeigen
        [remote] Alle Remotes anzeigen
       *[tag] Alle Tags anzeigen
    }

panels-local = Lokal
panels-remote = Remote
panels-pull-requests-2 = Pull Requests
panels-teams = Teams
panels-expand-panel-ctrl-j = Panel erweitern (Ctrl+J)
panels-focus-section = Focus { $section } Abschnitt
panels-restore-sidebar-sections = Seitenleistenabschnitte wiederherstellen
panels-no-matching-files = Keine passenden Dateien.
panels-this-folder-is-empty = Dieser Ordner ist leer.
panels-loading-files = Dateien laden…
panels-all-changes = Alle Änderungen anzeigen
panels-tracked-changes-only = Nur nachverfolgte Änderungen
panels-keep-staged-changes = Vorgemerkte Änderungen behalten
panels-untracked-files-only = Nur unversionierte Dateien
panels-include-staged-unstaged-and-untracked-files = Vorgemerkte, nicht vorgemerkte und nicht verfolgte Dateien einschließen.
panels-new-untracked-files-stay-in-the = Neue nicht verfolgte Dateien bleiben im Arbeitsordner.
panels-stash-changes-and-new-files-while = Stash Änderungen und neue Dateien, während vorgemerkte Änderungen erhalten bleiben.
panels-leave-tracked-edits-and-the-index = Belassen Sie nachverfolgte Änderungen und den Index an Ort und Stelle.

panels-a-file-with-staged-and-unstaged =
    { "" }
    Eine Datei mit vorgemerkten und nicht vorgemerkten Änderungen erscheint in beiden Zählungen.

panels-discard-summary =
    { $count ->
        [one] { $count } Datei betroffen
       *[other] { $count } Dateien betroffen
    }

    Vorgemerkt  { $staged }
    Nicht vorgemerkt  { $unstaged }
    Unversioniert  { $untracked }{ $overlap }

    Verwenden Sie „{ app-undo }“ oder die Sicherung der verworfenen Änderungen unter „Aktionen“, um die Dateien wiederherzustellen.

panels-resolve-the-files-to-keep-the = Löse die Dateien, um die wieder angewendeten Änderungen zu behalten.
panels-stash-pop-stopped-on-conflicts = Stash Pop auf Konflikte gestoppt
panels-stash-apply-stopped-on-conflicts = Stash-Anwendungen wurden bei Konflikten gestoppt
panels-resolve-the-files-on-the-new = Lösen Sie die Dateien auf dem neuen Zweig auf.
panels-stash-branch-stopped-on-conflicts = Stash-Zweig auf Konflikte gestoppt
panels-pull-completed-with-autostash-conflicts = Pull mit Autostash-Konflikten abgeschlossen
panels-the-upstream-changes-are-on-the = Die vorgelagerten Änderungen befinden sich im Zweig. Löse die lokalen Änderungen auf, die Git erneut angewendet hat.
panels-other-conflicts-remain = Andere Konflikte bleiben
panels-stash-conflicts-resolved = Stash-Konflikte gelöst

panels-recovery-summary =
    { $scope ->
        [stash] Stash-Pfade · { $unresolved } nicht aufgelöst · { $staged } vorgemerkt · { $unstaged } nicht vorgemerkt
       *[conflict] Konfliktpfade · { $unresolved } nicht aufgelöst · { $staged } vorgemerkt · { $unstaged } nicht vorgemerkt
    }

panels-retained-stash = Stash beibehalten · { $sha }· { $message }
panels-check-stashes-for-the-copy-git = Überprüfen Sie Stashes für die Git-Kopie, die nach dem Konflikt gespeichert wurde.
panels-the-original-stash-is-absent-from = Der ursprüngliche Stash fehlt in der aktuellen Stash-Liste.

panels-review-resolved-stash-paths =
    { $count ->
        [one] Überprüfen Sie { $count } aufgelösten Pfad und alle anderen erneut angewendeten Änderungen, bevor Sie den Stash übertragen oder löschen.
       *[other] Überprüfen Sie { $count } aufgelöste Pfade und alle anderen erneut angewendeten Änderungen, bevor Sie den Stash übertragen oder löschen.
    }

panels-review-stash = Stash überprüfen
panels-dismiss = Wegwerfen
panels-partially-staged = Teilweise vorgemerkt
panels-partially-staged-2 = { $path } (Teilweise vorgemerkt)

panels-partially-staged-this-file-has-staged =
    { "" }
    Teilweise vorgemerkt · Diese Datei hat vorgemerkte und nicht vorgemerkte Änderungen.

panels-collapse-all = Alle einklappen
panels-expand-all = Alle erweitern

panels-file-changes-in-working-directory =
    { $count ->
        [one] { $count } Dateiänderung im Arbeitsverzeichnis
       *[other] { $count } Dateiänderungen im Arbeitsverzeichnis
    }

panels-view-changes = Änderungen anzeigen
panels-back-to-history = Zurück zur Geschichte
panels-move-to-bottom = Nach unten verschieben
panels-move-to-right = Nach rechts bewegen
panels-recompose-with-ai = Recompose mit KI
panels-sorted-by-path-click-to-sort = Sortiert nach Pfad (Klicken Sie hier, um nach Status zu sortieren)
panels-sorted-by-status-click-to-sort = Nach Status sortiert (Klicken Sie hier, um nach Pfad zu sortieren)
panels-path = Pfad
panels-tree = Baum
panels-resolve-the-conflicts-or-abort-the = Lösen Sie die Konflikte oder brechen Sie den Vorgang ab, bevor Sie die Änderungen verwerfen.
panels-checking-discard = Überprüfen der zu verwerfenden Änderungen…
panels-review-discard = Verwerfen
panels-discard-all = Alles verwerfen
panels-discard-all-changes = Alle Änderungen verwerfen?
panels-cannot-preview-discard = Verwerfen nicht voransichtbar
panels-check-again = Noch einmal prüfen
panels-close = Schließen
panels-pulled-branch = Gepullter Branch
panels-stashed-local-changes = Lokale Änderungen gestashed
panels-current-changes = Aktuelle Änderungen
panels-stashed-changes = Änderungen im Stash
panels-discard-all-changes-2 = Alle Änderungen verwerfen

panels-file-changes-on-branch =
    { $count ->
        [one] { $count } Dateiänderung an
       *[other] { $count } Dateiänderungen am
    }

panels-compose-commits-with-ai = Compose-Commits mit KI
panels-conflicts-in-progress = Konflikte im Gange

panels-file-conflicts-were-found =
    { $count ->
        [one] Ein Dateikonflikt wurde gefunden
       *[other] Es wurden { $count } Dateikonflikte gefunden
    }

panels-conflicted-files = Konfliktdateien ({ $count })
panels-mark-all-resolved = Alle als gelöst markieren
panels-current = Aktuell
panels-incoming = Eingehend
panels-take-current = Aktuelle Version übernehmen ({ $branch })
panels-take-incoming = Eingehende Version übernehmen ({ $branch })
panels-open-in-the-merge-tool = Öffnen im Zusammenführungswerkzeug
panels-mark-resolved = Gelöst markieren
panels-filter-changed-files = Geänderte Dateien filtern
panels-clear = Löschen
panels-files-shown-of-total = { $label } ({ $shown } von { $total })
panels-unstaged-files = Nicht vorgemerkte Dateien
panels-stage-all-including-hidden = Alle Änderungen, einschließlich Dateien, die durch den Filter versteckt sind, vorgemerken.
panels-stage-all = Alle vormerken
panels-stage-all-changes = Alle vormerken
panels-no-unstaged-changes = Keine nicht vorgemerkten Änderungen
panels-no-unstaged-files-match-the-filter = Keine nicht vorgemerkten Dateien passen zum Filter
panels-working-directory-clean = Arbeitsverzeichnis sauber
panels-stage-file = Datei vormerken
panels-staged-files = Vorgemerkte Dateien
panels-unstage-all-including-hidden = Alle Änderungen, einschließlich Dateien, die durch den Filter versteckt sind, nicht vorgemerken.
panels-unstage-all = Alle abwählen
panels-unstage-all-changes = Alle abwählen
panels-unstage-file = Datei abwählen
panels-no-staged-files-match-the-filter = Keine vorgemerkten Dateien passen zum Filter
panels-commit = Commit
panels-patch = Patch
panels-stash = Stash
panels-amend-previous-commit-option = Vorherigen Commit ändern
panels-generate-a-commit-message-with-ai = Generieren einer Commit-Nachricht mit AI
panels-review-ai-context = Überprüfen Sie den AI-Kontext…
panels-could-not-generate-a-commit-message = Eine Commit-Meldung konnte nicht generiert werden. { $error }
panels-copy-error = Kopierfehler
panels-ai-settings = AI Einstellungen
panels-share-your-uncommitted-changes-as-a = Teilen Sie Ihre noch nicht committeten Änderungen als .patch-Datei, ohne einen Branch zu pushen. Nehmen Sie unversionierte Dateien zuerst in den Index auf. Jeder kann den Patch mit GitCraft oder git apply anwenden.
panels-stash-title = Stash-Titel
panels-name-the-stash-with-ai = Stash mit KI benennen
panels-commit-options = Optionen für Commit
panels-compose-with-ai = Mit KI komponieren
panels-split-your-changes-into-focused-commits = Teilen Sie Ihre Änderungen mit KI in fokussierte Commits auf
panels-explain-the-working-changes-with-ai = Erklären Sie die Arbeitsänderungen mit KI
panels-unavailable = Nicht verfügbar
panels-git-default-key = Git-Standardschlüssel
panels-off = Aus
panels-author = Autor · { $author }
panels-this-amend-keeps-as-the-author = Dieser Amend behält { $author } als Autor.
panels-signing = Signieren · { $signing }

panels-effective-git-signing-configuration-for-this =
    Effektive Git-Signaturkonfiguration für dieses Arbeitsverzeichnis
    { $signing }

panels-reading-git-identity = Git Identität lesen…
panels-push-after-committing = Push nach dem Commit
panels-co-authors = Co-Autoren:
panels-adds-a-co-authored-by-line = Fügt pro Person eine Co-authored-by-Zeile hinzu (mehrere Personen durch Kommas trennen)
panels-name-email = Name <email>,…
panels-skip-git-hooks = Git-Hooks überspringen
panels-add-a-signed-off-by-trailer = Fügen Sie einen Signed-off-by-Trailer mit Ihrer Git-Identität hinzu
panels-sign-off-dco = Bestätigung hinzufügen (DCO, Signed-off-by)
panels-amend-message-only = Nur Nachricht ändern
panels-staged-unstaged-stay = { $staged } vorgemerkt · { $unstaged } nicht vorgemerkt bleiben
panels-commit-includes-the-staged-changes-unstaged = Commit beinhaltet die vorgemerkten Änderungen. Nicht vorgemerkte Änderungen und nicht verfolgte Dateien bleiben im Arbeitsordner.
panels-scope = Umfang
panels-waiting-for-git = Warten auf Git
panels-no-tracked-changes-for-a-patch = Keine nachverfolgten Änderungen für einen Patch
panels-save-patch = Patch speichern
panels-no-changes-in-this-scope = Keine Änderungen in diesem Bereich

panels-stash-changes-to-files =
    { $count ->
        [one] Stash-Änderungen für { $count } Datei
       *[other] Stash-Änderungen für { $count } Dateien
    }

panels-resolve-conflicts-to-commit =
    { $count ->
        [one] { $count } Konflikt in Commit auflösen
       *[other] { $count } Konflikte in Commit auflösen
    }

panels-commit-and-merge = Commit und Merge
panels-no-changes-to-commit = Keine Änderungen zum Commit
panels-stage-files-to-commit = Dateien für Commit vorgemerkt
panels-type-a-message-to-commit = Geben Sie eine Nachricht zum Commit ein
panels-amend-previous-commit = Vorherigen Commit ändern
panels-amend-previous-commit-and-push = Vorherigen Commit und Push ändern

panels-commit-changes-to-files =
    { $count ->
        [one] Änderungen für { $count } Datei committen
       *[other] Änderungen für { $count } Dateien committen
    }

panels-commit-changes-to-files-and-push =
    { $count ->
        [one] Änderungen für { $count } Datei committen und pushen
       *[other] Änderungen für { $count } Dateien committen und pushen
    }

panels-wait-for-the-running-commit-to = Warten Sie, bis der laufende Commit abgeschlossen ist, bevor Sie erneut Commit durchführen.
panels-resolve-and-stage-every-conflicted-file = Lösen und vorgemerkte Dateien vor dem Commit.
panels-amend-a-published-commit = Einen veröffentlichten Commit ändern?
panels-this-commit-is-already-on-its = Dieser Commit befindet sich bereits auf seinem Upstream-Branch, das Ändern ändert seine ID und kann einen Force Push erfordern.
panels-amend-commit = Commit ändern
panels-filter-visible-files = Sichtbare Dateien filtern
panels-retry-folder-load = Ordnerladen erneut versuchen
panels-submodule-at = Submodul bei { $commit }
panels-this-path-contains-bytes-outside-utf = Dieser Pfad enthält Bytes außerhalb von UTF-8 und kann nicht geöffnet werden.
panels-loading-commit = Commit wird geladen…
panels-commit-label = Commit:
panels-copy-commit-sha = Kopieren von Commit sha
panels-close-esc = Schließen (Esc)
panels-explain-this-commit-with-ai = Erklären Sie diesen Commit mit AI
panels-verified-signature = Verifizierte Signatur
panels-bad-signature = Ungültige Signatur
panels-valid-signature-unknown-trust = Gültige Signatur, unbekannte Vertrauenswürdigkeit
panels-expired-signature = Abgelaufene Signatur
panels-signature-key-expired = Signaturschlüssel abgelaufen
panels-signature-key-revoked = Signaturschlüssel widerrufen
panels-signature-could-not-be-checked = Die Signatur konnte nicht überprüft werden
panels-authored-date = erstellt von { $date }
panels-based-on = Basierend auf
panels-parent = Eltern
panels-more-parents = +{ $count } mehr
panels-compare-with-2 = Vergleichen Sie mit
panels-parent-2 = Elternteil { $number } · { $sha }
panels-delete-reviewed-stash = Überprüften Stash löschen
panels-delete-the-saved-copy-after-reviewing = Löschen Sie die gespeicherte Kopie nach der Überprüfung der Dateien
panels-resolve-the-conflicts-first = Lösen Sie zuerst die Konflikte
panels-modified-count = { $count } modifiziert
panels-added-count = + { $count } hinzugefügt
panels-deleted-count = − { $count } gestrichen
panels-files = Dateien
panels-include-unchanged-files = Unveränderte Dateien einschließen
panels-browse-every-file-in-this-commit = Durchsuchen Sie jede Datei in diesem Commit, einschließlich der Dateien, die nicht geändert wurden
panels-loading-files-2 = Dateien laden…
panels-no-file-changes-to-show = Keine Dateiänderungen zu zeigen.
panels-the-stash-or-conflict-state-changed = Der Stash- oder Konfliktstatus hat sich geändert. Überprüfen Sie ihn noch einmal, bevor Sie ihn löschen.
panels-delete-the-saved-stash-after-reviewing = Löschen Sie den gespeicherten Stash { $sha } ({ $message }) nach der Überprüfung der neu angewendeten Dateien?
panels-delete-reviewed-stash-2 = Überprüften Stash löschen?
panels-delete-stash = Stash löschen
panels-resolve-the-current-conflicts-before-deleting = Löse die aktuellen Konflikte, bevor du den gespeicherten Stash löschst.
panels-compare-with-upstream = Vergleichen Sie mit Upstream
panels-viewing-diff-between-a-commit-and = Unterschied zwischen einem Commit und dem WIP anzeigen
panels-combined-changes = Kombinierte Änderungen
panels-viewing-diff-between-2-commits = Unterschied zwischen 2 Commits anzeigen
panels-close-comparison-esc = Vergleich schließen (Esc)
panels-from = Von
panels-to = Nach
panels-working-directory = Arbeitsverzeichnis
panels-copy = { $sha } kopieren
panels-the-upstream-is-a-local-branch = Der Upstream ist ein lokaler Zweig.
panels-comparison-uses-a-snapshot-of-fetch = Vergleich verwendet einen Snapshot von { $remote }. Fetch-Status bei Anforderung: { $status }
panels-swap-endpoints = Endpunkte tauschen

panels-files-changed =
    { $count ->
        [one] { $count } Datei geändert
       *[other] { $count } Dateien geändert
    }

panels-clear-selection-esc = Auswahl löschen (Esc)
panels-selected-commit-actions = Ausgewählte Commit-Aktionen
panels-interactive-rebase = Interaktives Rebase

panels-drop-commits =
    { $count ->
        [one] { $count } Commit löschen
       *[other] { $count } Commits löschen
    }

panels-commits-selected =
    { $count ->
        [one] { $count } Commit ausgewählt
       *[other] { $count } Commits ausgewählt
    }

panels-select-consecutive-commits-to-see-their = Wählen Sie aufeinanderfolgende Commits aus, um ihre kombinierten Änderungen anzuzeigen.
panels-commit-summary = Commit-Zusammenfassung
panels-description = Beschreibung
panels-no-spelling-suggestions = Keine Rechtschreibvorschläge
