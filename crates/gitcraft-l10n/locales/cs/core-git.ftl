core-git-the-branch-commit-or-push-destination = Cíl větve, commitu nebo pushu se změnil při kontrole vzdáleného počítače.
core-git-force-push-requires-a-local-branch = Force push vyžaduje lokální větev.
core-git-the-current-branch-is-no-longer = Aktuální větev již není k dispozici.
core-git-set-a-single-push-destination-for = Nastavte jedinou destinaci pro odoslání této větve před vynuceným odosláním.
core-git-this-push-mapping-requires-an-explicit = Toto mapování pushu vyžaduje explicitní cílové místo před force push.
core-git-the-push-destination-could-not-be = Destinace odoslání se nevedla určit.
core-git-force-push-requires-a-branch-destination = Force push vyžaduje cílovou větev.
core-git-force-push-requires-one-explicitly-reviewed = Force push vyžaduje jeden explicitně ověřený URL pushu.

core-git-enter-a-name =
    { $kind ->
        [branch] Zadejte název pobočky.
       *[tag] Zadejte název značky.
    }

core-git-unknown-git-reference-type = Neznámý typ odkazu Git.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Zadejte platný název větve. Git si vyhrazuje úvodní pomlčky a některé znaky.
       *[tag] Zadejte platný název značky. Git si vyhrazuje počáteční pomlčky a některé znaky.
    }

core-git-no-local-changes-to-save = Žádné lokální změny k uložení
core-git-there-are-no-changes-to-discard = Nejsou žádné změny k zahození.
core-git-resolve-the-conflicts-in-working-changes = Řešte konflikty v Pracovních změnách. Odložení bylo uloženo.
core-git-pulled-successfully-but-reapplying-your-local = Úspěšně načteno, ale opětovné použití místních změn způsobilo konflikty.
core-git-checkout-and-restore-stashed-changes = checkout { $to } a obnovit odložené změny
core-git-undo-checkout = Přepnout na { $to }
core-git-create-branch = vytvořit pobočku { $name }
core-git-delete-branch = smazat pobočku { $name }
core-git-undo-rename-branch = přejmenovat { $from } na { $to }
core-git-create-tag = Vytvořit tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = Smazat tag { $name }
core-git-discard-changes = Zahodit změny
core-git-undo-history-exceeds-the-storage-limit = Historie zpětných akcí překračuje limit úložiště.
core-git-undo-history-is-not-a-regular-file = Historie zpětných akcí není běžný soubor.
core-git-invalid-undo-storage-path = Neplatná cesta k úložišti odvolání.
core-git-operation-branch = Větev
core-git-operation-checkout = Přepnout
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Konfigurace
core-git-operation-fetch = Stáhnout
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Zkontrolovat
core-git-operation-merge = Sloučit
core-git-operation-other = Ostatní
core-git-operation-patch = Patch
core-git-operation-pull = Stáhnout a sloučit
core-git-operation-push = Odeslat
core-git-operation-rebase = Rebase
core-git-operation-remote = Vzdálené
core-git-operation-repository-setup = Nastavení Repozitáře
core-git-operation-revert = Revert
core-git-operation-stage = Připravit
core-git-operation-stash = Odložit
core-git-operation-submodule = Submodul
core-git-operation-tag = Štítek
core-git-operation-undo = Zpět
core-git-operation-working-changes = Pracovní změny
core-git-operation-worktree = Pracovní strom
core-git-save-undo-history = Uložit historii odvolání
core-git-cancelled = Zrušeno
core-git-finish-or-abort-the-current-merge = Dokončit nebo zrušit aktuální sloučení, rebase nebo přehrát před odložením. Jeho stav konfliktu byl zachován.
core-git-choose-how-to-handle-your-uncommitted = Před pokladnou si zvolte, jak chcete s neodevzdanými změnami zacházet.

core-git-could-not-save-local-changes-in =
    Nelze uložit lokální změny do odložení.

    { $message }

core-git-could-not-verify-the-stash-git = Nelze ověřit odložení vytvořené Gitem. Projděte Odložení před přepnutím.
core-git-your-local-changes-are-saved-in = Vaše lokální změny jsou uloženy v odložení { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } již není k dispozici. Obnovte repozitář a zkuste znovu.
core-git-squashed-review-and-commit-the-staged = Změny z { $ref_name } byly sloučeny do jednoho celku. Zkontrolujte připravené změny a vytvořte commit.
core-git-merged = Sloučený { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Cílová cesta checkoutu není dostupná. Obnovte repozitář a zkuste znovu.
core-git-already-checked-out = { $target } je již otevřen
core-git-changes-before-checking-out = Změny před odhlášením { $target }
core-git-checked-out = Odhlášení { $target }

core-git-local-changes-block-this-checkout =
    Místní změny blokují tento checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Tato vzdálená větev již není dostupná. Obnovte úložiště a zkuste to znovu.
core-git-local-branch-does-not-track-create = Lokální větev '{ $local }' nepořádá '{ $remote_branch }'. Vytvořte lokální větev s jiným názvem z vybraného vzdáleného commu, nebo explicitně změňte její upstream před checkoutem.
core-git-changes-before-checking-out-2 = Změny před odhlášením { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Místní pobočka se změnila během pokladny. Obnovte stránku a zkuste to znovu.

core-git-the-local-branch-is-checked-out =
    { $error }

    Místní pobočka { $local } je odhlášena.

core-git-the-local-branch-changed-during-the = Místní větev se během rychlého posunu změnila. Obnovte a zkontrolujte její aktuální stav.
core-git-checked-out-and-fast-forwarded-it = Checkoutována { $local } a fast-forwardována na { $remote_branch }
core-git-fast-forwarded-to = Rychlý přechod na stránku { $local } až { $remote_branch }
core-git-undo-fast-forward = rychlý posun vpřed { $branch }
core-git-checked-out-2 = Odhlášení { $local }
core-git-is-already-up-to-date-with = { $local } je již aktuální s { $remote_branch }.
core-git-is-ahead-of = { $local } je před { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } se rozdivilo od { $remote_branch }. Sloučte nebo rebaseujte je, abyste je spojili.
core-git-checked-out-3 = Checkoutována { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } se změnilo během checkoutu, takže { $local } nebyl spojován s ním. Zkuste ho znovu, abyste ho spojili.
core-git-could-not-be-linked-to = { $message } { $local } se nemohlo propojit s { $remote_branch }: { $detail }
core-git-linked-to = Propojení { $local } s { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Vyberte rodiče tohoto merge commu (1–{ $count }).
core-git-cherry-picked-commit = Cherry-pickovaný commit
core-git-reverted-commit = Zvolený commit revertován
core-git-the-selected-stash-no-longer-exists = Vybrané odložení již neexistuje. Obnovte seznam odložení a zkuste znovu.
core-git-staged = Připravené
core-git-unstaged = Nepřipravené
core-git-staged-all-changes = Připraveny všechny změny
core-git-unstaged-all-changes = Nepřipraveny všechny změny
core-git-the-file-has-no-containing-folder = Soubor nemá obsahující adresář.
core-git-only-regular-files-inside-the-current = Pouze běžné soubory uvnitř aktuálního pracovního adresáře mohou být smazány.
core-git-this-file-is-no-longer-in = Tento soubor již není v pracovních změnách. Před smazáním jej obnovte.
core-git-could-not-delete = Nelze smazat { $file }: { $error }
core-git-deleted-from-the-working-directory = Smazáno { $file } z pracovního adresáře
core-git-the-working-changes-no-longer-match = Pracovní změny již neodpovídají tomuto náhledu. Před zahození je znovu zkontrolujte.
core-git-restored-discarded-changes = Obnovené zahozené změny
core-git-resolve-and-stage-every-conflicted-file = Vyřešte a přidejte do stagingu každý konfliktní soubor před commitem. Commit All automaticky konflikty vyřešit nemůže.
core-git-type-a-commit-summary-first = Nejdříve zadejte shrnutí commitu
core-git-amend-commit = Upravit commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Změnil předchozí commit
core-git-committed = Commitován
core-git-the-pull-request-has-an-invalid = Žádost o sloučení má neplatný zdrojový commit.
core-git-the-pull-request-changed-during-checkout = Pull request se změnil během pokladny. Obnovte jej a zkuste to znovu.
core-git-checked-out-the-pull-requests-source = Vyzkoušel jsem zdrojový commit požadavku na vytažení

core-git-created-branch-but-could-not-check =
    Vytvořil větev { $name }, ale nemohl ji získávat.

    { $message }

core-git-created-and-checked-out = Vytvořeno a otevřeno { $name }
core-git-created-branch = Vytvořená pobočka { $name }
core-git-the-local-branch-is-protected-or = Místní větev je chráněna nebo již neodpovídá sloučené revizi.
core-git-deleted = Smazáno { $name }
core-git-the-remote-branch-is-no-longer = Vzdálená pobočka již není nakonfigurována.
core-git-the-remote-branch-name-is-invalid = Název vzdálené pobočky je neplatný.
core-git-deleted-2 = Smazáno { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Větev se změnila. Obnovte stránku a zkuste to znovu.
core-git-the-branchs-upstream-configuration-has-several = Konfigurace větve má několik záznamů. Opravte je před smazáním vzdálené větve.
core-git-the-branchs-upstream-isnt-a-remote = Větev, která je proti proudu, není vzdálenou větví.
core-git-pushes-to-several-or-no-addresses = { $remote } odesílá na několik adres nebo žádnou adresu. Odstraňte { $remote_branch } zvlášť.
core-git-could-not-check-s-default-branch = Nelze zkontrolovat výchozí větev { $remote }, takže nic nebylo smazáno: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } nehlásí výchozí větev, takže nic nebylo smazáno. Smažte { $remote_branch } zvlášť.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } je výchozí větev vzdáleného počítače, odstraňte pouze { $name } nebo nejprve změňte výchozí větve na hostitelské službě.
core-git-deleted-locally-could-not-delete = { $name } byl lokálně smazán. Nelze smazat { $remote_branch }: { $message }
core-git-deleted-and = Vymazány { $name } a { $remote_branch }
core-git-renamed-to = Přejmenováno { $old } na { $new }
core-git-created-tag = Vytvořený tag { $name }
core-git-deleted-tag = Smazaný tag { $name }
core-git-choose-a-valid-tag-name = Zvolte platný název značky.
core-git-the-selected-remote-no-longer-exists = Vybraný vzdálený branch již neexistuje.
core-git-local-tag-no-longer-exists = Lokální tag { $name } již neexistuje.

core-git-pushed-tag =
    { $action ->
        [delete] Smazáno tag { $name } z { $remote }
       *[push] Odesláno tag { $name } na { $remote }
    }

core-git-fetched-all-remotes = Stáhnuty všechny vzdálené
core-git-check-out-a-local-branch-before = Před operací pull přepněte na místní větev.
core-git-set-an-upstream-branch-before-pulling = Nastavte před tažením větev proti proudu.
core-git-pulled-fast-forward-only = Vytažené (pouze rychlý posun vpřed)
core-git-pulled-rebase = Stáhnuto (rebase)
core-git-pulled = Stáhnuto a sloučeno
core-git-pull-local-branch = pull (lokální větev)
core-git-review-the-branch-and-destination-again = Zkontrolujte větev a cílové místo znovu před vynuceným odesláním.
core-git-the-branch-commit-push-destination-or = Větev, commit, cílové místo odeslání nebo tip vzdáleného serveru se změnily po potvrzení. Zkontrolujte odeslání znovu.
core-git-pushed-the-reviewed-commit = Odesláno ověřený commit
core-git-push-is-not-available-when-in = Push není k dispozici, když je v odděleném stavu HEAD
core-git-this-repository-has-no-remote-to = Tento repozitář nemá vzdálený server pro odeslání. Přidejte jeden nejprve.
core-git-pushed-2 = Odesláno { $branch }
core-git-force-pushed = Síla tlačil { $name }
core-git-local-branch-no-longer-exists = Místní pobočka { $branch } již neexistuje.
core-git-choose-a-server-remote-for-this = Před odesláním vyberte vzdálený server pro tuto větev.
core-git-the-branch-upstream-must-point-to = Větev proti proudu musí ukazovat na vzdálenou větev.
core-git-the-branch-no-longer-exists = Větev již neexistuje.
core-git-the-branchs-upstream-changed-during-the = Upstream větvě se změnila během stáhnout. Zkuste znovu.
core-git-the-branch-or-its-upstream-no = Větev nebo její předchůdce již neexistuje.
core-git-is-up-to-date-with = { $branch } je aktuální s { $ref_name }
core-git-stashed-changes = Odložené změny
core-git-finish-or-abort-the-current-git = Dokončete nebo zrušte aktuální Git operaci před odložením hunku.
core-git-stashed-the-selected-changes = Odloženy zvolené změny
core-git-popped-stash = Vytáhnout odloženou změnu
core-git-applied-stash = Aplikováno odložené
core-git-created-from-stash = Vytvořeno { $name } z odložení
core-git-resolve-the-unmerged-files-before-deleting = Vyřešte nesloučené soubory před smazáním odložení.
core-git-deleted-stash = Smazáno odložení
core-git-choose-a-soft-mixed-or-hard = Vyberte si softwarový, smíšený nebo tvrdý reset.
core-git-reset-branch = Resetovat větev
core-git-rebase-onto = rebase na { $ref_name }
core-git-rebased-onto = Přeprogramováno na { $ref_name }
core-git-the-git-operation-changed-review-the = Operace Git se změnila. Před přerušením zkontrolujte aktuální stav.
core-git-merge-aborted = Sloučení přerušeno
core-git-unsupported-recovery-command = Nepodporovaný příkaz pro obnovení.
core-git-git-operation-updated = Aktualizována operace Git
core-git-rebase-aborted = Rebase přerušeno
core-git-rebase-paused-amend-or-split-the = Rebase zastaven. Upravte nebo rozdělte commit, poté vyberte Pokračovat v Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase pokračoval
core-git-skipped-commit = Přeskočený commit
core-git-remote-refs-changed = Vzdálené refs změněny
core-git-reset-the-current-bisect-before-starting = Resetujte aktuální úsek před zahájením jiného.
core-git-no-bisect-is-in-progress = Neprobíhá žádný bisect.
core-git-finish-the-current-git-operation-and = Dokončete aktuální Git operaci a commitujte nebo odložte sledované změny nejprve.
core-git-choose-a-commit-for-this-bisect = Vyberte commit pro tento krok bisectu.
core-git-git-could-not-resolve-the-selected = Git nemohl vybranou revizi vyřešit.
core-git-choose-a-known-good-ancestor-of = Vyberte známého dobrého předka špatné revize.
core-git-the-first-bad-commit-is-known = První špatná revize je známá. Resetujte tento úsek pro dokončení.
core-git-unknown-bisect-action = Neznámá bisect akce.
core-git-bisect-reset = Reset bisectu
core-git-bisect-updated = Bisect byl aktualizován
core-git-repository-maintenance-completed = Údržba úložiště dokončena
core-git-commit-graph-updated = Graf commit aktualizován
core-git-choose-a-supported-maintenance-task = Vyberte podporovanou úlohu údržby.
core-git-choose-an-existing-remote = Vyberte existující dálkový ovladač.
core-git-this-fetch-option-is-no-longer = Tato možnost stáhnout není pro vybraný vzdálený server dostupná.
core-git-fetched-repository-history = Historie načteného repozitáře
core-git-fetched = Stáhnuto { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } pobočka aktualizována
                [few] { $count } pobočky aktualizovány
               *[other] { $count } poboček aktualizováno
            }
        [added]
            { $count ->
                [one] Přidána { $count } větev
                [few] Přidány { $count } větve
               *[other] Přidáno { $count } větví
            }
       *[deleted]
            { $count ->
                [one] { $count } větev smazána
                [few] { $count } větve smazány
               *[other] { $count } větví smazáno
            }
    }

core-git-fetched-remote-branches-already-up-to = Stáhnuto { $remote }: vzdálené větvě jsou již aktuální
core-git-fetched-2 = Stáhnuto { $remote }
core-git-remote-updated = Remote aktualizováno
core-git-removed-remote = Odstraněno dálkové ovládání { $name }
core-git-worktree-created-at = Worktree vytvořeno v { $path }
core-git-worktree-locked = Pracovní strom uzamčen
core-git-worktree-unlocked = Worktree odemčený
core-git-submodule-added = Přidán submodul
core-git-submodules-updated = Aktualizované submoduly
core-git-updated-the-submodule-url = Aktualizováno URL submodulu
core-git-the-submodule-has-local-work-commit = Submodul má lokální práci. Commitujte, odložte nebo ho zarezervujte před odstraněním.
core-git-the-submodule-folder-contains-local-files = Složka submodulu obsahuje lokální soubory, které si před odstraněním zálohujte.
core-git-removed-submodule = Odstraněn submodul { $path }
core-git-its-upstream-changed = { $branch } (její předchůdce změnil)

core-git-deleted-branches =
    { $count ->
        [one] Smazáno { $count } větev
        [few] Smazané { $count } větve
       *[other] Smazaných { $count } větví
    }

core-git-could-not-delete-2 = Nelze smazat: { $failed }
core-git-opening-in-the-diff-tool = Otevření { $file } v nástroji diff
core-git-opening-in-the-merge-tool = Otevření { $file } v nástroji pro sloučení
core-git-the-branch-changed-while-recompose-was = Větev se změnila, když byl příkaz Recompose otevřený.
core-git-the-staged-files-changed-while-recompose = Změněné připravené soubory, zatímco byl Recompose otevřen. Zkontrolujte změny znovu.
core-git-the-proposed-commits-no-longer-cover = Navrhované commity již nezahájí soubory k rekonstrukci.
core-git-partially-composed-commits = částečně sestavené commity
core-git-commit-of-completed-commits-remain-and = Commit { $number } z { $total }: { $message }. Dokončené commity zůstávají a lze je zrušit.
core-git-the-recomposed-tree-differs-from-the = Rekompoziční strom se liší od původního

core-git-composed-commits =
    { $count ->
        [one] { $count } sestavený commit
        [few] { $count } sestavené commity
       *[other] { $count } sestavených commitů
    }

core-git-created-commits =
    { $count ->
        [one] Vytvořen { $count } commit
        [few] Vytvořeno { $count } commity
       *[other] Vytvořeno { $count } commitů
    }

core-git-stash-the-selected-rename-by-itself = Odložit vybranou změnu samostatně.
core-git-discard-the-selected-rename-by-itself = Zahodí vybrané přejmenování samo o sobě.
core-git-stashed-rename-to = Stashed přejmenovat na { $destination }
core-git-stashed-1-file = Stashed 1 soubor
core-git-cannot-stash-changes-one-of-the = Nelze odložit změny - jeden z souborů nemá žádné změny pro odložení.

core-git-stashed-files =
    { $count ->
        [one] Odloženo { $count } soubor
        [few] Odloženo { $count } soubory
       *[other] Odloženo { $count } souborů
    }

core-git-commit-or-unstage-your-staged-changes = Před použitím souboru ze stash potvrďte připravené změny nebo je odeberte z indexu.
core-git-stash-or-commit-the-current-changes = Odložte nebo commitujte aktuální změny do { $path } před aplikací jeho odložené verze.
core-git-took-from-the-stash = Vytvořeno { $path } z odložení
core-git-that-change-could-not-be-found = Tuto změnu nebylo možné v revizi najít.
core-git-could-not-revert-the-hunk-has = Nelze zrušit hunk: { $error } ({ $file } se změnila od tohoto commu)
core-git-revert-hunk-in = revert hunk v { $file }
core-git-reverted-the-change-in-it-is = Změna v roce { $file } byla vrácena zpět; nyní je to neodevzdaná změna
core-git-the-hunk-could-not-be-reverted = Tento kus nemohl být vrácen, protože { $file } se změnil od té doby: { $error }
core-git-patch-applied = Aplikovaná náplast
core-git-git-lfs-enabled-for-this-repository = Git LFS povolen pro tento repozitář
core-git-lfs-now-tracks = LFS nyní sleduje { $pattern }
core-git-lfs-no-longer-tracks = LFS již nesleduje { $pattern }
core-git-lfs-files-downloaded = LFS soubory staženy
core-git-download-lfs-object = Stáhnout LFS objekt
core-git-lfs-object-downloaded-to-the-local = LFS objekt stažený do lokální cache
core-git-restore-lfs-file = Obnovení souboru LFS
core-git-restored-the-lfs-working-file = Obnoven pracovní soubor LFS
core-git-cache-cleanup-requires-a-remote-that = Čištění mezipaměti vyžaduje vzdálený počítač, který podporuje dávkové ověřování Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Změnila se vyrovnávací paměť LFS. Před ořezáváním znovu zobrazte náhled.
core-git-git-lfs-cache-cleaned-up = Vyčistěno cache Git LFS
core-git-locked = Zablokováno { $path }
core-git-unlocked = Odemčené { $path }
core-git-added-to-gitignore = Přidáno { $pattern } do .gitignore
core-git-sparse-checkout-updated = Sparse checkout aktualizováno
core-git-sparse-checkout-turned-off = Sparse checkout vypnutý
core-git-gitflow-has-been-initialized = Gitflow byl inicializován

core-git-started =
    { $kind ->
        [feature] Začalá funkce '{ $name }'
        [release] Začalá verze '{ $name }'
       *[hotfix] Začalá hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Větev nebo značka se po kontrole změnila. Otevřete znovu náhled dokončení Gitflow.

core-git-finished =
    { $kind ->
        [feature] Dokončena funkce '{ $name }'
        [release] Dokončena verze '{ $name }'
       *[hotfix] Dokončena hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Vyberte commit na aktuální větvi k opravě.
core-git-finish-the-current-git-operation-before = Před vytvořením revize opravy dokončete aktuální operaci Git.
core-git-fixup-commit = Opravit commit
core-git-created-fixup-commit-from-staged-changes = Vytvořen commit fixup z připravených změn
core-git-the-branch-tip-or-base-changed = Větev, tip nebo základ se změnily po přípravě tohoto plánu. Otevřete plánovač a zkontrolujte aktuální historii.
core-git-interactive-rebase = interaktivní rebase
core-git-rebase-complete = Rebase dokončen
core-git-the-rebase-paused-check-conflicts-or = Rebase byl zastaven. Zkontrolujte konflikty nebo log Git aktivity, poté pokračujte, přejděte nebo zrušte rebase.
core-git-the-cherry-pick-target-changed-review = Změnil se cíl cherry-pick. Znovu zkontrolujte vybrané revize.
core-git-interactive-cherry-pick = Interaktivní cherry pick
core-git-cherry-pick-complete = Cherry pick kompletní
core-git-choose-the-files-to-restore = Vyberte soubory k obnovení.
core-git-none-of-these-files-exist-in = Žádný z těchto souborů v revizi neexistuje.
core-git-the-changes-were-kept-in-stashes = Změny byly uloženy do Stashů. Nelze uložit zálohu obnovy.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Obnoveno { $count } soubor z { $commit }
        [few] Obnoveno { $count } soubory z { $commit }
       *[other] Obnoveno { $count } souborů z { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Vyberte aktuální nebo příchozí obsah konfliktu.
core-git-is-no-longer-an-unresolved-file = { $path } již není nevyřešeným souborem. Nejprve aktualizujte jeho změny.
core-git-could-not-back-up = Nelze zálohovat { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Nelze obnovit { $path }: { $error }. Originální obsah je zachován v { $recovery }

core-git-took-current = Vzal proud
core-git-took-incoming = Vzal příchozí
core-git-marked-resolved = Označeno jako vyřešeno
core-git-marked-conflicted = Označen jako konfliktní
core-git-conflict-content-cannot-be-decoded = Obsah konfliktu obsahuje nedekódovatelné bajty. Vyberte jeho kódování repozitáře nebo explicitně převedete zkontrolovaný výstup na UTF-8.
core-git-saved-and-resolved = Uloženo a vyřešeno { $file }
core-git-the-branch-or-target-no-longer = Větev nebo cíl již neexistuje. Obnovte úložiště a zkuste to znovu.
core-git-fast-forwarded-to-2 = Rychlý přechod na stránku { $ref_name } až { $target }
core-git-open-the-worktree-that-has-checked = Otevřete pracovní strom s { $ref_name } checkoutem před fast-forwardingem.
core-git-cannot-be-fast-forwarded-to = { $ref_name } nelze rychle přesměrovat na { $target }.
core-git-upstream-removed = Upstream odstraněno
core-git-now-tracks = { $branch } nyní sleduje { $upstream }
core-git-stash-message-updated = Aktualizována zpráva Stash
core-git-remote-added = Přidáno vzdálené ovládání

core-git-undo-discard =
    { $what ->
        [lines] Odstranit řádky v { $file }
       *[hunk] Odstranit hunk v { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Řádky připraveny
               *[hunk] Hunk připraven
            }
        [unstage]
            { $what ->
                [lines] Řádky odebrány z přípravy
               *[hunk] Hunk odebrán z přípravy
            }
       *[discard]
            { $what ->
                [lines] Řádky vyřazeny
               *[hunk] Hunk vyřazen
            }
    }
core-git-select-commits-to-cherry-pick = Vybrat se zavazuje k cherry-pick.
core-git-this-selection-includes-a-merge-commit = Tato volba zahrnuje commit sloučení. Cherry-pickněte jej individuálně, abyste vybrali jeho hlavní rodiče.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry pick { $count } commit
        [few] Cherry pick { $count } commity
       *[other] Vybral { $count } commitů
    }

core-git-auto-fetch-timed-out-fetch-manually = Automatické stažení časově vypršlo. Stáhněte manuálně, abyste se pokusili znovu.
core-git-auto-fetch-failed-fetch-manually-for = Automatické stažení selhalo. Stáhněte manuálně pro více informací.
core-git-removed-stale-worktree-registration = Odstraněna zastaralá registrace worktree.
core-git-this-worktree-is-no-longer-stale = Tento pracovní strom již není zastaralý nebo se jeho Git spojení změnilo. Obnovte a zkontrolujte odstranění znovu.
core-git-worktree-removed = Worktree byl odstraněn.
core-git-this-worktree-or-its-branch-changed = Změnil se tento pracovní strom nebo jeho větev. Obnovte a zkontrolujte odstranění znovu.
core-git-the-branchs-upstream-changed-refresh-and-2 = Upstream větev se změnila. Obnovte a znovu prozkoumejte odstranění.
core-git-could-not-delete-3 = { $message } Nelze smazat { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Lokalně byl smazán { $branch }. Nelze smazat vzdálenou větev.: { $detail }
core-git-deleted-4 = { $message } Vymazáno { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Nevyřešené změny stále potřebují pozornost v pracovních změnách.
core-git-working-tree-is-clean = { $operation }. Pracovní strom je čistý.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Zkontrolujte Pracovní změny. Zůstávají { $staged_count } připravených a { $unstaged_count } nepřipravených položek.
core-git-refresh-working-changes-to-verify-what = { $operation }. Obnovte Pracovní změny, abyste ověřili, co zůstalo.
core-git-stash-git-saved-the-local-tracked = Stash · Git dočasně uložil lokální sledované změny.
core-git-pull-integration-stopped-on-conflicts = Pull · Integrace byla zastavena kvůli konfliktům.
core-git-pull-the-command-stopped-see-the = Pull · Příkaz byl zastaven. Viz výstup Git níže.
core-git-pull-the-branch-tip-stayed-the = Pull · Špička větve zůstala stejná.
core-git-pull-updated-the-checked-out-branch = Pull · Aktualizováno vyzvednuté větve.
core-git-reapply-git-hit-conflicts-and-kept = Použít znovu · Git narazil na konflikty a uložil kopii do Stashů.
core-git-reapply-git-hit-conflicts-look-in = Použít znovu · Git se setkal s konflikty. Podívejte se do Stashů na zachovanou kopii.
core-git-reapply-git-restored-the-local-changes = · Git obnovil místní změny.
core-git-reapply-git-did-not-report-a = · Git neoznámil dokončení obnovení.
core-git-pull = Stáhnout a sloučit· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commitujte nebo odstavte do nepřípravě změny, které jste připravili, než obnovíte toto přejmenování z odloženého.
core-git-resolve-the-existing-conflicts-before-restoring = Vyřešte existující konflikty, než obnovíte jiný stash.
core-git-the-stash-list-changed-select-the = Seznam Stashů se změnil. Vyberte stash znovu, než ho obnovíte.
core-git-git-could-not-restore-the-original = { $success }. Git nemohl obnovit původní stav připravených souborů.
core-git-cannot-discard-changes-while-is-in = Není možné zahodit změny, pokud je používán kód „{ $path }“. Ukončete program, který jej používá, a zkuste to znovu.

core-git-git-saved-a-backup-in-stashes =
    Git uložil zálohu do Stashes před selháním čištění. Některé změny již mohly být odstraněny.
    { $message }

core-git-discarded-changes-a-backup-is-available = Záloha je k dispozici v části Akce.
core-git-discarded-changes-the-backup-was-kept = Změny byly zaneseny. Záloha byla zachována v Stashích.
core-git-return-to-the-original-branch-and = Vrátit se na původní větev a commit před zrušením nebo opakovaným provedením této akce; repozitář se změnil.
core-git-this-branch-or-its-settings-changed = Tato větev nebo její nastavení se změnila po Undo; odmítá ji smazat.
core-git-the-deleted-branch-or-its-settings = Smazaná větev nebo její nastavení byla znovu vytvořena externě. Odmítá je přepsat.
core-git-the-renamed-branch-moved-or-no = Přesmenovaná větev se přesunula nebo už neexistuje.
core-git-this-branch-has-changed-since-the = Tato větev se od zaznamenané akce změnila; odmítá smazat své nové revize.
core-git-return-to-the-created-branch-before = Vraťte se do vytvořené větve před vrácením jejího vytvoření zpět.
core-git-return-to-the-original-checkout-before = Před opětovným vytvořením větve se vraťte do původního checkoutu.
core-git-return-to-the-branch-and-commit = Vrátit se na větev a commit, kde byla provedena tato reset, před zrušením nebo opakovaným provedením.
core-git-stash-or-commit-your-changes-before = Stashujte nebo commitujte své změny, než zrušíte nebo provedete znovu hard reset.
core-git-the-working-tree-changed-after-undo = Pracovní strom se po operaci Zpět změnil. Zamýšlené soubory znovu zahoďte, místo abyste akci opakovali.
core-git-check-out-another-branch-before-undoing = Check out jinou větev před zrušením nebo opakovaným provedením tohoto fast-forwardu.
core-git-the-branch-moved-after-this-fast = Větev se po tomto rychlém posunu dopředu přesunula; odmítla změnu vrátit zpět nebo ji opakovat.
core-git-the-checkout-stash-is-no-longer = Stash checkout není déle v Stashích.
core-git-could-not-find-the-checkout-stash = Nelze najít stash checkout: { $error }
core-git-the-working-tree-has-changes-or = Pracovní strom má změny nebo se nemohl ověřit. Stash byl zachován.
core-git-could-not-restore-the-checkout-stash = Nemohl obnovit stash checkout. Byl zachován. { $message }
core-git-restored-the-stashed-changes = Obnovil odložené změny.
core-git-restored-the-stashed-changes-review-stashes = Obnovena odložená změny. Zkontrolujte Stashy na zachovanou kopii.
core-git-nothing-to-undo = Žád něco zrušit
core-git-undo-successful = Odvolat úspěšně: { $label }
core-git-undo-failed = Odvolat selhání: { $message }
core-git-nothing-to-redo = Žád něco opakovat
core-git-redo-successful = Počet úspěšných opakování: { $label }
core-git-redo-failed = Opakovat selhání: { $message }
core-git-cannot-safely-verify-a-non-utf = Nelze bezpečně ověřit název souboru, který není UTF-8 pro opakování.
core-git-saved-tag-target-invalid = Uložený cíl značky je neplatný. Značka nebyla změněna.
core-git-persistent-undo-unavailable = Nelze načíst trvalé zrušení na { $path }: { $error }. Existující soubory jsou zachovány. Opravte úložiště a restartujte GitCraft před uložením historie.
core-git-show-whitespace-changes-to-change-parts = Zobrazit všechny změny bílých míst na stage, discard, stash nebo vrátit část tohoto rozdílu.
core-git-select-paths-first = Vyberte alespoň jeden soubor.
core-git-resolution-saved-not-staged = Uložil { $file } do pracovního prostoru, ale GitCraft nemohl provést staging. Zkontrolujte soubor v pracovním prostoru a index. { $message }
core-git-keep-one-commit = Při přepisování celé větve ponechte alespoň jeden commit.
core-git-empty-pick = Pro tento cherry-pick už nezbývají žádné změny k zapsání. Pokračujte volbou Přeskočit Commit.
core-git-revert-side = Vrácení změn z { $subject }
core-git-pick-paused = Cherry-pick je pozastaven. Vyřešte konflikty a pokračujte, nebo tento commit přeskočte.
core-git-stash-path-collision = Před obnovením této úschovy přesuňte nebo přejmenujte { $file }. Nesledovaný soubor z úschovy by přepsal existující cestu.
core-git-discard-needs-history = K zahození změn potřebuje GitCraft první commit, aby mohl soubory zálohovat. Nejprve vytvořte commit.
core-git-push-reset-upstreams = Tato větev sleduje více větví. Odeberte stávající nastavení sledování, nastavte jedinou sledovanou větev a zkuste změny odeslat znovu.
core-git-pull-upstream-gone = Sledovaná větev { $upstream } chybí. Aktualizujte vzdálené větve stažením dat nebo zvolte jinou větev pomocí volby Nastavit proti proudu.
