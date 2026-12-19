repo-base-version = Basisversie
repo-common-ancestor = Gemeenschappelijke voorouder
repo-copy-base-version = Basisversie kopiëren
repo-the-base-file-is-empty = Het basisbestand is leeg.
repo-review-this-encoding-before-saving = Bekijk deze codering voordat u opslaat
repo-some-original-bytes-could-not-be = Sommige oorspronkelijke bytes konden niet worden gedecodeerd. Kies de juiste archiefcodering om ze te behouden. Door deze uitvoer om te zetten naar UTF-8 wordt de getoonde tekst opgeslagen en kunnen niet-decodeerbare bytes worden vervangen.
repo-convert-output-to-utf-8 = Converteer uitvoer naar UTF-8
repo-saved-conflict-markers-remain-to-resolve = { $file } opgeslagen; conflictmarkeringen moeten nog worden opgelost
repo-save-this-file-as-utf-8 = Dit bestand opslaan als UTF-8?
repo-the-current-encoding-cannot-preserve-all = De huidige codering kan niet alle tekens behouden. Het originele bestand is ongewijzigd. Omzetten naar UTF-8 met een bytevolgordemarkering?
repo-save-as-utf-8 = Opslaan als UTF-8
repo-loading-conflict = Conflict bij laden…
repo-keep-deletion = Verwijdering behouden
repo-keep-modified-file = Gewijzigd bestand behouden
repo-take-current = Huidige versie gebruiken ({ $branch })
repo-take-incoming = Inkomende versie gebruiken ({ $branch })
repo-keep-current = Huidige behouden
repo-keep-incoming = Inkomende behouden
repo-previous-conflict = Vorige conflict
repo-next-conflict = Volgende conflict
repo-conflict-of = Conflict { $current } van { $total }
repo-next-unresolved-file = Volgende onopgeloste bestand
repo-hide-base = Basis verbergen
repo-show-base = Basis tonen
repo-inspect-the-common-ancestor-from-gits = Inspecteer de gemeenschappelijke voorouder van Git's conflict index
repo-no-base-added-on-both-sides = Geen basis · Aan beide zijden toegevoegd
repo-no-base-version = Geen basisversie
repo-base-preview-unavailable-for-binary-conflicts = Basisvoorbeeld niet beschikbaar voor binaire conflicten

repo-files-left =
    { $count ->
        [one] { $count } bestand over
       *[other] { $count } bestanden over
    }

repo-deleted-in-modified-in = Verwijderd in { $deleted }, gewijzigd in { $modified }.
repo-this-is-a-binary-file-so = Dit is een binair bestand, dus de regels kunnen hier niet worden samengevoegd. Kies welke versie je wilt behouden met Neem huidige of Neem inkomende.
repo-this-file-has-no-conflict-markers = Dit bestand heeft geen conflictmarkeringen. Kies welke versie je wilt behouden, of markeer het als opgelost in de bestandslijst.
repo-take-all = Alles selecteren
repo-no-lines-on-this-side = (geen lijnen aan deze kant)
repo-take-this-line = Neem deze lijn
repo-conflict-markers-remain = Conflictmarkers blijven

repo-conflicts-left =
    { $count ->
        [one] { $count } conflict over
       *[other] { $count } conflicten over
    }

repo-edited-by-hand = Handmatig bewerkt
repo-all-conflicts-decided = Alle conflicten opgelost
repo-output = Uitvoer
repo-create-conflict-chunks = Conflict Chunks maken
repo-save-output = Uitvoer opslaan
repo-type-in-the-output-directly = Typ de output direct in
repo-auto-resolve-with-ai = Automatisch oplossen met AI
repo-resolving = Oplossen…
repo-ask-the-ai-preferences-ai-to = Vraag de AI ({ core-ai-settings }) om beide zijden samen te voegen; controleer het resultaat voordat je opslaat

repo-ai-confidence =
    { $confidence ->
        [high] Hoge zekerheid
        [medium] Middelmatige zekerheid
       *[low] Lage zekerheid
    }

repo-the-conflict-or-your-output-changed = Het conflict of uw uitvoer is gewijzigd. De verouderde AI-suggesties zijn niet toegepast.
repo-the-output-was-being-saved-so = De uitvoer werd opgeslagen, dus de AI-suggestie werd niet toegepast. Vraag opnieuw als de opslag is voltooid.
repo-the-update-is-installing-so-the-ai = GitCraft installeert een update, dus de AI-suggesties werden niet toegepast.
repo-ai-suggestion-is-in-the-output = AI-suggesties zijn in de uitvoer - bekijk het en sla de uitvoer op
repo-file-history = Geschiedenis van bestanden
repo-close-esc = Sluiten (Esc)
repo-apply-gits-blame-ignore-lists-including = Pas Git's blame ignore lijsten toe, inclusief .git-blame-ignore-revs wanneer aanwezig
repo-ignore-revisions = Herzieningen negeren
repo-blame = Blame
repo-history = Geschiedenis
repo-could-not-load-file-history = Kon de bestandsgeschiedenis niet laden: { $error }
repo-retry = Herproberen
repo-loading-history = Geschiedenis aan het laden…
repo-no-commits-touch-this-file = Geen commits raken dit bestand.
repo-working-folder-current = Werkmap (huidig)
repo-copied-from = Gekopieerd van
repo-renamed-from = Hernoemd van
repo-path-then = Pad dan: { $path }
repo-double-click-to-view-on-the = Dubbelklik om de grafiek te bekijken

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Dubbelklik om de grafiek te bekijken

repo-load-older-history = Oudere geschiedenis laden
repo-loading-older-history = Oudere geschiedenis laden…
repo-retry-older-history = Probeer oudere geschiedenis opnieuw
repo-view-on-graph = Op grafiek bekijken
repo-loading-blame = Laden blame…
repo-loading-file-history = Bestandsgeschiedenis laden…
repo-select-a-revision-from-this-files = Selecteer een revisie uit de geladen geschiedenis van dit bestand om zijn blame te bekijken.
repo-this-commit-is-outside-the-loaded = Deze commit is buiten de geladen grafiek of de huidige filters. De bestandsgeschiedenis is nog steeds open.
repo-loading = Aan het laden…
repo-this-file-exceeds-the-preview-limit = Dit bestand overschrijdt de limiet voor het bekijken van een voorbeeld. Open het in een externe editor om het te inspecteren.
repo-binary-file = Binair bestand

repo-blame-line-count =
    { $count ->
        [one] { $count } lijn
       *[other] { $count } lijnen
    }

repo-copy-file-text = Bestandstekst kopiëren
repo-you = Jij
repo-blame-uncommitted = Niet gecommitteerd

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Klik om de grafiek te bekijken

repo-not-committed-yet = Nog niet gecommit
repo-blame-revision-actions = Blame revisie acties
repo-view-previous-revision = Vorige revisie bekijken
repo-no-previous-revision = Geen vorige revisie
repo-view-originating-commit = Bekijk originele commit
repo-copy-commit-sha = Kopieer commit SHA
repo-detached = Losgekoppelde HEAD op { $sha }
repo-no-remote = Geen afstandsbediening
repo-last-fetch-failed = Laatste fetch mislukt
repo-auto-fetch-off = Auto-fetch uit
repo-fetch-pending = Fetch in behandeling
repo-fetch-overdue = Fetch overduur
repo-fetched-recently = Recent gefetched
repo-local-work = Lokale Werk
repo-reviews = Beoordelingen
repo-open-a-repository-to-see-its = Open een repository om de werkende wijzigingen, worktrees en fetch status te zien.
repo-open-a-repository = Een repository openen
repo-filter-repositories-or-branches = Repositories of branches filteren
repo-no-open-repositories-match-this-filter = Geen open repositories komen overeen met dit filter.
repo-open-a-git-repository = Een Git-repository openen
repo-merge-in-progress = Samenvoegen in uitvoering
repo-rebase-in-progress = Rebase in uitvoering
repo-cherry-pick-in-progress = Cherry-pick in uitvoering
repo-revert-in-progress = Revert in uitvoering
repo-git-operation-in-progress = Git-bewerking in uitvoering
repo-repository-unavailable = Repository niet beschikbaar
repo-repository-unavailable-showing-last-known-detail = Repository niet beschikbaar. Toont laatste bekende details.
repo-working-tree-clean = Werkende boom schoon
repo-staged-and-unstaged = Klaargezet { $staged } · Niet klaargezet { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } gekoppelde werkboom
       *[other] { $count } gekoppelde werkbomen
    }

repo-last-successful-fetch = Laatste succesvolle fetch { $time }
repo-repository-details-pending = Repository details in behandeling
repo-open-working-changes = Open werkende wijzigingen
repo-open-working-changes-for = Open Werkwijze Wijzigingen voor { $repository }
repo-there-are-no-commits-to-rebase = Er zijn geen commits om te rebasen.
repo-some-selected-commits-are-no-longer = Sommige geselecteerde commits zijn niet meer in de grafiek. Selecteer ze opnieuw.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick een merge commit individueel om de ouder te kiezen om het mee te vergelijken.
repo-no-commits-to-review = Geen commits om te bekijken
repo-and-more = En nog { $count } meer.

repo-merge-commits-excluded =
    Merge commits hebben een individuele cherry-pick nodig om een ouder te kiezen. Bekijk de andere geselecteerde commits?

    Uitgesloten van het plan
    { $names }

repo-review-commits =
    { $count ->
        [one] Beoordeel { $count } Commit
       *[other] Beoordeling { $count } commits
    }

repo-review-selected-commits = Geselecteerde commits bekijken

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Hernoemen verandert het ID van deze commit. Bekijk het bericht voordat je opslaat. Je kunt dit ongedaan maken met Ongedaan maken.
        [one] Hernoemen verandert het ID van deze commit en de ID's van { $newer } nieuwere commit. Bekijk het bericht voordat je opslaat, je kunt dit ongedaan maken met Ongedaan maken.
       *[other] Hernoemen verandert het ID van deze commit en de ID's van { $newer } nieuwere commits. Bekijk het bericht voordat je opslaat. Je kunt dit ongedaan maken met Ongedaan maken.
    }

repo-commit-message-first-line-is-the = Commit bericht (eerste regel is de samenvatting)
repo-rename-commit = Hernoem commit

repo-drop-commits-confirm =
    { $count ->
        [one] Weet je zeker dat je { $count } commit wilt verwijderen?
       *[other] Weet je zeker dat je { $count } commits wilt verwijderen?
    }

repo-pick-commits-next-to-each-other = Pick commits naast elkaar op de uitgecheckte branch om ze te squashen.
repo-pick-commits-next-to-each-other-2 = Pick commits naast elkaar om ze te verpletteren.
repo-there-is-no-older-commit-to = Er is geen oudere commit om in te squashen.
repo-pick = Kies
repo-reword = Herformuleren
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Bewerken
repo-drop = Verwijderen
repo-interactive-cherry-pick = Interactieve Cherry Pick
repo-interactive-rebase = Interactieve rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit naar { $onto }
       *[other] Cherry picking { $count } commits op { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Rebaseer { $count } commit op { $onto }
       *[other] Rebaseer { $count } commits op { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing { $count } commit op de start van de geschiedenis
       *[other] Rebasing { $count } commits op de start van de geschiedenis
    }

repo-cancel-esc = Annuleren (Esc)
repo-newest-at-the-top-drag-rows = Nieuwste bovenaan. Sleep rijen of gebruik Ctrl+↑ ↓ om de volgorde aan te passen. Squash combineert berichten, Fixup behoudt het eerdere bericht, en Edit pauzeert voor wijzigingen.
repo-skip-checks-that-git-allows-rewording = Skip controles dat Git herverwoording toestaat om te omzeilen
repo-move-down-ctrl = Naar beneden bewegen (Ctrl+↓)
repo-move-up-ctrl = Omhoog gaan (Ctrl+↑)
repo-finish-editing-the-message-first = Het bericht eerst bewerken
repo-run-after-this-commit = Uitvoeren na deze commit
repo-optional-shell-command = Optioneel shell commando
repo-run = Voer { $command } uit
repo-update-message = Bericht bijwerken
repo-cancel = Annuleren
repo-start-cherry-pick = Start Cherry Pick opnieuw
repo-start-rebase = Rebase starten
repo-cancel-cherry-pick = Annuleren Cherry Pick
repo-cancel-rebase = Rebase annuleren
repo-reset = Opnieuw instellen
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } van { $total } commit behouden
       *[other] { $kept } van { $total } commits behouden
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } van { $total } commit behouden · de eerste commit zal worden gekozen omdat er geen eerdere commit is om mee te combineren
       *[other] { $kept } van { $total } commits behouden · de eerste commit zal worden gekozen omdat er geen eerdere commit is om mee te combineren
    }

repo-failed-at = { $name } mislukte bij { $time }.
repo-last-succeeded-at = { $name } slaagde voor het laatst in { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Alles ophalen
repo-no-matching-fetch-recorded-in-this = Geen overeenkomende fetch opgenomen in deze GitCraft-sessie.
repo-create-branch = Branch aanmaken
repo-rename-branch = Branch hernoemen
repo-delete-branch = Verwijder een tak
repo-checkout = Uitchecken
repo-set-upstream = Upstream instellen
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Samenvoegen
repo-abort-merge = Samenvoegen afbreken
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Pas stash toe
repo-create-branch-from-stash = Branch aanmaken vanuit stash
repo-discard-changes = Wijzigingen negeren
repo-delete-file = Bestand verwijderen
repo-download-lfs-object = LFS-object downloaden
repo-restore-lfs-working-file = LFS werkbestand herstellen
repo-update-submodule-url = Submodule URL bijwerken
repo-git-operation = Git-bewerking
repo-staging = Staging…
repo-staging-all-changes = Alle wijzigingen staggen…
repo-unstaging = Niet-klaargezette bestanden…
repo-unstaging-all-changes = Alle wijzigingen onklaar maken…
repo-updating = Bijwerken…
repo-fetching = Fetchen…
repo-fetching-history = Geschiedenis ophalen…
repo-pulling = Pullen…
repo-pushing = Pushen…
repo-pushing-tag = Het duwen van tag…
repo-deleting-remote-tag = Remote tag verwijderen…
repo-committing = Committen…
repo-checking-out = Schakelt naar…
repo-checking-out-remote-branch = Remote branch check-out…
repo-merging = Merging…
repo-rebasing = Rebasing…
repo-downloading-lfs-object = LFS-object downloaden…
repo-restoring-lfs-working-file = Het herstellen van LFS werkbestand…
repo-stashing = Stash…
repo-working = Bezig…
repo-the-repository-read-stopped-unexpectedly = Het lezen van de opslagplaats is onverwacht gestopt.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft heeft gestopt met het ontvangen van bestandswijzigingsgebeurtenissen van het systeem, dus wijzigingen die buiten het systeem zijn aangebracht, worden mogelijk niet weergegeven totdat u vernieuwt: { $error }
repo-changes-made-outside-gitcraft-wont-show = Wijzigingen die buiten GitCraft zijn aangebracht, worden pas weergegeven als u ververst: { $error }
repo-the-repository-is-no-longer-open = De repository is niet meer open.
repo-choose-what-to-do-with-your = Kies wat je met je niet-gecommit wijzigingen wilt doen voordat je { $target } uitcheckt.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Wijzigingen brengen: breng compatibele wijzigingen over en houd klaargezette bestanden klaargezet.

repo-checkout-stash-and-commit =
    { "" }

    Stash: sla klaargezette, niet-klaargezette en niet-getrackte werk op in een benoemd stash.

    Commit eerst: blijf op de huidige branch en open het commitpaneel.

repo-checkout-discard-details =
    { "" }

    Verwijder: niet-gecommitteerde wijzigingen verwijderen na het bevestigen.

repo-local-changes-block-checkout = Lokale wijzigingen blokkeren bij afrekenen
repo-switch-with-uncommitted-changes = Overschakelen met niet-gecommit wijzigingen?
repo-bring-changes = Wijzigingen ophalen
repo-stash-and-continue = Stash en doorgaan
repo-stash-and-switch = Stash en wisselen
repo-commit-first = Commit eerst
repo-discard-and-switch = Verwijderen en omschakelen
repo-discard-changes-and-switch = Wijzigingen verwijderen en overschakelen?
repo-staged-unstaged-and-untracked-changes-will = Staged, unstaged en untracked wijzigingen worden verwijderd voordat { $target } wordt uitgecheckt. GitCraft houdt een herstel back-up.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integreert wijzigingen van je geconfigureerde upstream en kan je vragen om eerst lokale wijzigingen te stash.

repo-the-remote-branch-has-commits-you =
    De remote branch heeft commits die jij niet hebt. Fetch { $remote } om de laatste referenties te bekijken.{ $pull }

    Force Push stuurt { $branch } naar { $remote }/{ $destination }, en vervangt de gecontroleerde remote tip, Git weigert de update als de remote opnieuw verandert.

repo-push-rejected = Push is afgewezen
repo-fetch-remote = Remote ophalen
repo-force-push = Push forceren
repo-no-remote-to-push-to = Geen afstandsbediening om naar te duwen
repo-this-repository-has-no-remote-to = Deze repository heeft geen remote om naar te pushen. Wilt u er een toevoegen? Verbind een bestaande URL of maak een repository aan op een verbonden hostingaccount.
repo-add-remote = Remote toevoegen
repo-update-push-destination = Update pushbestemming
repo-the-remote-or-push-destination-needs = De remote of de pushbestemming heeft een nieuwe beoordeling nodig. Fetch de remotes, controleer de bestemming en de laatste commits, en probeer Push opnieuw om de nieuwe staat te beoordelen. Pull kan je begeleiden bij het tijdelijk stashen van lokale wijzigingen als deze de integratie blokkeren.
repo-fetch-remotes = Remotes ophalen
repo-remote-rejected-the-push = De afstandsbediening heeft de push afgewezen

repo-review-the-servers-reason-and-use =
    Controleer de reden van de server en gebruik een toegestane bestemming of los de vermelde vereiste op voordat u het opnieuw probeert.

    { $details }

repo-open-terminal = Open de Terminal
repo-local-changes-block-the-pull = Lokale wijzigingen blokkeren de pull
repo-stash-and-pull = Stash en Pull
repo-ssh-found-a-different-key-than = SSH vond een andere sleutel dan die is opgeslagen voor deze host. Vraag de serverbeheerder om de nieuwe fingerprint te bevestigen. Nadat dit is geverifieerd, updateer de invoer van de host in uw SSH known_hosts bestand en probeer de Git-commando opnieuw.
repo-ssh-could-not-verify-the-servers = SSH kon de identiteit van de server niet verifiëren. Controleer de verwachte vingerafdruk bij uw host- of serverbeheerder. Probeer het Git-commando opnieuw in een terminal en accepteer de sleutel alleen als de weergegeven vingerafdruck overeenkomt.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Vingerafdruk gemeld door SSH: { $fingerprint }

repo-ssh-host-key-changed = SSH hostsleutel gewijzigd
repo-ssh-host-key-needs-verification = SSH hostsleutel vereist verificatie

repo-working-in-repositories =
    { $count ->
        [one] Werken in { $count } repository…
       *[other] Werken in { $count } repositories…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Verwijderd { $count } .orig back-upbestand
       *[other] Verwijderd { $count } .orig back-upbestanden
    }

repo-squash-merge-into = Squash { $branch } samenvoegen tot { $into }
repo-all = Allemaal
repo-changes = Veranderingen
repo-behind = Loopt achter
repo-missing = Ontbrekend
repo-workspace = Werkruimte
repo-add-from-hosting-services = Toevoegen vanuit hostingdiensten
repo-close = Sluiten
repo-search-repositories = Repository’s zoeken
repo-clone-with = Kloon met
repo-for-newly-added-repositories = Voor nieuw toegevoegde repositories
repo-no-hosting-account-is-connected-connect = Er is geen hostingaccount verbonden. Verbind GitHub, GitLab, Bitbucket of Azure DevOps in Voorkeuren om zijn repositories te vermelden.
repo-loading-repositories = Repositories laden…
repo-no-repositories = Geen repositories.
repo-private = Privé

repo-add-count-repositories =
    { $count ->
        [one] Voeg { $count } repository toe
       *[other] Voeg { $count } repositories toe
    }

repo-clone-after-adding = Kloon na toevoegen
repo-open-integrations = Open Integraties en Aanbiedingen
repo-select-at-least-one-repository = Selecteer ten minste één repository

repo-added-repositories-to-workspace =
    { $count ->
        [one] { $count } repository toegevoegd aan de werkruimte
       *[other] { $count } repositories toegevoegd aan de werkruimte
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Deze repository staat al in de werkruimte
       *[other] Deze repositories staan al in de werkruimte
    }

repo-choose-where-to-clone-the-new = Kies waar de nieuwe repositories gekloond moeten worden
repo-this-workspace-no-longer-exists = Dit werkruimte bestaat niet meer.
repo-change-workspace-colour = Werkruimtekleur wijzigen
repo-workspace-colour = Werkboom kleur
repo-colour = Kleur { $number }
repo-export = Exporteren
repo-save-this-workspace-as-a-file = Deze werkruimte opslaan als een bestand om te delen of een back-up te maken
repo-add-a-folder-a-remote-url = Een map, een externe URL of een gehoste opslagplaats toevoegen
repo-add-repositories = Voeg repositories toe

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflict
               *[other] { $count } conflicten
            }
        [changes] { $count } met wijzigingen
        [behind] { $count } achter
       *[missing] { $count } ontbreken
    }

repo-read-branch-and-working-copy-status = Lees de status van de tak en werkkopie opnieuw
repo-refresh = Vernieuwen
repo-fetch-every-cloned-repository = Elke gekloonde repository ophalen
repo-pull-all = Alles pullen
repo-pull-every-cloned-repository = Pull elke gekloonde repository
repo-open-all = Open alles
repo-open-every-cloned-repository-in-tabs = Open elke gekloonde repository in tabbladen
repo-clone-missing = Kloon ontbreekt
repo-clone-the-missing-repositories-that-have = Kloon de ontbrekende repositories die een opgeslagen remote hebben
repo-this-workspace-has-no-repositories-yet = Deze werkruimte heeft nog geen repositories. Voeg een map of een remote URL toe.
repo-no-repositories-to-show = Geen repositories om te tonen.
repo-no-repositories-match-this-search-or = Er komen geen repositories overeen met deze zoekopdracht of filter.
repo-choose-where-to-clone-the-missing = Kies waar de ontbrekende repositories gekloond moeten worden
repo-removed-the-repository-from-the-workspace = De opslagplaats uit de werkruimte verwijderd
repo-choose-where-to-clone-the-repository = Kies waar de repository gekloond moet worden
repo-choose-the-repository-folder = Kies de opslagplaatsmap
repo-export-workspace = Werkruimte exporteren
repo-gitcraft-workspace = GitCraft werkruimte
repo-could-not-write-the-workspace = Kon de werkruimte niet schrijven.: { $error }
repo-exported-the-workspace-to = De werkruimte geëxporteerd naar { $file }
repo-choose-a-gitcraft-workspace-file = Kies een GitCraft-werkruimtebestand

repo-imported-repositories-into =
    { $count ->
        [one] { $count } repository geïmporteerd in { $name }
       *[other] { $count } repositories geïmporteerd in { $name }
    }

repo-remote-url = URL van remote
repo-local-folder = Lokale map
repo-add-a-local-folder-a-remote = Voeg een lokale map, een remote URL om later te klonen, of reeds open repositories toe in GitCraft.
repo-browse-hosted-repositories = Blader door gehoste repositories…
repo-add = Toevoegen
repo-enter-a-repository-url-or-path = Voer een opslagplaats-URL of pad in, zonder opdrachtopties
repo-is-not-a-git-repository = { $folder } is geen Git repository
repo-choose-a-folder-enter-a-remote = Kies een map, voer een externe locatie in of selecteer een opslagplaats
repo-choose-a-repository-to-add = Kies een opslagplaats om toe te voegen
repo-no-missing-repository-has-a-saved = Geen enkele ontbrekende repository heeft een opgeslagen remote. Gebruik Locate… om een bestaande map te linken.
repo-every-repository-in-this-workspace-is = Elke repository in deze werkruimte staat al op deze machine

repo-cloning-repositories =
    { $count ->
        [one] Klonen van { $count } repository…
       *[other] Klonen van { $count } repositories…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $count } van { $total } repositories gekloond, maar de werkruimte is ondertussen veranderd. Klonen: { $locations }
       *[other] { $count } van de { $total } repositories gekloond, maar de werkruimte is ondertussen veranderd. Klonen: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Geklonen { $count } van { $total } repository
       *[other] Geklonen { $count } van { $total } repositories
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] { $count } van { $total } repositories gekloond. { $errors }
       *[other] { $count } van de { $total } repositories gekloond. { $errors }
    }

repo-has-a-different-origin = { $folder } heeft een andere oorsprong ({ $remote })
repo-linked = Gelinkt { $name }
repo-not-cloned = Niet gekloond
repo-folder-not-found = Map niet gevonden
repo-checking = Controleren…

repo-double-click-to-open =
    { $remote }
    { $path }
    Dubbelklik om te openen

repo-double-click-to-open-2 =
    { $subtitle }
    Dubbelklik om te openen

repo-open-repository = Repository openen
repo-fetch-repository = Repository ophalen
repo-pull-repository = Repository pullen
repo-open-in-file-manager = Openen in bestandsbeheerder
repo-remove-from-workspace = Verwijderen uit werkruimte
repo-clone-this-repository = Kloon deze repository
repo-clone = Klonen
repo-use-a-folder-that-already-has = Gebruik een map die al deze opslagplaats heeft
repo-locate = Lokaliseer…
repo-unavailable = Niet beschikbaar
repo-conflicts = Conflicten
repo-clean = Schoon
repo-undo-pick = Resolutie ongedaan maken
repo-redo-pick = Herstel Resolutie
repo-next-unpicked = Volgende onopgeloste blok
repo-search-output = Vind in Output
repo-confirm-output-link = Open deze link uit de conflictuitvoer in uw browser?
