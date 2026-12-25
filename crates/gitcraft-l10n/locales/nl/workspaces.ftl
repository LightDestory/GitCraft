workspaces-failed = Mislukt
workspaces-succeeded = Succesvol
workspaces-scan-for-repositories = Zoek naar repositories

workspaces-checked-folders =
    { $count ->
        [one] Gecontroleerd { $count } map
       *[other] { $count } mappen gecontroleerd
    }

workspaces-close = Sluiten

workspaces-repositories-found =
    { $count ->
        [one] { $count } repository gevonden
       *[other] { $count } repositories gevonden
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } gekoppelde werkboom gegroepeerd
       *[other] { $count } gekoppelde werkbomen gegroepeerd
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } map kon niet worden gelezen
       *[other] { $count } mappen konden niet worden gelezen
    }

workspaces-filter-discovered-repositories = Filter ontdekte repositories
workspaces-select-visible = Selecteer zichtbaar
workspaces-clear-visible = Zichtbare wissen
workspaces-selected-count = { $count } geselecteerde producten
workspaces-no-git-working-directories-found = Geen Git werkmappen gevonden.
workspaces-no-repositories-match-the-filter = Geen repositories komen overeen met het filter.
workspaces-already-in-favorites = Al in favorieten
workspaces-review-discovered-repositories = Bekijk ontdekte repositories
workspaces-add-to-favorites = Toevoegen aan Favorieten

workspaces-added-to-favorites =
    { $count ->
        [one] { $count } repository toegevoegd aan Favorieten
       *[other] { $count } repositories toegevoegd aan Favorieten
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Waarschuwing: { $count } remote branch zal worden verwijderd, dit kan niet ongedaan worden gemaakt.
       *[other] Waarschuwing: { $count } remote branches zullen worden verwijderd. Dit kan niet ongedaan worden gemaakt.
    }

workspaces-older-than-days = Ouder dan (dagen):
workspaces-merge-status = Status van samenvoegen:
workspaces-any = Elk
workspaces-merged = Samengevoegd
workspaces-not-merged = Niet samengevoegd
workspaces-remote-status = Status op afstand:
workspaces-has-upstream = Heeft stroomopwaarts
workspaces-doesnt-have-upstream = Heeft geen upstream
workspaces-upstream-gone = Upstream verdwenen
workspaces-compare-patches-against-the-default-branch = Vergelijk patches met de standaard branch. Equivalente patches kunnen verschillende commits hebben.
workspaces-include-squash-and-rebase-merged-changes = Inclusief squash- en rebase-samenvoegde wijzigingen
workspaces-enter-the-age-in-whole-days = Voer de leeftijd in hele dagen in.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } van { $total } in aanmerking komende branch
       *[other] { $shown } van { $total } in aanmerking komende branches
    }

workspaces-select-all-branches = Selecteer alle branches

workspaces-show-excluded =
    { $action ->
        [hide] Uitgesloten verbergen ({ $count })
       *[show] Toon uitgesloten ({ $count })
    }

workspaces-default-branch = Standaard branch
workspaces-checked-out-at = Uitgecheckt op { $worktree }
workspaces-loading = Aan het laden…
workspaces-no-branches-match-the-current-filters = Geen branches overeenkomen met de huidige filters
workspaces-equivalent-patch = equivalente patch
workspaces-not-merged-2 = niet samengevoegd
workspaces-upstream-branch-gone = { $upstream } (verdwenen)
workspaces-none = Geen
workspaces-upstream = Upstream
workspaces-delete-remote-option = Remote
workspaces-also-delete-remote-branch = Verwijder ook remote branch { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Verwijder { $count } tak
       *[other] Verwijder { $count } takken
    }

workspaces-clean-up-local-branches = Lokale branches opruimen
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Aanzetten
workspaces-update = Bijwerken
workspaces-turn-off = Uitschakelen
workspaces-only-files-matching-these-patterns-stay = Alleen bestanden die overeenkomen met deze patronen blijven in de werkmap (één per regel, .gitignore stijl), al het andere blijft in de repository.
workspaces-favorites = Favorieten
workspaces-open = Openen
workspaces-recent = Recent
workspaces-search-repositories = Repository’s zoeken
workspaces-scan-folder = Map scannen
workspaces-choose-a-folder-to-scan-for = Kies een map om te scannen op Git-opslagplaatsen
workspaces-read-the-working-copy-and-branch = Lees de werkkopie en de status van de tak opnieuw
workspaces-refresh-status = Status vernieuwen
workspaces-fetch-all = Alles ophalen
workspaces-fetch-all-repositories = Fetch alle repositories
workspaces-pull-all = Alles pullen
workspaces-pull-all-repositories = Pull alle repositories
workspaces-location = Locatie
workspaces-repository = Repository
workspaces-resize-column = Formaat wijzigen { $title } kolom
workspaces-branch = Branch
workspaces-remove-all = Verwijder alles
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] { $count } repository openen
       *[other] { $count } repositories openen
    }

workspaces-no-results-found = Geen resultaten gevonden
workspaces-none-yet = Nog niets
workspaces-git-operation-running = Git-bewerking actief
workspaces-add-repository-to-favorites = Voeg repository toe aan favorieten
workspaces-remove-repository-from-favorites = Verwijder repository uit favorieten
workspaces-worktree-of = werkboom van { $repository }
workspaces-fetch-repository = Repository ophalen
workspaces-open-in-file-manager = Openen in Bestandsbeheer
workspaces-pull-repository = Repository pullen
workspaces-remove-repository = Verwijder de opslagplaats
workspaces-checked = Gecontroleerd { $age } keer
workspaces-checking = Controleren…
workspaces-the-repository-is-unavailable = De repository is niet beschikbaar.
workspaces-conflicts = Conflicten
workspaces-clean = Schoon

workspaces-change-count =
    { $count ->
        [one] { $count } verandering
       *[other] { $count } wijzigingen
    }

workspaces-repository-management = Repository’s beheren
workspaces-no-repositories-to-fetch = Geen repositories om te fetchen
workspaces-no-repositories-to-pull = Geen repositories om te pullen
workspaces-wait-for-the-repositories-being-pulled = Wacht tot de repositories die worden getrokken of opgehaald zijn voltooid
workspaces-wait-for-the-current-repository-operation = Wacht tot de huidige opslagplaatsbewerking is voltooid voordat u deze selectie ophaalt of ophaalt

workspaces-bulk-progress =
    { $action ->
        [pull] Pulling repositories ({ $done } van { $total } voltooid)…
       *[fetch] Ophalen van repositories ({ $done } van { $total } voltooid)…
    }

workspaces-skipped-the-folder-no-longer-contains = Overgeslagen { $path }. De map bevat niet langer de werkruimte-opslagplaats.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Gepulled { $done } van { $total } repository
                       *[other] { $done } van { $total } repositories gepulled
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } van { $total } repository opgehaald
                       *[other] { $done } van { $total } repositories opgehaald
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } van { $total } repository getrokken; { $failed } mislukt
                       *[other] { $done } van de { $total } repositories opgehaald; { $failed } mislukt
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } van { $total } repository opgehaald; { $failed } mislukt
                       *[other] { $done } van { $total } repositories opgehaald; { $failed } mislukt
                    }
            }
    }

workspaces-all-repositories = Alle repositories
workspaces-all-operations = Alle operaties
workspaces-any-result = Elk resultaat
workspaces-copy-summary = Kopieer de samenvatting
workspaces-copy-the-time-operation-and-result = Kopieer de tijd, bewerking en resultaat voor elke overeenkomende vermelding, waarbij commando's, uitvoer en opslagpaden worden weggelaten.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } van { $count } item
       *[other] { $shown } van { $count } inzendingen
    }

workspaces-no-activity-matches-these-filters = Geen activiteiten die overeenkomen met deze filters.
workspaces-no-git-activity-yet = Nog geen Git activiteit.
workspaces-command-duration = Commando duur
workspaces-command-took-at-least-2-seconds = Opdracht duurde ten minste 2 seconden
workspaces-open-conflict = Conflict openen
workspaces-review-stash = Beoordeel Stash nu
workspaces-activity-log = Activiteitenlogboek
workspaces-plan-main-window = Hoofdvenster en dagelijks Git
workspaces-stage-1 = Fase 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Tabbladen, werkbalk, panelen, commit grafiek · Stage, commit, amend, discard · Branches, tags, stashes · Fetch, pull, push · Ongedaan maken / opnieuw doen, zoeken, activiteitenlogboek
workspaces-plan-deeper-graph-and-diffs = Diepere grafiek en diffs
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inline / split diffs, lijnstaging, bewerken en opslaan · Bestandsgeschiedenis en blame · Meer grafiekkolommen, solo / verberg branches · Vergelijk commits, laad meer geschiedenis, afbeeldingsdiffs
workspaces-stage-2 = Fase 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interactieve rebase · Samenvoegconflicthulpmiddel · Herschrijven, squashen, verwijderen
workspaces-rewriting-history-and-conflicts = Geschiedenis en conflicten herschrijven
workspaces-stage-3 = Fase 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, werkbomen, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · Taakwachtrij met voortgang
workspaces-repository-management-and-accounts = Repositorybeheer en accounts
workspaces-stage-4 = Fase 4
workspaces-command-palette-built-in-terminal-workspaces = Opdrachtpalet · Ingebouwde terminal · Werkruimten, profielen, voorkeuren · Thema's
workspaces-productivity = Productiviteit
workspaces-stage-5 = Fase 5
workspaces-online-services-ai-and-shipping = Online services, AI en verzending
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull-verzoeken, problemen, Launchpad · Cloudpatches, teams · AI-helpers, Agents-weergave · Installatieprogramma's en updates
workspaces-stage-6 = Fase 6
workspaces-gitcraft-feature-plan = GitCraft-functieplan
workspaces-plan-done = Klaar
workspaces-plan-in-progress = Bezig
workspaces-plan-planned = Gepland
workspaces-workspace-heading = WERKRUIMTE
workspaces-repositories-shown = { $shown } van { $total } getoond
workspaces-workspaces = Werkruimten
workspaces-workspace = Werkruimte
workspaces-deleted-the-workspace = De werkruimte verwijderd
workspaces-workspaces-heading = Werkruimten
workspaces-new-workspace = Nieuwe werkruimte
workspaces-import = Importeren
workspaces-editor-workspace-file = Editor-werkruimtebestand…
workspaces-gitcraft-workspace-file = GitCraft-werkruimtebestand…
workspaces-all-workspaces = ← Alle werkruimten
workspaces-choose-a-code-workspace-file = Kies een .code-workspace bestand
workspaces-editor-workspace = Werkruimte voor editor
workspaces-created-the-workspace = De { $name } werkruimte gemaakt
workspaces-search-workspaces = Zoek werkruimten
workspaces-no-workspaces-yet-create-one-to = Nog geen werkruimten. Maak er een aan om repositories te groeperen.
workspaces-no-workspaces-match-this-search = Er komen geen werkruimten overeen met deze zoekopdracht.

workspaces-repository-count =
    { $count ->
        [one] { $count } repository
       *[other] { $count } repositories
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repository · { $missing } ontbrekende bestanden
       *[other] { $count } repositories · { $missing } ontbrekende
    }

workspaces-delete-workspace = Werkruimte verwijderen
workspaces-export-workspace = Werkruimte exporteren
workspaces-edit-workspace = Werkruimte bewerken
workspaces-edit-the-workspace-name-and = Naam en kleur van werkruimte wijzigen
workspaces-save-changes = Wijzigingen opslaan
workspaces-concurrent-edit = Het profiel of de lijst met werkruimten is in een ander venster gewijzigd. Controleer de huidige werkruimte en probeer het opnieuw.
workspaces-updated-the-workspace = De werkruimte { $name } is bijgewerkt.
workspaces-this-workspace = Deze werkruimte
workspaces-delete-the-workspace = De { $name } werkruimte verwijderen?
workspaces-its-repositories-stay-on-disk-only = De repositories blijven op de schijf staan, alleen de werkruimte wordt verwijderd.
workspaces-cancel = Annuleren
workspaces-select-a-workspace-to-see-its = Selecteer een werkruimte om de opslagplaatsen en acties te zien.
workspaces-workspace-name = Naam van werkruimte
workspaces-open-or-clone-some-repositories-first = Open of kloon eerst enkele repositories, of voeg ze toe vanuit het werkruimtedashboard.
workspaces-repositories = Repository’s
workspaces-clear = Duidelijk
workspaces-select-all = Alles selecteren
workspaces-create-workspace = Werkruimte maken
