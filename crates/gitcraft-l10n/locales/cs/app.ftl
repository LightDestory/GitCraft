# Git terminology: repository = Repozitář, branch = Větev, commit = Commit, staged files = Připravené soubory.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Připojte GitHub, GitLab, Bitbucket a další
app-open-the-launchpad = Otevřete Launchpad
app-ready = Připraveno
app-waiting-for-ai = Čekání na AI…
app-stop-ai = Zastavit AI
app-cancel = Zrušit
app-stop-this-job = Zastavit tuto úlohu
app-report-a-problem-or-ask-for = Nahlásit problém nebo požádat o pomoc
app-support = Podpora
app-zoom = Zoom
app-reset-zoom = Obnovit zoom
app-whats-new-release-notes = Co je nového (poznámky k verzi)
app-feature-plan = Plánované funkce
app-keyboard-shortcuts = Klávesové zkratky
app-activity-log = Protokol o aktivitě
app-install-gitcraft-and-restart = Nainstalujte GitCraft { $version } a restartujte
app-update-to-version = Aktualizovat na v{ $version }
app-checking-update = Kontrola aktualizací…
app-update-retry-when-idle = GitCraft je zaměstnán. Klikněte znovu na tlačítko aktualizace, když se aktuální operace dokončí.
app-update-unconfirmed = Nejdůležitější verze nebyla potvrzena. Zkuste znovu před restartem.
app-downloading-update = Stáhnout aktualizaci…
app-downloading-update-2 = Stahování aktualizace { $percent }%
app-installing-gitcraft-update = Instalace GitCraft aktualizace…
app-wait-for-the-update-to-finish = Před zahájením další operace počkejte na dokončení aktualizace.
app-repositories = Repozitáře
app-open = Otevřít
app-drop-a-folder-or-file-to-open-its-repository = Upusťte složku nebo soubor pro otevření jeho repozitáře Git
app-drop-a-folder-or-file-to-add-to-the-workspace = Upusťte složku nebo soubor pro přidání jeho repozitáře Git do pracovního prostoru
app-clone = Klonovat
app-create = Vytvořit
app-search-repositories = Hledat repozitáře
app-favorites = Oblíbené
app-recent = Nedávné
app-repository-management = Správa repozitářů
app-no-recent-repositories-yet = Zatím žádné nedávné repozitáře.
app-no-repositories-match = Žádné repozitáře neodpovídají „{ $filter }“.
app-preparing-the-sample-project = Příprava vzorového projektu…
app-try-the-sample-project = Vyzkoušet ukázkový projekt
app-connect-more-integrations = Připojit další služby
app-connect-a-hosting-or-issue-tracking = Připojte účet hostingu kódu nebo systému pro sledování požadavků. Žádosti o sloučení a požadavky se zobrazí v levém panelu a v Launchpadu.
app-connect-integrations = Připojit služby
app-resources = Zdroje
app-preparing = Příprava…
app-intro-tutorials = Úvodní návody
app-release-notes = Poznámky k vydání
app-documentation = Dokumentace
app-keyboard-shortcuts-2 = Klávesové zkratky
app-feature-plan-2 = Plánované funkce
app-about-gitcraft = O aplikaci GitCraft
app-preparing-a-sample-repository = Příprava ukázkového repozitáře…
app-guided-sample-workflows = Řízené ukázkové pracovní postupy
app-practice-in-a-disposable-local-repository = Cvičení v jednorázovém lokálním repozitáři s vlastními soubory a historií, každý pracovní postup začíná čerstvým vzorkem.
app-close = Zavřít
app-resume-last-sample = Pokračovat v posledním vzorku
app-resolve-a-conflict = Řešení konfliktu
app-recover-a-stash = Obnovit odložené změny
app-review-a-commit = Přehled commitu
app-review-the-merge-sample = Zkontrolujte vzorek sloučení
app-the-sample-has-no-active-merge = Vzor nemá žádné aktivní sloučení, zkontrolujte výsledek v grafu nebo začněte nový konflikt z nápovědy.
app-resolve-a-merge-conflict = Vyřešení konfliktu sloučení

app-the-sample-is-paused-in-a =
    Záznam je pozastaven v sloučení. Otevřete settings.txt v seznamu konfliktních souborů.

    Vyberte změny, které chcete zachovat, nebo upravte výsledek přímo. Po vyřešení konfliktu vyberte v panelu commitu „{ panels-commit-and-merge }“.

app-recover-changes-from-a-stash = Obnovení změn z odloženého

app-expand-stashes-and-select-draft-release =
    Rozbalte „{ panels-stashes-heading }“ a výběrem „Draft release note edits“ zobrazte uloženou změnu. V nabídce této položky vyberte „{ commands-pop-stash }“.

    Aktuální větev upravuje stejnou řádku. Vyřešte notes.txt ze seznamu konfliktních souborů. Zkontrolujte, zda jsou obnovené změny přítomny, než odstraníte uložený stash.

app-select-document-the-release-checks-in =
    V grafu vyberte „Document the release checks“. V seznamu změněných souborů otevřete guide.md a prohlédněte si rozdíly.

    Zapněte „{ panels-include-unchanged-files }“ a otevřete checklist.md ve verzi uložené v tomto commitu.

app-start-practicing = Začít trénovat
app-close-sample-tab = Zavřít kartu vzorku
app-dismiss-notification = Odmítnout upozornění
app-copy-error-message = Kopírovat chybovou zprávu
app-minimize = Minimalizovat
app-restore = Obnovit
app-maximize = Maximalizovat
app-save-or-discard-the-changes-to = Nejprve uložte nebo zahoďte změny na { $file }.
app-wait-for-the-file-to-finish = Počkejte, až se soubor uloží.
app-save-changes-before-closing = Uložit změny před zavřením?
app-save-changes-before-leaving = Uložit změny před odchodem?

app-your-changes-are-lost-if-you =
    { $files }

    Pokud změny neuložíte, budou ztraceny.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Při instalaci aktualizace GitCraft není dostupná úprava. Tyto změny zanechte, nebo zrušte a zkuste znovu po dokončení instalace.

app-discard = Zahodit
app-save = Uložit

app-age-short =
    { $unit ->
        [year] { $count } r.
        [month] { $count } měs.
        [week] { $count } týd.
        [day] { $count } d
        [hour] { $count } h
        [minute] { $count } min
       *[second] { $count } s
    }

app-check-for-updates-checked-just-now = Zkontrolovat aktualizace · právě zkontrolováno
app-check-for-updates-checked-minutes-ago = Zkontrolovat aktualizace · zkontrolováno { $minutes }m před
app-check-for-updates = Zkontrolovat aktualizace
app-new-tab = Nová karta
app-close-tab = Zavřít kartu
app-reopen-closed-tab = Znovu otevřít zavřený panel
app-clone-repo = Klonovat repozitář…
app-init-repo = Vytvořit repozitář…
app-open-repo = Otevřít repozitář…
app-open-repo-in-new-window = Otevřít repozitář v novém okně…
app-open-repo-management = Správa repozitářů
app-manage-workspaces = Správa pracovních prostorů…
app-open-repo-in = Otevřít repozitář v { $editor }
app-open-external-terminal = Otevřete externí terminál
app-open-in-file-manager = Otevřít ve Správci souborů
app-file-history-blame = Historie souborů / Blame…
app-preferences = Předvolby…
app-sign-out = Odhlásit se
app-exit = Ukončit
app-quit = Ukončit
app-redo = Znovu
app-undo = Zpět
app-show-left-panel = Zobrazit levý panel
app-show-commit-details-panel = Zobrazit panel detailů commitu
app-commit-details-below-graph = Detaily commitu pod grafem
app-show-toolbar-labels = Zobrazit popisky panelů nástrojů
app-show-menus-in-title-bar = Zobrazit nabídky v záhlaví
app-show-terminal-panel = Zobrazit panel terminálu
app-increase-zoom = Zvýšit zoom
app-decrease-zoom = Snížit zoom
app-reset-zoom-2 = Obnovit zoom
app-toggle-full-screen = Přepnout na celou obrazovku
app-activity-log-2 = Protokol o aktivitě
app-command-palette = Paleta příkazů
app-guided-sample-workflows-2 = Ukázkové pracovní postupy s průvodcem
app-copy-diagnostics = Kopírovat diagnostiku
app-view-activity-logs = Zobrazit protokoly aktivity
app-view-release-notes = Zobrazit poznámky k vydání
app-join-discord = Přidejte se k Discord
app-file = Soubor
app-edit = Úpravy
app-view = Zobrazení
app-help = Nápověda
app-diagnostics-copied = Diagnostika zkopírována
app-version-stage-6 = Verze { $version } · Stage 6
app-a-graphical-git-client-built-with = Grafický Git klient postavený v Rustu. Každá akce spouští skutečný příkazový řádek Git.
app-could-not-save-preferences = Nelze uložit předvolby: { $error }
app-rebased = Rebase { $branch }
app-rebased-detached-head = Rebase odpojený HEAD
app-dismiss-rebase-result = Odmítnout výsledek rebase
app-compare = Porovnat
app-compare-the-tips-before-and-after = Porovnat tipy před a po rebase
app-history-filters-could-not-be-applied = Filtry historie nemohly být aplikovány
app-this-repository-could-not-be-opened = Tento repozitář nebyl otevřen
app-clear-history-filters = Vymazat filtry historie
app-try-again = Zkusit znovu
app-locate-folder = Najít složku…
app-locate-the-repository-folder = Vyhledejte složku úložiště
app-loading-repository = Načítání repozitáře…
app-default-profile = Výchozí profil
app-repositories-start-screen = Repozitáře (úvodní obrazovka)
app-launchpad = Launchpad
app-workspaces = Pracovní prostory
app-new-tab-2 = Nová karta ({ $shortcut })
app-preferences-2 = Předvolby
app-notifications = Oznámení
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Oznámení ({ $badge } nepřečtené)
app-tabs-list = Seznam záložek
app-tabs-list-2 = Seznam záložek ({ $shortcut })
app-close-2 = Zavřít { $title }

app-tab-workspaces =
    { $count ->
        [one] Pracovní prostor: { $names }
        [few] Pracovní prostory: { $names }
       *[other] Pracovní prostory: { $names }
    }

app-close-tab-2 = Zavřít kartu
app-close-other-tabs = Zavřít ostatní karty
app-close-tabs-to-the-right = Zavřít karty vpravo
app-rename-tab = Přejmenovat kartu
app-move-tab-left = Přesunout kartu doleva
app-move-tab-right = Přesunout kartu doprava
app-drag-to-resize-the-tab-escape = Přetažením změníte velikost záložky { $title }. Klávesa Esc zruší. Dvojitým kliknutím upravte velikost záložek tak, aby odpovídaly názvu.
app-tab-name = Název záložky
app-rename = Přejmenovat
app-open-tabs = Otevřít karty
app-closed-recently = Nedávno zavřeno
app-profiles-heading = Profily
app-manage-profiles = Správa profilů…
app-accounts = Účty…
app-follow-system = Sledovat systém
app-dark = Tmavý
app-light = Světlý
app-dark-high-contrast = Tmavý (vysoký kontrast)
app-light-high-contrast = Světlé (vysoký kontrast)
app-fetch-all = Stáhnout vše
app-pull-fast-forward-if-possible = Pull (fast-forward, pokud je to možné)
app-pull-fast-forward-only = Pull (pouze fast-forward)
app-pull-rebase = Stáhnout a sloučit (rebase)
app-toolbar-repository = repozitář
app-open-repositories = Otevřené repozitáře
app-toolbar-branch = větev
app-toolbar-detached = { $sha } (odpojený)
app-filter-branches = Filtrovat větve
app-checkout-a-local-branch = Přepnout lokální větev
app-open-worktree = { $name } (otevřít pracovní strom)
app-no-matching-branches = Žádné odpovídající větve
app-create-branch-b = Vytvořit větev…    { $menu }+B
app-nothing-to-undo = Žád něco zrušit
app-undo-2 = Zrušit { $action }
app-nothing-to-redo = Žád něco opakovat
app-redo-2 = Opakovat { $action }
app-pull = Stáhnout a sloučit
app-pull-is-not-available-when-in = Pull není k dispozici, když je v odděleném stavu HEAD
app-fetch = Stáhnout
app-pull-options = Možnosti pullu
app-select-the-default-pull-fetch-operation = Vyberte výchozí operaci pull/fetch k provedení při kliknutí na tuto tlačítko
app-set-as-default = Nastavit jako výchozí
app-push = Odeslat
app-push-is-not-available-when-in = Push není k dispozici, když je v odděleném stavu HEAD
app-branch = Větev
app-create-branch-b-2 = Vytvořit větev ({ $menu }+B)
app-stash = Odložit
app-stash-changes = Odložit změny
app-stash-options = Možnosti odložení
app-stash-with-a-title = Odložit s názvem
app-stash-and-keep-staged-changes = Odložit změny a ponechat připravené změny
app-stash-untracked-files-only = Odložit jen nesledované soubory
app-pop = Obnovit
app-pop-the-latest-stash = Použít a odstranit poslední stash
app-terminal = Terminál
app-toggle-the-terminal-panel-ctrl = Přepnutí panelu terminálu (Ctrl+`)
app-actions = Akce
app-search = Hledat
app-search-commits-f = Hledat commity ({ $menu }+F)
app-fetch-all-remotes-l = Stáhnout ze všech vzdálených repozitářů    { $menu }+L
app-fetch-more-history = Stáhnout další historii…
app-add-remote = Přidat vzdálený repozitář…
app-repository-maintenance = Údržba repozitáře…
app-compare-commit-ranges = Porovnat rozmezí commitů…
app-recover-commits-from-reflog = Obnovit commity z reflogu…
app-recover-discarded-changes = Obnovení zahodených změn…
app-initialize-edit-gitflow = Inicializovat / editovat Gitflow…
app-add-submodule = Přidat submodul…
app-add-a-new-worktree = Přidat nový pracovní strom…
app-clean-up-local-branches = Vyčistěte místní pobočky…
app-sparse-checkout = Sparse Checkout…
app-git-lfs-enable-for-this-repository = Git LFS: povolit pro tento repozitář
app-git-lfs-track-a-pattern = Git LFS: sledování vzoru…
app-git-lfs-pull-lfs-files = Git LFS: vytáhnout soubory LFS
app-git-lfs-review-cache-cleanup = Git LFS: přezkoumání vyčištění vyrovnávací paměti…
app-save-or-cancel-the-changes-to = Uložte nebo zrušte změny v tomto souboru pro vyhledávání commitů.
app-an-update-is-ready-restart-gitcraft = Aktualizace je připravena. Restartujte GitCraft a nainstalujte ji.
app-gitcraft-is-the-newest-version = GitCraft { $version } je nejnovější verze.
app-could-not-check-for-updates = Nebyl možné ověřit aktualizace: { $error }
app-the-update-could-not-be-downloaded = Aktualizace nebyla stažena: { $error }
app-could-not-save-preferences-before-restarting = Nelze uložit před restartem: { $error }
app-the-update-could-not-be-installed = Aktualizace nebyla nainstalována: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } není na webu, na který může GitCraft odkazovat.
app-on-remote = { $link } na dálkovém ovladači: { $remote }
app-on-remote-2 = Na dálkovém ovladači: { $remote }

app-month-name =
    { $month ->
        [1] ledna
        [2] února
        [3] března
        [4] dubna
        [5] května
        [6] června
        [7] července
        [8] srpna
        [9] září
        [10] října
        [11] listopadu
       *[12] prosince
    }

app-month-short =
    { $month ->
        [1] led
        [2] úno
        [3] bře
        [4] dub
        [5] kvě
        [6] čvn
        [7] čvc
        [8] srp
        [9] zář
        [10] říj
        [11] lis
       *[12] pro
    }

app-weekday-name =
    { $day ->
        [1] pondělí
        [2] úterý
        [3] středa
        [4] čtvrtek
        [5] pátek
        [6] sobota
       *[7] neděle
    }

app-weekday-short =
    { $day ->
        [1] po
        [2] út
        [3] st
        [4] čt
        [5] pá
        [6] so
       *[7] ne
    }

app-time-hours-ago =
    { $count ->
        [one] před { $count } hodinou
        [few] před { $count } hodinami
        [many] před { $count } hodiny
       *[other] před { $count } hodinami
    }

app-time-days-ago =
    { $count ->
        [one] před { $count } dnem
        [few] před { $count } dny
        [many] před { $count } dne
       *[other] před { $count } dny
    }

app-time-weeks-ago =
    { $count ->
        [one] před { $count } týdnem
        [few] před { $count } týdny
        [many] před { $count } týdne
       *[other] před { $count } týdny
    }

app-time-months-ago =
    { $count ->
        [one] před { $count } měsícem
        [few] před { $count } měsíci
        [many] před { $count } měsíce
       *[other] před { $count } měsíci
    }

app-time-years-ago =
    { $count ->
        [one] před { $count } rokem
        [few] před { $count } lety
        [many] před { $count } roku
       *[other] před { $count } lety
    }

app-time-years-or-more-ago = před { $count }+ lety
