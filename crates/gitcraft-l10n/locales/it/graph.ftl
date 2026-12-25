graph-filter-branches-and-tags = Filtra rami e tag
graph-no-matching-branches-or-tags = Nessun ramo o tag corrispondente.
graph-check-out = Esegui checkout
graph-check-out-detached = Check Out Indipendente
graph-check-out-2 = Esegui checkout di { $name }
graph-preset-name = Nome Preset
graph-save-graph-preset = Salvare il preset del grafico
graph-save-preset = Salva Preset
graph-a-graph-preset-already-uses-that = Un preset grafico utilizza già quel nome.
graph-the-checked-out-commit-is-outside = Il commit checked-out è al di fuori della cronologia caricata.
graph-go-to-checked-out-commit = Vai a Checked-out Commit

graph-column-width =
    { $column ->
        [refs] Larghezza colonna Ramo / Tag
        [graph] Larghezza colonna Graph
        [message] Larghezza colonna Descrizione Commit
        [author] Larghezza colonna Autore
        [date] Larghezza colonna Data / Ora Commit
        [sha] Larghezza colonna Sha
       *[changes] Larghezza colonna Modifiche
    }

graph-drag-or-use-the-left-and = Trascinare o usare i tasti freccia sinistra e destra per ridimensionare. Fare doppio clic o premere CANC per reimpostare.
graph-column-branch-tag = RAMO / TAG
graph-go-to-the-pinned-branch = Vai al ramo bloccato
graph-column-commit-message = Messaggio di commit
graph-column-settings = Impostazioni della colonna
graph-columns = Colonne
graph-author = Autore
graph-branch-tag = Ramo / Tag
graph-changes = Modifiche
graph-commit-date-time = Data/ora di commit
graph-commit-description = Descrizione del commit
graph-graph = Grafico
graph-sha = Sha
graph-reset-column-widths = Reset delle larghezze delle colonne
graph-reset-columns-to-default-layout = Ripristina colonne layout predefinito
graph-reset-columns-to-compact-layout = Ripristina colonne layout compatto
graph-customize-this-repository = Personalizza questo repository
graph-smart-branch-visibility-2 = Visibilità intelligente dei rami
graph-save-current-layout = Salvare il layout corrente…
graph-use-profile-defaults = Utilizzare i profili predefiniti
graph-repository-graph-presets = Preset del grafico del repository
graph-lazy-load-commits = Lazy Load commit nel grafico
graph-show-commit-description-in-graph = Mostra la descrizione del commit nel grafico
graph-hidden-branches-tags = Rami nascosti / Tag
graph-show = Mostra { $name }
graph-show-all = Mostra tutti
graph-column-author = Autore
graph-column-commit-date-time = Data/ora di commit
graph-column-sha = SHA
graph-column-changes = Modifiche
graph-clear-filters = Cancella i filtri
graph-edit = Modifica
graph-committer-dates-through-utc = Date del commit dal { $from } al { $through } UTC
graph-committer-date-from-utc = Data di commit da { $from } UTC
graph-committer-date-through-utc = Data committente tramite { $through } UTC
graph-filtered-history = Cronologia filtrata
graph-filtered-history-2 = Storia filtrata· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } ramo: { $names }
       *[other] Solo { $count } rami visibili: { $names }
    }

graph-stop-soloing = Mostra di nuovo tutti i rami
graph-first-bad-commit = Primo bad commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect in corso · { $count } segnati · testing { $sha }
graph-reset-bisect = Termina bisezione
graph-no-commits-yet-make-the-first = Non ci sono ancora commit — fai il primo a destra.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Impossibile caricare la cronologia.
graph-load-more-commits = Carica più commit
graph-loading-more-commits = Caricamento di più commit…
graph-browse-branches-and-tags-on-this = Sfoglia i rami e i tag su questo commit
graph-search-branches-and-tags-on-this = Cerca rami e tag su questo commit
graph-remote-branch = Filiale remota: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } modifica non committata nel worktree a { $path }. Clicca per aprirla.
       *[other] { $count } modifiche non committate nel worktree a { $path }. Clicca per aprirla.
    }

graph-file-count = { $count } file
graph-search-commits-by-message-author-or = Cerca commit per messaggio, autore o sha
graph-previous-shift-enter = Precedente (Shift+Enter)
graph-next-enter = Avanti (Invio)
graph-close-esc = Chiudere (Esc)
graph-history-filters = Filtri della storia

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } partita caricata
               *[other] { $count } partite caricate
            }
       *[all]
            { $count ->
                [one] { $count } partita
               *[other] { $count } partite giocate
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } di { $count } partite caricate
       *[all] { $position } di { $count } risultati
    }

graph-searching-older-commits = Cercare vecchi commit…
graph-search-older-commits = Cerca vecchi commit
graph-could-not-load-older-commits = Impossibile caricare commit più vecchi

graph-pull-request =
    { "" }
    Richiesta di pull #{ $number }

graph-tag = Tag
graph-remote-branch-2 = Filiale remota
graph-current-branch = Branche corrente
graph-local-branch = Filiale locale
graph-upstream-is-missing-locally-fetch-with = L'{ $upstream } upstream è mancante localmente. Fetch con pruning o imposta un nuovo upstream.
graph-no-upstream-branch-configured = Nessun ramo upstream configurato.
graph-up-to-date-with-upstream = Aggiornato con il riferimento locale per { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit avanti rispetto al riferimento locale per { $upstream }.
       *[other] { $count } commit avanti rispetto al riferimento locale per { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit dietro il ref locale per { $upstream }.
       *[other] { $count } commit dietro il ref locale per { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } avanti e { $behind } dietro il ref locale per { $upstream }.
graph-merging-into = Fusione di { $incoming } in { $current }
graph-rebasing-onto = Riassegnazione { $incoming } su { $current }
graph-merge-in-progress = Merge in corso
graph-rebase-in-progress = Rebase in corso

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick in corso
        [reverting] Revert in corso
        [applying-mailbox] Import patch in corso
       *[other] Operazione Git in corso
    }

graph-with-merge-conflicts = { $status } — rilevati conflitti di fusione
graph-abort-merge = Annulla fusione

graph-abort-operation =
    { $operation ->
        [cherry-pick] Annulla Cherry-pick
        [revert] Annulla Revert
        [am] Annulla Import patch
       *[other] Annulla Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Continua Cherry-pick
        [revert] Continua Revert
        [am] Continua Import patch
       *[other] Continua Rebase
    }

graph-recovery = Recupero
graph-skip-commit = Salta il commit
graph-git-could-not-verify-the-merge = Git non è stato in grado di verificare l'unione. Aggiorna il repository e riprova.
graph-git-could-not-verify-the-operation = Git non è stato in grado di verificare l'operazione. Aggiorna il repository e riprova.
graph-git-will-try-to-restore-the = Git cercherà di ripristinare l'indice e l'albero di lavoro da prima dell'unione, quindi controlla le modifiche di lavoro dopo, specialmente se l'unione è iniziata con modifiche locali.
graph-git-will-return-the-branch-to = Git riporterà il ramo alla sua tipologia pre-rebase, ma le modifiche fatte durante il rebase possono andare perse. Controlla Working Changes in seguito per eventuali autostash riapplicati.
graph-git-will-stop-this-operation-and = Git interromperà questa operazione e tenterà di ripristinare lo stato iniziale, ma le risoluzioni dei conflitti effettuate durante l'operazione potrebbero andare perse.
graph-the-git-operation-changed-review-the = L'operazione Git è cambiata. Rivedi lo stato corrente prima di interrompere.
