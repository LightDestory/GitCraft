workspaces-failed = Fallito
workspaces-succeeded = Riuscito
workspaces-scan-for-repositories = Scansiona Repository

workspaces-checked-folders =
    { $count ->
        [one] Controllata { $count } cartella
       *[other] Controllate { $count } cartelle
    }

workspaces-close = Chiudi

workspaces-repositories-found =
    { $count ->
        [one] { $count } repository trovato
       *[other] { $count } repository trovati
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } albero di lavoro collegato raggruppato
       *[other] { $count } alberi di lavoro collegati raggruppati
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] Impossibile leggere { $count } cartella
       *[other] Non è stato possibile leggere { $count } cartelle
    }

workspaces-filter-discovered-repositories = Filtrare i repository scoperti
workspaces-select-visible = Seleziona visibile
workspaces-clear-visible = Deseleziona gli elementi visibili
workspaces-selected-count = { $count } selezionati
workspaces-no-git-working-directories-found = Nessuna directory di lavoro Git trovata.
workspaces-no-repositories-match-the-filter = Nessun repository corrisponde al filtro.
workspaces-already-in-favorites = Già nei Preferiti
workspaces-review-discovered-repositories = Rivedere i repository scoperti
workspaces-add-to-favorites = Aggiungi ai preferiti

workspaces-added-to-favorites =
    { $count ->
        [one] Aggiunto { $count } repository ai Preferiti
       *[other] Aggiunti { $count } repository ai Preferiti
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Attenzione: { $count } ramo remoto verrà eliminato. Questa operazione non può essere annullata.
       *[other] Attenzione: { $count } rami remoti saranno cancellati, questa operazione non può essere annullata.
    }

workspaces-older-than-days = Più vecchio di (giorni):
workspaces-merge-status = Stato unione:
workspaces-any = Qualsiasi
workspaces-merged = Unito
workspaces-not-merged = Non unito
workspaces-remote-status = Stato remoto:
workspaces-has-upstream = Ha a monte
workspaces-doesnt-have-upstream = Non ha upstream
workspaces-upstream-gone = Upstream perso
workspaces-compare-patches-against-the-default-branch = Confronta le patch con il ramo predefinito. Patch equivalenti possono avere commit diversi.
workspaces-include-squash-and-rebase-merged-changes = Includere le modifiche squash- e rebase-merged
workspaces-enter-the-age-in-whole-days = Immettere l'età in giorni interi.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } di { $total } filiale idonea
       *[other] { $shown } di { $total } rami idonei
    }

workspaces-select-all-branches = Seleziona tutti i rami

workspaces-show-excluded =
    { $action ->
        [hide] Nascondere esclusi ({ $count })
       *[show] Mostra esclusi ({ $count })
    }

workspaces-default-branch = Ramo predefinito
workspaces-checked-out-at = Passato a { $worktree }
workspaces-loading = Caricamento in corso…
workspaces-no-branches-match-the-current-filters = Nessun ramo corrisponde ai filtri attuali
workspaces-equivalent-patch = Patch equivalente
workspaces-not-merged-2 = non unito
workspaces-upstream-branch-gone = { $upstream } (perso)
workspaces-none = Nessuno
workspaces-upstream = A monte
workspaces-delete-remote-option = Remoto
workspaces-also-delete-remote-branch = Elimina anche il ramo remoto { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Eliminare { $count } ramo
       *[other] Eliminare { $count } rami
    }

workspaces-clean-up-local-branches = Ripulire i rami locali
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Accendere
workspaces-update = Aggiornamento
workspaces-turn-off = Disattiva
workspaces-only-files-matching-these-patterns-stay = Solo i file che corrispondono a questi modelli rimangono nella cartella di lavoro (uno per riga, stile .gitignore), tutto il resto è ancora nel repository.
workspaces-favorites = Preferiti
workspaces-open = Apri
workspaces-recent = Recenti
workspaces-search-repositories = Cerca repository
workspaces-scan-folder = Scansiona Cartella
workspaces-choose-a-folder-to-scan-for = Scegliere una cartella per la ricerca di repository Git
workspaces-read-the-working-copy-and-branch = Leggere di nuovo lo stato della copia di lavoro e del ramo
workspaces-refresh-status = Aggiorna lo stato
workspaces-fetch-all = Recupera tutto
workspaces-fetch-all-repositories = Fetch tutti i repository
workspaces-pull-all = Tira tutto
workspaces-pull-all-repositories = Pull tutti i repository
workspaces-location = Posizione
workspaces-repository = Repository
workspaces-resize-column = Ridimensiona { $title } colonna
workspaces-branch = Ramo
workspaces-remove-all = Rimuovi tutto
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] Apri { $count } repository
       *[other] Apri { $count } repository
    }

workspaces-no-results-found = Nessun risultato trovato
workspaces-none-yet = Nessuno ancora
workspaces-git-operation-running = Operazione Git in esecuzione
workspaces-add-repository-to-favorites = Aggiungi repository ai preferiti
workspaces-remove-repository-from-favorites = Rimuovi repository dai preferiti
workspaces-worktree-of = albero di lavoro di { $repository }
workspaces-fetch-repository = Recupera aggiornamenti dal repository
workspaces-open-in-file-manager = Apri in File Manager
workspaces-pull-repository = Esegui pull del repository
workspaces-remove-repository = Rimuovi repository
workspaces-checked = Verificato alle { $age }
workspaces-checking = Controllo…
workspaces-the-repository-is-unavailable = Il Repository non è disponibile.
workspaces-conflicts = Conflitti
workspaces-clean = Pulito

workspaces-change-count =
    { $count ->
        [one] { $count } cambio
       *[other] { $count } modifiche
    }

workspaces-repository-management = Gestione repository
workspaces-no-repositories-to-fetch = Nessun repository da fetchare
workspaces-no-repositories-to-pull = Nessun repository da pullare
workspaces-wait-for-the-repositories-being-pulled = Attendere che i repository vengano tirati o recuperati per finire
workspaces-wait-for-the-current-repository-operation = Attendere il completamento dell'operazione corrente del repository prima di recuperare o estrarre questa selezione

workspaces-bulk-progress =
    { $action ->
        [pull] Pulling repository ({ $done } di { $total } completati)…
       *[fetch] Recupero dei repository ({ $done } di { $total } completi)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. La cartella non contiene più l'archivio dell'area di lavoro.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pulled { $done } di { $total } repository
                       *[other] Pulled { $done } di { $total } repository
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } di { $total } repository
                       *[other] { $done } di { $total } repository
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pulled { $done } da { $total } repository; { $failed } fallito
                       *[other] Pulled { $done } di { $total } repository; { $failed } fallito
                    }
               *[fetch]
                    { $total ->
                        [one] Fetching { $done } di { $total } repository; { $failed } fallito
                       *[other] Fetching { $done } di { $total } repository; { $failed } fallito
                    }
            }
    }

workspaces-all-repositories = Tutti i repository
workspaces-all-operations = Tutte le operazioni
workspaces-any-result = Qualsiasi risultato
workspaces-copy-summary = Copia del riepilogo
workspaces-copy-the-time-operation-and-result = Copia l'ora, l'operazione e il risultato per ogni voce corrispondente, omettendo i comandi, l'output e i percorsi del repository.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } di { $count } voce
       *[other] { $shown } di { $count } voci
    }

workspaces-no-activity-matches-these-filters = Nessuna attività corrisponde a questi filtri.
workspaces-no-git-activity-yet = Nessuna attività Git ancora.
workspaces-command-duration = Durata del comando
workspaces-command-took-at-least-2-seconds = Il comando ha richiesto almeno 2 secondi
workspaces-open-conflict = Conflitto aperto
workspaces-review-stash = Recensione di Stash
workspaces-activity-log = Registro attività
workspaces-plan-main-window = Finestra principale e Git quotidiano
workspaces-stage-1 = Fase 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Schede, barra degli strumenti, pannelli, grafico di commit · Stage, commit, amend, discard · Rami, tag, stashes · Fetch, pull, push · Annulla / ripeti, ricerca, registro delle attività
workspaces-plan-deeper-graph-and-diffs = Grafico più profondo e diff
workspaces-hunk-inline-split-diffs-line-staging = Diff a hunk / inline / split, staging delle righe, modifica e salva · Storia dei file e blame · Più colonne del grafico, solo / nascondi rami · Confronta commit, carica più storia, diff immagini
workspaces-stage-2 = Fase 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interattivo · Strumento di conflitto di fusione · Riformulare, squash, drop
workspaces-rewriting-history-and-conflicts = Riscrivere storia e conflitti
workspaces-stage-3 = Fase 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remote, worktrees, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · Coda di lavoro con avanzamento
workspaces-repository-management-and-accounts = Gestione e account del repository
workspaces-stage-4 = Fase 4
workspaces-command-palette-built-in-terminal-workspaces = Tavolozza dei comandi · Terminale integrato · Spazi di lavoro, profili, preferenze · Temi
workspaces-productivity = Produttività
workspaces-stage-5 = Fase 5
workspaces-online-services-ai-and-shipping = Servizi online, IA e spedizioni
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull request, problemi, Launchpad · Patch cloud, team · Aiutanti AI, vista Agenti · Programmi di installazione e aggiornamenti
workspaces-stage-6 = Fase 6
workspaces-gitcraft-feature-plan = Piano delle funzionalità di GitCraft
workspaces-plan-done = Fatto
workspaces-plan-in-progress = In corso
workspaces-plan-planned = Pianificato
workspaces-workspace-heading = AREA DI LAVORO
workspaces-repositories-shown = { $shown } di { $total } mostrati
workspaces-workspaces = Aree di lavoro
workspaces-workspace = Area di lavoro
workspaces-deleted-the-workspace = Eliminato il workspace
workspaces-workspaces-heading = Aree di lavoro
workspaces-new-workspace = Nuovo spazio di lavoro
workspaces-import = Importazione
workspaces-editor-workspace-file = File dell'area di lavoro dell'editor…
workspaces-gitcraft-workspace-file = File dell'area di lavoro GitCraft…
workspaces-all-workspaces = ← Tutti gli spazi di lavoro
workspaces-choose-a-code-workspace-file = Scegli un file .code-workspace
workspaces-editor-workspace = Area di lavoro dell'editor
workspaces-created-the-workspace = Creato lo spazio di lavoro { $name }
workspaces-search-workspaces = Cerca workspaces
workspaces-no-workspaces-yet-create-one-to = Non ci sono ancora spazi di lavoro. Crearne uno per raggruppare i repository.
workspaces-no-workspaces-match-this-search = Nessun workspace corrisponde a questa ricerca.

workspaces-repository-count =
    { $count ->
        [one] { $count } repository
       *[other] { $count } repository
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repository · { $missing } mancanti
       *[other] { $count } repository · { $missing } mancanti
    }

workspaces-delete-workspace = Eliminare l'area di lavoro
workspaces-export-workspace = Esporta l'area di lavoro
workspaces-edit-workspace = Modifica spazio di lavoro
workspaces-edit-the-workspace-name-and = Cambia il nome e il colore dello spazio di lavoro
workspaces-save-changes = Salvare le modifiche
workspaces-concurrent-edit = Il profilo o l’elenco delle aree di lavoro è cambiato in un’altra finestra. Controlla l’area di lavoro corrente e riprova.
workspaces-updated-the-workspace = Spazio di lavoro { $name } aggiornato
workspaces-this-workspace = Questo workspace
workspaces-delete-the-workspace = Eliminare l'area di lavoro { $name }?
workspaces-its-repositories-stay-on-disk-only = I suoi repository rimangono sul disco, solo lo spazio di lavoro viene rimosso.
workspaces-cancel = Annulla
workspaces-select-a-workspace-to-see-its = Seleziona un'area di lavoro per visualizzare i relativi repository e le relative azioni.
workspaces-workspace-name = Nome dell'area di lavoro
workspaces-open-or-clone-some-repositories-first = Apri o clona prima alcuni repository, oppure aggiungili dalla dashboard dell'area di lavoro.
workspaces-repositories = Repository
workspaces-clear = Cancella
workspaces-select-all = Seleziona tutto
workspaces-create-workspace = Creare uno spazio di lavoro
