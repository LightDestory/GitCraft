repo-base-version = Basisversion
repo-common-ancestor = Gemeinsamer Vorfahre
repo-copy-base-version = Basisversion kopieren
repo-the-base-file-is-empty = Die Basisdatei ist leer.
repo-review-this-encoding-before-saving = Überprüfen Sie diese Codierung vor dem Speichern
repo-some-original-bytes-could-not-be = Einige ursprüngliche Bytes konnten nicht dekodiert werden. Wählen Sie die korrekte Repository-Kodierung, um sie zu erhalten. Die Konvertierung dieser Ausgabe in UTF-8 speichert den angezeigten Text und kann nicht dekodierbare Bytes ersetzen.
repo-convert-output-to-utf-8 = Ausgabe in UTF-8 konvertieren
repo-saved-conflict-markers-remain-to-resolve = { $file } gespeichert; Konfliktmarker müssen noch aufgelöst werden
repo-save-this-file-as-utf-8 = Diese Datei als UTF-8 speichern?
repo-the-current-encoding-cannot-preserve-all = Die aktuelle Kodierung kann nicht alle Zeichen speichern. Die Originaldatei bleibt unverändert. Konvertieren Sie sie in UTF-8 mit Byte-Order-Markierung?
repo-save-as-utf-8 = Speichern als UTF-8
repo-loading-conflict = Konflikt wird geladen…
repo-keep-deletion = Löschung beibehalten
repo-keep-modified-file = Modifizierte Datei behalten
repo-take-current = Aktuelle Version übernehmen ({ $branch })
repo-take-incoming = Eingehende Version übernehmen ({ $branch })
repo-keep-current = Aktuelle Version behalten
repo-keep-incoming = Eingehende Version behalten
repo-previous-conflict = Vorheriger Konflikt
repo-next-conflict = Nächster Konflikt
repo-conflict-of = Konflikt { $current } von { $total }
repo-next-unresolved-file = Nächste ungelöste Datei
repo-hide-base = Basis ausblenden
repo-show-base = Basis anzeigen
repo-inspect-the-common-ancestor-from-gits = Untersuchen Sie den gemeinsamen Vorfahren aus Gits Konfliktindex
repo-no-base-added-on-both-sides = Keine Basis · Auf beiden Seiten hinzugefügt
repo-no-base-version = Keine Basisversion
repo-base-preview-unavailable-for-binary-conflicts = Vorschaubasis für binäre Konflikte nicht verfügbar

repo-files-left =
    { $count ->
        [one] { $count } Datei verbleiben
       *[other] { $count } Dateien übrig
    }

repo-deleted-in-modified-in = { $deleted } gelöscht, { $modified } geändert.
repo-this-is-a-binary-file-so = Dies ist eine Binärdatei, deren Zeilen hier nicht zusammengeführt werden können. Wählen Sie, welche Version Sie behalten möchten, mit Aktuelle Version übernehmen oder Eingehende Version übernehmen.
repo-this-file-has-no-conflict-markers = Diese Datei hat keine Konfliktmarkierungen. Wählen Sie aus der Dateiliste die Version aus, die Sie behalten möchten, oder markieren Sie sie als gelöst.
repo-take-all = Nehmen Sie alle
repo-no-lines-on-this-side = (keine Zeilen auf dieser Seite)
repo-take-this-line = Nehmen Sie diese Linie
repo-conflict-markers-remain = Konfliktmarker bleiben

repo-conflicts-left =
    { $count ->
        [one] { $count } Konflikt verblieben
       *[other] { $count } Konflikte verblieben
    }

repo-edited-by-hand = manuell bearbeitet
repo-all-conflicts-decided = Alle Konflikte entschieden
repo-output = Ausgabe
repo-create-conflict-chunks = Konflikt-Chunks erstellen
repo-save-output = Ausgabe speichern
repo-type-in-the-output-directly = Direkt in die Ausgabe eingeben
repo-auto-resolve-with-ai = Mit KI automatisch auflösen
repo-resolving = Auflösung…
repo-ask-the-ai-preferences-ai-to = Bitten Sie die KI ({ core-ai-settings }), beide Seiten zusammenzufügen; überprüfen Sie das Ergebnis vor dem Speichern

repo-ai-confidence =
    { $confidence ->
        [high] Hohe Sicherheit
        [medium] Mittlere Sicherheit
       *[low] Geringe Sicherheit
    }

repo-the-conflict-or-your-output-changed = Der Konflikt oder die Ausgabe hat sich geändert. Der veraltete KI-Vorschlag wurde nicht angewendet.
repo-the-output-was-being-saved-so = Die Ausgabe wurde gespeichert, daher wurde der KI-Vorschlag nicht angewendet. Fragen Sie erneut, wenn der Speicher abgeschlossen ist.
repo-the-update-is-installing-so-the-ai = GitCraft installiert ein Update, so dass der KI-Vorschlag nicht angewendet wurde.
repo-ai-suggestion-is-in-the-output = AI-Vorschlag ist in der Ausgabe - überprüfen Sie es, dann speichern Sie die Ausgabe
repo-file-history = Datei-Verlauf
repo-close-esc = Schließen (Esc)
repo-apply-gits-blame-ignore-lists-including = Git's Blame-Ignorierelisten anwenden, einschließlich .git-blame-ignore-revs, falls vorhanden
repo-ignore-revisions = Revisionen ignorieren
repo-blame = Blame
repo-history = Verlauf
repo-could-not-load-file-history = Dateiverlauf konnte nicht geladen werden: { $error }
repo-retry = Wiederholen
repo-loading-history = Verlauf laden…
repo-no-commits-touch-this-file = Keine Commits berühren diese Datei.
repo-working-folder-current = Arbeitsordner (aktuell)
repo-copied-from = Kopiert von
repo-renamed-from = Umbenannt von
repo-path-then = Pfad dann: { $path }
repo-double-click-to-view-on-the = Doppelklicken, um auf dem Graphen zu sehen

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Doppelklicken, um auf dem Graphen zu sehen

repo-load-older-history = Ältere Historie laden
repo-loading-older-history = Ältere Geschichte wird geladen…
repo-retry-older-history = Ältere Historie erneut versuchen
repo-view-on-graph = Ansicht auf Grafik
repo-loading-blame = Blame laden…
repo-loading-file-history = Dateiverlauf laden…
repo-select-a-revision-from-this-files = Eine Revision aus der geladenen Historie dieser Datei auswählen, um deren Blame anzuzeigen.
repo-this-commit-is-outside-the-loaded = Dieser Commit befindet sich außerhalb des geladenen Graphen oder seiner aktuellen Filter. Der Dateiverlauf ist noch offen.
repo-loading = Laden…
repo-this-file-exceeds-the-preview-limit = Diese Datei überschreitet die Vorschaugrenze. Öffnen Sie sie in einem externen Editor, um sie zu überprüfen.
repo-binary-file = Binärdatei

repo-blame-line-count =
    { $count ->
        [one] { $count } Linie
       *[other] { $count } Linien
    }

repo-copy-file-text = Dateitext kopieren
repo-you = Sie
repo-blame-uncommitted = nicht committet

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Klicken Sie, um auf den Graphen zu schauen

repo-not-committed-yet = Noch nicht besetzt
repo-blame-revision-actions = Blame-Revisionen
repo-view-previous-revision = Vorherige Revision anzeigen
repo-no-previous-revision = Keine vorherige Revision
repo-view-originating-commit = Ursprünglichen Commit anzeigen
repo-copy-commit-sha = Kopieren des SHA-Commits
repo-detached = Abgekoppeltes { $sha }
repo-no-remote = Kein Remote
repo-last-fetch-failed = Letzter fetch fehlgeschlagen
repo-auto-fetch-off = Automatischer Fetch deaktiviert
repo-fetch-pending = Pending Fetch
repo-fetch-overdue = Overdue Fetch
repo-fetched-recently = Recently Fetched
repo-local-work = Lokale Arbeit
repo-reviews = Bewertungen
repo-open-a-repository-to-see-its = Repository öffnen, um die Arbeitsänderungen, Arbeitsverzeichnisse und den Fetch-Status zu sehen.
repo-open-a-repository = Ein Repository öffnen
repo-filter-repositories-or-branches = Repositories oder Zweige filtern
repo-no-open-repositories-match-this-filter = Keine offenen Repositories entsprechen diesem Filter.
repo-open-a-git-repository = Ein Git-Repository öffnen
repo-merge-in-progress = Merge im Gange
repo-rebase-in-progress = Rebase in Bearbeitung
repo-cherry-pick-in-progress = Cherry-pick in Arbeit
repo-revert-in-progress = Revert im Gange
repo-git-operation-in-progress = Git-Operation im Gange
repo-repository-unavailable = Repository nicht verfügbar
repo-repository-unavailable-showing-last-known-detail = Repository nicht verfügbar. Zeigt zuletzt bekannte Details an.
repo-working-tree-clean = Arbeitsbaum sauber
repo-staged-and-unstaged = Vorgemerkt { $staged } · Nicht vorgemerkt { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } verknüpftes Arbeitsverzeichnis
       *[other] { $count } verknüpfte Arbeitsverzeichnisse
    }

repo-last-successful-fetch = Letzter erfolgreicher Fetch { $time }
repo-repository-details-pending = Repository Details ausstehend
repo-open-working-changes = Arbeitsänderungen öffnen
repo-open-working-changes-for = Öffnen Sie Arbeitsänderungen für { $repository }
repo-there-are-no-commits-to-rebase = Es gibt keine Commits zum Rebase.
repo-some-selected-commits-are-no-longer = Einige ausgewählte Commits sind nicht mehr im Graphen, wählen Sie sie erneut aus.
repo-cherry-pick-a-merge-commit-individually = Einen Merge-Commit einzeln cherry-picken, um den Elternteil zur Vergleichsbasis auszuwählen.
repo-no-commits-to-review = Keine Commits zum Überprüfen
repo-and-more = Und { $count } weitere.

repo-merge-commits-excluded =
    Merge-Commits erfordern ein einzelnes Cherry-Pick, um einen Elternteil auszuwählen. Andere ausgewählte Commits überprüfen?

    Aus dem Plan ausgeschlossen
    { $names }

repo-review-commits =
    { $count ->
        [one] { $count } Commit überprüfen
       *[other] { $count } Commits überprüfen
    }

repo-review-selected-commits = Ausgewählte Commits überprüfen

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Umbenennung ändert die ID dieses Commits. Überprüfen Sie die Nachricht vor dem Speichern. Sie können dies mit { app-undo } rückgängig machen.
        [one] Umbenennung ändert die ID dieses Commits und die IDs von { $newer } neueren Commits. Überprüfen Sie die Nachricht vor dem Speichern. Sie können dies mit { app-undo } rückgängig machen.
       *[other] Umbenennung ändert die ID dieses Commits und die IDs von { $newer } neueren Commits. Überprüfen Sie die Nachricht vor dem Speichern. Sie können dies mit { app-undo } rückgängig machen.
    }

repo-commit-message-first-line-is-the = Commit-Nachricht (erste Zeile ist die Zusammenfassung)
repo-rename-commit = Umbenennen eines Commit

repo-drop-commits-confirm =
    { $count ->
        [one] Bist du sicher, dass du { $count } Commit löschen willst?
       *[other] Bist du sicher, dass du { $count } Commits löschen willst?
    }

repo-pick-commits-next-to-each-other = Picke Commits nebeneinander auf dem ausgecheckten Zweig, um sie zu squashen.
repo-pick-commits-next-to-each-other-2 = Pick commits nebeneinander, um sie zu zerquetschen.
repo-there-is-no-older-commit-to = Es gibt keinen älteren Commit, in den man squaschen kann.
repo-pick = Auswählen
repo-reword = Umformulieren
repo-squash = Squashen
repo-fixup = Korrigieren
repo-edit = Bearbeiten
repo-drop = Entfernen
repo-interactive-cherry-pick = Interaktives Cherry Pick
repo-interactive-rebase = Interaktives Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } Commit auf { $onto }
       *[other] Cherry picking { $count } Commits auf { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Rebasing { $count } Commit auf { $onto }
       *[other] Rebasing { $count } Commits auf { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing von { $count } Commit auf den Anfang der Historie
       *[other] Rebasing von { $count } Commits auf den Anfang der Historie
    }

repo-cancel-esc = Abbrechen (Esc)
repo-newest-at-the-top-drag-rows = Neueste oben. Zeilen ziehen oder Strg+↑ ↓ zum Neuordnen. Squash kombiniert Nachrichten, Fixup behält die frühere Nachricht, und Edit pausiert für Änderungen.
repo-skip-checks-that-git-allows-rewording = Prüfungen überspringen, die Git beim Ändern der Commit-Nachricht umgehen lässt
repo-move-down-ctrl = Nach unten bewegen (Ctrl+↓)
repo-move-up-ctrl = Nach oben verschieben (Ctrl+↑)
repo-finish-editing-the-message-first = Beenden Sie zuerst die Bearbeitung der Nachricht
repo-run-after-this-commit = Nach diesem Commit ausführen
repo-optional-shell-command = Optionaler Shell-Befehl
repo-run = { $command } ausführen
repo-update-message = Nachricht aktualisieren
repo-cancel = Abbrechen
repo-start-cherry-pick = Cherry Pick starten
repo-start-rebase = Rebase starten
repo-cancel-cherry-pick = Abbrechen Cherry Pick
repo-cancel-rebase = Rebase abbrechen
repo-reset = Zurücksetzen
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } von { $total } Commit behalten
       *[other] { $kept } von { $total } Commits behalten
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } von { $total } Commit behalten · der erste Commit wird ausgewählt, da er keinen früheren Commit hat, mit dem er kombiniert werden kann
       *[other] { $kept } von { $total } Commits werden beibehalten · der erste Commit wird ausgewählt, da er keinen früheren Commit hat, mit dem er kombiniert werden kann
    }

repo-failed-at = { $name } scheiterte bei { $time }.
repo-last-succeeded-at = { $name } gelang es zuletzt bei { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Alles abrufen
repo-no-matching-fetch-recorded-in-this = In dieser GitCraft-Sitzung wurde kein passender Fetch aufgezeichnet.
repo-create-branch = Branch erstellen
repo-rename-branch = Zweig umbenennen
repo-delete-branch = Zweig löschen
repo-checkout = Auschecken
repo-set-upstream = Upstream festlegen
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Merge
repo-abort-merge = Merge abbrechen
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Tragen Sie stash auf
repo-create-branch-from-stash = Zweig aus dem Stash erstellen
repo-discard-changes = Änderungen verwerfen
repo-delete-file = Datei löschen
repo-download-lfs-object = LFS-Objekt herunterladen
repo-restore-lfs-working-file = LFS Arbeitsdatei wiederherstellen
repo-update-submodule-url = Submodul-URL aktualisieren
repo-git-operation = Git-Operation
repo-staging = Staging…
repo-staging-all-changes = Alle Änderungen ins Staging bringen…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Alle Änderungen unstage…
repo-updating = Aktualisieren…
repo-fetching = Fetchen…
repo-fetching-history = Verlauf abrufen…
repo-pulling = Pullen…
repo-pushing = Pushen…
repo-pushing-tag = Tag pushen…
repo-deleting-remote-tag = Entfernen von Remote-Tag…
repo-committing = Committen…
repo-checking-out = Wechseln…
repo-checking-out-remote-branch = Remote-Branch auschecken…
repo-merging = Zusammenführen…
repo-rebasing = Umformen…
repo-downloading-lfs-object = LFS-Objekt herunterladen…
repo-restoring-lfs-working-file = Wiederherstellen der LFS-Arbeitsdatei…
repo-stashing = Stash…
repo-working = Arbeiten…
repo-the-repository-read-stopped-unexpectedly = Der Repository-Lesevorgang wurde unerwartet gestoppt.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft hat aufgehört, Dateiänderungsereignisse vom System zu empfangen, sodass Änderungen, die außerhalb des Systems vorgenommen wurden, möglicherweise erst angezeigt werden, wenn Sie die Seite aktualisieren: { $error }
repo-changes-made-outside-gitcraft-wont-show = Änderungen, die außerhalb von GitCraft vorgenommen wurden, werden erst angezeigt, wenn Sie aktualisieren: { $error }
repo-the-repository-is-no-longer-open = Das Repository ist nicht mehr geöffnet.
repo-choose-what-to-do-with-your = Wählen Sie aus, was Sie mit Ihren nicht übertragenen Änderungen tun wollen, bevor Sie { $target } auschecken.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Änderungen anwenden: kompatible Änderungen übernehmen und vorgemerkte Dateien vorgemerkt lassen.

repo-checkout-stash-and-commit =
    { "" }

    Stash: vorgemerkte, nicht vorgemerkte und nicht verfolgte Arbeit in einem benannten Stash speichern.

    Commit zuerst: Bleiben Sie auf dem aktuellen Branch und öffnen Sie das Commit-Panel.

repo-checkout-discard-details =
    { "" }

    Verwerfen: Löschen nicht übertragener Änderungen nach der Bestätigung.

repo-local-changes-block-checkout = Lokale Änderungen blockieren Checkout
repo-switch-with-uncommitted-changes = Wechseln mit nicht übertragenen Änderungen?
repo-bring-changes = Bringen Sie Veränderungen
repo-stash-and-continue = Stash und fortfahren
repo-stash-and-switch = Stash und Schalter
repo-commit-first = Zuerst committen
repo-discard-and-switch = Verwerfen und wechseln
repo-discard-changes-and-switch = Änderungen verwerfen und wechseln?
repo-staged-unstaged-and-untracked-changes-will = Vorgemerkte, nicht vorgemerkte und nicht verfolgte Änderungen werden verworfen, bevor { $target } ausgezogen wird. GitCraft behält eine Wiederherstellungs-Backup.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integriert Änderungen aus Ihrem konfigurierten Upstream und kann Sie bitten, lokale Änderungen zuerst zu stashen.

repo-the-remote-branch-has-commits-you =
    Der entfernte Branch hat Commits, die du nicht hast. Fetch { $remote }, um die neuesten Referenzen zu überprüfen.{ $pull }

    Force Push sendet { $branch } an { $remote }/{ $destination } und ersetzt den überprüften Remote-Tipp, Git lehnt das Update ab, wenn sich der Remote erneut ändert.

repo-push-rejected = Push wurde abgelehnt
repo-fetch-remote = Remote abrufen
repo-force-push = Push erzwingen
repo-no-remote-to-push-to = Kein Remote zum Pushen
repo-this-repository-has-no-remote-to = Dieses Repository hat keinen Remote zum Pushen. Möchten Sie einen hinzufügen? Verbinden Sie eine bestehende URL oder erstellen Sie ein Repository auf einem verbundenen Hosting-Konto.
repo-add-remote = Remote hinzufügen
repo-update-push-destination = Push-Ziel aktualisieren
repo-the-remote-or-push-destination-needs = Das entfernte oder Push-Ziel benötigt eine neue Überprüfung. Fetch die Remotes, prüfen Sie das Ziel und seine neuesten Commits, und versuchen Sie dann den Push erneut, um den neuen Zustand zu überprüfen. Pull kann Sie durch das temporäre Stashen lokaler Änderungen führen, falls diese die Integration blockieren.
repo-fetch-remotes = Remotes abrufen
repo-remote-rejected-the-push = Remote lehnte den Push ab

repo-review-the-servers-reason-and-use =
    Überprüfen Sie den Grund des Servers und verwenden Sie ein erlaubtes Ziel oder lösen Sie die angegebene Anforderung, bevor Sie es erneut versuchen.

    { $details }

repo-open-terminal = Terminal öffnen
repo-local-changes-block-the-pull = Lokale Änderungen blockieren den Pull
repo-stash-and-pull = Stash und Pull
repo-ssh-found-a-different-key-than = SSH fand einen anderen Schlüssel als der für diesen Host gespeichert. Bitten Sie den Serveradministrator, den neuen Fingerabdruck zu bestätigen. Nach der Überprüfung aktualisieren Sie den Eintrag des Hosts in Ihrer SSH known_hosts-Datei und versuchen Sie den Git-Befehl erneut.
repo-ssh-could-not-verify-the-servers = SSH konnte die Identität des Servers nicht überprüfen. Überprüfen Sie den erwarteten Fingerabdruck bei Ihrem Host- oder Serveradministrator. Versuchen Sie den Git-Befehl in einem Terminal erneut und akzeptieren Sie den Schlüssel nur, wenn der angezeigte Fingerabdruck übereinstimmt.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Fingerabdruck von SSH gemeldet: { $fingerprint }

repo-ssh-host-key-changed = SSH Hostschlüssel geändert
repo-ssh-host-key-needs-verification = SSH-Hostschlüssel muss verifiziert werden

repo-working-in-repositories =
    { $count ->
        [one] Arbeiten in { $count } Repository…
       *[other] Arbeiten in { $count } Repositories…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] { $count } .orig Backup-Datei entfernt
       *[other] { $count } .orig Backup-Dateien entfernt
    }

repo-squash-merge-into = Squash { $branch } in { $into } zusammenführen
repo-all = Alle
repo-changes = Änderungen
repo-behind = Hinter
repo-missing = Fehlt
repo-workspace = Arbeitsbereich
repo-add-from-hosting-services = Hinzufügen von Hosting-Diensten
repo-close = Schließen
repo-search-repositories = Repositories suchen
repo-clone-with = Klonen mit
repo-for-newly-added-repositories = für neu hinzugefügte Repositories
repo-no-hosting-account-is-connected-connect = Kein Hosting-Konto ist verbunden. Verbinden Sie GitHub, GitLab, Bitbucket oder Azure DevOps in Einstellungen, um seine Repositories auflisten zu können.
repo-loading-repositories = Laden von Repositories…
repo-no-repositories = Keine Repositories.
repo-private = Privat

repo-add-count-repositories =
    { $count ->
        [one] { $count } Repository hinzufügen
       *[other] { $count } Repositories hinzufügen
    }

repo-clone-after-adding = Klonen nach dem Hinzufügen
repo-open-integrations = Offene Integrationen
repo-select-at-least-one-repository = Wählen Sie mindestens ein Repository aus

repo-added-repositories-to-workspace =
    { $count ->
        [one] { $count } Repository zum Arbeitsbereich hinzugefügt
       *[other] { $count } Repositories zum Arbeitsbereich hinzugefügt
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Dieses Repository ist bereits im Arbeitsbereich
       *[other] Diese Repositories sind bereits im Arbeitsbereich
    }

repo-choose-where-to-clone-the-new = Wählen Sie aus, wo die neuen Repositories geklont werden sollen
repo-this-workspace-no-longer-exists = Dieser Arbeitsbereich existiert nicht mehr.
repo-change-workspace-colour = Arbeitsbereichsfarbe ändern
repo-workspace-colour = Arbeitsverzeichnisfarbe
repo-colour = Farbe { $number }
repo-export = Exportieren
repo-save-this-workspace-as-a-file = Speichern Sie diesen Arbeitsbereich als Datei zum Freigeben oder Sichern
repo-add-a-folder-a-remote-url = Hinzufügen eines Ordners, einer Remote-URL oder eines gehosteten Repositories
repo-add-repositories = Repositories hinzufügen

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } Konflikt
               *[other] { $count } Konflikte
            }
        [changes] { $count } mit Änderungen
        [behind] { $count } hinter
       *[missing] { $count } fehlt
    }

repo-read-branch-and-working-copy-status = Lesen Sie den Status von Zweig und Arbeitskopie erneut
repo-refresh = Aktualisieren
repo-fetch-every-cloned-repository = Jeden geklonten Repository abrufen
repo-pull-all = Ziehen Sie alle
repo-pull-every-cloned-repository = Jeden geklonten Repository pullen
repo-open-all = Alle öffnen
repo-open-every-cloned-repository-in-tabs = Jedes geklonte Repository in Tabs öffnen
repo-clone-missing = Klon fehlt
repo-clone-the-missing-repositories-that-have = Klonen Sie die fehlenden Repositories, die eine gespeicherte Remote-Verbindung haben
repo-this-workspace-has-no-repositories-yet = Dieser Arbeitsbereich hat noch keine Repositories. Fügen Sie einen Ordner oder eine Remote-URL hinzu.
repo-no-repositories-to-show = Keine Repositories zum Anzeigen.
repo-no-repositories-match-this-search-or = Es gibt keine Repositories, die dieser Suche oder diesem Filter entsprechen.
repo-choose-where-to-clone-the-missing = Wählen Sie aus, wo die fehlenden Repositories geklont werden sollen
repo-removed-the-repository-from-the-workspace = Das Repository wurde aus dem Arbeitsbereich entfernt
repo-choose-where-to-clone-the-repository = Wählen Sie aus, wo das Repository geklont werden soll
repo-choose-the-repository-folder = Wählen Sie den Repository-Ordner
repo-export-workspace = Arbeitsbereich exportieren
repo-gitcraft-workspace = GitCraft-Arbeitsbereich
repo-could-not-write-the-workspace = Der Arbeitsbereich konnte nicht geschrieben werden: { $error }
repo-exported-the-workspace-to = Exportiert den Arbeitsbereich auf { $file }
repo-choose-a-gitcraft-workspace-file = Wählen Sie eine GitCraft-Arbeitsbereichsdatei aus

repo-imported-repositories-into =
    { $count ->
        [one] { $count } Repository in { $name } importiert
       *[other] { $count } Repositories in { $name } importiert
    }

repo-remote-url = Remote-URL
repo-local-folder = Lokaler Ordner
repo-add-a-local-folder-a-remote = Fügen Sie einen lokalen Ordner, eine Remote-URL zum späteren Klonen oder bereits geöffnete Repositories in GitCraft hinzu.
repo-browse-hosted-repositories = Gehostete Repositories durchsuchen…
repo-add = Hinzufügen
repo-enter-a-repository-url-or-path = Geben Sie eine Repository-URL oder einen Pfad ein, ohne Befehlsoptionen
repo-is-not-a-git-repository = { $folder } ist kein Git-Repository
repo-choose-a-folder-enter-a-remote = Wählen Sie einen Ordner, geben Sie einen Remote-Ort ein oder wählen Sie ein Repository aus
repo-choose-a-repository-to-add = Wählen Sie ein Repository zum Hinzufügen aus
repo-no-missing-repository-has-a-saved = Kein fehlendes Repository hat ein gespeichertes Remote. Verwenden Sie Suchen… (Locate…) um einen bestehenden Ordner zu verknüpfen.
repo-every-repository-in-this-workspace-is = Jedes Repository in diesem Arbeitsbereich befindet sich bereits auf diesem Rechner

repo-cloning-repositories =
    { $count ->
        [one] Klonen von { $count } Repository…
       *[other] Klonen von { $count } Repositories…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $count } von { $total } Repositories geklont. Der Arbeitsbereich hat sich inzwischen geändert. Klone: { $locations }
       *[other] { $count } von { $total } Repositories geklont. Der Arbeitsbereich hat sich inzwischen geändert. Klone: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Klon { $count } von { $total } Repository
       *[other] Klonen { $count } von { $total } Repositories
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Klon { $count } von { $total } Repository. { $errors }
       *[other] { $count } von { $total } Repositories geklont. { $errors }
    }

repo-has-a-different-origin = { $folder } hat einen anderen Ursprung ({ $remote })
repo-linked = Verknüpft { $name }
repo-not-cloned = Nicht geklont
repo-folder-not-found = Ordner nicht gefunden
repo-checking = Überprüfen…

repo-double-click-to-open =
    { $remote }
    { $path }
    Doppelklicken zum Öffnen

repo-double-click-to-open-2 =
    { $subtitle }
    Doppelklicken zum Öffnen

repo-open-repository = Repository öffnen
repo-fetch-repository = Repository abrufen
repo-pull-repository = Pull-Repository
repo-open-in-file-manager = Im Dateimanager öffnen
repo-remove-from-workspace = Aus Arbeitsbereich entfernen
repo-clone-this-repository = Klonen Sie dieses Repository
repo-clone = Klonen
repo-use-a-folder-that-already-has = Verwenden Sie einen Ordner, der dieses Repository bereits enthält
repo-locate = Auffinden…
repo-unavailable = Nicht verfügbar
repo-conflicts = Konflikt
repo-clean = Keine Änderungen
repo-undo-pick = Auflösung rückgängig machen
repo-redo-pick = Wiederherstellung der Auflösung
repo-next-unpicked = Nächster ungelöster Block
repo-search-output = In Ausgabe finden
repo-confirm-output-link = Diesen Link aus der Konflikt-Ausgabe in Ihrem Browser öffnen?
