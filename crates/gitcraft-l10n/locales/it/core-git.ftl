core-git-the-branch-commit-or-push-destination = La destinazione del ramo, commit o push è cambiata durante il controllo del remoto.
core-git-force-push-requires-a-local-branch = Force push richiede un ramo locale.
core-git-the-current-branch-is-no-longer = Il ramo corrente non è più disponibile.
core-git-set-a-single-push-destination-for = Imposta una singola destinazione di push per questo Ramo prima di forzare un push.
core-git-this-push-mapping-requires-an-explicit = Questa mappatura del push richiede una destinazione esplicita prima del force push.
core-git-the-push-destination-could-not-be = La destinazione di push non è stata risolta.
core-git-force-push-requires-a-branch-destination = Force push richiede una destinazione di ramo.
core-git-force-push-requires-one-explicitly-reviewed = Il force push richiede un URL di push esplicitamente rivisto.

core-git-enter-a-name =
    { $kind ->
        [branch] Immettere un nome di ramo.
       *[tag] Immettere un nome per il tag.
    }

core-git-unknown-git-reference-type = Tipo di riferimento Git sconosciuto.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Inserisci un nome valido per il ramo. Git riserva trattini iniziali e alcuni caratteri.
       *[tag] Inserisci un nome valido per il tag. Git riserva trattini iniziali e alcuni caratteri.
    }

core-git-no-local-changes-to-save = Nessuna modifica locale da salvare
core-git-there-are-no-changes-to-discard = Non ci sono modifiche da scartare.
core-git-resolve-the-conflicts-in-working-changes = Risolvi i conflitti in Working Changes. Il stash è stato mantenuto.
core-git-pulled-successfully-but-reapplying-your-local = Estrazione riuscita, ma la riapplicazione delle modifiche locali ha causato conflitti.
core-git-checkout-and-restore-stashed-changes = checkout { $to } e ripristina le modifiche stashate
core-git-undo-checkout = Esegui checkout di { $to }
core-git-create-branch = Creare ramo { $name }
core-git-delete-branch = Cancellare ramo { $name }
core-git-undo-rename-branch = Rinomina da { $from } a { $to }
core-git-create-tag = Creare tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = Rimuovi tag { $name }
core-git-discard-changes = scartare le modifiche
core-git-undo-history-exceeds-the-storage-limit = La cronologia di annullamento supera il limite di archiviazione.
core-git-undo-history-is-not-a-regular-file = La cronologia di annullamento non è un file normale.
core-git-invalid-undo-storage-path = Percorso di archiviazione di annullamento non valido.
core-git-operation-branch = Ramo
core-git-operation-checkout = Esegui checkout
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configurazione
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Ispeziona
core-git-operation-merge = Unisci
core-git-operation-other = Altro
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Remoto
core-git-operation-repository-setup = Configurazione Repository
core-git-operation-revert = Revert
core-git-operation-stage = Aggiungi all’indice
core-git-operation-stash = Stash
core-git-operation-submodule = Sottomodulo
core-git-operation-tag = Tag
core-git-operation-undo = Annulla
core-git-operation-working-changes = Modifiche in corso
core-git-operation-worktree = Albero di lavoro
core-git-save-undo-history = Salvare la cronologia di annullamento
core-git-cancelled = Annullato
core-git-finish-or-abort-the-current-merge = Completa o annulla l'attuale merge, rebase o replay prima dello stashing. Lo stato di conflitto è stato mantenuto.
core-git-choose-how-to-handle-your-uncommitted = Scegli come gestire le modifiche non confermate prima del checkout.

core-git-could-not-save-local-changes-in =
    Impossibile salvare le modifiche locali in uno stash.

    { $message }

core-git-could-not-verify-the-stash-git = Impossibile verificare lo stash Git creato. Rivedere gli stash prima di passare.
core-git-your-local-changes-are-saved-in = Le modifiche locali vengono salvate nello stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } non è più disponibile. Aggiorna il repository e riprova.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; rivedi e committa i file nell'indice
core-git-merged = Fusionato nel { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = La destinazione del checkout non è disponibile. Aggiorna il Repository e riprova.
core-git-already-checked-out = Già check-out { $target }
core-git-changes-before-checking-out = Modifiche prima del check-out { $target }
core-git-checked-out = Spostato { $target }

core-git-local-changes-block-this-checkout =
    Le modifiche locali bloccano questo checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Il ramo remoto non è più disponibile. Aggiorna il repository e riprova.
core-git-local-branch-does-not-track-create = Il ramo locale '{ $local }' non segue '{ $remote_branch }'. Crea un ramo locale con un nome diverso dal commit remoto selezionato, o modifica esplicitamente il suo upstream prima di fare checkout.
core-git-changes-before-checking-out-2 = Modifiche prima del check-out { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Il ramo locale è cambiato durante il checkout. Aggiorna e riprova.

core-git-the-local-branch-is-checked-out =
    { $error }

    Il ramo locale { $local } è controllato.

core-git-the-local-branch-changed-during-the = Il ramo locale è cambiato durante il rapido avanzamento. Aggiorna e rivedi il suo stato corrente.
core-git-checked-out-and-fast-forwarded-it = Checkout di { $local } e fast-forwardato su { $remote_branch }
core-git-fast-forwarded-to = Aggiornamento fast-forward di { $local } a { $remote_branch } completato
core-git-undo-fast-forward = Avanza { $branch } con fast-forward
core-git-checked-out-2 = Spostato { $local }
core-git-is-already-up-to-date-with = { $local } è già aggiornato con { $remote_branch }.
core-git-is-ahead-of = { $local } è avanti di { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } è divergente da { $remote_branch }. Unisci o rielabora per combinarli.
core-git-checked-out-3 = { $local }. { $summary }.
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } è stato modificato durante il checkout, quindi { $local } non è stato collegato ad esso.
core-git-could-not-be-linked-to = { $message } { $local } non è stato collegato a { $remote_branch }: { $detail }
core-git-linked-to = Collegato { $local } a { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Scegli un genitore di questo commit di merge (1–{ $count }).
core-git-cherry-picked-commit = Commit cherry-pickato
core-git-reverted-commit = Commit revertato
core-git-the-selected-stash-no-longer-exists = Il stash selezionato non esiste più. Aggiorna l'elenco dei stash e riprova.
core-git-staged = Nell’indice
core-git-unstaged = Fuori dall’indice
core-git-staged-all-changes = Stagia tutte le modifiche
core-git-unstaged-all-changes = Unstagia tutte le modifiche
core-git-the-file-has-no-containing-folder = Il file non ha una cartella contenitore.
core-git-only-regular-files-inside-the-current = Solo i file normali all'interno della directory di lavoro corrente possono essere cancellati.
core-git-this-file-is-no-longer-in = Questo file non è più nelle modifiche di lavoro. Aggiorna prima di eliminarlo.
core-git-could-not-delete = Impossibile eliminare { $file }: { $error }
core-git-deleted-from-the-working-directory = Cancellato { $file } dalla directory di lavoro
core-git-the-working-changes-no-longer-match = Le modifiche in corso non corrispondono più a questa anteprima. Rivederle prima di scartarle.
core-git-restored-discarded-changes = Ripristinato le modifiche scartate
core-git-resolve-and-stage-every-conflicted-file = Risolvi e aggiungi all'indice ogni file in conflitto prima di committare. Commit All non risolve automaticamente i conflitti.
core-git-type-a-commit-summary-first = Digitare prima un riepilogo del commit
core-git-amend-commit = Modifica commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Modificato il commit precedente
core-git-committed = Impegnato
core-git-the-pull-request-has-an-invalid = La richiesta di pull ha un commit di origine non valido.
core-git-the-pull-request-changed-during-checkout = La richiesta di pull è cambiata durante il checkout. Aggiorna e riprova.
core-git-checked-out-the-pull-requests-source = Controllato il commit del sorgente della richiesta di pull

core-git-created-branch-but-could-not-check =
    Creato il ramo { $name }, ma non è stato possibile estrarlo.

    { $message }

core-git-created-and-checked-out = Creato e controllato { $name }
core-git-created-branch = Creato ramo { $name }
core-git-the-local-branch-is-protected-or = Il ramo locale è protetto o non corrisponde più al commit merge.
core-git-deleted = Eliminato { $name }
core-git-the-remote-branch-is-no-longer = Il ramo remoto non è più configurato.
core-git-the-remote-branch-name-is-invalid = Il nome del ramo remoto è non valido.
core-git-deleted-2 = Eliminato { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Il ramo a monte è cambiato. Aggiorna e riprova.
core-git-the-branchs-upstream-configuration-has-several = La configurazione a monte del ramo ha diverse voci. Correggerla prima di eliminare il ramo remoto.
core-git-the-branchs-upstream-isnt-a-remote = Il branch a monte non è un branch remoto.
core-git-pushes-to-several-or-no-addresses = { $remote } invia a più indirizzi o a nessun indirizzo. Eliminare { $remote_branch } separatamente.
core-git-could-not-check-s-default-branch = Impossibile controllare il ramo predefinito di { $remote }, quindi nulla è stato eliminato: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } non segnala un ramo predefinito, quindi nulla è stato eliminato. Elimina { $remote_branch } separatamente.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } è il ramo predefinito del server remoto, cancellare solo { $name } o cambiare prima il ramo predeterminato sul servizio di hosting.
core-git-deleted-locally-could-not-delete = Eliminato { $name } localmente. Impossibile eliminare { $remote_branch }: { $message }
core-git-deleted-and = Cancellati { $name } e { $remote_branch }
core-git-renamed-to = Rinominato { $old } a { $new }
core-git-created-tag = Creato tag { $name }
core-git-deleted-tag = Tag cancellato { $name }
core-git-choose-a-valid-tag-name = Scegli un nome di tag valido.
core-git-the-selected-remote-no-longer-exists = Il remoto selezionato non esiste più.
core-git-local-tag-no-longer-exists = Il tag locale { $name } non esiste più.

core-git-pushed-tag =
    { $action ->
        [delete] Tag { $name } eliminato da { $remote }
       *[push] Tag { $name } pushato su { $remote }
    }

core-git-fetched-all-remotes = Fetchati tutti i remoti
core-git-check-out-a-local-branch-before = Controlla un ramo locale prima di tirare.
core-git-set-an-upstream-branch-before-pulling = Impostare un ramo a monte prima di tirare.
core-git-pulled-fast-forward-only = Tirato (solo avanzamento rapido)
core-git-pulled-rebase = Pullato (rebase)
core-git-pulled = Pullato
core-git-pull-local-branch = pull (ramo locale)
core-git-review-the-branch-and-destination-again = Rivedi il ramo e la destinazione prima di forzare una spinta.
core-git-the-branch-commit-push-destination-or = Il Ramo, il Commit, la destinazione di push o la punta remota sono cambiati dopo la conferma. Rivedi nuovamente il push.
core-git-pushed-the-reviewed-commit = Pushato il commit rivisto
core-git-push-is-not-available-when-in = La funzione push non è disponibile quando lo stato HEAD è scollegato
core-git-this-repository-has-no-remote-to = Questo Repository non ha un remoto a cui fare push. Aggiungine uno prima.
core-git-pushed-2 = Pushato { $branch }
core-git-force-pushed = Forza spinto { $name }
core-git-local-branch-no-longer-exists = Il ramo locale { $branch } non esiste più.
core-git-choose-a-server-remote-for-this = Scegliere un server remoto per questo ramo prima di inviare.
core-git-the-branch-upstream-must-point-to = Il ramo a monte deve puntare a un ramo remoto.
core-git-the-branch-no-longer-exists = Il ramo non esiste più.
core-git-the-branchs-upstream-changed-during-the = L'upstream del Ramo è cambiato durante il fetch. Riprova.
core-git-the-branch-or-its-upstream-no = Il ramo o il suo ascendente non esiste più.
core-git-is-up-to-date-with = { $branch } è aggiornato con { $ref_name }
core-git-stashed-changes = Modifiche nello stash
core-git-finish-or-abort-the-current-git = Completa o annulla l'operazione Git corrente prima di stashare un hunk.
core-git-stashed-the-selected-changes = Stashato le modifiche selezionate
core-git-popped-stash = Ripristina stash
core-git-applied-stash = Applicato stash
core-git-created-from-stash = Creato { $name } da stash
core-git-resolve-the-unmerged-files-before-deleting = Risolvere i file non uniti prima di eliminare lo stash.
core-git-deleted-stash = Eliminato stash
core-git-choose-a-soft-mixed-or-hard = Scegli un ripristino soft, misto o hard.
core-git-reset-branch = Reset ramo
core-git-rebase-onto = Rebase su { $ref_name }
core-git-rebased-onto = Rebase su { $ref_name }
core-git-the-git-operation-changed-review-the = L'operazione Git è cambiata. Rivedi lo stato corrente prima di interrompere.
core-git-merge-aborted = Merge abortito
core-git-unsupported-recovery-command = Comando di recupero non supportato.
core-git-git-operation-updated = Operazione Git aggiornata
core-git-rebase-aborted = Rebase abortito
core-git-rebase-paused-amend-or-split-the = Modifica o suddividi il commit, quindi scegli Continua Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase continuato
core-git-skipped-commit = Commit saltato
core-git-remote-refs-changed = Le refs remote sono cambiate
core-git-reset-the-current-bisect-before-starting = Resetta la bisezione corrente prima di iniziarne un'altra.
core-git-no-bisect-is-in-progress = Nessuna bisezione è in corso.
core-git-finish-the-current-git-operation-and = Termina l'operazione Git corrente e commit o stash le modifiche tracciate prima.
core-git-choose-a-commit-for-this-bisect = Scegli un commit per questo passo di bisect.
core-git-git-could-not-resolve-the-selected = Git non è riuscito a risolvere il commit selezionato.
core-git-choose-a-known-good-ancestor-of = Scegli un antenato noto-buono del bad commit.
core-git-the-first-bad-commit-is-known = Il primo bad commit è noto. Resetta questo bisetto per finire.
core-git-unknown-bisect-action = Sconosciuta azione bisect.
core-git-bisect-reset = Termina la bisezione
core-git-bisect-updated = Bisect aggiornato
core-git-repository-maintenance-completed = Manutenzione del repository completata
core-git-commit-graph-updated = Commit graph aggiornato
core-git-choose-a-supported-maintenance-task = Scegliere un'attività di manutenzione supportata.
core-git-choose-an-existing-remote = Scegli un remoto esistente.
core-git-this-fetch-option-is-no-longer = Questa opzione fetch non è più disponibile per il remoto selezionato.
core-git-fetched-repository-history = Cronologia del repository recuperato
core-git-fetched = Fetch da { $remote } completato: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } ramo aggiornato
               *[other] { $count } rami aggiornati
            }
        [added]
            { $count ->
                [one] { $count } ramo aggiunto
               *[other] { $count } rami aggiunti
            }
       *[deleted]
            { $count ->
                [one] { $count } ramo cancellato
               *[other] { $count } rami cancellati
            }
    }

core-git-fetched-remote-branches-already-up-to = Fetchato { $remote }: rami remoti già aggiornati
core-git-fetched-2 = Fetchato { $remote }
core-git-remote-updated = Remote aggiornato
core-git-removed-remote = Rimosso il remoto { $name }
core-git-worktree-created-at = Worktree creato a { $path }
core-git-worktree-locked = Worktree bloccato
core-git-worktree-unlocked = Worktree sbloccato
core-git-submodule-added = Submodulo aggiunto
core-git-submodules-updated = I sottomoduli aggiornati
core-git-updated-the-submodule-url = Aggiornato l'URL del sottomodulo
core-git-the-submodule-has-local-work-commit = Il sottodiretto ha lavoro locale. Committa, stash o fai un backup prima di rimuoverlo.
core-git-the-submodule-folder-contains-local-files = La cartella del sottomodulo contiene file locali, eseguirne il backup prima di rimuoverlo.
core-git-removed-submodule = Rimosso sottomodulo { $path }
core-git-its-upstream-changed = { $branch } (il suo a monte è cambiato)

core-git-deleted-branches =
    { $count ->
        [one] Eliminato { $count } ramo
       *[other] Cancellati { $count } rami
    }

core-git-could-not-delete-2 = Impossibile eliminare: { $failed }
core-git-opening-in-the-diff-tool = Apertura di { $file } nello strumento diff
core-git-opening-in-the-merge-tool = Apri { $file } nel tool di merge
core-git-the-branch-changed-while-recompose-was = Il ramo è cambiato mentre Recompose era aperto. Rivedi le modifiche.
core-git-the-staged-files-changed-while-recompose = I file nell'indice sono cambiati mentre Recompose era aperto. Rivedi nuovamente le modifiche.
core-git-the-proposed-commits-no-longer-cover = I commit proposti non coprono più i file da ricomporre.
core-git-partially-composed-commits = Commit parzialmente composti
core-git-commit-of-completed-commits-remain-and = Commit { $number } di { $total }: { $message }. I commit completati rimangono e possono essere annullati.
core-git-the-recomposed-tree-differs-from-the = L'albero ricomposto differisce dall'originale

core-git-composed-commits =
    { $count ->
        [one] { $count } commit composto
       *[other] { $count } commit composti
    }

core-git-created-commits =
    { $count ->
        [one] Creato { $count } commit
       *[other] Creato { $count } commit
    }

core-git-stash-the-selected-rename-by-itself = Stashato il rename selezionato da solo.
core-git-discard-the-selected-rename-by-itself = Elimina la ridenominazione selezionata da sola.
core-git-stashed-rename-to = Stashed rinominato a { $destination }
core-git-stashed-1-file = Stashato 1 file
core-git-cannot-stash-changes-one-of-the = Impossibile stashare le modifiche - uno dei file non ha modifiche da stashare.

core-git-stashed-files =
    { $count ->
        [one] Stashato { $count } file
       *[other] Stashato { $count } file
    }

core-git-commit-or-unstage-your-staged-changes = Committa o rimuovi dall'indice le tue modifiche aggiunte prima di applicare un file stashato.
core-git-stash-or-commit-the-current-changes = Stash o commit le modifiche correnti a { $path } prima di applicare la sua versione stashed.
core-git-took-from-the-stash = Preso { $path } dallo stash
core-git-that-change-could-not-be-found = Questa modifica non è stata trovata nel Commit.
core-git-could-not-revert-the-hunk-has = Impossibile ripristinare il pezzo: { $error } ({ $file } è cambiato da quel commit)
core-git-revert-hunk-in = Ripristinare hunk in { $file }
core-git-reverted-the-change-in-it-is = Revertito la modifica in { $file }; è ora una modifica non committata
core-git-the-hunk-could-not-be-reverted = Non è stato possibile annullare l'hunk perché { $file } è cambiato da: { $error }
core-git-patch-applied = Patch applicato
core-git-git-lfs-enabled-for-this-repository = Git LFS abilitato per questo repository
core-git-lfs-now-tracks = LFS ora traccia { $pattern }
core-git-lfs-no-longer-tracks = LFS non traccia più { $pattern }
core-git-lfs-files-downloaded = File LFS scaricati
core-git-download-lfs-object = Scarica LFS object
core-git-lfs-object-downloaded-to-the-local = Oggetto LFS scaricato nella cache locale
core-git-restore-lfs-file = Ripristinare il file LFS
core-git-restored-the-lfs-working-file = Ripristinato il file di lavoro LFS
core-git-cache-cleanup-requires-a-remote-that = La pulizia della cache richiede un dispositivo remoto che supporti la verifica batch Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = La cache LFS è stata modificata. Anteprima di pulizia di nuovo prima di potare.
core-git-git-lfs-cache-cleaned-up = Cache Git LFS pulita
core-git-locked = Bloccato { $path }
core-git-unlocked = Sbloccato { $path } volte
core-git-added-to-gitignore = Aggiunto { $pattern } a .gitignore
core-git-sparse-checkout-updated = Sparse checkout aggiornato
core-git-sparse-checkout-turned-off = Sparse checkout disattivato
core-git-gitflow-has-been-initialized = Gitflow è stato inizializzato

core-git-started =
    { $kind ->
        [feature] Avviata la funzione '{ $name }'
        [release] Iniziato il rilascio '{ $name }'
       *[hotfix] Avviato hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = È cambiato un ramo o un tag dopo la revisione. Apri nuovamente la anteprima Gitflow.

core-git-finished =
    { $kind ->
        [feature] Completato feature '{ $name }'
        [release] Completato release '{ $name }'
       *[hotfix] Completato hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Scegli un commit sul ramo selezionato per sistemare.
core-git-finish-the-current-git-operation-before = Termina l'operazione Git corrente prima di creare un commit di riparazione.
core-git-fixup-commit = commit fixup
core-git-created-fixup-commit-from-staged-changes = Creato commit di fixup dalle modifiche nell'indice
core-git-the-branch-tip-or-base-changed = Il ramo, la punta o la base è cambiato dopo che questo piano è stato preparato. Riapri il planner e rivedi la cronologia corrente.
core-git-interactive-rebase = Rebase interattivo
core-git-rebase-complete = Rebase completato
core-git-the-rebase-paused-check-conflicts-or = Controllare i conflitti o il registro delle attività di Git, quindi continuare, saltare o annullare il rebase.
core-git-the-cherry-pick-target-changed-review = Il target cherry-pick è cambiato. Rivedi i commit selezionati.
core-git-interactive-cherry-pick = Cherry Pick interattivo
core-git-cherry-pick-complete = Cherry pick completo
core-git-choose-the-files-to-restore = Scegli i file da ripristinare.
core-git-none-of-these-files-exist-in = Nessuno di questi file esiste in quel commit.
core-git-the-changes-were-kept-in-stashes = Le modifiche sono state conservate negli Stash. Impossibile salvare il backup di ripristino: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Ripristinato { $count } file da { $commit }
       *[other] Ripristinato { $count } file da { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Scegli il contenuto del conflitto corrente o in arrivo.
core-git-is-no-longer-an-unresolved-file = { $path } non è più un file non risolto. Aggiorna prima le sue modifiche.
core-git-could-not-back-up = Impossibile fare backup di { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Impossibile ripristinare { $path }: { $error }. I contenuti originali sono conservati in { $recovery }

core-git-took-current = Preso corrente
core-git-took-incoming = Preso in arrivo
core-git-marked-resolved = Segnalato risolto
core-git-marked-conflicted = Conflitto segnalato
core-git-conflict-content-cannot-be-decoded = Il contenuto del conflitto contiene byte indecodificabili. Scegli l'encoding del repository o converti esplicitamente l'output rivisto in UTF-8.
core-git-saved-and-resolved = Salvato e risolto { $file }
core-git-the-branch-or-target-no-longer = Il ramo o la destinazione non esiste più. Aggiorna il repository e riprova.
core-git-fast-forwarded-to-2 = Aggiornamento fast-forward di { $ref_name } a { $target } completato
core-git-open-the-worktree-that-has-checked = Apri l'albero di lavoro con { $ref_name } selezionato prima di eseguire un fast-forward.
core-git-cannot-be-fast-forwarded-to = { $ref_name } non può essere inviato velocemente a { $target }.
core-git-upstream-removed = Upstream rimosso
core-git-now-tracks = { $branch } ora segue { $upstream }
core-git-stash-message-updated = Messaggio di Stash aggiornato
core-git-remote-added = Remote aggiunto

core-git-undo-discard =
    { $what ->
        [lines] Scarta linee in { $file }
       *[hunk] Scarta hunk in { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Linee aggiunte all’indice
               *[hunk] Hunk aggiunto all’indice
            }
        [unstage]
            { $what ->
                [lines] Linee rimosse dall’indice
               *[hunk] Hunk rimosso dall’indice
            }
       *[discard]
            { $what ->
                [lines] Linee scartate
               *[hunk] Hunk scartato
            }
    }
core-git-select-commits-to-cherry-pick = Seleziona i commit da cherry-pickare.
core-git-this-selection-includes-a-merge-commit = Questa selezione include un commit di merge. Cherry-pickalo individualmente per scegliere il suo genitore principale.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry ha scelto { $count } commit
       *[other] Cherry ha scelto { $count } commit
    }

core-git-auto-fetch-timed-out-fetch-manually = Fetch automatico scaduto. Fetch manualmente per riprovare.
core-git-auto-fetch-failed-fetch-manually-for = Fallito l'auto-fetch. Esegui un fetch manuale per maggiori informazioni.
core-git-removed-stale-worktree-registration = Rimosso il registro del worktree obsoleto.
core-git-this-worktree-is-no-longer-stale = Questo worktree non è più obsoleto o il suo link Git è cambiato. Aggiorna e rivedi la rimozione.
core-git-worktree-removed = Worktree rimosso.
core-git-this-worktree-or-its-branch-changed = Questo albero di lavoro o il suo ramo sono cambiati. Aggiorna e rivedi nuovamente la rimozione.
core-git-the-branchs-upstream-changed-refresh-and-2 = Il upstream del ramo è cambiato. Aggiorna e rivedi nuovamente la rimozione.
core-git-could-not-delete-3 = { $message } Impossibile eliminare { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Eliminato { $branch } localmente. Impossibile eliminare il ramo remoto.: { $detail }
core-git-deleted-4 = { $message } Eliminato { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation } - I cambiamenti non risolti hanno ancora bisogno di attenzione nei Cambiamenti di Lavoro.
core-git-working-tree-is-clean = { $operation }. L'albero di lavoro è pulito.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Rivedi i Cambiamenti di Lavoro. Rimangono { $staged_count } elementi nell'indice e { $unstaged_count } elementi fuori dall'indice.
core-git-refresh-working-changes-to-verify-what = { $operation }. Aggiorna le Modifiche in Lavoro per verificare cosa rimane.
core-git-stash-git-saved-the-local-tracked = Stash · Git ha salvato temporaneamente le modifiche tracciate locali.
core-git-pull-integration-stopped-on-conflicts = Pull · L'integrazione si è interrotta per conflitti.
core-git-pull-the-command-stopped-see-the = Pull · Il comando è stato interrotto. Vedi l'output di Git sotto.
core-git-pull-the-branch-tip-stayed-the = Pull · La punta del ramo è rimasta la stessa.
core-git-pull-updated-the-checked-out-branch = Pull · Aggiornato il ramo checked-out.
core-git-reapply-git-hit-conflicts-and-kept = · Git ha incontrato conflitti e ha mantenuto una copia in Stashes.
core-git-reapply-git-hit-conflicts-look-in = · Git ha trovato dei conflitti. Cerca in Stashes la copia conservata.
core-git-reapply-git-restored-the-local-changes = · Git ha ripristinato le modifiche locali.
core-git-reapply-git-did-not-report-a = · Git non ha segnalato un ripristino completato.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Committa o rimuovi dall'indice le tue modifiche nell'indice prima di ripristinare questo rename stash.
core-git-resolve-the-existing-conflicts-before-restoring = Risolvi i conflitti esistenti prima di ripristinare un altro stash.
core-git-the-stash-list-changed-select-the = La lista stash è cambiata. Seleziona nuovamente lo stash prima di ripristinarlo.
core-git-git-could-not-restore-the-original = { $success }. Git non è riuscito a ripristinare lo stato di staging originale.
core-git-cannot-discard-changes-while-is-in = Non è possibile eliminare le modifiche mentre "{ $path }" è in uso. Chiudere il programma utilizzandolo, quindi riprovare.

core-git-git-saved-a-backup-in-stashes =
    Git ha salvato un backup in Stashes prima che la pulizia non riuscisse. Alcune modifiche potrebbero essere già state rimosse.
    { $message }

core-git-discarded-changes-a-backup-is-available = Modifiche scartate. È disponibile una copia di sicurezza in Azioni.
core-git-discarded-changes-the-backup-was-kept = Modifiche scartate. Il backup è stato conservato in Stashes.
core-git-return-to-the-original-branch-and = Il repository è cambiato. Torna al ramo e al commit originali prima di annullare o ripetere questa azione.
core-git-this-branch-or-its-settings-changed = Questo ramo o le sue impostazioni sono cambiate dopo Annulla; rifiutando di eliminarlo.
core-git-the-deleted-branch-or-its-settings = Il ramo cancellato o le sue impostazioni sono stati ricreati esternamente. Rifiuto di sovrascriverli.
core-git-the-renamed-branch-moved-or-no = Il ramo rinominato è stato spostato o non esiste più.
core-git-this-branch-has-changed-since-the = Questo ramo è cambiato dall'azione registrata; rifiutando di eliminare i suoi nuovi commit.
core-git-return-to-the-created-branch-before = Torna al ramo creato prima di annullare la sua creazione.
core-git-return-to-the-original-checkout-before = Torna al checkout originale prima di ripetere la creazione del ramo.
core-git-return-to-the-branch-and-commit = Torna al ramo e al commit in cui è stato eseguito il reset prima di annullarlo o ripeterlo.
core-git-stash-or-commit-your-changes-before = Stash o committa le tue modifiche prima di annullare o rifare un hard reset.
core-git-the-working-tree-changed-after-undo = L'albero di lavoro è cambiato dopo Annulla. Scarta di nuovo i file desiderati invece di ripetere questa azione.
core-git-check-out-another-branch-before-undoing = Controlla un altro ramo prima di annullare o rifare questo avanzamento rapido.
core-git-the-branch-moved-after-this-fast = Il ramo si è spostato dopo questo rapido avanzamento; rifiutando di annullare o rifare.
core-git-the-checkout-stash-is-no-longer = Lo stash di checkout non si trova più negli Stash.
core-git-could-not-find-the-checkout-stash = Impossibile trovare il stash di checkout: { $error }
core-git-the-working-tree-has-changes-or = Il working tree ha modifiche o non è stato possibile controllare. Lo stash è stato mantenuto.
core-git-could-not-restore-the-checkout-stash = Impossibile ripristinare lo stash di checkout. È stato mantenuto. { $message }
core-git-restored-the-stashed-changes = Ripristinate le modifiche stashate.
core-git-restored-the-stashed-changes-review-stashes = Ripristinato le modifiche stashate. Controlla gli Stash per la copia salvata.
core-git-nothing-to-undo = Niente da annullare
core-git-undo-successful = Annullamento Riuscito: { $label }
core-git-undo-failed = Annullamento Fallito: { $message }
core-git-nothing-to-redo = Niente da rifare
core-git-redo-successful = Ripristino riuscito: { $label }
core-git-redo-failed = Ripetizione Fallita: { $message }
core-git-cannot-safely-verify-a-non-utf = Impossibile verificare in modo sicuro un nome di file non UTF-8 per Ripeti.
core-git-saved-tag-target-invalid = Il target del tag salvato non è valido. Il tag non è stato modificato.
core-git-persistent-undo-unavailable = Impossibile caricare l'annullamento persistente a { $path }: { $error }. I file esistenti vengono conservati. Correggi l'archiviazione e riavvia GitCraft prima di salvare la cronologia.
core-git-show-whitespace-changes-to-change-parts = Mostra tutte le modifiche di spazio bianco per stage, discard, stash o revert una parte di questo diff.
core-git-select-paths-first = Selezionare almeno un file.
core-git-resolution-saved-not-staged = Salvato { $file } nel working tree, ma GitCraft non è riuscito a stage la risoluzione. Controlla il file di lavoro e l'indice. { $message }
core-git-keep-one-commit = Mantieni almeno un commit quando riscrivi l’intero ramo.
core-git-empty-pick = Non ci sono più modifiche da registrare per questo cherry-pick. Scegli Salta il commit per proseguire.
core-git-revert-side = Annullamento di { $subject }
core-git-pick-paused = Cherry-pick in pausa. Risolvi i conflitti e continua oppure salta questo commit.
core-git-stash-path-collision = Sposta o rinomina { $file } prima di ripristinare questo stash. Un file non tracciato dello stash sovrascriverebbe un percorso esistente.
core-git-discard-needs-history = Per scartare le modifiche, GitCraft ha bisogno di un commit iniziale per creare una copia di sicurezza dei file. Crea prima un commit.
core-git-push-reset-upstreams = Questo ramo ha più rami upstream. Rimuovi la configurazione upstream esistente, imposta un solo ramo upstream e ripeti il push.
core-git-pull-upstream-gone = Il ramo upstream { $upstream } non è disponibile. Esegui il fetch per aggiornare i rami remoti o usa Imposta Upstream per scegliere un altro ramo.
