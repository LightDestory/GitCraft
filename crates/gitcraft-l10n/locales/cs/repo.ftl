repo-base-version = Základní verze
repo-common-ancestor = Společný předek
repo-copy-base-version = Kopírovat základní verzi
repo-the-base-file-is-empty = Základní soubor je prázdný.
repo-review-this-encoding-before-saving = Před uložením zkontrolujte toto kódování
repo-some-original-bytes-could-not-be = Některé původní bajty nebylo možné dekódovat, zvolte správné kódování úložiště, aby byly zachovány. Převod tohoto výstupu na UTF-8 uloží zobrazený text a může nahradit nedekódovatelné bajty.
repo-convert-output-to-utf-8 = Převést výstup na UTF-8
repo-saved-conflict-markers-remain-to-resolve = Uložené { $file }; značky konfliktu zůstávají k vyřešení
repo-save-this-file-as-utf-8 = Uložit tento soubor jako UTF-8?
repo-the-current-encoding-cannot-preserve-all = Aktuální kódování nemůže zachovat všechny znaky. Originální soubor je nezměněn. Převést na UTF-8 s byte-order markem?
repo-save-as-utf-8 = Uložit jako UTF-8
repo-loading-conflict = Konflikt při načítání…
repo-keep-deletion = Ponechat smazání
repo-keep-modified-file = Ponechat upravený soubor
repo-take-current = Použít aktuální verzi ({ $branch })
repo-take-incoming = Použít příchozí verzi ({ $branch })
repo-keep-current = Ponechat aktuální
repo-keep-incoming = Ponechat příchozí
repo-previous-conflict = Předchozí konflikt
repo-next-conflict = Další konflikt
repo-conflict-of = Konflikt { $current } z { $total }
repo-next-unresolved-file = Další nevyřešený soubor
repo-hide-base = Skrýt základnu
repo-show-base = Zobrazit základnu
repo-inspect-the-common-ancestor-from-gits = Zkontrolujte společného předka z indexu konfliktů Git
repo-no-base-added-on-both-sides = Bez základny · Přidáno na obou stranách
repo-no-base-version = Žádná základní verze
repo-base-preview-unavailable-for-binary-conflicts = U konfliktů binárních souborů není náhled základní verze k dispozici.

repo-files-left =
    { $count ->
        [one] { $count } soubor vlevo
        [few] { $count } soubory vlevo
       *[other] { $count } souborů vlevo
    }

repo-deleted-in-modified-in = Smazáno v { $deleted }, modifikováno v { $modified }.
repo-this-is-a-binary-file-so = Jedná se o binární soubor, takže jeho řádky zde nelze sloučit.Vyberte, kterou verzi ponechat s Take current nebo Take incoming.
repo-this-file-has-no-conflict-markers = Tento soubor nemá žádné značky konfliktů. Vyberte verzi, kterou chcete zachovat, nebo ji označte jako vyřešenou ze seznamu souborů.
repo-take-all = Vezmi si všechno
repo-no-lines-on-this-side = (žádné řádky na této straně)
repo-take-this-line = Převzít tento řádek
repo-conflict-markers-remain = Značky konfliktu zůstávají

repo-conflicts-left =
    { $count ->
        [one] Zůstává { $count } konflikt
        [few] Zůstává { $count } konflikty
       *[other] Zůstává { $count } konfliktů
    }

repo-edited-by-hand = editováno ručně
repo-all-conflicts-decided = Všechny konflikty vyřešené
repo-output = Výstup
repo-create-conflict-chunks = Vytvořit konfliktní části
repo-save-output = Uložit výstup
repo-type-in-the-output-directly = Zadejte výstup přímo
repo-auto-resolve-with-ai = Automatické vyřešení s AI
repo-resolving = Řešení…
repo-ask-the-ai-preferences-ai-to = Požádejte AI ({ core-ai-settings }) o sloučení obou stran; před uložením zkontrolujte výsledek

repo-ai-confidence =
    { $confidence ->
        [high] Vysoká jistota
        [medium] Střední jistota
       *[low] Nízká jistota
    }

repo-the-conflict-or-your-output-changed = Konflikt nebo výstup se změnil. Zastaralý návrh umělé inteligence nebyl použit.
repo-the-output-was-being-saved-so = Výstup byl v procesu ukládání, takže návrh AI nebyl aplikován. Po dokončení ukládání se zeptat znovu.
repo-the-update-is-installing-so-the-ai = GitCraft instaluje aktualizaci, takže návrh AI nebyl použit.
repo-ai-suggestion-is-in-the-output = Návrh AI je ve výstupu - zkontrolujte jej a poté uložte výstup
repo-file-history = Historie souborů
repo-close-esc = Zavřít (Esc)
repo-apply-gits-blame-ignore-lists-including = Použijte seznamy ignorování viny Git, včetně .git-blame-ignore-revs, pokud jsou přítomny
repo-ignore-revisions = Ignorovat revize
repo-blame = Blame
repo-history = Historie
repo-could-not-load-file-history = Nelze načíst historii souboru: { $error }
repo-retry = Zkusit znovu
repo-loading-history = Historie načítání…
repo-no-commits-touch-this-file = Žádný commit se k tomuto souboru nevztahuje.
repo-working-folder-current = Pracovní složka (current)
repo-copied-from = Zkopírováno z
repo-renamed-from = Přejmenováno z
repo-path-then = Cesta pak: { $path }
repo-double-click-to-view-on-the = Dvojklikem zobrazíte graf

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Dvojklikem zobrazíte graf

repo-load-older-history = Načíst starší historii
repo-loading-older-history = Načítání starší historie…
repo-retry-older-history = Zkuste starší historii
repo-view-on-graph = Zobrazení na grafu
repo-loading-blame = Načítání blame…
repo-loading-file-history = Načítání historie souborů…
repo-select-a-revision-from-this-files = Vyberte revizi z načtené historie tohoto souboru pro zobrazení jeho blame.
repo-this-commit-is-outside-the-loaded = Tento commit je mimo načtený graf nebo jeho aktuální filtry. Historie souborů je stále otevřená.
repo-loading = Načítání…
repo-this-file-exceeds-the-preview-limit = Tento soubor překračuje limit náhledu. Otevřete jej v externím editoru a zkontrolujte jej.
repo-binary-file = Binární soubor

repo-blame-line-count =
    { $count ->
        [one] { $count } linka
        [few] { $count } linky
       *[other] { $count } řádků
    }

repo-copy-file-text = Kopírovat text souboru
repo-you = Vy
repo-blame-uncommitted = nekomitované

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Klikněte pro zobrazení na grafu

repo-not-committed-yet = Zatím není zavázáno
repo-blame-revision-actions = Akce revize blame
repo-view-previous-revision = Zobrazení předchozí revize
repo-no-previous-revision = Žádná předchozí revize
repo-view-originating-commit = Zobrazení původního commitu
repo-copy-commit-sha = Kopírovat commit SHA
repo-detached = Odpojený { $sha }
repo-no-remote = Žádný vzdálený repozitář
repo-last-fetch-failed = Selhání posledního stáhnout
repo-auto-fetch-off = Automatické stahování je vypnuté
repo-fetch-pending = Stáhnout v čekání
repo-fetch-overdue = Stáhnout prodle lhůty
repo-fetched-recently = Stáhnuto nedávno
repo-local-work = Lokální pracovní stromy
repo-reviews = Recenze
repo-open-a-repository-to-see-its = Otevřete repozitář pro zobrazení jeho pracovních změn, pracovních stromů a stavu fetchu.
repo-open-a-repository = Otevřít repozitář
repo-filter-repositories-or-branches = Filtrování repozitářů nebo větví
repo-no-open-repositories-match-this-filter = Žádné otevřené repozitáře neodpovídají tomuto filtru.
repo-open-a-git-repository = Otevření úložiště Git
repo-merge-in-progress = Sloučení v chodu
repo-rebase-in-progress = Rebase v průběhu
repo-cherry-pick-in-progress = Cherry-pick v průběhu
repo-revert-in-progress = Revert v chodu
repo-git-operation-in-progress = Probíhá operace Git
repo-repository-unavailable = Repozitář nedostupný
repo-repository-unavailable-showing-last-known-detail = Repozitář nedostupný. Zobrazuje se posledních známé detailů.
repo-working-tree-clean = Pracovní strom čistý
repo-staged-and-unstaged = Připravené { $staged } · Nepřipravené { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } propojený pracovní strom
        [few] { $count } propojené pracovní stromy
       *[other] { $count } propojených pracovních stromů
    }

repo-last-successful-fetch = Poslední úspěšné stáhnout { $time }
repo-repository-details-pending = Podrobnosti o úložišti čekají
repo-open-working-changes = Otevřít pracovní změny
repo-open-working-changes-for = Otevřít Pracovní změny pro { $repository }
repo-there-are-no-commits-to-rebase = Žádné commity k rebaseování.
repo-some-selected-commits-are-no-longer = Některé vybrané commity již nejsou v grafu. Vyberte je znovu.
repo-cherry-pick-a-merge-commit-individually = Cherry-pickněte merge commit individuálně, abyste vybrali rodiče pro porovnání.
repo-no-commits-to-review = Žádné commity k prozkoumání
repo-and-more = A { $count } dalších.

repo-merge-commits-excluded =
    Merge commity vyžadují individuální cherry-pick pro výběr rodiče. Prohlédněte ostatní vybrané commity?

    Vyj exclusion z plánu
    { $names }

repo-review-commits =
    { $count ->
        [one] Prozkoumat { $count } Commit
        [few] Prozkoumat { $count } Commity
       *[other] Prozkoumat { $count } Commity
    }

repo-review-selected-commits = Prozkoumat vybrané commity

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Přesměrování mění ID tohoto Commitu. Pro kontrolu zprávy před uložení. Můžete to zrušit pomocí { app-undo }.
        [one] Přesměrování mění ID tohoto Commitu a ID { $newer } novějšího Commitu. Pro kontrolu zprávy před uložení. Můžete to zrušit pomocí { app-undo }.
        [few] Přesměrování mění ID tohoto Commitu a ID { $newer } novějších Commitů. Pro kontrolu zprávy před uložení. Můžete to zrušit pomocí { app-undo }.
       *[other] Přesměrování mění ID tohoto Commitu a ID { $newer } novějších Commitů. Pro kontrolu zprávy před uložení. Můžete to zrušit pomocí { app-undo }.
    }

repo-commit-message-first-line-is-the = Zpráva o odevzdání (první řádek je shrnutí)
repo-rename-commit = Přejmenovat commit

repo-drop-commits-confirm =
    { $count ->
        [one] Jste si jistý, že chcete odstranit { $count } Commit?
        [few] Jste si jistý, že chcete odstranit { $count } Commity?
       *[other] Jste si jistý, že chcete odstranit { $count } Commity?
    }

repo-pick-commits-next-to-each-other = Vyberte commity vedle sebe na vybrané větvici pro jejich zkušení (squash).
repo-pick-commits-next-to-each-other-2 = Pick se zavazuje vedle sebe, aby je rozdrtil.
repo-there-is-no-older-commit-to = Nebyly starší commity k zkušení.
repo-pick = Vybrat
repo-reword = Přepsat
repo-squash = Squash
repo-fixup = Opravit
repo-edit = Úpravy
repo-drop = Odstranit
repo-interactive-cherry-pick = Interaktivní Cherry Pick
repo-interactive-rebase = Interaktivní Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit na { $onto }
        [few] Cherry picking { $count } commity na { $onto }
       *[other] Cherry picking { $count } commity na { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Rebasing { $count } commit na { $onto }
        [few] Rebasing { $count } commity na { $onto }
       *[other] Rebasing { $count } commity na { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing { $count } Commit na začátek historie
        [few] Rebasing { $count } Commity na začátek historie
       *[other] Rebasing { $count } Commity na začátek historie
    }

repo-cancel-esc = Zrušit (Esc)
repo-newest-at-the-top-drag-rows = Přetáhněte řádky nebo použijte Ctrl+↑ ↓ pro změnu pořadí. Squash sloučí zprávy, Fixup zachová předchozí zprávu a Edit pozastaví změny.
repo-skip-checks-that-git-allows-rewording = Přeskočit kontroly, že Git umožňuje přeformulování k obcházení
repo-move-down-ctrl = Pohyb dolů (Ctrl+↓)
repo-move-up-ctrl = Pohyb nahoru (Ctrl+↑)
repo-finish-editing-the-message-first = Nejprve dokončete úpravy zprávy
repo-run-after-this-commit = Spustit po tomto commitu
repo-optional-shell-command = Volitelný shellový příkaz
repo-run = Spustit { $command }
repo-update-message = Aktualizovat zprávu
repo-cancel = Zrušit
repo-start-cherry-pick = Spustit Cherry Pick
repo-start-rebase = Začít Rebase
repo-cancel-cherry-pick = Zrušit Cherry Pick
repo-cancel-rebase = Zrušit Rebase
repo-reset = Resetovat
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } z { $total } commitů zachováno
        [few] { $kept } z { $total } commitů zachováno
       *[other] { $kept } z { $total } commitů zachováno
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } z { $total } Commitů zachováno · první Commit bude vybrán, protože nemá žádný předchozí Commit k kombinaci
        [few] { $kept } z { $total } commitů zachováno · první commit bude vybrán, protože nemá žádný předchozí commit k kombinaci
       *[other] { $kept } z { $total } commitů zachováno · první commit bude vybrán, protože nemá žádný předchozí commit k kombinaci
    }

repo-failed-at = { $name } selhal na { $time }.
repo-last-succeeded-at = { $name } naposledy uspěl v { $time }.
repo-fetch = Stáhnout { $remote }
repo-fetch-all = Stáhnout vše
repo-no-matching-fetch-recorded-in-this = V této relaci GitCraft nebyl zaznamenán žádný odpovídající fetch.
repo-create-branch = Vytvořit větev
repo-rename-branch = Přejmenovat větev
repo-delete-branch = Smazat větev
repo-checkout = Přepnout
repo-set-upstream = Nastavit proti proudu
repo-fetch-2 = Stáhnout
repo-pull = Stáhnout a sloučit
repo-push = Odeslat
repo-merge = Sloučit
repo-abort-merge = Zrušit sloučení
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Aplikovat stash
repo-create-branch-from-stash = Vytvořte větev z odloženého
repo-discard-changes = Zahodit změny
repo-delete-file = Smazat soubor
repo-download-lfs-object = Stáhnout LFS objekt
repo-restore-lfs-working-file = Obnovení pracovního souboru LFS
repo-update-submodule-url = Aktualizovat URL submodulu
repo-git-operation = Operace Git
repo-staging = Připravování…
repo-staging-all-changes = Staging všech změn…
repo-unstaging = Odpravování…
repo-unstaging-all-changes = Odpravit všechny změny…
repo-updating = Aktualizace…
repo-fetching = Stahování…
repo-fetching-history = Stáhnout historii…
repo-pulling = Stáhnout a sloučit…
repo-pushing = Tlačení…
repo-pushing-tag = Odeslat tag…
repo-deleting-remote-tag = Odstranění vzdáleného tagu…
repo-committing = Commitovat…
repo-checking-out = Přepnout na…
repo-checking-out-remote-branch = Odhlášení ze vzdálené pobočky…
repo-merging = Sloučení…
repo-rebasing = Rebasing…
repo-downloading-lfs-object = Stahování LFS objektu…
repo-restoring-lfs-working-file = Obnovení pracovního souboru LFS…
repo-stashing = Odložit…
repo-working = Pracovní…
repo-the-repository-read-stopped-unexpectedly = Čtení úložiště se neočekávaně zastavilo.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft přestal přijímat události změny souboru ze systému, takže změny provedené mimo něj se nemusí zobrazit, dokud neprovedete obnovení: { $error }
repo-changes-made-outside-gitcraft-wont-show = Změny provedené mimo GitCraft se nezobrazí, dokud neprovedete obnovení: { $error }
repo-the-repository-is-no-longer-open = Úložiště již není otevřeno.
repo-choose-what-to-do-with-your = Před získáním { $target } si vyberte, co udělat s vašimi neodevzdanými změnami.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Přinášejte změny: přeneste kompatibilní úpravy a udržujte připravené soubory připravené.

repo-checkout-stash-and-commit =
    { "" }

    Stash: uložte připravené, nepřipravené a nesledované práce do pojmenovaného stashu.

    Commit první: zůstaň na aktuální větvi a otevři panel commitů.

repo-checkout-discard-details =
    { "" }

    Zahodit: vymazat neodevzdané změny po potvrzení.

repo-local-changes-block-checkout = Lokální změny blokují checkout
repo-switch-with-uncommitted-changes = Přepnout s neodevzdanými změnami?
repo-bring-changes = Přinést změny
repo-stash-and-continue = Odložit a pokračovat
repo-stash-and-switch = Odložit a přepnout
repo-commit-first = Nejprve vytvořte commit
repo-discard-and-switch = Odstranit a přepnout
repo-discard-changes-and-switch = Zahodit změny a přepnout?
repo-staged-unstaged-and-untracked-changes-will = Před přepnutím na { $target } budou zahozeny připravené i nepřipravené změny a nesledované soubory. GitCraft uchová zálohu pro obnovení.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integruje změny z konfigurovaného upstreamu a může požádat vás o nejprve odložení lokálních úprav.

repo-the-remote-branch-has-commits-you =
    Remotní větev má commity, které nemáte. Stáhnout { $remote } pro zobrazení nejnovějších odkazů.{ $pull }

    Force Push odesílá { $branch } na { $remote }/{ $destination }, nahrazuje ověřený vzdálený vrchol. Git odmítne aktualizaci, pokud se vzdálené změny znovu objeví.

repo-push-rejected = Odeslání zamítnuto
repo-fetch-remote = Stáhnout vzdálené
repo-force-push = Vynutit odeslání
repo-no-remote-to-push-to = Žádný dálkový ovladač, na který byste se museli tlačit
repo-this-repository-has-no-remote-to = Tento repozitář nemá vzdálený k odeslání. Chcete přidat jeden? Připojte existující URL nebo vytvořte repozitář na připojeném účtu hostingu.
repo-add-remote = Přidat vzdálený repozitář
repo-update-push-destination = Aktualizovat cíl push
repo-the-remote-or-push-destination-needs = Vzdálený nebo cílový adresář pro push vyžaduje nové posouzení. Stáhněte vzdálené, zkontrolujte cílový adresář a jeho nejnovější commity, poté zkuste Push pro posouzení nového stavu. Pull vás může vést při dočasném odložení lokálních úprav, pokud blokují integraci.
repo-fetch-remotes = Stáhnout vzdálené
repo-remote-rejected-the-push = Dálkové ovládání odmítlo tlačit

repo-review-the-servers-reason-and-use =
    Prozkoumejte důvod serveru a použijte povolenou destinaci nebo vyřešte uvedené požadavky před pokusem o opakování.

    { $details }

repo-open-terminal = Otevřete Terminál
repo-local-changes-block-the-pull = Lokální změny blokují pull
repo-stash-and-pull = Stash a Pull
repo-ssh-found-a-different-key-than = SSH našel jiný klíč než ten uložený pro tento host. Požádejte administrátora serveru o potvrzení nového odtisku. Po ověření aktualizujte záznam hosta ve svém souboru known_hosts SSH a pokuste se o Git příkaz znovu.
repo-ssh-could-not-verify-the-servers = SSH nemohlo ověřit identitu serveru. Zkontrolujte očekávaný otisk u svého hostitele nebo správce serveru. Opakujte příkaz Git v terminálu a přijměte klíč pouze v případě, že se zobrazený otisk shoduje.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Otisk prstu hlášen SSH: { $fingerprint }

repo-ssh-host-key-changed = Změna SSH hostitelského klíče
repo-ssh-host-key-needs-verification = SSH hostitelský klíč potřebuje ověření

repo-working-in-repositories =
    { $count ->
        [one] Práce v { $count } repozitáři…
        [few] Práce ve { $count } repozitářích…
       *[other] Práce v { $count } repozitářích…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Odstraněn { $count } .orig záložní soubor
        [few] Odstraněny { $count } .orig zálohovací soubory
       *[other] Odstraněno { $count } .orig zálohovací soubory
    }

repo-squash-merge-into = Squash sloučení { $branch } do { $into }
repo-all = Vše
repo-changes = Změny
repo-behind = Zašloupené
repo-missing = Chybějící
repo-workspace = Pracovní prostor
repo-add-from-hosting-services = Přidat z hostingových služeb
repo-close = Zavřít
repo-search-repositories = Hledat repozitáře
repo-clone-with = Klonovat s
repo-for-newly-added-repositories = pro nově přidané repozitáře
repo-no-hosting-account-is-connected-connect = Žádný účet hostingu není připojen. Připojte GitHub, GitLab, Bitbucket nebo Azure DevOps v Předvolbách, abyste zjistili jeho repozitáře.
repo-loading-repositories = Načítání repozitářů…
repo-no-repositories = Žádné repozitáře.
repo-private = Soukromé

repo-add-count-repositories =
    { $count ->
        [one] Přidat { $count } repozitář
        [few] Přidat { $count } repozitáře
       *[other] Přidat { $count } repozitářů
    }

repo-clone-after-adding = Klonovat po přidání
repo-open-integrations = Otevřené integrace
repo-select-at-least-one-repository = Vyberte alespoň jeden repozitář

repo-added-repositories-to-workspace =
    { $count ->
        [one] Přidáno { $count } úložiště do pracovního prostoru
        [few] Přidány { $count } úložiště do pracovního prostoru
       *[other] Přidáno { $count } úložišť do pracovního prostoru
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Tento repozitář je již v pracovním prostoru
        [few] Tyto repozitáře jsou již v pracovním prostoru
       *[other] Tyto repozitáře jsou již v pracovním prostoru
    }

repo-choose-where-to-clone-the-new = Vyberte, kam chcete naklonovat nové repozitáře
repo-this-workspace-no-longer-exists = Tato stránka již neexistuje.
repo-change-workspace-colour = Změna barvy pracovního prostoru
repo-workspace-colour = Barva pracovního prostoru
repo-colour = Barva { $number }
repo-export = Exportovat
repo-save-this-workspace-as-a-file = Uložte toto pracovní prostředí jako soubor k sdílení nebo záloze
repo-add-a-folder-a-remote-url = Přidání složky, vzdálené adresy URL nebo hostovaného úložiště
repo-add-repositories = Přidat repozitáře

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } konflikt
                [few] { $count } konflikty
               *[other] { $count } konfliktů
            }
        [changes] { $count } s změnami
        [behind] { $count } za
       *[missing] { $count } chybí
    }

repo-read-branch-and-working-copy-status = Znovu načíst stav větve a pracovní kopie
repo-refresh = Obnovit
repo-fetch-every-cloned-repository = Stáhnout každý klonovaný repozitář
repo-pull-all = Vytáhni všechno
repo-pull-every-cloned-repository = Vytáhnout každý klonovaný repozitář
repo-open-all = Otevřít vše
repo-open-every-cloned-repository-in-tabs = Otevřít každý klonovaný repozitář v záložkách
repo-clone-missing = Chybějící klon
repo-clone-the-missing-repositories-that-have = Stáhněte chybějící repozitáře, které mají uložený vzdálený adresář
repo-this-workspace-has-no-repositories-yet = Tento pracovní prostor zatím nemá žádné repozitáře. Přidejte složku nebo vzdálenou adresu URL.
repo-no-repositories-to-show = Žádné repozitáře k zobrazení.
repo-no-repositories-match-this-search-or = Žádné repozitáře neodpovídají tomuto vyhledávání nebo filtru.
repo-choose-where-to-clone-the-missing = Vyberte, kam klonovat chybějící repozitáře
repo-removed-the-repository-from-the-workspace = Odstraněno úložiště z pracovního prostoru
repo-choose-where-to-clone-the-repository = Vyberte, kam chcete úložiště naklonovat
repo-choose-the-repository-folder = Vyberte složku úložiště
repo-export-workspace = Export pracovního prostoru
repo-gitcraft-workspace = Pracovní prostor GitCraft
repo-could-not-write-the-workspace = Nelze zapisovat pracovní prostředí: { $error }
repo-exported-the-workspace-to = Exportoval pracovní prostor do { $file }
repo-choose-a-gitcraft-workspace-file = Vyberte soubor pracovního prostoru GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Importováno { $count } úložiště do { $name }
        [few] Importováno { $count } repozitáře do { $name }
       *[other] Importováno { $count } repozitářů do { $name }
    }

repo-remote-url = Vzdálená adresa URL
repo-local-folder = Místní složka
repo-add-a-local-folder-a-remote = Přidejte lokální složku, vzdálený URL pro pozdější klonování nebo repozitáře již otevřené v GitCraftu
repo-browse-hosted-repositories = Procházet hostované repozitáře…
repo-add = Přidat
repo-enter-a-repository-url-or-path = Zadejte URL nebo cestu k úložišti, bez parametrů příkazu
repo-is-not-a-git-repository = { $folder } není repozitář Git
repo-choose-a-folder-enter-a-remote = Vyberte složku, zadejte vzdálený adresář nebo vyberte úložiště
repo-choose-a-repository-to-add = Vyberte repozitář k přidání
repo-no-missing-repository-has-a-saved = Žádný chybějící repozitář nemá uložený vzdálený adresář. Použijte Najít… pro propojení existujícího adresáře.
repo-every-repository-in-this-workspace-is = Každý repozitář v tomto pracovním prostoru je již na tomto počítači

repo-cloning-repositories =
    { $count ->
        [one] Klonování { $count } repozitáře…
        [few] Klonování { $count } repozitářů…
       *[other] Klonování { $count } repozitářů…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Klonován { $count } ze { $total } repozitářů, ale pracovní prostor se mezitím změnil. Klony: { $locations }
        [few] Klonování { $count } ze { $total } repozitářů, ale pracovní prostor se mezitím změnil. Klony: { $locations }
       *[other] Klonováno { $count } ze { $total } repozitářů, ale pracovní prostor se mezitím změnil. Klony: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Klonováno { $count } z { $total } repozitářů
        [few] Klonováno { $count } z { $total } repozitářů
       *[other] Klonováno { $count } z { $total } repozitářů
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Klonováno { $count } z { $total } repozitářů. { $errors }
        [few] Klonováno { $count } z { $total } repozitářů. { $errors }
       *[other] Klonováno { $count } z { $total } repozitářů. { $errors }
    }

repo-has-a-different-origin = { $folder } má jiný původ ({ $remote })
repo-linked = Vázané { $name }
repo-not-cloned = Není klonováno
repo-folder-not-found = Stránka nenalezena
repo-checking = Kontrola…

repo-double-click-to-open =
    { $remote }
    { $path }
    Dvojklik pro otevření

repo-double-click-to-open-2 =
    { $subtitle }
    Dvojklik pro otevření

repo-open-repository = Otevřít repozitář
repo-fetch-repository = Fetch repozitář
repo-pull-repository = Pull repozitář
repo-open-in-file-manager = Otevřít ve správci souborů
repo-remove-from-workspace = Odebrat z pracovního prostoru
repo-clone-this-repository = Klonovat tento repozitář
repo-clone = Klonovat
repo-use-a-folder-that-already-has = Použijte složku, která již tento repozitář obsahuje
repo-locate = Najít…
repo-unavailable = Nedostupné
repo-conflicts = Konflikty
repo-clean = Beze změn
repo-undo-pick = Zrušit řešení
repo-redo-pick = Opakovat řešení
repo-next-unpicked = Další nevyřešený blok
repo-search-output = Najít v Output
repo-confirm-output-link = Otevřít tento odkaz z výstupu konfliktu ve vašem prohlížeči?
