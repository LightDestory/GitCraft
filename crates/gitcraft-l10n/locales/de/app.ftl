# Git terminology: repository = Repository, branch = Branch, commit = Commit, staged files = Vorgemerkte Dateien.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Verbinde GitHub, GitLab, Bitbucket und mehr
app-open-the-launchpad = Öffnen Sie das Launchpad
app-ready = Bereit
app-waiting-for-ai = Warten auf KI…
app-stop-ai = KI stoppen
app-cancel = Abbrechen
app-stop-this-job = Diese Aufgabe stoppen
app-report-a-problem-or-ask-for = Ein Problem melden oder Hilfe anfordern
app-support = Support
app-zoom = Zoomen
app-reset-zoom = Zoom zurücksetzen
app-whats-new-release-notes = Was ist neu (Versionshinweise)
app-feature-plan = Geplante Funktionen
app-keyboard-shortcuts = Tastenkürzel
app-activity-log = Aktivitätsprotokoll
app-install-gitcraft-and-restart = Installieren Sie GitCraft { $version } und starten Sie es neu
app-update-to-version = Auf v{ $version } aktualisieren
app-checking-update = Updates prüfen…
app-update-retry-when-idle = GitCraft ist beschäftigt. Klicken Sie erneut auf die Aktualisieren-Schaltfläche, wenn die aktuelle Operation abgeschlossen ist.
app-update-unconfirmed = Die neueste Version konnte nicht bestätigt werden. Versuchen Sie es erneut, bevor Sie neu starten.
app-downloading-update = Update wird heruntergeladen…
app-downloading-update-2 = Update wird heruntergeladen { $percent }%
app-installing-gitcraft-update = Installieren von GitCraft Update…
app-wait-for-the-update-to-finish = Warten Sie, bis das Update abgeschlossen ist, bevor Sie einen weiteren Vorgang starten.
app-repositories = Repositories
app-open = Öffnen
app-drop-a-folder-or-file-to-open-its-repository = Legen Sie einen Ordner oder eine Datei ab, um das Git-Repository zu öffnen
app-drop-a-folder-or-file-to-add-to-the-workspace = Legen Sie einen Ordner oder eine Datei ab, um das Git-Repository dem Arbeitsbereich hinzuzufügen
app-clone = Klonen
app-create = Erstellen
app-search-repositories = Repositories suchen
app-favorites = Favoriten
app-recent = Zuletzt geöffnet
app-repository-management = Repositories verwalten
app-no-recent-repositories-yet = Noch keine kürzlich geöffneten Repositories.
app-no-repositories-match = Keine Repositories entsprechen „{ $filter }“.
app-preparing-the-sample-project = Vorbereitung des Beispielprojekts…
app-try-the-sample-project = Beispielprojekt ausprobieren
app-connect-more-integrations = Weitere Dienste verbinden
app-connect-a-hosting-or-issue-tracking = Verbinden Sie ein Konto für Codehosting oder Fehlerverwaltung, um Pull Requests und Issues im linken Bereich und im Launchpad zu sehen.
app-connect-integrations = Integrationen verbinden
app-resources = Ressourcen
app-preparing = Vorbereiten…
app-intro-tutorials = Einführungen
app-release-notes = Versionshinweise
app-documentation = Dokumentation
app-keyboard-shortcuts-2 = Tastenkürzel
app-feature-plan-2 = Geplante Funktionen
app-about-gitcraft = Über GitCraft
app-preparing-a-sample-repository = Vorbereiten eines Beispiel-Repositories…
app-guided-sample-workflows = Geführte Beispiel-Workflows
app-practice-in-a-disposable-local-repository = Üben Sie in einem lokalen Repository mit eigenen Dateien und Verlauf, wobei jeder Workflow mit einem neuen Sample beginnt.
app-close = Schließen
app-resume-last-sample = Letzte Probe fortsetzen
app-resolve-a-conflict = Konflikt auflösen
app-recover-a-stash = Stash wiederherstellen
app-review-a-commit = Commit überprüfen
app-review-the-merge-sample = Merge-Vorschau überprüfen
app-the-sample-has-no-active-merge = Das Beispiel hat keinen aktiven Merge. Überprüfen Sie das Ergebnis im Graph oder starten Sie einen neuen Konflikt über Hilfe.
app-resolve-a-merge-conflict = Lösen eines Zusammenführungskonflikts

app-the-sample-is-paused-in-a =
    Das Beispiel wird in einem Merge angehalten. Öffnen Sie settings.txt in der Liste der in Konflikt stehenden Dateien.

    Wählen Sie die gewünschten Änderungen aus oder bearbeiten Sie das Ergebnis direkt. Wählen Sie nach der Konfliktlösung im Commit-Bereich „{ panels-commit-and-merge }“.

app-recover-changes-from-a-stash = Änderungen aus einem Stash wiederherstellen

app-expand-stashes-and-select-draft-release =
    Klappen Sie „{ panels-stashes-heading }“ auf und wählen Sie „Draft release note edits“, um die gespeicherte Änderung zu sehen. Öffnen Sie das zugehörige Menü und wählen Sie „{ commands-pop-stash }“.

    Der aktuelle Zweig bearbeitet die gleiche Zeile. Lösen Sie notes.txt aus der Liste der in Konflikt stehenden Dateien auf. Überprüfen Sie, ob die wiederhergestellten Änderungen vorhanden sind, bevor Sie den gespeicherten Stash entfernen.

app-select-document-the-release-checks-in =
    Wählen Sie im Graphen „Document the release checks“. Öffnen Sie guide.md in der Liste der geänderten Dateien, um den Diff zu prüfen.

    Aktivieren Sie „{ panels-include-unchanged-files }“ und öffnen Sie checklist.md, um die in diesem Commit gespeicherte Version zu lesen.

app-start-practicing = Beginnen Sie zu üben
app-close-sample-tab = Beispiel-Tab schließen
app-dismiss-notification = Benachrichtigung ausblenden
app-copy-error-message = Fehlermeldung kopieren
app-minimize = Minimieren
app-restore = Wiederherstellen
app-maximize = Maximieren
app-save-or-discard-the-changes-to = Speichern oder verwerfen Sie zuerst die Änderungen an { $file }.
app-wait-for-the-file-to-finish = Warten Sie, bis die Datei gespeichert ist.
app-save-changes-before-closing = Änderungen vor dem Schließen speichern?
app-save-changes-before-leaving = Änderungen vor dem Verlassen speichern?

app-your-changes-are-lost-if-you =
    { $files }

    Ihre Änderungen gehen verloren, wenn Sie sie nicht speichern.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Speichern ist während der Installation des Updates von GitCraft nicht verfügbar. Diese Änderungen verwerfen oder abbrechen und versuchen Sie es erneut, wenn die Installation abgeschlossen ist.

app-discard = Verwerfen
app-save = Speichern

app-age-short =
    { $unit ->
        [year] { $count } J
        [month] { $count } M
        [week] { $count } W
        [day] { $count } T
        [hour] { $count }h
        [minute] { $count } Min.
       *[second] { $count } Sek.
    }

app-check-for-updates-checked-just-now = Nach Updates suchen · gerade überprüft
app-check-for-updates-checked-minutes-ago = Updates prüfen · vor { $minutes }m
app-check-for-updates = Nach Updates suchen
app-new-tab = Neuer Tab
app-close-tab = Tab schließen
app-reopen-closed-tab = Geschlossenen Tab erneut öffnen
app-clone-repo = Repository klonen…
app-init-repo = Repository erstellen…
app-open-repo = Repository öffnen…
app-open-repo-in-new-window = Repository in neuem Fenster öffnen…
app-open-repo-management = Repositories verwalten
app-manage-workspaces = Arbeitsbereiche verwalten…
app-open-repo-in = Repository in { $editor } öffnen
app-open-external-terminal = Öffnen Sie das externe Terminal
app-open-in-file-manager = Im Dateimanager öffnen
app-file-history-blame = Dateiverlauf / Blame…
app-preferences = Einstellungen…
app-sign-out = Abmelden
app-exit = Beenden
app-quit = Beenden
app-redo = Wiederholen
app-undo = Rückgängig
app-show-left-panel = Linkes Bedienfeld anzeigen
app-show-commit-details-panel = Details zum Commit anzeigen
app-commit-details-below-graph = Details zum Commit unterhalb des Graphen
app-show-toolbar-labels = Symbolleistenbeschriftungen anzeigen
app-show-menus-in-title-bar = Menüs in der Titelleiste anzeigen
app-show-terminal-panel = Terminal-Panel anzeigen
app-increase-zoom = Zoom erhöhen
app-decrease-zoom = Zoom verringern
app-reset-zoom-2 = Zoom zurücksetzen
app-toggle-full-screen = Vollbildmodus ein-/ausschalten
app-activity-log-2 = Aktivitätsprotokoll
app-command-palette = Befehlspalette
app-guided-sample-workflows-2 = Beispiel-Workflows mit Anleitung
app-copy-diagnostics = Diagnose kopiert
app-view-activity-logs = Aktivitätsprotokolle anzeigen
app-view-release-notes = Versionshinweise anzeigen
app-join-discord = Zu Discord hinzufügen
app-file = Datei
app-edit = Bearbeiten
app-view = Ansicht
app-help = Hilfe
app-diagnostics-copied = Diagnose kopiert
app-version-stage-6 = Version { $version } · Phase 6
app-a-graphical-git-client-built-with = Ein grafischer Git-Client, der mit Rust gebaut wurde. Jede Aktion führt die echte Git-Kommandozeile aus.
app-could-not-save-preferences = Einstellungen speichern nicht möglich: { $error }
app-rebased = { $branch } rebasen
app-rebased-detached-head = Rebasen von detached HEAD
app-dismiss-rebase-result = Rebase-Ergebnis verwerfen
app-compare = Vergleichen
app-compare-the-tips-before-and-after = Vergleichen Sie die Tipps vor und nach dem Rebase
app-history-filters-could-not-be-applied = Verlaufsfilter konnten nicht angewendet werden
app-this-repository-could-not-be-opened = Dieses Repository konnte nicht geöffnet werden
app-clear-history-filters = Historiefilter löschen
app-try-again = Erneut versuchen
app-locate-folder = Ordner finden…
app-locate-the-repository-folder = Suchen Sie den Repository-Ordner
app-loading-repository = Repository wird geladen…
app-default-profile = Standardprofil
app-repositories-start-screen = Repositories (Startbildschirm)
app-launchpad = Launchpad
app-workspaces = Arbeitsbereiche
app-new-tab-2 = Neuer Tab ({ $shortcut })
app-preferences-2 = Einstellungen
app-notifications = Benachrichtigungen
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Benachrichtigungen ({ $badge } ungelesen)
app-tabs-list = Liste der Tabs
app-tabs-list-2 = Liste der Tabs ({ $shortcut })
app-close-2 = { $title } schließen

app-tab-workspaces =
    { $count ->
        [one] Arbeitsverzeichnis: { $names }
       *[other] Arbeitsverzeichnisse: { $names }
    }

app-close-tab-2 = Tab schließen
app-close-other-tabs = Andere Tabs schließen
app-close-tabs-to-the-right = Tabs nach rechts schließen
app-rename-tab = Umbenennen eines Tabs
app-move-tab-left = Tab nach links verschieben
app-move-tab-right = Tab nach rechts verschieben
app-drag-to-resize-the-tab-escape = Ziehen Sie, um den { $title }-Tab zu vergrößern. Escape annulliert. Doppelklicken Sie, um den Titel anzupassen.
app-tab-name = Tab-Name
app-rename = Umbenennen
app-open-tabs = Tabs öffnen
app-closed-recently = Vor kurzem geschlossen
app-profiles-heading = Profile
app-manage-profiles = Profile verwalten…
app-accounts = Konten…
app-follow-system = Folgen Sie dem System
app-dark = Dunkel
app-light = Hell
app-dark-high-contrast = Dunkel (hoher Kontrast)
app-light-high-contrast = Hell (hoher Kontrast)
app-fetch-all = Alles abrufen
app-pull-fast-forward-if-possible = Pull (Fast-Forward, wenn möglich)
app-pull-fast-forward-only = Pull (nur Fast-Forward)
app-pull-rebase = Pull (rebase)
app-toolbar-repository = repository
app-open-repositories = Offene Repositories
app-toolbar-branch = branch
app-toolbar-detached = { $sha } (getrennt)
app-filter-branches = Branches filtern
app-checkout-a-local-branch = Lokalen Branch auswählen
app-open-worktree = { $name } (Worktree öffnen)
app-no-matching-branches = Keine passenden Branches gefunden
app-create-branch-b = Branch erstellen…    { $menu }+B
app-nothing-to-undo = Nichts zu rückgängig machen
app-undo-2 = { $action } rückgängig machen
app-nothing-to-redo = Keine Wiederholung möglich
app-redo-2 = { $action } wiederholen
app-pull = Pull
app-pull-is-not-available-when-in = Pull ist nicht verfügbar, wenn sich der HEAD-Zustand löst
app-fetch = Fetch
app-pull-options = Pull-Optionen
app-select-the-default-pull-fetch-operation = Wählen Sie die Standard-Pull/Fetch-Operation aus, die beim Klicken auf diese Schaltfläche ausgeführt wird
app-set-as-default = Als Standard festlegen
app-push = Push
app-push-is-not-available-when-in = Push ist nicht verfügbar, wenn sich der HEAD-Zustand getrennt befindet
app-branch = Branch
app-create-branch-b-2 = Branch erstellen ({ $menu }+B)
app-stash = Stash
app-stash-changes = Änderungen im Stash
app-stash-options = Stash-Optionen
app-stash-with-a-title = Stash mit einem Titel
app-stash-and-keep-staged-changes = Stash erstellen und vorgemerkte Änderungen behalten
app-stash-untracked-files-only = Nur unversionierte Dateien im Stash speichern
app-pop = Pop
app-pop-the-latest-stash = Neuesten Stash anwenden
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Schalten Sie das Terminal-Panel ein (Ctrl+`)
app-actions = Aktionen
app-search = Suchen
app-search-commits-f = Commits suchen ({ $menu }+F)
app-fetch-all-remotes-l = Von allen Remotes abrufen    { $menu }+L
app-fetch-more-history = Weiteren Verlauf abrufen…
app-add-remote = Remote hinzufügen…
app-repository-maintenance = Wartung des Repositories…
app-compare-commit-ranges = Commit-Bereiche vergleichen…
app-recover-commits-from-reflog = Commits aus dem Reflog wiederherstellen…
app-recover-discarded-changes = Verworfene Änderungen wiederherstellen…
app-initialize-edit-gitflow = Gitflow initialisieren / bearbeiten…
app-add-submodule = Submodul hinzufügen…
app-add-a-new-worktree = Neues Worktree hinzufügen…
app-clean-up-local-branches = Lokale Zweige aufräumen…
app-sparse-checkout = Sparse Checkout…
app-git-lfs-enable-for-this-repository = Git LFS: für dieses Repository aktivieren
app-git-lfs-track-a-pattern = Git LFS: ein Muster verfolgen…
app-git-lfs-pull-lfs-files = Git LFS: LFS-Dateien pullen
app-git-lfs-review-cache-cleanup = Git LFS: Cache-Bereinigung überprüfen…
app-save-or-cancel-the-changes-to = Speichern oder abbrechen Sie die Änderungen an dieser Datei, um Commits zu suchen.
app-an-update-is-ready-restart-gitcraft = Ein Update ist bereit. Starten Sie GitCraft neu, um es zu installieren.
app-gitcraft-is-the-newest-version = GitCraft { $version } ist die neueste Version.
app-could-not-check-for-updates = Konnte nicht nach Updates suchen: { $error }
app-the-update-could-not-be-downloaded = Das Update konnte nicht heruntergeladen werden: { $error }
app-could-not-save-preferences-before-restarting = Einstellungen konnten nicht gespeichert werden, bevor der Neustart erfolgte.: { $error }
app-the-update-could-not-be-installed = Das Update konnte nicht installiert werden: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } befindet sich nicht auf einer Website, auf die GitCraft verlinken kann.
app-on-remote = { $link } auf Remote: { $remote }
app-on-remote-2 = Auf Remote: { $remote }

app-month-name =
    { $month ->
        [1] Januar
        [2] Februar
        [3] März
        [4] April
        [5] Mai
        [6] Juni
        [7] Juli
        [8] August
        [9] September
        [10] Oktober
        [11] November
       *[12] Dezember
    }

app-month-short =
    { $month ->
        [1] Jan.
        [2] Feb.
        [3] März
        [4] Apr.
        [5] Mai
        [6] Juni
        [7] Juli
        [8] Aug.
        [9] Sept.
        [10] Okt.
        [11] Nov.
       *[12] Dez.
    }

app-weekday-name =
    { $day ->
        [1] Montag
        [2] Dienstag
        [3] Mittwoch
        [4] Donnerstag
        [5] Freitag
        [6] Samstag
       *[7] Sonntag
    }

app-weekday-short =
    { $day ->
        [1] Mo.
        [2] Di.
        [3] Mi.
        [4] Do.
        [5] Fr.
        [6] Sa.
       *[7] So.
    }

app-time-hours-ago =
    { $count ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }

app-time-days-ago =
    { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }

app-time-weeks-ago =
    { $count ->
        [one] vor { $count } Woche
       *[other] vor { $count } Wochen
    }

app-time-months-ago =
    { $count ->
        [one] vor { $count } Monat
       *[other] vor { $count } Monaten
    }

app-time-years-ago =
    { $count ->
        [one] vor { $count } Jahr
       *[other] vor { $count } Jahren
    }

app-time-years-or-more-ago = vor { $count }+ Jahren
