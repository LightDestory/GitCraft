workspaces-failed = Selhání
workspaces-succeeded = Úspěšné
workspaces-scan-for-repositories = Skenovat repozitáře

workspaces-checked-folders =
    { $count ->
        [one] Zkontrolováno { $count } složka
        [few] Zkontroloval { $count } složky
       *[other] Zkontrolováno { $count } složek
    }

workspaces-close = Zavřít

workspaces-repositories-found =
    { $count ->
        [one] Nalezen { $count } repozitář
        [few] Nalezeny { $count } repozitáře
       *[other] Nalezeno { $count } repozitářů
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } propojený worktree seskupený
        [few] { $count } propojené worktrees seskupené
       *[other] { $count } propojených worktrees seskupených
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] Nebyl možné přečíst { $count } složku
        [few] Nebyl možné přečíst { $count } složky
       *[other] { $count } adresářů se nevedlo přečíst
    }

workspaces-filter-discovered-repositories = Filtr objevených repozitářů
workspaces-select-visible = Vyberte viditelné
workspaces-clear-visible = Vyčistit viditelné
workspaces-selected-count = { $count } vybraných položek
workspaces-no-git-working-directories-found = Nebyly nalezeny žádné pracovní adresáře Git.
workspaces-no-repositories-match-the-filter = Žádné repozitáře neodpovídají filtru.
workspaces-already-in-favorites = Již v oblíbených
workspaces-review-discovered-repositories = Zkontrolujte objevené repozitáře
workspaces-add-to-favorites = Přidat do oblíbených

workspaces-added-to-favorites =
    { $count ->
        [one] Přidáno { $count } repozitář do oblíbených
        [few] Přidány { $count } repozitáře do oblíbených
       *[other] Přidáno { $count } repozitářů do oblíbených
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Upozornění: { $count } vzdálená větev bude smazána. To nelze vrátit zpět.
        [few] Upozornění: { $count } vzdálené větve budou smazány, což nelze vrátit zpět.
       *[other] Upozornění: { $count } vzdálených větví bude smazáno. Tuto akci nelze vrátit zpět.
    }

workspaces-older-than-days = Starší než (dní):
workspaces-merge-status = Stav sloučení:
workspaces-any = Jakýkoli
workspaces-merged = Sloučeno
workspaces-not-merged = Není sloučena
workspaces-remote-status = Stav vzdáleného přístupu:
workspaces-has-upstream = Má upstream
workspaces-doesnt-have-upstream = Nemá upstream
workspaces-upstream-gone = Upstream zmizel
workspaces-compare-patches-against-the-default-branch = Porovnání záplat s výchozí větví. Ekvivalentní záplaty mohou mít různé revize.
workspaces-include-squash-and-rebase-merged-changes = Zahrnout změny sloučené squash-em a rebase-em
workspaces-enter-the-age-in-whole-days = Zadejte věk v celých dnech.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } z { $total } způsobilé pobočky
        [few] { $shown } z { $total } způsobilých poboček
       *[other] { $shown } z { $total } způsobilých poboček
    }

workspaces-select-all-branches = Vybrat všechny pobočky

workspaces-show-excluded =
    { $action ->
        [hide] Skrýt vyloučené ({ $count })
       *[show] Zobrazit vyloučené ({ $count })
    }

workspaces-default-branch = Výchozí větev
workspaces-checked-out-at = Odhlášení v { $worktree }
workspaces-loading = Načítání…
workspaces-no-branches-match-the-current-filters = Žádné větve neodpovídají aktuálním filtrům
workspaces-equivalent-patch = ekvivalentní náplast
workspaces-not-merged-2 = nebyl sloučen
workspaces-upstream-branch-gone = { $upstream } (zmizel)
workspaces-none = Žádný
workspaces-upstream = Upstream
workspaces-delete-remote-option = Vzdálené
workspaces-also-delete-remote-branch = Také smazat vzdálenou pobočku { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Smazat { $count } větev
        [few] Odstranit { $count } větve
       *[other] Smazat { $count } větví
    }

workspaces-clean-up-local-branches = Vyčistěte místní pobočky
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Zapnout
workspaces-update = Aktualizace
workspaces-turn-off = Vypnout
workspaces-only-files-matching-these-patterns-stay = V pracovním adresáři zůstanou pouze soubory, které odpovídají těmto vzorům (jeden na řádek, styl .gitignore), vše ostatní zůstane v repozitáři.
workspaces-favorites = Oblíbené
workspaces-open = Otevřít
workspaces-recent = Nedávné
workspaces-search-repositories = Hledat repozitáře
workspaces-scan-folder = Skenovat složku
workspaces-choose-a-folder-to-scan-for = Vyberte složku pro vyhledání úložišť Git
workspaces-read-the-working-copy-and-branch = Znovu přečíst pracovní kopii a stav větve
workspaces-refresh-status = Aktualizovat stav
workspaces-fetch-all = Stáhnout vše
workspaces-fetch-all-repositories = Stáhnout všechny repozitáře
workspaces-pull-all = Vytáhni všechno
workspaces-pull-all-repositories = Provést pull ve všech repozitářích
workspaces-location = Umístění
workspaces-repository = Repozitář
workspaces-resize-column = Změna velikosti { $title } sloupce
workspaces-branch = Větev
workspaces-remove-all = Odstranit vše
workspaces-fetch = Stáhnout { $count }

workspaces-open-repositories =
    { $count ->
        [one] Otevřít { $count } repozitář
        [few] Otevřete { $count } repozitáře
       *[other] Otevřeno { $count } repozitářů
    }

workspaces-no-results-found = Nebyly nalezeny žádné výsledky
workspaces-none-yet = Jespech
workspaces-git-operation-running = Spuštěná operace Git
workspaces-add-repository-to-favorites = Přidat repozitář k oblíbeným
workspaces-remove-repository-from-favorites = Odebrat repozitář z oblíbených
workspaces-worktree-of = pracovní strom { $repository }
workspaces-fetch-repository = Fetch repozitář
workspaces-open-in-file-manager = Otevřít ve Správci souborů
workspaces-pull-repository = Pull repozitář
workspaces-remove-repository = Odstranit repozitář
workspaces-checked = Zkontrolováno { $age }
workspaces-checking = Kontrola…
workspaces-the-repository-is-unavailable = Repozitář není dostupný.
workspaces-conflicts = Konflikty
workspaces-clean = Beze změn

workspaces-change-count =
    { $count ->
        [one] { $count } změna
        [few] { $count } změny
       *[other] { $count } změn
    }

workspaces-repository-management = Správa repozitářů
workspaces-no-repositories-to-fetch = Žádné repozitáře k stažení
workspaces-no-repositories-to-pull = Žádné repozitáře k sloučení
workspaces-wait-for-the-repositories-being-pulled = Počkejte, až se dokončí stažení nebo získání repozitářů
workspaces-wait-for-the-current-repository-operation = Počkat na dokončení operace aktuálního úložiště před načtením nebo vytažením tohoto výběru

workspaces-bulk-progress =
    { $action ->
        [pull] Stahování repozitářů ({ $done } z { $total } kompletních)…
       *[fetch] Načítání repozitářů ({ $done } z { $total } kompletních)…
    }

workspaces-skipped-the-folder-no-longer-contains = Přeskočeno { $path }. Složka již neobsahuje úložiště pracovního prostoru.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Staženo { $done } z { $total } repozitáře
                        [few] Staženo { $done } z { $total } repozitářů
                       *[other] Staženo { $done } z { $total } repozitářů
                    }
               *[fetch]
                    { $total ->
                        [one] Načteno { $done } z { $total } repozitáře
                        [few] Načteno { $done } z { $total } repozitářů
                       *[other] Načteno { $done } z { $total } repozitářů
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Staženo { $done } z { $total } repozitáře; { $failed } selhalo
                        [few] Staženo { $done } ze { $total } repozitářů; { $failed } selhalo
                       *[other] Staženo { $done } z { $total } repozitářů; { $failed } selhalo
                    }
               *[fetch]
                    { $total ->
                        [one] Načteno { $done } z { $total } repozitáře; { $failed } selhalo
                        [few] Načteno { $done } z { $total } repozitářů; { $failed } selhalo
                       *[other] Načteno { $done } z { $total } repozitářů; { $failed } selhalo
                    }
            }
    }

workspaces-all-repositories = Všechny repozitáře
workspaces-all-operations = Všechny operace
workspaces-any-result = Jakýkoli výsledek
workspaces-copy-summary = Kopírovat shrnutí
workspaces-copy-the-time-operation-and-result = Zkopíruje čas, operaci a výsledek pro každou odpovídající položku, vynechá příkazy, výstup a cestu k úložišti.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } z { $count } položky
        [few] { $shown } z { $count } položek
       *[other] { $shown } z { $count } položek
    }

workspaces-no-activity-matches-these-filters = Žádná aktivita neodpovídá těmto filtrům.
workspaces-no-git-activity-yet = Zatím žádná aktivita v Gitu.
workspaces-command-duration = Doba příkazu
workspaces-command-took-at-least-2-seconds = Příkaz trval nejméně 2 sekundy
workspaces-open-conflict = Otevřený konflikt
workspaces-review-stash = Recenze Stash
workspaces-activity-log = Protokol o aktivitě
workspaces-plan-main-window = Hlavní okno a každodenní Git
workspaces-stage-1 = Fáze 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Taby, nástrojová lišta, panely, graf commitů · Stage, commit, amend, discard · Věteve, značky, stashes · Fetch, pull, push · Undo / redo, vyhledávání, deník aktivit
workspaces-plan-deeper-graph-and-diffs = Hlubší graf a rozdíly
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inline / split diffy, staging řádků, úprava a uložení · Historie souboru a blame · Více sloupců grafu, solo / skrytí větev · Porovnání commitů, načtení více historie, vizuální diffy
workspaces-stage-2 = Fáze 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktivní rebase · Nástroj pro řešení konfliktů · Přepísať, zmenšit, vynechat
workspaces-rewriting-history-and-conflicts = Přepisování historie a konfliktů
workspaces-stage-3 = Fáze 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remóty, pracovní stromy, submóduly · Gitflow, LFS · Správce ověřování, SSH, GPG · Fronta s pokrokem
workspaces-repository-management-and-accounts = Správa úložiště a účty
workspaces-stage-4 = Fáze 4
workspaces-command-palette-built-in-terminal-workspaces = Paleta příkazů · Vestavěný terminál · Pracovní plochy, profily, nastavení · Témata
workspaces-productivity = Produktivita
workspaces-stage-5 = Fáze 5
workspaces-online-services-ai-and-shipping = Online služby, AI a přeprava
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requesty, problémy, Launchpad · Cloudové opravy, týmy · Pomocníci AI, zobrazení agentů · Instalační programy a aktualizace
workspaces-stage-6 = Fáze 6
workspaces-gitcraft-feature-plan = GitCraft feature plán
workspaces-plan-done = Hotovo
workspaces-plan-in-progress = Probíhá
workspaces-plan-planned = Naplánováno
workspaces-workspace-heading = PRACOVNÍ PROSTOR
workspaces-repositories-shown = { $shown } z { $total } zobrazených
workspaces-workspaces = Pracovní prostory
workspaces-workspace = Pracovní prostor
workspaces-deleted-the-workspace = Odstranil pracovní prostor
workspaces-workspaces-heading = Pracovní prostory
workspaces-new-workspace = Nový pracovní prostor
workspaces-import = Importovat
workspaces-editor-workspace-file = Soubor pracovního prostoru editoru…
workspaces-gitcraft-workspace-file = Soubor pracovního prostoru GitCraft…
workspaces-all-workspaces = ← Všechny pracovní prostory
workspaces-choose-a-code-workspace-file = Vyberte soubor .code-workspace
workspaces-editor-workspace = Pracovní plocha editoru
workspaces-created-the-workspace = Vytvořil pracovní prostor { $name }
workspaces-search-workspaces = Hledat pracovní prostory
workspaces-no-workspaces-yet-create-one-to = Zatím žádné pracovní prostory. Vytvořte si jeden pro seskupení úložišť.
workspaces-no-workspaces-match-this-search = Nebyly nalezeny žádné pracovní prostory odpovídající tomuto vyhledávání.

workspaces-repository-count =
    { $count ->
        [one] { $count } repozitář
        [few] { $count } repozitáře
       *[other] { $count } repozitářů
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repozitář · { $missing } chybí
        [few] { $count } repozitáře · { $missing } chybí
       *[other] { $count } repozitářů · { $missing } chybí
    }

workspaces-delete-workspace = Odstranit pracovní prostor
workspaces-export-workspace = Export pracovního prostoru
workspaces-edit-workspace = Upravit pracovní prostor
workspaces-edit-the-workspace-name-and = Změnit název a barvu pracovního prostoru
workspaces-save-changes = Uložit změny
workspaces-concurrent-edit = V jiném okně se změnil profil nebo seznam pracovních prostorů. Zkontrolujte aktuální pracovní prostor a zkuste to znovu.
workspaces-updated-the-workspace = Pracovní prostor { $name } byl aktualizován
workspaces-this-workspace = Zobrazit tento pracovní prostor
workspaces-delete-the-workspace = Smazat pracovní prostor { $name }?
workspaces-its-repositories-stay-on-disk-only = Jeho repozitáře zůstanou na disku, pouze pracovní prostor je odstraněn.
workspaces-cancel = Zrušit
workspaces-select-a-workspace-to-see-its = Vyberte pracovní prostor, abyste viděli jeho úložiště a akce.
workspaces-workspace-name = Název pracovního prostoru
workspaces-open-or-clone-some-repositories-first = Nejprve otevřete nebo naklonujte některá úložiště nebo je přidejte z řídicího panelu pracovního prostoru.
workspaces-repositories = Repozitáře
workspaces-clear = Vyčistit
workspaces-select-all = Vybrat vše
workspaces-create-workspace = Vytvořit pracovní prostor
