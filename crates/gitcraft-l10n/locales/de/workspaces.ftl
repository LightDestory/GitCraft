workspaces-failed = Fehlgeschlagen
workspaces-succeeded = Erfolgreich
workspaces-scan-for-repositories = Repositorys scannen

workspaces-checked-folders =
    { $count ->
        [one] { $count } Ordner überprüft
       *[other] { $count } Ordner überprüft
    }

workspaces-close = Schließen

workspaces-repositories-found =
    { $count ->
        [one] { $count } Repository gefunden
       *[other] { $count } Repositories gefunden
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } verknüpftes Arbeitsverzeichnis gruppiert
       *[other] { $count } verknüpfte Arbeitsverzeichnisse gruppiert
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } Ordner konnte nicht gelesen werden
       *[other] { $count } Ordner konnten nicht gelesen werden
    }

workspaces-filter-discovered-repositories = Entdeckte Repositories filtern
workspaces-select-visible = Sichtbar auswählen
workspaces-clear-visible = Sichtbares löschen
workspaces-selected-count = { $count } ausgewählt
workspaces-no-git-working-directories-found = Keine Git-Arbeitsverzeichnisse gefunden.
workspaces-no-repositories-match-the-filter = Es gibt keine Repositories, die dem Filter entsprechen.
workspaces-already-in-favorites = Bereits in Favoriten
workspaces-review-discovered-repositories = Überprüfen von entdeckten Repositories
workspaces-add-to-favorites = Zu Favoriten hinzufügen

workspaces-added-to-favorites =
    { $count ->
        [one] { $count } Repository zu Favoriten hinzugefügt
       *[other] { $count } Repositories zu Favoriten hinzugefügt
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Warnung: { $count } Remote-Branch wird gelöscht. Dies kann nicht rückgängig gemacht werden.
       *[other] Warnung: { $count } Remote-Branches werden gelöscht. Dies kann nicht rückgängig gemacht werden.
    }

workspaces-older-than-days = Älter als (Tage):
workspaces-merge-status = Merge-Status:
workspaces-any = Alle
workspaces-merged = Gemergt
workspaces-not-merged = Nicht zusammengeführt
workspaces-remote-status = Remote-Status:
workspaces-has-upstream = Hat stromaufwärts
workspaces-doesnt-have-upstream = Kein Upstream vorhanden
workspaces-upstream-gone = Upstream fehlt
workspaces-compare-patches-against-the-default-branch = Vergleichen Sie Patches mit dem Standardzweig. Äquivalente Patches können unterschiedliche Commits haben.
workspaces-include-squash-and-rebase-merged-changes = Squash- und Rebase-zusammengeführte Änderungen einschließen
workspaces-enter-the-age-in-whole-days = Geben Sie das Alter in ganzen Tagen ein.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } von { $total } berechtigtem Branch
       *[other] { $shown } von { $total } berechtigten Branches
    }

workspaces-select-all-branches = Alle Branches auswählen

workspaces-show-excluded =
    { $action ->
        [hide] Ausgeschlossen ausblenden ({ $count })
       *[show] Ausgeschlossen anzeigen ({ $count })
    }

workspaces-default-branch = Standard-Branch
workspaces-checked-out-at = In { $worktree } gecheckt
workspaces-loading = Laden…
workspaces-no-branches-match-the-current-filters = Keine Branches entsprechen den aktuellen Filtern
workspaces-equivalent-patch = Äquivalenter Patch
workspaces-not-merged-2 = nicht zusammengeführt
workspaces-upstream-branch-gone = { $upstream } (fehlt)
workspaces-none = Keine
workspaces-upstream = Upstream
workspaces-delete-remote-option = Remote
workspaces-also-delete-remote-branch = Remote-Branch { $upstream } auch löschen

workspaces-delete-branches =
    { $count ->
        [one] { $count } Branch löschen
       *[other] { $count } Branches löschen
    }

workspaces-clean-up-local-branches = Lokale Zweige aufräumen
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Aktivieren
workspaces-update = Aktualisieren
workspaces-turn-off = Deaktivieren
workspaces-only-files-matching-these-patterns-stay = Nur Dateien, die diesen Mustern entsprechen, bleiben im Arbeitsverzeichnis (eine pro Zeile, .gitignore-Stil), alles andere bleibt im Repository.
workspaces-favorites = Favoriten
workspaces-open = Öffnen
workspaces-recent = Zuletzt geöffnet
workspaces-search-repositories = Repositories suchen
workspaces-scan-folder = Ordner scannen
workspaces-choose-a-folder-to-scan-for = Wählen Sie einen Ordner aus, um nach Git-Repositories zu suchen
workspaces-read-the-working-copy-and-branch = Lesen Sie die Arbeitskopie und den Zweigstatus erneut
workspaces-refresh-status = Status aktualisieren
workspaces-fetch-all = Alles abrufen
workspaces-fetch-all-repositories = Alle Repositories fetchen
workspaces-pull-all = Ziehen Sie alle
workspaces-pull-all-repositories = Alle Repositories pullen
workspaces-location = Lage
workspaces-repository = Repository
workspaces-resize-column = Größe der Spalte { $title } ändern
workspaces-branch = Branch
workspaces-remove-all = Alle entfernen
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] Öffnen Sie { $count } Repository
       *[other] Öffnen Sie { $count } Repositories
    }

workspaces-no-results-found = Keine Ergebnisse gefunden
workspaces-none-yet = Noch nichts
workspaces-git-operation-running = Git-Operation läuft
workspaces-add-repository-to-favorites = Repository zu Favoriten hinzufügen
workspaces-remove-repository-from-favorites = Repository aus Favoriten entfernen
workspaces-worktree-of = Worktree von { $repository }
workspaces-fetch-repository = Repository abrufen
workspaces-open-in-file-manager = Im Dateimanager öffnen
workspaces-pull-repository = Pull-Repository
workspaces-remove-repository = Repository entfernen
workspaces-checked = { $age } geprüft
workspaces-checking = Überprüfen…
workspaces-the-repository-is-unavailable = Das Repository ist nicht verfügbar.
workspaces-conflicts = Konflikt
workspaces-clean = Keine Änderungen

workspaces-change-count =
    { $count ->
        [one] { $count } Wechsel
       *[other] { $count } Änderungen
    }

workspaces-repository-management = Repositories verwalten
workspaces-no-repositories-to-fetch = Keine Repositories zum Fetchen
workspaces-no-repositories-to-pull = Keine Repositories zum Pullen
workspaces-wait-for-the-repositories-being-pulled = Warten Sie, bis die zu ziehenden oder abgeholten Repositories abgeschlossen sind.
workspaces-wait-for-the-current-repository-operation = Warten Sie, bis der aktuelle Repository-Vorgang abgeschlossen ist, bevor Sie diese Auswahl abrufen oder ziehen

workspaces-bulk-progress =
    { $action ->
        [pull] Pulling-Repositories ({ $done } von { $total } vollständig)…
       *[fetch] Repositories werden abgerufen ({ $done } von { $total } vollständig)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. Der Ordner enthält nicht mehr das Repository für den Arbeitsbereich.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } von { $total } Repository gepulled
                       *[other] { $done } von { $total } Repositories gepulled
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } von { $total } Repository abgerufen
                       *[other] { $done } von { $total } Repositories abgerufen
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } von { $total } Repository gepulled; { $failed } fehlgeschlagen
                       *[other] { $done } von { $total } Repositories wurden gepulled; { $failed } fehlgeschlagen
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } von { $total } Repository abgerufen; { $failed } fehlgeschlagen
                       *[other] { $done } von { $total } Repositories abgerufen; { $failed } fehlgeschlagen
                    }
            }
    }

workspaces-all-repositories = Alle Repositories anzeigen
workspaces-all-operations = Alle Operationen
workspaces-any-result = Jedes Ergebnis
workspaces-copy-summary = Kopieren Sie die Zusammenfassung
workspaces-copy-the-time-operation-and-result = Kopieren Sie die Zeit, den Vorgang und das Ergebnis für jeden übereinstimmenden Eintrag, Befehle, Ausgabe und Repository-Pfade werden weggelassen.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } von { $count } Eintrag
       *[other] { $shown } von { $count } Einträgen
    }

workspaces-no-activity-matches-these-filters = Keine Aktivitäten entsprechen diesen Filtern.
workspaces-no-git-activity-yet = Noch keine Git-Aktivität.
workspaces-command-duration = Befehlsdauer
workspaces-command-took-at-least-2-seconds = Der Befehl dauerte mindestens 2 Sekunden
workspaces-open-conflict = Konflikt öffnen
workspaces-review-stash = Stash überprüfen
workspaces-activity-log = Aktivitätsprotokoll
workspaces-plan-main-window = Hauptfenster und alltägliches Git
workspaces-stage-1 = Phase 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Tabs, Symbolleiste, Panels, Commit-Graph · Stage, Commit, Amend, Verwerfen · Branches, Tags, Stashes · Fetch, Pull, Push · Undo / Redo, Suche, Aktivitätsprotokoll
workspaces-plan-deeper-graph-and-diffs = Tieferer Graph und Unterschiede
workspaces-hunk-inline-split-diffs-line-staging = Hunk / Inline / Split-Diffs, Zeile Staging, bearbeiten und speichern · Datei-Historie und Blame · Mehr Graph-Spalten, Solo / Hide-Zweige · Vergleichen Sie Commits, laden Sie mehr Geschichte, Bild-Diffs
workspaces-stage-2 = Phase 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktives Rebase · Merge-Konflikt-Tool · Umformulieren, Squashen, Entfernen
workspaces-rewriting-history-and-conflicts = Geschichte und Konflikte neu schreiben
workspaces-stage-3 = Phase 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, Worktrees, Submodule · Gitflow, LFS · Credential Manager, SSH, GPG · Job-Warteschlange mit Fortschritt
workspaces-repository-management-and-accounts = Repository-Verwaltung und Konten
workspaces-stage-4 = Phase 4
workspaces-command-palette-built-in-terminal-workspaces = Befehlspalette · Eingebautes Terminal · Arbeitsbereiche, Profile, Einstellungen · Themen
workspaces-productivity = Produktivität
workspaces-stage-5 = Phase 5
workspaces-online-services-ai-and-shipping = Online-Services, KI und Versand
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull-Anfragen, Probleme, Launchpad · Cloud-Patches, Teams · KI-Helfer, Agentenansicht · Installationsprogramme und Updates
workspaces-stage-6 = Phase 6
workspaces-gitcraft-feature-plan = GitCraft-Feature-Plan
workspaces-plan-done = Fertig
workspaces-plan-in-progress = In Arbeit
workspaces-plan-planned = Geplant
workspaces-workspace-heading = ARBEITSBEREICH
workspaces-repositories-shown = { $shown } von { $total } angezeigt
workspaces-workspaces = Arbeitsbereiche
workspaces-workspace = Arbeitsbereich
workspaces-deleted-the-workspace = Der Arbeitsbereich wurde gelöscht
workspaces-workspaces-heading = Arbeitsbereiche
workspaces-new-workspace = Neuer Arbeitsbereich
workspaces-import = Importieren
workspaces-editor-workspace-file = Editor-Arbeitsbereichsdatei…
workspaces-gitcraft-workspace-file = GitCraft-Arbeitsbereichsdatei…
workspaces-all-workspaces = ← Alle Arbeitsbereiche
workspaces-choose-a-code-workspace-file = Wählen Sie eine .code-workspace-Datei
workspaces-editor-workspace = Editor-Arbeitsbereich
workspaces-created-the-workspace = Erstellt den { $name }-Arbeitsbereich
workspaces-search-workspaces = Arbeitsbereiche suchen
workspaces-no-workspaces-yet-create-one-to = Noch keine Arbeitsbereiche. Erstellen Sie einen, um Repositories zu gruppieren.
workspaces-no-workspaces-match-this-search = Es wurden keine Workspaces gefunden, die dieser Suche entsprechen.

workspaces-repository-count =
    { $count ->
        [one] { $count } Repository
       *[other] { $count } Repositories
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } Repository · { $missing } fehlen
       *[other] { $count } Repositories · { $missing } fehlen
    }

workspaces-delete-workspace = Workspace löschen
workspaces-export-workspace = Arbeitsbereich exportieren
workspaces-edit-workspace = Arbeitsbereich bearbeiten
workspaces-edit-the-workspace-name-and = Name und Farbe des Arbeitsbereichs ändern
workspaces-save-changes = Änderungen speichern
workspaces-concurrent-edit = Das Profil oder die Liste der Arbeitsbereiche wurde in einem anderen Fenster geändert. Prüfen Sie den aktuellen Arbeitsbereich und versuchen Sie es erneut.
workspaces-updated-the-workspace = Der Arbeitsbereich „{ $name }“ wurde aktualisiert
workspaces-this-workspace = Diesen Arbeitsbereich verwalten
workspaces-delete-the-workspace = Löschen Sie den { $name }-Arbeitsbereich?
workspaces-its-repositories-stay-on-disk-only = Die Repositories bleiben auf der Festplatte, nur der Arbeitsbereich wird entfernt.
workspaces-cancel = Abbrechen
workspaces-select-a-workspace-to-see-its = Wählen Sie einen Arbeitsbereich aus, um seine Repositories und Aktionen anzuzeigen.
workspaces-workspace-name = Name des Arbeitsbereichs
workspaces-open-or-clone-some-repositories-first = Öffnen oder klonen Sie zuerst einige Repositories oder fügen Sie sie über das Arbeitsbereichs-Dashboard hinzu.
workspaces-repositories = Repositories
workspaces-clear = Löschen
workspaces-select-all = Alle auswählen
workspaces-create-workspace = Arbeitsbereich erstellen
