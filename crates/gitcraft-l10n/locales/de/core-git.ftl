core-git-the-branch-commit-or-push-destination = Das Zweig-, Commit- oder Push-Ziel wurde während der Überprüfung des Remote-Servers geändert.
core-git-force-push-requires-a-local-branch = Force Push erfordert einen lokalen Zweig.
core-git-the-current-branch-is-no-longer = Der aktuelle Branch ist nicht mehr verfügbar.
core-git-set-a-single-push-destination-for = Legen Sie ein einziges Push-Ziel für diesen Branch fest, bevor Sie einen Force Push durchführen.
core-git-this-push-mapping-requires-an-explicit = Diese Push-Zuordnung erfordert ein explizites Ziel vor einem Force Push.
core-git-the-push-destination-could-not-be = Das Push-Ziel konnte nicht aufgelöst werden.
core-git-force-push-requires-a-branch-destination = Force Push erfordert ein Zweigziel.
core-git-force-push-requires-one-explicitly-reviewed = Force Push erfordert eine explizit geprüfte Push-URL.

core-git-enter-a-name =
    { $kind ->
        [branch] Geben Sie einen Zweignamen ein.
       *[tag] Geben Sie einen Tag-Namen ein.
    }

core-git-unknown-git-reference-type = Unbekannter Git-Referenztyp.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Gib einen gültigen Branch-Namen ein. Git reserviert führende Bindestriche und einige Zeichen.
       *[tag] Gib einen gültigen Tag-Namen ein. Git reserviert führende Bindestriche und einige Zeichen.
    }

core-git-no-local-changes-to-save = Keine lokalen Änderungen zum Speichern
core-git-there-are-no-changes-to-discard = Es gibt keine Änderungen zum Verwerfen.
core-git-resolve-the-conflicts-in-working-changes = Löse die Konflikte in Working Changes. Der Stash wurde beibehalten.
core-git-pulled-successfully-but-reapplying-your-local = Erfolgreich abgerufen, aber das erneute Anwenden Ihrer lokalen Änderungen verursachte Konflikte.
core-git-checkout-and-restore-stashed-changes = checkout { $to } und Stash-Änderungen wiederherstellen
core-git-undo-checkout = Zur Kasse { $to }
core-git-create-branch = Branch { $name } erstellen
core-git-delete-branch = Branch { $name } löschen
core-git-undo-rename-branch = { $from } bis { $to } umbenennen
core-git-create-tag = Tag erstellen { $name }
core-git-undo-reset = Zurücksetzen
core-git-delete-tag = Tag löschen { $name }
core-git-discard-changes = Änderungen verwerfen
core-git-undo-history-exceeds-the-storage-limit = Der Rückgängigmachungsverlauf überschreitet das Speicherlimit.
core-git-undo-history-is-not-a-regular-file = Die Undo-Historie ist keine normale Datei.
core-git-invalid-undo-storage-path = Ungültiger Speicherpfad für Rückgängigmachen.
core-git-operation-branch = Branch
core-git-operation-checkout = Auschecken
core-git-operation-cherry-pick = Cherry-Pick
core-git-operation-commit = Commit
core-git-operation-configuration = Konfiguration
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Überprüfen
core-git-operation-merge = Merge
core-git-operation-other = Andere
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Remote
core-git-operation-repository-setup = Repository einrichten
core-git-operation-revert = Zurücksetzen
core-git-operation-stage = Vormerken
core-git-operation-stash = Stash
core-git-operation-submodule = Submodul
core-git-operation-tag = Tag
core-git-operation-undo = Rückgängig
core-git-operation-working-changes = Arbeitsänderungen
core-git-operation-worktree = Arbeitsverzeichnis
core-git-save-undo-history = Rückgängigmachungsverlauf speichern
core-git-cancelled = Abgebrochen
core-git-finish-or-abort-the-current-merge = Merge, Rebase oder Replay abschließen oder abbrechen, bevor gestashed wird. Sein Konfliktstatus wurde beibehalten.
core-git-choose-how-to-handle-your-uncommitted = Wählen Sie, wie Sie Ihre nicht committierten Änderungen vor dem checkout behandeln möchten.

core-git-could-not-save-local-changes-in =
    Konnte lokale Änderungen in einem Stash nicht speichern.

    { $message }

core-git-could-not-verify-the-stash-git = Der erstellte Git-Stash konnte nicht überprüft werden. Überprüfen Sie Stashes vor dem Wechsel.
core-git-your-local-changes-are-saved-in = Deine lokalen Änderungen werden im Stash { $name } gespeichert.
core-git-is-no-longer-available-refresh-the = { $ref_name } ist nicht mehr verfügbar. Aktualisieren Sie das Repository und versuchen Sie es erneut.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; gestagede Änderungen überprüfen und committen
core-git-merged = Zusammengefügt { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Das Checkout-Ziel ist nicht verfügbar. Aktualisieren Sie das Repository und versuchen Sie es erneut.
core-git-already-checked-out = Bereits ausgecheckt { $target }
core-git-changes-before-checking-out = Änderungen vor dem Check-out { $target }
core-git-checked-out = Ausgecheckt { $target }

core-git-local-changes-block-this-checkout =
    Lokale Änderungen blockieren diesen Checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Dieser entfernte Branch ist nicht mehr verfügbar. Aktualisieren Sie das Repository und versuchen Sie es erneut.
core-git-local-branch-does-not-track-create = Der lokale Branch '{ $local }' verfolgt '{ $remote_branch }' nicht. Erstellen Sie einen lokal anders benannten Branch aus dem ausgewählten Remote-Commit oder ändern Sie dessen Upstream explizit, bevor Sie ihn auschecken.
core-git-changes-before-checking-out-2 = Änderungen vor dem Check-out { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Der lokale Branch hat sich während des checkouts geändert. Aktualisieren und erneut versuchen.

core-git-the-local-branch-is-checked-out =
    { $error }

    Der lokale Branch { $local } wurde ausgecheckt.

core-git-the-local-branch-changed-during-the = Der lokale Zweig hat sich während des Fast-Forward geändert. Aktualisieren Sie und überprüfen Sie seinen aktuellen Status.
core-git-checked-out-and-fast-forwarded-it = { $local } ausgecheckt und schnell weitergeleitet zu { $remote_branch }
core-git-fast-forwarded-to = Schnellvorlauf { $local } bis { $remote_branch }
core-git-undo-fast-forward = { $branch } per Fast-Forward aktualisieren
core-git-checked-out-2 = Ausgecheckt { $local }
core-git-is-already-up-to-date-with = { $local } ist bereits mit { $remote_branch } auf dem neuesten Stand.
core-git-is-ahead-of = { $local } liegt vor { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } ist von { $remote_branch } abgewichen. Merge oder Rebase, um sie zu kombinieren.
core-git-checked-out-3 = Ausgecheckt { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } hat sich während des checkouts geändert, daher war { $local } nicht mit ihm verknüpft. Checkout erneut, um es zu verknüpfen.
core-git-could-not-be-linked-to = { $message } { $local } konnte nicht mit { $remote_branch } verknüpft werden: { $detail }
core-git-linked-to = { $local } mit { $remote_branch } verknüpft. { $message }
core-git-choose-a-parent-of-this-merge = Wählen Sie einen übergeordneten Commit dieses Merge-Commits (1–{ $count }).
core-git-cherry-picked-commit = Cherry-Picked Commit
core-git-reverted-commit = Revertierter Commit
core-git-the-selected-stash-no-longer-exists = Der ausgewählte Stash existiert nicht mehr. Stash-Liste aktualisieren und erneut versuchen.
core-git-staged = Vorgemerkt
core-git-unstaged = Nicht vorgemerkt
core-git-staged-all-changes = Alle Änderungen vorgemerkt
core-git-unstaged-all-changes = Alle Änderungen nicht vorgemerkt
core-git-the-file-has-no-containing-folder = Die Datei hat keinen übergeordneten Ordner.
core-git-only-regular-files-inside-the-current = Nur normale Dateien innerhalb des aktuellen Arbeitsverzeichnisses können gelöscht werden.
core-git-this-file-is-no-longer-in = Diese Datei ist nicht mehr in den Arbeitsänderungen, aktualisieren Sie sie bitte, bevor Sie sie löschen.
core-git-could-not-delete = Konnte { $file } nicht löschen: { $error }
core-git-deleted-from-the-working-directory = { $file } aus dem Arbeitsverzeichnis gelöscht
core-git-the-working-changes-no-longer-match = Die Änderungen, die Sie vornehmen, entsprechen nicht mehr dieser Vorschau. Überprüfen Sie sie noch einmal, bevor Sie sie verwerfen.
core-git-restored-discarded-changes = Verworfene Änderungen wiederhergestellt
core-git-resolve-and-stage-every-conflicted-file = Lösen und stagen Sie jede Konfliktdatei vor dem Committen. Commit All kann Konflikte nicht automatisch lösen.
core-git-type-a-commit-summary-first = Geben Sie zuerst eine Commit-Zusammenfassung ein
core-git-amend-commit = Commit ändern
core-git-undo-commit = commit
core-git-amended-previous-commit = Vorheriger Commit geändert
core-git-committed = Commit
core-git-the-pull-request-has-an-invalid = Die Pull-Anfrage hat einen ungültigen Quell-Commit.
core-git-the-pull-request-changed-during-checkout = Der Pull Request wurde während des Checkouts geändert. Aktualisieren Sie ihn und versuchen Sie es erneut.
core-git-checked-out-the-pull-requests-source = Der Quell-Commit der Pull-Anfrage wurde ausgecheckt

core-git-created-branch-but-could-not-check =
    Zweig { $name } erstellt, konnte aber nicht ausgecheckt werden.

    { $message }

core-git-created-and-checked-out = Erstellt und ausgecheckt { $name }
core-git-created-branch = Branch { $name } erstellen
core-git-the-local-branch-is-protected-or = Der lokale Zweig ist geschützt oder entspricht nicht mehr dem zusammengeführten Commit.
core-git-deleted = { $name } gelöscht
core-git-the-remote-branch-is-no-longer = Die entfernte Verzweigung ist nicht mehr konfiguriert.
core-git-the-remote-branch-name-is-invalid = Der Remote-Branchname ist ungültig.
core-git-deleted-2 = { $remote_branch } gelöscht
core-git-the-branchs-upstream-changed-refresh-and = Der Zweig wurde geändert. Aktualisieren Sie und versuchen Sie es erneut.
core-git-the-branchs-upstream-configuration-has-several = Die Upstream-Konfiguration des Branches hat mehrere Einträge. Beheben Sie dies, bevor Sie den entfernten Branch löschen.
core-git-the-branchs-upstream-isnt-a-remote = Der Upstream des Zweiges ist kein Remote-Zweig.
core-git-pushes-to-several-or-no-addresses = { $remote } pusht an mehrere oder keine Adressen. { $remote_branch } separat löschen.
core-git-could-not-check-s-default-branch = Der Standardzweig von { $remote } konnte nicht überprüft werden, daher wurde nichts gelöscht: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } meldet keinen Standardzweig, also wurde nichts gelöscht. Löschen Sie { $remote_branch } separat.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } ist der Standardzweig des Remote-Servers, löschen Sie nur { $name } oder ändern Sie zuerst den Standardzweig auf dem Hosting-Dienst.
core-git-deleted-locally-could-not-delete = { $name } lokal gelöscht. Konnte { $remote_branch } nicht löschen.: { $message }
core-git-deleted-and = { $name } und { $remote_branch } gelöscht
core-git-renamed-to = Umbenannt { $old } nach { $new }
core-git-created-tag = Tag { $name } erstellen
core-git-deleted-tag = Tag { $name } löschen
core-git-choose-a-valid-tag-name = Wählen Sie einen gültigen Tag-Namen.
core-git-the-selected-remote-no-longer-exists = Der ausgewählte Remote existiert nicht mehr.
core-git-local-tag-no-longer-exists = Lokales Tag { $name } existiert nicht mehr.

core-git-pushed-tag =
    { $action ->
        [delete] Tag { $name } von { $remote } gelöscht
       *[push] Tag { $name } zu { $remote } gepusht
    }

core-git-fetched-all-remotes = Alle Remotes geholt
core-git-check-out-a-local-branch-before = Wechseln Sie vor dem Pull auf einen lokalen Branch.
core-git-set-an-upstream-branch-before-pulling = Setzen Sie einen Upstream-Zweig vor dem Ziehen.
core-git-pulled-fast-forward-only = Gezogen (nur Vorlauf)
core-git-pulled-rebase = Gepullt (rebase)
core-git-pulled = Gepullt
core-git-pull-local-branch = Pull (lokaler Zweig)
core-git-review-the-branch-and-destination-again = Überprüfen Sie den Branch und das Ziel erneut, bevor Sie einen Force Push durchführen.
core-git-the-branch-commit-push-destination-or = Der Zweig, der Commit, das Ziel des Push oder der Remote-Tipp hat sich nach der Bestätigung geändert.
core-git-pushed-the-reviewed-commit = Überarbeiteten Commit gepusht
core-git-push-is-not-available-when-in = Push ist nicht verfügbar, wenn sich der HEAD-Zustand getrennt befindet
core-git-this-repository-has-no-remote-to = Dieses Repository hat keinen Remote zum Pushen. Fügen Sie eines hinzu.
core-git-pushed-2 = { $branch } gepusht
core-git-force-pushed = Kraft gedrückt { $name }
core-git-local-branch-no-longer-exists = Lokale Niederlassung { $branch } existiert nicht mehr.
core-git-choose-a-server-remote-for-this = Wählen Sie einen Server-Remote für diesen Zweig, bevor Sie pushen.
core-git-the-branch-upstream-must-point-to = Der vorgelagerte Zweig muss auf einen entfernten Zweig verweisen.
core-git-the-branch-no-longer-exists = Der Branch existiert nicht mehr.
core-git-the-branchs-upstream-changed-during-the = Die Upstream-Information des Branches hat sich während des Fetches geändert. Versuchen Sie es erneut.
core-git-the-branch-or-its-upstream-no = Der Zweig oder sein Upstream existiert nicht mehr.
core-git-is-up-to-date-with = { $branch } ist auf dem neuesten Stand mit { $ref_name }
core-git-stashed-changes = Änderungen im Stash
core-git-finish-or-abort-the-current-git = Beenden oder abbrechen Sie die aktuelle Git-Operation, bevor Sie einen Hunk stashen.
core-git-stashed-the-selected-changes = Ausgewählte Änderungen gestashed
core-git-popped-stash = Stash abgerufen
core-git-applied-stash = Stash angewendet
core-git-created-from-stash = { $name } aus Stash erstellt
core-git-resolve-the-unmerged-files-before-deleting = Lösen Sie die nicht zusammengeführten Dateien auf, bevor Sie den Stash löschen.
core-git-deleted-stash = Stash gelöscht
core-git-choose-a-soft-mixed-or-hard = Wählen Sie einen weichen, gemischten oder harten Reset.
core-git-reset-branch = Branch zurückgesetzt
core-git-rebase-onto = Rebase auf { $ref_name }
core-git-rebased-onto = Auf { $ref_name } rebased
core-git-the-git-operation-changed-review-the = Der Git-Vorgang wurde geändert. Überprüfen Sie den aktuellen Status, bevor Sie abbrechen.
core-git-merge-aborted = Merge abgebrochen
core-git-unsupported-recovery-command = Nicht unterstützter Wiederherstellungsbefehl.
core-git-git-operation-updated = Git-Betrieb aktualisiert
core-git-rebase-aborted = Rebase abgebrochen
core-git-rebase-paused-amend-or-split-the = Ändern oder teilen Sie den Commit und wählen Sie dann Rebase fortsetzen aus.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase fortgesetzt
core-git-skipped-commit = Commit übersprungen
core-git-remote-refs-changed = Remote refs geändert
core-git-reset-the-current-bisect-before-starting = Setzen Sie den aktuellen Bisekt zurück, bevor Sie einen neuen beginnen.
core-git-no-bisect-is-in-progress = Es ist keine Bisect-Operation im Gange.
core-git-finish-the-current-git-operation-and = Beenden Sie die aktuelle Git-Operation und committen oder stashen Sie die verfolgten Änderungen zuerst.
core-git-choose-a-commit-for-this-bisect = Wählen Sie einen Commit für diesen Bisect-Schritt.
core-git-git-could-not-resolve-the-selected = Git konnte den ausgewählten Commit nicht auflösen.
core-git-choose-a-known-good-ancestor-of = Wählen Sie einen bekannten guten Vorfahren des schlechten Commits.
core-git-the-first-bad-commit-is-known = Der erste schlechte Commit ist bekannt. Setzen Sie diesen Bisekt zurück, um zu beenden.
core-git-unknown-bisect-action = Unbekannte Bisect-Aktion.
core-git-bisect-reset = Bisect-Reset
core-git-bisect-updated = Bisect aktualisiert
core-git-repository-maintenance-completed = Repository-Wartung abgeschlossen
core-git-commit-graph-updated = Commit-Grafik aktualisiert
core-git-choose-a-supported-maintenance-task = Wählen Sie eine unterstützte Wartungsaufgabe aus.
core-git-choose-an-existing-remote = Ein bestehendes Remote auswählen.
core-git-this-fetch-option-is-no-longer = Diese Fetch-Option ist für das ausgewählte Remote nicht mehr verfügbar.
core-git-fetched-repository-history = Abgerufene Repository-Historie
core-git-fetched = { $remote }: { $changes } geholt

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } Branch aktualisiert
               *[other] { $count } Branches aktualisiert
            }
        [added]
            { $count ->
                [one] { $count } Branch hinzugefügt
               *[other] { $count } Branches hinzugefügt
            }
       *[deleted]
            { $count ->
                [one] { $count } Branch gelöscht
               *[other] { $count } Branches gelöscht
            }
    }

core-git-fetched-remote-branches-already-up-to = Fetched { $remote }: Remote-Zweige sind bereits auf dem neuesten Stand
core-git-fetched-2 = { $remote } geholt
core-git-remote-updated = Remote aktualisiert
core-git-removed-remote = Remote { $name } entfernt
core-git-worktree-created-at = Worktree erstellt um { $path }
core-git-worktree-locked = Worktree gesperrt
core-git-worktree-unlocked = Worktree freigeschaltet
core-git-submodule-added = Submodul hinzugefügt
core-git-submodules-updated = Submodule aktualisiert
core-git-updated-the-submodule-url = Aktualisiert die Submodul-URL
core-git-the-submodule-has-local-work-commit = Das Submodul hat lokale Arbeitsdaten. Committen, stashen oder sichern Sie es vor der Entfernung.
core-git-the-submodule-folder-contains-local-files = Der Ordner des Submoduls enthält lokale Dateien, die Sie sichern sollten, bevor Sie das Modul entfernen.
core-git-removed-submodule = Submodul { $path } entfernt
core-git-its-upstream-changed = { $branch } (vorgelagert geändert)

core-git-deleted-branches =
    { $count ->
        [one] { $count } Zweig gelöscht
       *[other] { $count } Zweige gelöscht
    }

core-git-could-not-delete-2 = Konnte nicht löschen: { $failed }
core-git-opening-in-the-diff-tool = { $file } im diff-Tool öffnen
core-git-opening-in-the-merge-tool = Öffnen von { $file } im Merge-Tool
core-git-the-branch-changed-while-recompose-was = Der Zweig wurde geändert, während Recompose geöffnet war. Überprüfen Sie die Änderungen erneut.
core-git-the-staged-files-changed-while-recompose = Die vorgemerkten Dateien wurden geändert, während Recompose geöffnet war. Überprüfen Sie die Änderungen erneut.
core-git-the-proposed-commits-no-longer-cover = Die vorgeschlagenen Commits decken nicht mehr die zu rekomponierenden Dateien ab.
core-git-partially-composed-commits = Teilweise zusammengesetzte Commits
core-git-commit-of-completed-commits-remain-and = Commit { $number } von { $total }: { $message }. Abgeschlossene Commits bleiben erhalten und können rückgängig gemacht werden.
core-git-the-recomposed-tree-differs-from-the = Der neu zusammengesetzte Baum weicht vom Original ab.

core-git-composed-commits =
    { $count ->
        [one] { $count } zusammengesetzter Commit
       *[other] { $count } zusammengesetzte Commits
    }

core-git-created-commits =
    { $count ->
        [one] Erstellt { $count } Commit
       *[other] Erstellt { $count } Commits
    }

core-git-stash-the-selected-rename-by-itself = Das ausgewählte Rename wird selbst gestashed.
core-git-discard-the-selected-rename-by-itself = Verwerfen Sie die ausgewählte Umbenennen von selbst.
core-git-stashed-rename-to = Stashed umbenennen auf { $destination }
core-git-stashed-1-file = 1 Datei gestashed
core-git-cannot-stash-changes-one-of-the = Änderungen nicht stashen können – eine der Dateien hat keine Änderungen zum Stashen.

core-git-stashed-files =
    { $count ->
        [one] { $count } Datei gestashed
       *[other] { $count } Dateien gestashed
    }

core-git-commit-or-unstage-your-staged-changes = Führen Sie für die vorgemerkten Änderungen einen Commit durch oder entfernen Sie sie aus dem Index, bevor Sie die Datei aus dem Stash anwenden.
core-git-stash-or-commit-the-current-changes = Stashen oder committen Sie die aktuellen Änderungen in { $path }, bevor Sie die gestashte Version anwenden.
core-git-took-from-the-stash = { $path } aus dem Stash abgerufen
core-git-that-change-could-not-be-found = Diese Änderung konnte im Commit nicht gefunden werden.
core-git-could-not-revert-the-hunk-has = Konnte den Hunk nicht rückgängig machen: { $error } ({ $file } hat sich seit diesem Commit geändert)
core-git-revert-hunk-in = Rückkehr Hunk in { $file }
core-git-reverted-the-change-in-it-is = Die Änderung in { $file } wurde rückgängig gemacht; es ist jetzt eine nicht übertragene Änderung
core-git-the-hunk-could-not-be-reverted = Der Knoten konnte nicht rückgängig gemacht werden, da sich { $file } seitdem geändert hat: { $error }
core-git-patch-applied = Patch angewendet
core-git-git-lfs-enabled-for-this-repository = Git LFS für dieses Repository aktiviert
core-git-lfs-now-tracks = LFS verfolgt jetzt { $pattern }
core-git-lfs-no-longer-tracks = LFS verfolgt nicht mehr { $pattern }
core-git-lfs-files-downloaded = LFS-Dateien heruntergeladen
core-git-download-lfs-object = LFS-Objekt herunterladen
core-git-lfs-object-downloaded-to-the-local = LFS-Objekt in den lokalen Cache heruntergeladen
core-git-restore-lfs-file = LFS-Datei wiederherstellen
core-git-restored-the-lfs-working-file = Die LFS-Arbeitsdatei wurde wiederhergestellt
core-git-cache-cleanup-requires-a-remote-that = Für die Cachebereinigung ist eine Remote-Maschine erforderlich, die die Git LFS-Batch-Überprüfung unterstützt.
core-git-the-lfs-cache-changed-preview-cleanup = Der LFS-Cache wurde geändert. Vorschaubereinigung vor dem Bereinigen.
core-git-git-lfs-cache-cleaned-up = Git LFS-Cache bereinigt
core-git-locked = { $path } gesperrt
core-git-unlocked = { $path } entsperrt
core-git-added-to-gitignore = Hinzugefügt { $pattern } zu .gitignore
core-git-sparse-checkout-updated = Sparse Checkout aktualisiert
core-git-sparse-checkout-turned-off = Sparse Checkout deaktiviert
core-git-gitflow-has-been-initialized = Gitflow wurde initialisiert

core-git-started =
    { $kind ->
        [feature] Gestartet Feature '{ $name }'
        [release] Gestartet Release '{ $name }'
       *[hotfix] Gestartet hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Ein Zweig oder Tag wurde nach der Überprüfung geändert. Öffnen Sie die Gitflow-Fertigstellungsvorschau erneut.

core-git-finished =
    { $kind ->
        [feature] Feature '{ $name }' abgeschlossen
        [release] Release '{ $name }' abgeschlossen
       *[hotfix] Hotfix '{ $name }' abgeschlossen
    }

core-git-choose-a-commit-on-the-checked = Wählen Sie einen Commit auf dem ausgewählten Branch zur Korrektur aus.
core-git-finish-the-current-git-operation-before = Beenden Sie die aktuelle Git-Operation, bevor Sie einen Fixup-Commit erstellen.
core-git-fixup-commit = Commit zusammenführen
core-git-created-fixup-commit-from-staged-changes = Fixup-Commit aus vorgemerkten Änderungen erstellt.
core-git-the-branch-tip-or-base-changed = Der Branch, der Spitze oder die Basis hat sich nach Erstellung dieses Plans geändert. Öffnen Sie den Plan erneut und überprüfen Sie die aktuelle Historie.
core-git-interactive-rebase = Interaktive Rebase-Funktion
core-git-rebase-complete = Rebase abgeschlossen
core-git-the-rebase-paused-check-conflicts-or = Überprüfen Sie Konflikte oder das Git-Aktivitätsprotokoll und setzen Sie dann die Rebase fort, überspringen Sie sie oder brechen Sie sie ab.
core-git-the-cherry-pick-target-changed-review = Das Cherry-Pick-Ziel wurde geändert. Überprüfen Sie die ausgewählten Commits erneut.
core-git-interactive-cherry-pick = interaktives Cherry Pick
core-git-cherry-pick-complete = Cherry Pick abgeschlossen
core-git-choose-the-files-to-restore = Wählen Sie die Dateien zum Wiederherstellen aus.
core-git-none-of-these-files-exist-in = Keine dieser Dateien existiert in diesem Commit.
core-git-the-changes-were-kept-in-stashes = Die Änderungen wurden in Stashes gespeichert. Restore-Backup konnte nicht gespeichert werden.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] { $count } Datei von { $commit } wiederhergestellt
       *[other] { $count } Dateien von { $commit } wiederhergestellt
    }

core-git-choose-current-or-incoming-conflict-contents = Wählen Sie den aktuellen oder eingehenden Konfliktinhalt aus.
core-git-is-no-longer-an-unresolved-file = { $path } ist keine ungelöste Datei mehr. Aktualisieren Sie zuerst die Änderungen.
core-git-could-not-back-up = Konnte nicht gesichert werden { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    { $path }: { $error } konnte nicht wiederhergestellt werden. Der ursprüngliche Inhalt wird bei { $recovery } beibehalten.

core-git-took-current = Nahm den Strom
core-git-took-incoming = Eingeschickt
core-git-marked-resolved = Als gelöst markiert
core-git-marked-conflicted = Konflikt markiert
core-git-conflict-content-cannot-be-decoded = Konfliktinhalt enthält nicht dekodierbare Bytes. Wählen Sie die Repository-Kodierung oder konvertieren Sie die überprüften Ausgaben explizit in UTF-8.
core-git-saved-and-resolved = Gespeichert und gelöst { $file }
core-git-the-branch-or-target-no-longer = Der Zweig oder das Ziel existiert nicht mehr. Aktualisieren Sie das Repository und versuchen Sie es erneut.
core-git-fast-forwarded-to-2 = Schnellvorlauf { $ref_name } bis { $target }
core-git-open-the-worktree-that-has-checked = Öffnen Sie das Arbeitsverzeichnis, das { $ref_name } auscheckt, bevor Sie es fast-forwarden.
core-git-cannot-be-fast-forwarded-to = { $ref_name } kann nicht zu { $target } weitergeleitet werden.
core-git-upstream-removed = Upstream entfernt
core-git-now-tracks = { $branch } verfolgt jetzt { $upstream }
core-git-stash-message-updated = Stash-Nachricht aktualisiert
core-git-remote-added = Remote hinzugefügt

core-git-undo-discard =
    { $what ->
        [lines] Zeilen in { $file } verworfen
       *[hunk] Hunk in { $file } verworfen
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Zeilen vorgemerkt
               *[hunk] Hunk vorgemerkt
            }
        [unstage]
            { $what ->
                [lines] Zeilen nicht mehr vorgemerkt
               *[hunk] Hunk nicht mehr vorgemerkt
            }
       *[discard]
            { $what ->
                [lines] Zeilen verworfen
               *[hunk] Hunk verworfen
            }
    }
core-git-select-commits-to-cherry-pick = Commits zum Cherry Pick auswählen.
core-git-this-selection-includes-a-merge-commit = Diese Auswahl beinhaltet einen Merge-Commit. Cherry-picken Sie ihn einzeln, um seinen Haupt-Parent auszuwählen.

core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } Commit Cherry Pick
       *[other] { $count } Commits Cherry Pick
    }

core-git-auto-fetch-timed-out-fetch-manually = Auto-Fetch fehlgeschlagen. Führen Sie manuell aus, um es erneut zu versuchen.
core-git-auto-fetch-failed-fetch-manually-for = Auto-Fetch fehlgeschlagen. Führen Sie manuell einen Fetch durch, um weitere Informationen zu erhalten.
core-git-removed-stale-worktree-registration = Veraltete Worktree-Registrierung entfernt.
core-git-this-worktree-is-no-longer-stale = Dieser Worktree ist nicht mehr veraltet oder der Git-Link wurde geändert. Aktualisieren Sie und überprüfen Sie die Entfernung erneut.
core-git-worktree-removed = Worktree entfernt.
core-git-this-worktree-or-its-branch-changed = Dieses Arbeitsverzeichnis oder sein Branch wurde geändert. Aktualisieren und überprüfen Sie die Entfernung erneut.
core-git-the-branchs-upstream-changed-refresh-and-2 = Der Upstream des Branches hat sich geändert. Aktualisieren Sie und überprüfen Sie die Entfernung erneut.
core-git-could-not-delete-3 = { $message } konnte { $branch } nicht löschen: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } lokal gelöscht. Remote-Branch konnte nicht gelöscht werden.: { $detail }
core-git-deleted-4 = { $message } Gelöscht { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Ungelöste Änderungen bedürfen noch immer der Aufmerksamkeit in Working Changes.
core-git-working-tree-is-clean = { $operation }. Der Arbeitsbaum ist sauber.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Überprüfen Sie die Arbeitsänderungen. { $staged_count } vorgemerkte und { $unstaged_count } nicht vorgemerkte Einträge verbleiben.
core-git-refresh-working-changes-to-verify-what = { $operation }. Aktualisieren Sie die Arbeitsänderungen, um zu überprüfen, was übrig bleibt.
core-git-stash-git-saved-the-local-tracked = Stash · Git hat die lokalen verfolgten Änderungen vorübergehend gespeichert.
core-git-pull-integration-stopped-on-conflicts = Pull · Integration auf Konflikte gestoppt.
core-git-pull-the-command-stopped-see-the = Pull · Der Befehl wurde gestoppt. Siehe die Git-Ausgabe unten.
core-git-pull-the-branch-tip-stayed-the = Pull · Der Branch-Tip blieb gleich.
core-git-pull-updated-the-checked-out-branch = Pull · Der ausgecheckte Zweig wurde aktualisiert.
core-git-reapply-git-hit-conflicts-and-kept = · Git hat Konflikte gefunden und eine Kopie in Stashes gespeichert.
core-git-reapply-git-hit-conflicts-look-in = · Git-Konflikte treffen. Suchen Sie in Stashes nach der beibehaltenen Kopie.
core-git-reapply-git-restored-the-local-changes = · Git hat die lokalen Änderungen wiederhergestellt.
core-git-reapply-git-did-not-report-a = · Git hat keine vollständige Wiederherstellung gemeldet.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Führen Sie für die vorgemerkten Änderungen einen Commit durch oder entfernen Sie sie aus dem Index, bevor Sie diese Umbenennung aus dem Stash wiederherstellen.
core-git-resolve-the-existing-conflicts-before-restoring = Lösen Sie die bestehenden Konflikte, bevor Sie einen weiteren Stash wiederherstellen.
core-git-the-stash-list-changed-select-the = Die Stash-Liste wurde geändert. Wählen Sie den Stash erneut aus, bevor Sie ihn wiederherstellen.
core-git-git-could-not-restore-the-original = { $success }. Git konnte den ursprünglichen Staging-Zustand nicht wiederherstellen.
core-git-cannot-discard-changes-while-is-in = Änderungen können nicht verworfen werden, während "{ $path }" verwendet wird. Schließen Sie das Programm damit und versuchen Sie es erneut.

core-git-git-saved-a-backup-in-stashes =
    Git hat ein Backup in Stashes gespeichert, bevor die Bereinigung fehlgeschlagen ist. Einige Änderungen wurden möglicherweise bereits entfernt.
    { $message }

core-git-discarded-changes-a-backup-is-available = Verworfene Änderungen. Eine Sicherung ist unter Aktionen verfügbar.
core-git-discarded-changes-the-backup-was-kept = Verworfene Änderungen. Das Backup wurde in Stashes aufbewahrt.
core-git-return-to-the-original-branch-and = Das Repository hat sich geändert. Kehren Sie zum ursprünglichen Branch und Commit zurück, bevor Sie diese Aktion rückgängig machen oder wiederholen.
core-git-this-branch-or-its-settings-changed = Dieser Zweig oder seine Einstellungen wurden nach Undo geändert; es wird abgelehnt, ihn zu löschen.
core-git-the-deleted-branch-or-its-settings = Der gelöschte Branch oder seine Einstellungen wurden extern neu erstellt. Ablehnung des Überschreibens.
core-git-the-renamed-branch-moved-or-no = Der umbenannte Branch wurde verschoben oder existiert nicht mehr.
core-git-this-branch-has-changed-since-the = Dieser Zweig hat sich seit der aufgezeichneten Aktion geändert; er weigert sich, seine neuen Commits zu löschen.
core-git-return-to-the-created-branch-before = Zur erstellten Branch zurückkehren, bevor deren Erstellung rückgängig gemacht wird.
core-git-return-to-the-original-checkout-before = Zur ursprünglichen Checkout-Position zurückkehren, bevor die Branch-Erstellung wiederholt wird.
core-git-return-to-the-branch-and-commit = Kehren Sie zu dem Branch und Commit zurück, auf dem der Reset ausgeführt wurde, bevor Sie ihn rückgängig machen oder wiederholen.
core-git-stash-or-commit-your-changes-before = Stash oder commiten Sie Ihre Änderungen, bevor Sie einen Hard Reset rückgängig machen oder wiederholen.
core-git-the-working-tree-changed-after-undo = Das Arbeitsverzeichnis hat sich nach Undo geändert. Verwerfen Sie die beabsichtigten Dateien erneut anstelle dieser Aktion wiederholen.
core-git-check-out-another-branch-before-undoing = Einen anderen Branch auschecken, bevor dieses Fast-Forward rückgängig gemacht oder wiederholt wird.
core-git-the-branch-moved-after-this-fast = Der Zweig bewegte sich nach diesem Schnellvorlauf; er weigerte sich, es rückgängig zu machen oder wiederherzustellen.
core-git-the-checkout-stash-is-no-longer = Der Checkout-Stash ist nicht mehr in Stashes vorhanden.
core-git-could-not-find-the-checkout-stash = Checkout Stash nicht gefunden: { $error }
core-git-the-working-tree-has-changes-or = Der Arbeitsbaum hat Änderungen oder konnte nicht überprüft werden. Der Stash wurde beibehalten.
core-git-could-not-restore-the-checkout-stash = Konnte den Checkout-Stash nicht wiederherstellen. Er wurde beibehalten. { $message }
core-git-restored-the-stashed-changes = Gestashed Änderungen wiederhergestellt.
core-git-restored-the-stashed-changes-review-stashes = Stashed Änderungen wiederhergestellt. Überprüfen Sie Stashes auf die gespeicherte Kopie.
core-git-nothing-to-undo = Nichts zu rückgängig machen
core-git-undo-successful = Undo Erfolgreich: { $label }
core-git-undo-failed = Undo fehlgeschlagen: { $message }
core-git-nothing-to-redo = Keine Wiederholung möglich
core-git-redo-successful = Wiederherstellen erfolgreich: { $label }
core-git-redo-failed = Redo fehlgeschlagen: { $message }
core-git-cannot-safely-verify-a-non-utf = Ein nicht-UTF-8-Dateiname kann nicht sicher für die Wiederherstellung überprüft werden.
core-git-saved-tag-target-invalid = Das gespeicherte Tag-Ziel ist ungültig. Das Tag wurde nicht geändert.
core-git-persistent-undo-unavailable = Konnte Undo nicht bei { $path } laden: { $error }. Bestehende Dateien werden beibehalten. Beheben Sie das Speicherproblem und starten Sie GitCraft neu, bevor Sie die Historie speichern.
core-git-show-whitespace-changes-to-change-parts = Zeigen Sie alle Whitespace-Änderungen für stage, discard, stash oder revert von Teilen dieses Diff an.
core-git-select-paths-first = Wählen Sie mindestens eine Datei aus.
core-git-resolution-saved-not-staged = { $file } wurde in das Arbeitsverzeichnis gespeichert, aber GitCraft konnte die Auflösung nicht vormerken. Überprüfen Sie die Arbeitsdatei und den Index. { $message }
core-git-keep-one-commit = Behalten Sie beim Umschreiben des gesamten Branches mindestens einen Commit bei.
core-git-empty-pick = Bei diesem Cherry-Pick gibt es keine Änderungen mehr zu committen. Wählen Sie „Commit überspringen“, um fortzufahren.
core-git-revert-side = Rücknahme von { $subject }
core-git-pick-paused = Cherry-Pick pausiert. Lösen Sie die Konflikte und fahren Sie fort oder überspringen Sie diesen Commit.
core-git-stash-path-collision = Verschieben Sie { $file } oder benennen Sie die Datei um, bevor Sie diesen Stash wiederherstellen. Eine nicht verfolgte Datei daraus würde einen vorhandenen Pfad überschreiben.
core-git-discard-needs-history = Damit GitCraft Ihre Dateien vor dem Verwerfen sichern kann, ist ein erster Commit erforderlich. Erstellen Sie zuerst einen Commit.
core-git-push-reset-upstreams = Dieser Branch hat mehrere Upstream-Branches. Entfernen Sie die bestehende Upstream-Konfiguration, legen Sie einen einzigen Upstream fest und pushen Sie erneut.
core-git-pull-upstream-gone = Der Upstream-Branch { $upstream } fehlt. Aktualisieren Sie die Remote-Branches mit Fetch oder wählen Sie über „Upstream einstellen“ einen anderen Branch.
