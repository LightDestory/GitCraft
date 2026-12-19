# Git terminology: repository = Arkiv, branch = Gren, commit = Incheckning, staged files = Förberedda filer.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Anslut GitHub, GitLab, Bitbucket och mer
app-open-the-launchpad = Öppna Launchpad
app-ready = Klar
app-waiting-for-ai = Väntar på AI…
app-stop-ai = Stoppa AI
app-cancel = Avbryt
app-stop-this-job = Stoppa detta jobb
app-report-a-problem-or-ask-for = Rapportera ett problem eller be om hjälp
app-support = Support
app-zoom = Zooma
app-reset-zoom = Återställ zoomning
app-whats-new-release-notes = Vad är nytt (versionsfakta)
app-feature-plan = Planerade funktioner
app-keyboard-shortcuts = Kortkommandon
app-activity-log = Aktivitetslogg för tjänsten
app-install-gitcraft-and-restart = Installera GitCraft { $version } och starta om
app-update-to-version = Uppdatera till v{ $version }
app-checking-update = Söker efter uppdateringar…
app-update-retry-when-idle = GitCraft är upptagen. Klicka på uppdateringsknappen igen när den aktuella åtgärden är klar.
app-update-unconfirmed = Det gick inte att bekräfta den senaste versionen. Försök igen innan du startar om.
app-downloading-update = Laddar ner uppdatering…
app-downloading-update-2 = Laddar ner uppdatering { $percent }%
app-installing-gitcraft-update = Installera GitCraft-uppdatering…
app-wait-for-the-update-to-finish = Vänta tills uppdateringen är klar innan du startar en annan åtgärd.
app-repositories = Arkiv
app-open = Öppna
app-drop-a-folder-or-file-to-open-its-repository = Släpp en mapp eller fil för att öppna dess Git-arkiv
app-drop-a-folder-or-file-to-add-to-the-workspace = Släpp en mapp eller fil för att lägga till dess Git-arkiv i arbetsytan
app-clone = Klona
app-create = Skapa
app-search-repositories = Sök efter arkiv
app-favorites = Favoriter
app-recent = Senaste
app-repository-management = Hantera arkiv
app-no-recent-repositories-yet = Inga nyligen öppnade arkiv.
app-no-repositories-match = Inga förråd matchar ”{ $filter }”.
app-preparing-the-sample-project = Förbereda exempelprojektet…
app-try-the-sample-project = Prova exempelprojektet
app-connect-more-integrations = Anslut fler tjänster
app-connect-a-hosting-or-issue-tracking = Anslut ett konto för kodlagring eller ärendehantering för att se pull-förfrågningar och ärenden i vänsterpanelen och i Launchpad.
app-connect-integrations = Anslut integrationer
app-resources = Resurser
app-preparing = Förberedelse…
app-intro-tutorials = Introduktionsguider
app-release-notes = Versionsinformation
app-documentation = Dokumentation
app-keyboard-shortcuts-2 = Kortkommandon
app-feature-plan-2 = Planerade funktioner
app-about-gitcraft = Om GitCraft
app-preparing-a-sample-repository = Förbereda ett provarkiv…
app-guided-sample-workflows = Guidade exempelarbetsflöden
app-practice-in-a-disposable-local-repository = Öva i en lokal engångsrepository med egna filer och historik, och varje arbetsflöde börjar med ett nytt exempel.
app-close = Stäng
app-resume-last-sample = Återuppta sista provet
app-resolve-a-conflict = Lös konflikt
app-recover-a-stash = Återställ undanlagda ändringar
app-review-a-commit = Granska en commit
app-review-the-merge-sample = Granska sammanfogningsexemplet
app-the-sample-has-no-active-merge = Exemplet har ingen aktiv sammanslagning, granska resultatet i grafen eller starta en ny konflikt från hjälpen.
app-resolve-a-merge-conflict = Lösa en sammanfogningskonflikt

app-the-sample-is-paused-in-a =
    Exemplet är pausat i en merge. Öppna settings.txt i listan över konflikterade filer.

    Välj vilka ändringar du vill behålla eller redigera resultatet direkt. När konflikten är löst väljer du ”{ panels-commit-and-merge }” i commitpanelen.

app-recover-changes-from-a-stash = Återställ ändringar från en stash

app-expand-stashes-and-select-draft-release =
    Expandera ”{ panels-stashes-heading }” och välj ”Draft release note edits” för att se den sparade ändringen. Öppna dess meny och välj ”{ commands-pop-stash }”.

    Den aktuella grenen ändrar samma rad. Lös notes.txt från listan över konflikterade filer. Kontrollera att de återställda ändringarna finns innan du tar bort den sparade stashen.

app-select-document-the-release-checks-in =
    Välj ”Document the release checks” i grafen. Öppna guide.md i listan över ändrade filer för att granska skillnaderna.

    Aktivera ”{ panels-include-unchanged-files }” och öppna checklist.md för att läsa versionen i denna commit.

app-start-practicing = Börja öva
app-close-sample-tab = Stäng exempelfliken
app-dismiss-notification = Stäng meddelande
app-copy-error-message = Kopiera felmeddelande
app-minimize = Minimera
app-restore = Återställ
app-maximize = Maximera
app-save-or-discard-the-changes-to = Spara eller förkasta ändringarna till { $file } först.
app-wait-for-the-file-to-finish = Vänta tills filen är klar att spara.
app-save-changes-before-closing = Spara ändringar innan du stänger?
app-save-changes-before-leaving = Spara ändringar innan du lämnar?

app-your-changes-are-lost-if-you =
    { $files }

    Dina ändringar går förlorade om du inte sparar dem.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Spara är otillgängligt medan GitCraft installerar uppdateringen. Kassera dessa ändringar, eller avbryt och försök igen när installationen är klar.

app-discard = Förkasta
app-save = Spara

app-age-short =
    { $unit ->
        [year] { $count } år
        [month] { $count } mån
        [week] { $count } v
        [day] { $count } d
        [hour] { $count } h
        [minute] { $count } min
       *[second] { $count } s
    }

app-check-for-updates-checked-just-now = Sök efter uppdateringar · kontrollerades nyss
app-check-for-updates-checked-minutes-ago = Sök efter uppdateringar · kontrollerades för { $minutes }m sedan
app-check-for-updates = Sök efter uppdateringar
app-new-tab = Ny flik
app-close-tab = Stäng flik
app-reopen-closed-tab = Öppna stängd flik igen
app-clone-repo = Klona arkiv…
app-init-repo = Skapa arkiv…
app-open-repo = Öppna arkiv…
app-open-repo-in-new-window = Öppna förråd i nytt fönster…
app-open-repo-management = Hantera arkiv
app-manage-workspaces = Hantera arbetsytor…
app-open-repo-in = Öppna förråd i { $editor }
app-open-external-terminal = Öppna extern terminal
app-open-in-file-manager = Öppna i filhanteraren
app-file-history-blame = Filhistorik / Blame…
app-preferences = Inställningar…
app-sign-out = Logga ut
app-exit = Avsluta
app-quit = Avsluta
app-redo = Gör om
app-undo = Ångra
app-show-left-panel = Visa vänster panel
app-show-commit-details-panel = Visa panelen för commit-detaljer
app-commit-details-below-graph = Incheckningsdetaljer under grafen
app-show-toolbar-labels = Visa etiketter för verktygsfält
app-show-menus-in-title-bar = Visa menyer i namnlisten
app-show-terminal-panel = Visa terminalpanelen
app-increase-zoom = Öka zoom
app-decrease-zoom = Minska zoom
app-reset-zoom-2 = Återställ zoomning
app-toggle-full-screen = Växla till helskärm
app-activity-log-2 = Aktivitetslogg
app-command-palette = Kommandopalett
app-guided-sample-workflows-2 = Guidade exempelarbetsflöden
app-copy-diagnostics = Kopiera diagnostik
app-view-activity-logs = Visa aktivitetsloggar
app-view-release-notes = Visa versionsfakta
app-join-discord = Gå med i Discord
app-file = Arkiv
app-edit = Redigera
app-view = Visa
app-help = Hjälp
app-diagnostics-copied = Diagnostik kopierad
app-version-stage-6 = Version { $version } · Förberedda filer 6
app-a-graphical-git-client-built-with = En grafisk Git-klient byggd med Rust. Varje åtgärd kör den verkliga Git kommandoraden.
app-could-not-save-preferences = Kunde inte spara inställningar: { $error }
app-rebased = Rebase { $branch }
app-rebased-detached-head = Rebase detached HEAD
app-dismiss-rebase-result = Ignorera rebase-resultatet
app-compare = Jämför
app-compare-the-tips-before-and-after = Jämför tips före och efter rebase
app-history-filters-could-not-be-applied = Historikfilter kunde inte tillämpas
app-this-repository-could-not-be-opened = Det gick inte att öppna den här förvaringen
app-clear-history-filters = Rensa historikfilter
app-try-again = Försök igen
app-locate-folder = Lokalisera mapp…
app-locate-the-repository-folder = Leta reda på lagringsplatsmappen
app-loading-repository = Läser in arkiv…
app-default-profile = Standardprofil
app-repositories-start-screen = Förråd (startskärmen)
app-launchpad = Launchpad
app-workspaces = Arbetsytor
app-new-tab-2 = Ny flik ({ $shortcut })
app-preferences-2 = Inställningar
app-notifications = Aviseringar
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Meddelanden ({ $badge } olästa)
app-tabs-list = Lista över flikar
app-tabs-list-2 = Lista över flikar ({ $shortcut })
app-close-2 = Stäng { $title }

app-tab-workspaces =
    { $count ->
        [one] Arbetsyta: { $names }
       *[other] Arbetsytor: { $names }
    }

app-close-tab-2 = Stäng flik
app-close-other-tabs = Stäng andra flikar
app-close-tabs-to-the-right = Stäng flikar till höger
app-rename-tab = Byt namn på flik
app-move-tab-left = Flytta flik åt vänster
app-move-tab-right = Flytta flik åt höger
app-drag-to-resize-the-tab-escape = Dra för att ändra storleken på { $title }-fliken. Escape avbryter. Dubbelklicka för att anpassa titeln.
app-tab-name = Fliknamn
app-rename = Byt namn
app-open-tabs = Öppna flikar
app-closed-recently = Stängt nyligen
app-profiles-heading = PROFILER
app-manage-profiles = Hantera profiler…
app-accounts = Konton…
app-follow-system = Följ systemet
app-dark = Mörkt
app-light = Ljust
app-dark-high-contrast = Mörk (hög kontrast)
app-light-high-contrast = Ljus (hög kontrast)
app-fetch-all = Hämta allt
app-pull-fast-forward-if-possible = Pull (fast-forward om möjligt)
app-pull-fast-forward-only = Pull (endast fast-forward)
app-pull-rebase = Hämta och integrera (rebase)
app-toolbar-repository = arkiv
app-open-repositories = Öppna arkiv
app-toolbar-branch = gren
app-toolbar-detached = { $sha } (avkopplad)
app-filter-branches = Filtrera grenar
app-checkout-a-local-branch = Checka ut en lokal gren
app-open-worktree = { $name } (öppna arbetsträd)
app-no-matching-branches = Inga matchande grenar
app-create-branch-b = Skapa gren…    { $menu }+B
app-nothing-to-undo = Inget att ångra
app-undo-2 = Ångra { $action }
app-nothing-to-redo = Inget att göra om
app-redo-2 = Gör om { $action }
app-pull = Hämta och integrera
app-pull-is-not-available-when-in = Pull är inte tillgängligt när det är i ett frikopplat HEAD-tillstånd
app-fetch = Hämta
app-pull-options = Pull-alternativ
app-select-the-default-pull-fetch-operation = Välj standardoperationen för pull/fetch att utföra när du klickar på denna knapp
app-set-as-default = Ange som standard
app-push = Skicka
app-push-is-not-available-when-in = Push är inte tillgängligt när det är i ett frikopplat HEAD-tillstånd
app-branch = Gren
app-create-branch-b-2 = Skapa gren ({ $menu }+B)
app-stash = Lägg undan
app-stash-changes = Lägg undan ändringar
app-stash-options = Alternativ för Stash
app-stash-with-a-title = Stash med en titel
app-stash-and-keep-staged-changes = Lägg undan och behåll förberedda ändringar
app-stash-untracked-files-only = Lägg bara undan ospårade filer
app-pop = Ta fram
app-pop-the-latest-stash = Ta upp senaste stashed
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Växla terminalpanelen (Ctrl+`)
app-actions = Åtgärder
app-search = Sök
app-search-commits-f = Sök incheckningar ({ $menu }+F)
app-fetch-all-remotes-l = Hämta från alla fjärrarkiv    { $menu }+L
app-fetch-more-history = Hämta mer historik…
app-add-remote = Lägg till fjärrarkiv…
app-repository-maintenance = Underhåll av förråd…
app-compare-commit-ranges = Jämför commit-intervall…
app-recover-commits-from-reflog = Återställ commits från reflog…
app-recover-discarded-changes = Återställ bortkastade ändringar…
app-initialize-edit-gitflow = Initiera / redigera Gitflow…
app-add-submodule = Lägg till undermodul…
app-add-a-new-worktree = Lägg till ett nytt arbetsträd…
app-clean-up-local-branches = Rensa lokala grenar…
app-sparse-checkout = Sparse Checkout…
app-git-lfs-enable-for-this-repository = Git LFS: aktivera för detta förråd
app-git-lfs-track-a-pattern = Git LFS: spåra ett mönster…
app-git-lfs-pull-lfs-files = Git LFS: hämta LFS-filer
app-git-lfs-review-cache-cleanup = Git LFS: granska cacherengöring…
app-save-or-cancel-the-changes-to = Spara eller avbryt ändringarna i den här filen för att söka efter commits.
app-an-update-is-ready-restart-gitcraft = En uppdatering är klar. Starta om GitCraft för att installera den.
app-gitcraft-is-the-newest-version = GitCraft { $version } är den senaste versionen.
app-could-not-check-for-updates = Det gick inte att söka efter uppdateringar: { $error }
app-the-update-could-not-be-downloaded = Det gick inte att hämta uppdateringen: { $error }
app-could-not-save-preferences-before-restarting = Det gick inte att spara inställningar innan omstart: { $error }
app-the-update-could-not-be-installed = Uppdateringen kunde inte installeras: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } finns inte på en webbplats som GitCraft kan länka till.
app-on-remote = { $link } på fjärrkontrollen: { $remote }
app-on-remote-2 = På fjärrkontroll: { $remote }

app-month-name =
    { $month ->
        [1] januari
        [2] februari
        [3] mars
        [4] april
        [5] maj
        [6] juni
        [7] juli
        [8] augusti
        [9] september
        [10] oktober
        [11] november
       *[12] december
    }

app-month-short =
    { $month ->
        [1] jan.
        [2] feb.
        [3] mars
        [4] apr.
        [5] maj
        [6] juni
        [7] juli
        [8] aug.
        [9] sep.
        [10] okt.
        [11] nov.
       *[12] dec.
    }

app-weekday-name =
    { $day ->
        [1] måndag
        [2] tisdag
        [3] onsdag
        [4] torsdag
        [5] fredag
        [6] lördag
       *[7] söndag
    }

app-weekday-short =
    { $day ->
        [1] mån
        [2] tis
        [3] ons
        [4] tors
        [5] fre
        [6] lör
       *[7] sön
    }

app-time-hours-ago =
    { $count ->
        [one] för { $count } timme sedan
       *[other] för { $count } timmar sedan
    }

app-time-days-ago =
    { $count ->
        [one] för { $count } dag sedan
       *[other] för { $count } dagar sedan
    }

app-time-weeks-ago =
    { $count ->
        [one] för { $count } vecka sedan
       *[other] för { $count } veckor sedan
    }

app-time-months-ago =
    { $count ->
        [one] för { $count } månad sedan
       *[other] för { $count } månader sedan
    }

app-time-years-ago = för { $count } år sedan
app-time-years-or-more-ago = för { $count }+ år sedan
