# Git terminology: repository = Repository, branch = Branch, commit = Commit, staged files = Klaargezette bestanden.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Verbind GitHub, GitLab, Bitbucket en meer
app-open-the-launchpad = Open het Launchpad
app-ready = Gereed
app-waiting-for-ai = Wachten op AI…
app-stop-ai = AI stoppen
app-cancel = Annuleren
app-stop-this-job = Stop deze taak
app-report-a-problem-or-ask-for = Een probleem melden of hulp vragen
app-support = Ondersteuning
app-zoom = Zoomen
app-reset-zoom = Zoom opnieuw instellen
app-whats-new-release-notes = Wat is er nieuw (release notes)
app-feature-plan = Geplande functies
app-keyboard-shortcuts = Sneltoetsen
app-activity-log = Activiteitenlogboek
app-install-gitcraft-and-restart = Installeer GitCraft { $version } en start opnieuw op
app-update-to-version = Update naar v{ $version }
app-checking-update = Controleert op updates…
app-update-retry-when-idle = GitCraft is bezig. Klik opnieuw op de updateknop wanneer de huidige bewerking is voltooid.
app-update-unconfirmed = De laatste versie kon niet worden bevestigd. Probeer het opnieuw voordat u opnieuw start.
app-downloading-update = Update wordt gedownload…
app-downloading-update-2 = Downloaden update { $percent }%
app-installing-gitcraft-update = GitCraft update installeren…
app-wait-for-the-update-to-finish = Wacht tot de update is voltooid voordat u een andere bewerking start.
app-repositories = Repository’s
app-open = Openen
app-drop-a-folder-or-file-to-open-its-repository = Zet een map of bestand neer om de Git-repository te openen
app-drop-a-folder-or-file-to-add-to-the-workspace = Zet een map of bestand neer om de Git-repository aan de werkruimte toe te voegen
app-clone = Klonen
app-create = Aanmaken
app-search-repositories = Repository’s zoeken
app-favorites = Favorieten
app-recent = Recent
app-repository-management = Repository’s beheren
app-no-recent-repositories-yet = Nog geen recente repository’s.
app-no-repositories-match = Geen repositories komen overeen met “{ $filter }”.
app-preparing-the-sample-project = Voorbereiding van het voorbeeldproject…
app-try-the-sample-project = Voorbeeldproject uitproberen
app-connect-more-integrations = Meer diensten koppelen
app-connect-a-hosting-or-issue-tracking = Koppel een account voor codehosting of issuebeheer om pull requests en issues in het linkerpaneel en in Launchpad te bekijken.
app-connect-integrations = Integraties koppelen
app-resources = Bronnen
app-preparing = Voorbereiden…
app-intro-tutorials = Inleidende handleidingen
app-release-notes = Versie-informatie
app-documentation = Documentatie
app-keyboard-shortcuts-2 = Sneltoetsen
app-feature-plan-2 = Geplande functies
app-about-gitcraft = Over GitCraft
app-preparing-a-sample-repository = Een voorbeeldrepository voorbereiden…
app-guided-sample-workflows = Begeleide voorbeeldworkflows
app-practice-in-a-disposable-local-repository = Oefen in een lokale opslagplaats met eigen bestanden en geschiedenis, elke workflow begint met een nieuw voorbeeld.
app-close = Sluiten
app-resume-last-sample = Laatste voorbeeld hervatten
app-resolve-a-conflict = Conflict oplossen
app-recover-a-stash = Een stash herstellen
app-review-a-commit = Commit bekijken
app-review-the-merge-sample = Merge voorbeeld bekijken
app-the-sample-has-no-active-merge = Het voorbeeld heeft geen actieve merge. Bekijk het resultaat in de grafiek of start een nieuw conflict vanaf Help.
app-resolve-a-merge-conflict = Een samenvoegconflict oplossen

app-the-sample-is-paused-in-a =
    Het voorbeeld wordt onderbroken in een samenvoeging. Open settings.txt in de lijst met conflicterende bestanden.

    Kies de wijzigingen die je wilt behouden of bewerk het resultaat direct. Kies na het oplossen van het conflict ‘{ panels-commit-and-merge }’ in het commitpaneel.

app-recover-changes-from-a-stash = Wijzigingen herstellen vanuit een stash

app-expand-stashes-and-select-draft-release =
    Vouw ‘{ panels-stashes-heading }’ uit en selecteer ‘Draft release note edits’ om de opgeslagen wijziging te bekijken. Open het bijbehorende menu en kies ‘{ commands-pop-stash }’.

    De huidige branch bewerkt dezelfde regel. Los notes.txt op uit de lijst met conflicterende bestanden. Controleer of de herstelde wijzigingen aanwezig zijn voordat je de opgeslagen stash verwijdert.

app-select-document-the-release-checks-in =
    Selecteer ‘Document the release checks’ in de grafiek. Open guide.md in de lijst met gewijzigde bestanden om het verschil te bekijken.

    Schakel ‘{ panels-include-unchanged-files }’ in en open checklist.md om de versie in deze commit te lezen.

app-start-practicing = Begin met oefenen
app-close-sample-tab = Sluit voorbeeldtabblad
app-dismiss-notification = Melding weglaten
app-copy-error-message = Kopieer foutmelding
app-minimize = Minimaliseren
app-restore = Herstellen
app-maximize = Maximaliseren
app-save-or-discard-the-changes-to = Sla eerst de wijzigingen in { $file } op of verwijder ze.
app-wait-for-the-file-to-finish = Wacht tot het bestand is opgeslagen.
app-save-changes-before-closing = Wijzigingen opslaan voordat u sluit?
app-save-changes-before-leaving = Wijzigingen opslaan voordat u vertrekt?

app-your-changes-are-lost-if-you =
    { $files }

    Je wijzigingen gaan verloren als je ze niet opslaat.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Opslaan is niet beschikbaar terwijl GitCraft zijn update installeert. Verwerp deze wijzigingen, of annuleer en probeer opnieuw als de installatie is voltooid.

app-discard = Verwerpen
app-save = Opslaan

app-age-short =
    { $unit ->
        [year] { $count } jr
        [month] { $count } mnd
        [week] { $count } wk
        [day] { $count } d
        [hour] { $count } u
        [minute] { $count } min
       *[second] { $count } s
    }

app-check-for-updates-checked-just-now = Controleer op updates · zojuist gecontroleerd
app-check-for-updates-checked-minutes-ago = Controleer op updates · gecontroleerd { $minutes }m geleden
app-check-for-updates = Controleren op updates
app-new-tab = Nieuw tabblad
app-close-tab = Tabblad sluiten
app-reopen-closed-tab = Gesloten tabblad opnieuw openen
app-clone-repo = Repository klonen…
app-init-repo = Repository aanmaken…
app-open-repo = Repository openen…
app-open-repo-in-new-window = Open opslagplaats in nieuw venster…
app-open-repo-management = Repository’s beheren
app-manage-workspaces = Werkruimten beheren…
app-open-repo-in = Repository in { $editor } openen
app-open-external-terminal = Externe terminal openen
app-open-in-file-manager = Openen in Bestandsbeheer
app-file-history-blame = Bestandsgeschiedenis / Blame…
app-preferences = Voorkeuren…
app-sign-out = Uitloggen
app-exit = Afsluiten
app-quit = Afsluiten
app-redo = Opnieuw
app-undo = Ongedaan maken
app-show-left-panel = Toon linkerpaneel
app-show-commit-details-panel = Toon paneel met commitdetails
app-commit-details-below-graph = Commit details onder grafiek
app-show-toolbar-labels = Werkbalklabels weergeven
app-show-menus-in-title-bar = Menu's in titelbalk weergeven
app-show-terminal-panel = Terminalpaneel tonen
app-increase-zoom = Zoom verhogen
app-decrease-zoom = Zoom verlagen
app-reset-zoom-2 = Zoom opnieuw instellen
app-toggle-full-screen = Volledig scherm inschakelen
app-activity-log-2 = Activiteitenlogboek
app-command-palette = Opdrachtpalet
app-guided-sample-workflows-2 = Voorbeeldworkflows met instructies
app-copy-diagnostics = Kopieer diagnostiek
app-view-activity-logs = Activiteitslogboeken bekijken
app-view-release-notes = Release-opmerkingen bekijken
app-join-discord = Word lid van Discord
app-file = Bestand
app-edit = Bewerken
app-view = Beeld
app-help = Help
app-diagnostics-copied = Diagnostiek gekopieerd
app-version-stage-6 = Versie { $version } · Stage 6
app-a-graphical-git-client-built-with = Een grafische Git client gebouwd met Rust. Elke actie draait de echte Git command line.
app-could-not-save-preferences = Kon voorkeuren niet opslaan: { $error }
app-rebased = Rebase { $branch }
app-rebased-detached-head = Rebase losse HEAD
app-dismiss-rebase-result = Rebase resultaat negeren
app-compare = Vergelijken
app-compare-the-tips-before-and-after = Vergelijk de tips voor en na de rebase
app-history-filters-could-not-be-applied = Geschiedenisfilters konden niet worden toegepast
app-this-repository-could-not-be-opened = Deze repository kon niet worden geopend
app-clear-history-filters = Geschiedenisfilters wissen
app-try-again = Opnieuw proberen
app-locate-folder = Map lokaliseren…
app-locate-the-repository-folder = Zoek de opslagplaatsmap
app-loading-repository = Repository laden…
app-default-profile = Standaardprofiel
app-repositories-start-screen = Repositories (startscherm)
app-launchpad = Launchpad
app-workspaces = Werkruimten
app-new-tab-2 = Nieuw tabblad ({ $shortcut })
app-preferences-2 = Voorkeuren
app-notifications = Meldingen
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Meldingen ({ $badge } ongelezen)
app-tabs-list = Lijst met tabbladen
app-tabs-list-2 = Lijst met tabbladen ({ $shortcut })
app-close-2 = { $title } sluiten

app-tab-workspaces =
    { $count ->
        [one] Werkruimte: { $names }
       *[other] Werkruimtes: { $names }
    }

app-close-tab-2 = Tabblad sluiten
app-close-other-tabs = Andere tabbladen sluiten
app-close-tabs-to-the-right = Tabbladen naar rechts sluiten
app-rename-tab = Tabblad hernoemen
app-move-tab-left = Tabblad naar links verplaatsen
app-move-tab-right = Tabblad naar rechts verplaatsen
app-drag-to-resize-the-tab-escape = Sleep om het { $title } tabblad te vergroten. Escape annuleert. Dubbelklik om het titel te passen.
app-tab-name = Tabbladnaam
app-rename = Naam wijzigen
app-open-tabs = Tabbladen openen
app-closed-recently = Recent gesloten diensten
app-profiles-heading = Profielen
app-manage-profiles = Profielen beheren…
app-accounts = Accounts…
app-follow-system = Volg het systeem
app-dark = Donker
app-light = Licht
app-dark-high-contrast = Donker (hoog contrast)
app-light-high-contrast = Licht (hoog contrast)
app-fetch-all = Alles ophalen
app-pull-fast-forward-if-possible = Pull (fast-forward indien mogelijk)
app-pull-fast-forward-only = Pull (alleen fast-forward)
app-pull-rebase = Pull (rebase)
app-toolbar-repository = repository
app-open-repositories = Geopende repository’s
app-toolbar-branch = branch
app-toolbar-detached = { $sha } (losgekoppeld)
app-filter-branches = Branches filteren
app-checkout-a-local-branch = Lokale branch uitchecken
app-open-worktree = { $name } (open werkboom)
app-no-matching-branches = Geen overeenkomende branches
app-create-branch-b = Branch aanmaken…    { $menu }+B
app-nothing-to-undo = Niets om ongedaan te maken
app-undo-2 = Ongedaan maken { $action }
app-nothing-to-redo = Geen te herstellen
app-redo-2 = { $action } opnieuw doen
app-pull = Pull
app-pull-is-not-available-when-in = Pull is niet beschikbaar in een losgekoppelde HEAD-toestand
app-fetch = Fetch
app-pull-options = Pull opties
app-select-the-default-pull-fetch-operation = Selecteer de standaard pull/fetch bewerking die uitgevoerd moet worden wanneer u op deze knop klikt
app-set-as-default = Als standaard instellen
app-push = Push
app-push-is-not-available-when-in = Push is niet beschikbaar in een losgekoppelde HEAD-status
app-branch = Branch
app-create-branch-b-2 = Branch aanmaken ({ $menu }+B)
app-stash = Stash
app-stash-changes = Wijzigingen in Stash
app-stash-options = Opties voor Stash
app-stash-with-a-title = Stash met een titel
app-stash-and-keep-staged-changes = Stash maken en klaargezette wijzigingen behouden
app-stash-untracked-files-only = Alleen niet-gevolgde bestanden in de stash zetten
app-pop = Pop
app-pop-the-latest-stash = Laatste stash ophalen
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Het terminalpaneel in- of uitschakelen (Ctrl+`)
app-actions = Acties
app-search = Zoeken
app-search-commits-f = Commits zoeken ({ $menu }+F)
app-fetch-all-remotes-l = Van alle remotes ophalen    { $menu }+L
app-fetch-more-history = Meer geschiedenis ophalen…
app-add-remote = Remote toevoegen…
app-repository-maintenance = Onderhoud van repository…
app-compare-commit-ranges = Vergelijk commit ranges…
app-recover-commits-from-reflog = Herstel commits van reflog…
app-recover-discarded-changes = Verworpen wijzigingen herstellen…
app-initialize-edit-gitflow = Gitflow initialiseren / bewerken…
app-add-submodule = Submodule toevoegen…
app-add-a-new-worktree = Nieuwe werkboom toevoegen…
app-clean-up-local-branches = Lokale branches opruimen…
app-sparse-checkout = Sparse Checkout…
app-git-lfs-enable-for-this-repository = Git LFS: inschakelen voor deze repository
app-git-lfs-track-a-pattern = Git LFS: een patroon volgen…
app-git-lfs-pull-lfs-files = Git LFS: LFS bestanden pullen
app-git-lfs-review-cache-cleanup = Git LFS: cache opschonen bekijken…
app-save-or-cancel-the-changes-to = Sla de wijzigingen in dit bestand op of annuleer ze om commits te zoeken.
app-an-update-is-ready-restart-gitcraft = Een update is klaar. Start GitCraft opnieuw om deze te installeren.
app-gitcraft-is-the-newest-version = GitCraft { $version } is de nieuwste versie.
app-could-not-check-for-updates = Kon geen updates controleren: { $error }
app-the-update-could-not-be-downloaded = De update kon niet worden gedownload: { $error }
app-could-not-save-preferences-before-restarting = Kon voorkeuren niet opslaan voordat opnieuw opstarten: { $error }
app-the-update-could-not-be-installed = De update kon niet worden geïnstalleerd: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } staat niet op een website waar GitCraft naar kan linken.
app-on-remote = { $link } op afstandsbediening: { $remote }
app-on-remote-2 = Op afstandsbediening: { $remote }

app-month-name =
    { $month ->
        [1] januari
        [2] februari
        [3] maart
        [4] april
        [5] mei
        [6] juni
        [7] juli
        [8] augustus
        [9] september
        [10] oktober
        [11] november
       *[12] december
    }

app-month-short =
    { $month ->
        [1] jan
        [2] feb
        [3] mrt
        [4] apr
        [5] mei
        [6] jun
        [7] jul
        [8] aug
        [9] sep
        [10] okt
        [11] nov
       *[12] dec
    }

app-weekday-name =
    { $day ->
        [1] maandag
        [2] dinsdag
        [3] woensdag
        [4] donderdag
        [5] vrijdag
        [6] zaterdag
       *[7] zondag
    }

app-weekday-short =
    { $day ->
        [1] ma
        [2] di
        [3] wo
        [4] do
        [5] vr
        [6] za
       *[7] zo
    }

app-time-hours-ago = { $count } uur geleden

app-time-days-ago =
    { $count ->
        [one] { $count } dag geleden
       *[other] { $count } dagen geleden
    }

app-time-weeks-ago =
    { $count ->
        [one] { $count } week geleden
       *[other] { $count } weken geleden
    }

app-time-months-ago =
    { $count ->
        [one] { $count } maand geleden
       *[other] { $count } maanden geleden
    }

app-time-years-ago = { $count } jaar geleden
app-time-years-or-more-ago = { $count }+ jaar geleden
