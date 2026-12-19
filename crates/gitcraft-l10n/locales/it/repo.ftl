repo-base-version = Versione base
repo-common-ancestor = Antenata comune
repo-copy-base-version = Copia versione base
repo-the-base-file-is-empty = Il file di base è vuoto.
repo-review-this-encoding-before-saving = Rivedi questa codifica prima di salvare
repo-some-original-bytes-could-not-be = Alcuni byte originali non sono stati decodificati. Scegli l'encoding del repository corretto per preservarli. Convertire questo output in UTF-8 salva il testo visualizzato e può sostituire i byte indecodificabili.
repo-convert-output-to-utf-8 = Converti l'output in UTF-8
repo-saved-conflict-markers-remain-to-resolve = Salvato { $file }; i marcatori di conflitto rimangono da risolvere
repo-save-this-file-as-utf-8 = Salvare questo file come UTF-8?
repo-the-current-encoding-cannot-preserve-all = La codifica corrente non può conservare tutti i caratteri. Il file originale non è stato modificato. Convertirlo in UTF-8 con un segno di ordine dei byte?
repo-save-as-utf-8 = Salva come UTF-8
repo-loading-conflict = Conflitto di caricamento…
repo-keep-deletion = Mantieni eliminazione
repo-keep-modified-file = Mantenere il file modificato
repo-take-current = Usa versione corrente ({ $branch })
repo-take-incoming = Usa versione in arrivo ({ $branch })
repo-keep-current = Mantieni corrente
repo-keep-incoming = Mantieni in arrivo
repo-previous-conflict = Conflitto precedente
repo-next-conflict = Prossimo conflitto
repo-conflict-of = Conflitto { $current } di { $total }
repo-next-unresolved-file = Prossimo file non risolto
repo-hide-base = Nascondi base
repo-show-base = Mostra base
repo-inspect-the-common-ancestor-from-gits = Ispeziona l'antenato comune dall'indice dei conflitti di Git
repo-no-base-added-on-both-sides = Nessuna base · Aggiunto su entrambi i lati
repo-no-base-version = Nessuna versione base
repo-base-preview-unavailable-for-binary-conflicts = Anteprima base non disponibile per i conflitti binari

repo-files-left =
    { $count ->
        [one] { $count } file a sinistra
       *[other] { $count } file rimasti
    }

repo-deleted-in-modified-in = Eliminato in { $deleted }, modificato in { $modified }.
repo-this-is-a-binary-file-so = Questo è un file binario, quindi le sue righe non possono essere unite qui. Scegli quale versione mantenere con Prendi corrente o Prendi in arrivo.
repo-this-file-has-no-conflict-markers = Questo file non ha marcatori di conflitto. Scegliere quale versione mantenere o contrassegnarla come risolta dall'elenco dei file.
repo-take-all = Prendi tutto
repo-no-lines-on-this-side = (nessuna linea su questo lato)
repo-take-this-line = Prendi questa linea
repo-conflict-markers-remain = I marcatori di conflitto rimangono

repo-conflicts-left =
    { $count ->
        [one] { $count } conflitto rimasto
       *[other] { $count } conflitti rimasti
    }

repo-edited-by-hand = Modificato a mano
repo-all-conflicts-decided = Tutti i conflitti risolti
repo-output = Uscita
repo-create-conflict-chunks = Creare Conflict Chunks
repo-save-output = Salva l'output
repo-type-in-the-output-directly = Digitare direttamente nell'output
repo-auto-resolve-with-ai = Risolvi automaticamente con AI
repo-resolving = In risoluzione…
repo-ask-the-ai-preferences-ai-to = Chiedi all'AI ({ core-ai-settings }) di unire entrambi i lati; controlla il risultato prima di salvare

repo-ai-confidence =
    { $confidence ->
        [high] Alta confidenza
        [medium] Media confidenza
       *[low] Bassa confidenza
    }

repo-the-conflict-or-your-output-changed = Il conflitto o l'output sono cambiati. Il suggerimento IA obsoleto non è stato applicato.
repo-the-output-was-being-saved-so = L'output stava venendo salvato, quindi il suggerimento dell'AI non è stato applicato. Chiedi di nuovo una volta terminato il salvataggio.
repo-the-update-is-installing-so-the-ai = GitCraft sta installando un aggiornamento, quindi il suggerimento dell'IA non è stato applicato.
repo-ai-suggestion-is-in-the-output = Il suggerimento AI è nell'output - rivederlo, quindi salvare l'output
repo-file-history = Cronologia dei file
repo-close-esc = Chiudere (Esc)
repo-apply-gits-blame-ignore-lists-including = Applica gli elenchi di ignorare la colpa di Git, inclusi .git-blame-ignore-revs quando presenti
repo-ignore-revisions = Ignora le revisioni
repo-blame = Blame
repo-history = Cronologia
repo-could-not-load-file-history = Impossibile caricare la cronologia dei file: { $error }
repo-retry = Riprova
repo-loading-history = Caricamento della cronologia…
repo-no-commits-touch-this-file = Nessun commit tocca questo file.
repo-working-folder-current = Cartella di lavoro (corrente)
repo-copied-from = Copiato da
repo-renamed-from = Rinominato da
repo-path-then = Percorso poi: { $path }
repo-double-click-to-view-on-the = Fare doppio clic per visualizzare sul grafico

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Fare doppio clic per visualizzare sul grafico

repo-load-older-history = Carica la cronologia più vecchia
repo-loading-older-history = Caricamento della cronologia più vecchia…
repo-retry-older-history = Riprova la storia più vecchia
repo-view-on-graph = Visualizza sul grafico
repo-loading-blame = Caricamento blame…
repo-loading-file-history = Caricamento della cronologia dei file…
repo-select-a-revision-from-this-files = Seleziona una revisione dalla cronologia caricata di questo file per visualizzare il blame.
repo-this-commit-is-outside-the-loaded = Questo commit è al di fuori del grafico caricato o dei suoi filtri correnti. La cronologia dei file è ancora aperta.
repo-loading = Caricamento in corso…
repo-this-file-exceeds-the-preview-limit = Questo file supera il limite di anteprima. Aprirlo in un editor esterno per ispezionarlo.
repo-binary-file = File binario

repo-blame-line-count =
    { $count ->
        [one] { $count } linea
       *[other] { $count } linee
    }

repo-copy-file-text = Copia del testo del file
repo-you = Tu...
repo-blame-uncommitted = non committato

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Clicca per visualizzare sul grafico

repo-not-committed-yet = Non ancora impegnato
repo-blame-revision-actions = Azioni revisione blame
repo-view-previous-revision = Visualizza la revisione precedente
repo-no-previous-revision = Nessuna revisione precedente
repo-view-originating-commit = Visualizza il commit originante
repo-copy-commit-sha = Copia commit SHA
repo-detached = { $sha } staccato
repo-no-remote = Nessun remoto
repo-last-fetch-failed = Ultimo fetch fallito
repo-auto-fetch-off = Auto-fetch disattivato
repo-fetch-pending = Fetch in sospeso
repo-fetch-overdue = Fetch scaduto
repo-fetched-recently = Fetch recente
repo-local-work = Lavoro locale
repo-reviews = Recensioni
repo-open-a-repository-to-see-its = Apri un Repository per visualizzare le modifiche in corso, gli Alberi di lavoro e lo stato del Fetch.
repo-open-a-repository = Aprire un repository
repo-filter-repositories-or-branches = Filtrare repository o rami
repo-no-open-repositories-match-this-filter = Nessun repository aperto corrisponde a questo filtro.
repo-open-a-git-repository = Aprire un repository Git
repo-merge-in-progress = Merge in corso
repo-rebase-in-progress = Rebase in corso
repo-cherry-pick-in-progress = Cherry-pick in corso
repo-revert-in-progress = Revert in corso
repo-git-operation-in-progress = Operazione Git in corso
repo-repository-unavailable = Repository non disponibile
repo-repository-unavailable-showing-last-known-detail = Repository non disponibile. Visualizzazione degli ultimi dettagli noti.
repo-working-tree-clean = Albero di lavoro pulito
repo-staged-and-unstaged = Nell’indice { $staged } · Fuori dall’indice { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } albero di lavoro collegato
       *[other] { $count } alberi di lavoro collegati
    }

repo-last-successful-fetch = Ultimo fetch riuscito { $time }
repo-repository-details-pending = Dettagli del repository in sospeso
repo-open-working-changes = Aprire le modifiche di lavoro
repo-open-working-changes-for = Apri Modifiche di Lavoro per { $repository }
repo-there-are-no-commits-to-rebase = Non ci sono commit da rebaseare.
repo-some-selected-commits-are-no-longer = Alcuni commit selezionati non sono più nel grafico. Selezionarli di nuovo.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick un commit di merge individualmente per scegliere il genitore con cui confrontarlo.
repo-no-commits-to-review = Nessun commit da rivedere
repo-and-more = E { $count } altri.

repo-merge-commits-excluded =
    I commit di merge richiedono un cherry-pick individuale per scegliere un genitore. Esaminare gli altri commit selezionati?

    Escluso dal piano
    { $names }

repo-review-commits =
    { $count ->
        [one] Recensione { $count } Commit
       *[other] Recensione { $count } commit
    }

repo-review-selected-commits = Rivedere i commit selezionati

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Rinomina modifica l'ID di questo Commit. Rivedi il messaggio prima di salvare. Puoi annullare con { app-undo }.
        [one] La modifica del messaggio cambia l’ID di questo commit e di { $newer } commit successivo. Controlla il messaggio prima di salvarlo. Puoi annullare l’operazione con «{ app-undo }».
       *[other] La modifica del messaggio cambia l’ID di questo commit e di { $newer } commit successivi. Controlla il messaggio prima di salvarlo. Puoi annullare l’operazione con «{ app-undo }».
    }

repo-commit-message-first-line-is-the = Messaggio di commit (la prima riga è il riepilogo)
repo-rename-commit = Rinomina commit

repo-drop-commits-confirm =
    { $count ->
        [one] Sei sicuro di voler eliminare { $count } commit?
       *[other] Sei sicuro di voler eliminare { $count } commit?
    }

repo-pick-commits-next-to-each-other = Pick commit uno accanto all'altro sul ramo checked-out per squash.
repo-pick-commits-next-to-each-other-2 = Seleziona commit adiacenti per combinarli (squash).
repo-there-is-no-older-commit-to = Non c'è nessun commit più vecchio in cui squash.
repo-pick = Scegli
repo-reword = Riformula
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Modifica
repo-drop = Elimina
repo-interactive-cherry-pick = Cherry Pick interattivo
repo-interactive-rebase = Rebase Interattivo

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit su { $onto }
       *[other] Cherry picking { $count } commit su { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Riposizionamento di { $count } commit su { $onto }
       *[other] Riposizionamento di { $count } commit su { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasa { $count } Commit sul punto di partenza della storia
       *[other] Rebasa { $count } Commit sul punto di partenza della storia
    }

repo-cancel-esc = Annulla (Esc)
repo-newest-at-the-top-drag-rows = Trascinare le righe o usare Ctrl+↑ ↓ per riordinare. Squash combina i messaggi, Fixup mantiene il messaggio precedente e Edit si interrompe per le modifiche.
repo-skip-checks-that-git-allows-rewording = Skip controlla che Git permetta di bypassare la riformulazione
repo-move-down-ctrl = Spostarsi verso il basso (Ctrl+↓)
repo-move-up-ctrl = Sposta su (Ctrl+↑)
repo-finish-editing-the-message-first = Terminare prima la modifica del messaggio
repo-run-after-this-commit = Eseguire dopo questo commit
repo-optional-shell-command = Comando shell opzionale
repo-run = Esegui { $command }
repo-update-message = Aggiornare il messaggio
repo-cancel = Annulla
repo-start-cherry-pick = Inizia Cherry Pick
repo-start-rebase = Avvia Rebase
repo-cancel-cherry-pick = Annulla Cherry Pick
repo-cancel-rebase = Annulla Rebase
repo-reset = Ripristina
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } di { $total } commit mantenuti
       *[other] { $kept } di { $total } commit mantenuti
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } di { $total } commit mantenuto · il primo commit verrà scelto perché non ha un commit precedente con cui combinarsi
       *[other] { $kept } di { $total } commit mantenuti · il primo commit verrà scelto perché non ha un commit precedente con cui combinarsi
    }

repo-failed-at = { $name } fallì al { $time }.
repo-last-succeeded-at = { $name } l'ultimo successo nel { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Recupera tutto
repo-no-matching-fetch-recorded-in-this = Nessun fetch corrispondente registrato in questa sessione GitCraft.
repo-create-branch = Crea ramo
repo-rename-branch = Rinomina ramo
repo-delete-branch = Elimina ramo
repo-checkout = Esegui checkout
repo-set-upstream = Impostare a monte
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Unisci
repo-abort-merge = Annulla fusione
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Applicare stash
repo-create-branch-from-stash = Creare un ramo da stash
repo-discard-changes = Scarta modifiche
repo-delete-file = Elimina file
repo-download-lfs-object = Scarica LFS object
repo-restore-lfs-working-file = Ripristinare il file di lavoro LFS
repo-update-submodule-url = Aggiorna URL del sottomodulo
repo-git-operation = Operazione di Git
repo-staging = Staging…
repo-staging-all-changes = Staging di tutte le modifiche…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Destaggia tutte le modifiche…
repo-updating = Aggiornamento…
repo-fetching = Fetching…
repo-fetching-history = Fetch storia…
repo-pulling = Pull…
repo-pushing = Push…
repo-pushing-tag = Push tag…
repo-deleting-remote-tag = Eliminazione del tag remoto…
repo-committing = Commit…
repo-checking-out = Checkout…
repo-checking-out-remote-branch = Check-out di una filiale remota…
repo-merging = Unisci…
repo-rebasing = Rebase…
repo-downloading-lfs-object = Scaricamento di un oggetto LFS…
repo-restoring-lfs-working-file = Ripristino del file di lavoro LFS…
repo-stashing = Stash…
repo-working = Lavoro…
repo-the-repository-read-stopped-unexpectedly = La lettura del repository si è interrotta inaspettatamente.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft ha smesso di ricevere eventi di modifica dei file dal sistema, quindi le modifiche apportate al di fuori di esso potrebbero non essere visualizzate fino all'aggiornamento: { $error }
repo-changes-made-outside-gitcraft-wont-show = Le modifiche fatte al di fuori di GitCraft non verranno mostrate fino a quando non si aggiorna: { $error }
repo-the-repository-is-no-longer-open = Il repository non è più aperto.
repo-choose-what-to-do-with-your = Scegli cosa fare con le tue modifiche non committate prima di fare checkout di { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Porta le modifiche: porta avanti le modifiche compatibili e mantieni i file nell’indice nell’indice.

repo-checkout-stash-and-commit =
    { "" }

    Stash: salva le modifiche nell’indice, fuori dall’indice e non tracciate in uno stash nominato.

    Committa prima: rimani sul ramo corrente e apri il pannello dei Commit.

repo-checkout-discard-details =
    { "" }

    Scarta: cancella le modifiche non committate dopo aver confermato.

repo-local-changes-block-checkout = Blocco checkout con modifiche non committate
repo-switch-with-uncommitted-changes = Switch con modifiche non committate?
repo-bring-changes = Portare i cambiamenti
repo-stash-and-continue = Stash e continuare
repo-stash-and-switch = Stash e switch
repo-commit-first = Commit per primo
repo-discard-and-switch = Scarta e cambia
repo-discard-changes-and-switch = Scartare le modifiche e passare?
repo-staged-unstaged-and-untracked-changes-will = Le modifiche nell’indice, fuori dall’indice e non tracciate verranno scartate prima di fare checkout di { $target }. GitCraft mantiene un backup di recupero.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integra le modifiche dal tuo upstream configurato e potrebbe chiederti di mettere in stash prima le modifiche locali.

repo-the-remote-branch-has-commits-you =
    Il ramo remoto ha commit che non hai. Fetch { $remote } per rivedere gli ultimi riferimenti.{ $pull }

    Force Push invia { $branch } a { $remote }/{ $destination }, sostituendo il tip remoto che è stato rivisto, e Git rifiuta l'aggiornamento se il remoto cambia di nuovo.

repo-push-rejected = Push rifiutato
repo-fetch-remote = Fetch Remoto
repo-force-push = Forza push
repo-no-remote-to-push-to = Nessun remoto per il push
repo-this-repository-has-no-remote-to = Questo Repository non ha un remoto a cui fare Push. Vuoi aggiungerne uno? Collega un URL esistente o crea un Repository su un account hosting collegato.
repo-add-remote = Aggiungi remoto
repo-update-push-destination = Aggiorna push destination
repo-the-remote-or-push-destination-needs = La destinazione remota o di push necessita di una nuova revisione. Fetch dei remote, verifica della destinazione e dei suoi ultimi commit, poi riprova Push per rivedere lo stato nuovo. Pull può guidarti attraverso lo stashing temporaneo delle modifiche locali se bloccano l'integrazione.
repo-fetch-remotes = Fetch Remoti
repo-remote-rejected-the-push = Il remoto ha rifiutato il push

repo-review-the-servers-reason-and-use =
    Rivedere il motivo del server e utilizzare una destinazione consentita o risolvere il requisito indicato prima di riprovare.

    { $details }

repo-open-terminal = Aprire il terminale
repo-local-changes-block-the-pull = Le modifiche locali bloccano il pull
repo-stash-and-pull = Stash e Pull
repo-ssh-found-a-different-key-than = SSH ha trovato una chiave diversa da quella salvata per questo host. Chiedi all'amministratore del server di confermare la nuova impronta digitale. Una volta verificata, aggiorna la voce dell'host nel file SSH known_hosts e riprova il comando Git.
repo-ssh-could-not-verify-the-servers = SSH non è stato in grado di verificare l'identità del server. Controlla l'impronta digitale prevista con l'amministratore del tuo host o server. Riprova il comando Git in un terminale e accetta la chiave solo se l'imprint visualizzata corrisponde.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Impronta digitale riportata da SSH: { $fingerprint }

repo-ssh-host-key-changed = La chiave host SSH è cambiata
repo-ssh-host-key-needs-verification = La chiave host SSH necessita di verifica

repo-working-in-repositories =
    { $count ->
        [one] Lavorando in { $count } repository…
       *[other] Lavorando in { $count } repository…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Rimosso { $count } file di backup .orig
       *[other] Rimosse { $count } file di backup .orig
    }

repo-squash-merge-into = Squash merge { $branch } in { $into }
repo-all = Tutti
repo-changes = Modifiche
repo-behind = Dietro
repo-missing = Mancante
repo-workspace = Area di lavoro
repo-add-from-hosting-services = Aggiungi da servizi di hosting
repo-close = Chiudi
repo-search-repositories = Cerca repository
repo-clone-with = Clonare con
repo-for-newly-added-repositories = Per i repository appena aggiunti
repo-no-hosting-account-is-connected-connect = Nessun account di hosting è connesso. Connetti GitHub, GitLab, Bitbucket o Azure DevOps nelle Preferenze per elencare i suoi Repository.
repo-loading-repositories = Caricamento dei repository…
repo-no-repositories = Nessun repository.
repo-private = Privato

repo-add-count-repositories =
    { $count ->
        [one] Aggiungi { $count } repository
       *[other] Aggiungi { $count } repository
    }

repo-clone-after-adding = Clona dopo l'aggiunta
repo-open-integrations = Integrazioni aperte
repo-select-at-least-one-repository = Selezionare almeno un repository

repo-added-repositories-to-workspace =
    { $count ->
        [one] Aggiunto { $count } repository allo spazio di lavoro
       *[other] Aggiunti { $count } repository allo spazio di lavoro
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Questo repository è già nell’area di lavoro
       *[other] Questi repository sono già nell’area di lavoro
    }

repo-choose-where-to-clone-the-new = Scegliere dove clonare i nuovi repository
repo-this-workspace-no-longer-exists = Questo workspace non esiste più.
repo-change-workspace-colour = Modificare il colore dell'area di lavoro
repo-workspace-colour = Colore workspace
repo-colour = Colore { $number }
repo-export = Esportazione
repo-save-this-workspace-as-a-file = Salvare questo spazio di lavoro come file da condividere o di cui eseguire il backup
repo-add-a-folder-a-remote-url = Aggiungere una cartella, un URL remoto o un repository ospitato
repo-add-repositories = Aggiungere i repository

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflitto
               *[other] { $count } conflitti
            }
        [changes] { $count } con modifiche
        [behind] { $count } dietro
       *[missing] { $count } repository mancanti
    }

repo-read-branch-and-working-copy-status = Leggere di nuovo lo stato del ramo e della copia di lavoro
repo-refresh = Aggiorna
repo-fetch-every-cloned-repository = Fetch ogni repository clonato
repo-pull-all = Tira tutto
repo-pull-every-cloned-repository = Pull ogni repository clonato
repo-open-all = Apri tutti i menu
repo-open-every-cloned-repository-in-tabs = Apri ogni repository clonato in schede
repo-clone-missing = Clone mancante
repo-clone-the-missing-repositories-that-have = Clona i Repository mancanti che hanno un remote salvato.
repo-this-workspace-has-no-repositories-yet = Questo workspace non ha ancora Repository. Aggiungi una cartella o un URL remoto.
repo-no-repositories-to-show = Nessun repository da mostrare.
repo-no-repositories-match-this-search-or = Nessun repository corrisponde a questa ricerca o filtro.
repo-choose-where-to-clone-the-missing = Scegliere dove clonare i repository mancanti
repo-removed-the-repository-from-the-workspace = Rimosso il Repository dal workspace.
repo-choose-where-to-clone-the-repository = Scegliere dove clonare il repository
repo-choose-the-repository-folder = Scegliere la cartella del repository
repo-export-workspace = Esporta l'area di lavoro
repo-gitcraft-workspace = Workspace GitCraft
repo-could-not-write-the-workspace = Impossibile scrivere l'area di lavoro: { $error }
repo-exported-the-workspace-to = Esportato lo spazio di lavoro a { $file }
repo-choose-a-gitcraft-workspace-file = Scegliere un file di workspace GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Importato { $count } repository in { $name }
       *[other] Importato { $count } repository in { $name }
    }

repo-remote-url = URL remoto
repo-local-folder = Cartella locale
repo-add-a-local-folder-a-remote = Aggiungi una cartella locale, un URL remoto da clonare in seguito o repository già aperti in GitCraft.
repo-browse-hosted-repositories = Sfoglia i repository ospitati…
repo-add = Aggiungi
repo-enter-a-repository-url-or-path = Inserisci un URL o un percorso di repository, senza opzioni di comando
repo-is-not-a-git-repository = { $folder } non è un repository Git
repo-choose-a-folder-enter-a-remote = Scegli una cartella, inserisci un remoto o seleziona un repository
repo-choose-a-repository-to-add = Scegliere un repository da aggiungere
repo-no-missing-repository-has-a-saved = Nessun Repository mancante ha un remote salvato. Usa Trova… per collegare una cartella esistente.
repo-every-repository-in-this-workspace-is = Ogni repository in questo spazio di lavoro è già su questa macchina

repo-cloning-repositories =
    { $count ->
        [one] Clonazione di { $count } repository…
       *[other] Clonazione di { $count } repository…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Clonato { $count } di { $total } Repository, ma l'ambiente di lavoro è cambiato nel frattempo. Clonati: { $locations }
       *[other] Clonati { $count } di { $total } Repository, ma l'ambiente di lavoro è cambiato nel frattempo. Clonati: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Clonato { $count } di { $total } repository
       *[other] Clonato { $count } di { $total } repository
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Clonato { $count } di { $total } repository. { $errors }
       *[other] Clonato { $count } di { $total } repository. { $errors }
    }

repo-has-a-different-origin = { $folder } ha un'origine diversa ({ $remote })
repo-linked = Collegato { $name }
repo-not-cloned = Non clonato
repo-folder-not-found = Pagina non trovata
repo-checking = Controllo…

repo-double-click-to-open =
    { $remote }
    { $path }
    Fare doppio clic per aprire

repo-double-click-to-open-2 =
    { $subtitle }
    Fare doppio clic per aprire

repo-open-repository = Apri repository
repo-fetch-repository = Recupera aggiornamenti dal repository
repo-pull-repository = Esegui pull del repository
repo-open-in-file-manager = Apri nel file manager
repo-remove-from-workspace = Rimuovi dall'area di lavoro
repo-clone-this-repository = Clona questo repository
repo-clone = Clona
repo-use-a-folder-that-already-has = Usa una cartella che ha già questo repository
repo-locate = Trova…
repo-unavailable = Non disponibile
repo-conflicts = Conflitti
repo-clean = Pulito
repo-undo-pick = Annulla Risoluzione
repo-redo-pick = Ripeti Risoluzione
repo-next-unpicked = Blocco non risolto successivo
repo-search-output = Trova in Output
repo-confirm-output-link = Apri questo link dall'output di conflitto nel tuo browser?
