repo-base-version = Versiune de bază
repo-common-ancestor = Strămoș comun
repo-copy-base-version = Copiază versiunea de bază
repo-the-base-file-is-empty = Fișierul de bază este gol.
repo-review-this-encoding-before-saving = Revizuiți această codificare înainte de salvare
repo-some-original-bytes-could-not-be = Unii octeți originali nu au putut fi decodați. Alegeți codificarea corectă a depozitului pentru a-i păstra. Conversia acestei ieșiri în UTF-8 salvează textul afișat și poate înlocui octeți necodificabili.
repo-convert-output-to-utf-8 = Convertește ieșirea în UTF-8
repo-saved-conflict-markers-remain-to-resolve = Salvat { $file }; marcatorii de conflict rămân de rezolvat
repo-save-this-file-as-utf-8 = Salvează acest fișier ca UTF-8?
repo-the-current-encoding-cannot-preserve-all = Codarea curentă nu poate păstra toate caracterele. Fișierul original nu este modificat. Convertește în UTF-8 cu marcă de ordinul octetului?
repo-save-as-utf-8 = Salvare ca UTF-8
repo-loading-conflict = Conflict de încărcare…
repo-keep-deletion = Păstrați ștergerea
repo-keep-modified-file = Păstrați fișierul modificat
repo-take-current = Folosește versiunea curentă ({ $branch })
repo-take-incoming = Folosește versiunea primită ({ $branch })
repo-keep-current = Păstrează versiunea curentă
repo-keep-incoming = Păstrează versiunea primită
repo-previous-conflict = Conflictul anterior
repo-next-conflict = Următorul conflict
repo-conflict-of = Conflict { $current } din { $total }
repo-next-unresolved-file = Următorul fișier nerezolvat
repo-hide-base = Ascunde baza
repo-show-base = Arată baza
repo-inspect-the-common-ancestor-from-gits = Inspectați strămoșul comun din indexul de conflict al Git
repo-no-base-added-on-both-sides = Fără bază · Adăugat pe ambele părți
repo-no-base-version = Nici o versiune de bază
repo-base-preview-unavailable-for-binary-conflicts = Previzualizarea de bază indisponibilă pentru conflictele binare

repo-files-left =
    { $count ->
        [one] { $count } fișier rămas
        [few] { $count } fișiere rămase
       *[other] { $count } fișiere rămase
    }

repo-deleted-in-modified-in = Șters în { $deleted }, modificat în { $modified }.
repo-this-is-a-binary-file-so = Acesta este un fișier binar, deci liniile sale nu pot fi îmbinate aici. Alege „Folosește versiunea curentă” sau „Folosește versiunea primită” pentru a indica versiunea de păstrat.
repo-this-file-has-no-conflict-markers = Acest fișier nu are marcatori de conflicte. Alegeți ce versiune să păstrați sau marcați-o ca rezolvată din lista de fișiere.
repo-take-all = Ia-le pe toate
repo-no-lines-on-this-side = (nici o linie pe această parte)
repo-take-this-line = Ia această linie
repo-conflict-markers-remain = Rămân marcatori ai conflictului

repo-conflicts-left =
    { $count ->
        [one] { $count } conflict rămas
        [few] { $count } conflicte rămase
       *[other] { $count } conflicte rămase
    }

repo-edited-by-hand = Editat manual
repo-all-conflicts-decided = Toate conflictele au fost rezolvate
repo-output = Ieșire
repo-create-conflict-chunks = Creați bucăți de conflict
repo-save-output = Salvare ieșire
repo-type-in-the-output-directly = Tastați direct în ieșire
repo-auto-resolve-with-ai = Rezolvare automată cu AI
repo-resolving = Rezolvare…
repo-ask-the-ai-preferences-ai-to = Cereți AI ({ core-ai-settings }) să fuzioneze ambele părți; verificați rezultatul înainte de a salva

repo-ai-confidence =
    { $confidence ->
        [high] Încredere mare
        [medium] Încredere medie
       *[low] Încredere scăzută
    }

repo-the-conflict-or-your-output-changed = Conflictul sau ieșirea s-au schimbat. Sugestia IA depășită nu a fost aplicată.
repo-the-output-was-being-saved-so = Ieșirea era salvată, așa că sugestia AI nu a fost aplicată. Ceră din nou odată ce salvarea se termină.
repo-the-update-is-installing-so-the-ai = GitCraft instalează o actualizare, astfel încât sugestia AI nu a fost aplicată.
repo-ai-suggestion-is-in-the-output = Sugestia AI este în ieșire - revizuiți-o, apoi salvați ieșirea
repo-file-history = Istoricul de fișiere
repo-close-esc = Închidere (Esc)
repo-apply-gits-blame-ignore-lists-including = Aplicați listele de ignorare a vina lui Git, inclusiv .git-blame-ignore-revs atunci când sunt prezente
repo-ignore-revisions = Ignoră reviziile
repo-blame = Blame
repo-history = Istoric
repo-could-not-load-file-history = Nu s-a putut încărca istoricul fișierelor: { $error }
repo-retry = Reîncercare
repo-loading-history = Istoricul de încărcare…
repo-no-commits-touch-this-file = Nici o commitare nu atinge acest fișier.
repo-working-folder-current = Dosar de lucru (current)
repo-copied-from = Copiat de la
repo-renamed-from = Redenumit de la
repo-path-then = Calea apoi: { $path }
repo-double-click-to-view-on-the = Dublu-click pentru a vizualiza pe grafic

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Dublu-click pentru a vizualiza pe grafic

repo-load-older-history = Încarcă istoricul mai vechi
repo-loading-older-history = Se încarcă istoricul mai vechi…
repo-retry-older-history = Reîncercați istoricul mai vechi
repo-view-on-graph = Afișare pe grafic
repo-loading-blame = Încărcare blame…
repo-loading-file-history = Încărcarea istoricului fișierelor…
repo-select-a-revision-from-this-files = Selectează o revizuire din istoricul încărcat al acestui fișier pentru a vedea blame-ul său.
repo-this-commit-is-outside-the-loaded = Acest commit este în afara graficului încărcat sau a filtrelor sale curente. Istoricul fișierelor este încă deschis.
repo-loading = Se încarcă…
repo-this-file-exceeds-the-preview-limit = Acest fișier depășește limita de previzualizare. Deschideți-l într-un editor extern pentru a-l inspecta.
repo-binary-file = Fișier binar

repo-blame-line-count =
    { $count ->
        [one] { $count } linie
        [few] { $count } linii
       *[other] { $count } de linii
    }

repo-copy-file-text = Copierea textului fișierului
repo-you = Tu...
repo-blame-uncommitted = Necomitet

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Click pentru a vizualiza pe grafic

repo-not-committed-yet = Nu este încă angajat
repo-blame-revision-actions = Acțiuni revizuire blame
repo-view-previous-revision = Vizualizarea versiunii anterioare
repo-no-previous-revision = Nicio revizuire anterioară
repo-view-originating-commit = Vezi commit-ul originar
repo-copy-commit-sha = Copiază commitul SHA
repo-detached = Detașat { $sha }
repo-no-remote = Fără remote
repo-last-fetch-failed = Ultima fetch a eșuat
repo-auto-fetch-off = Preluare automată dezactivată
repo-fetch-pending = Preluare în așteptare
repo-fetch-overdue = Preluare întârziată
repo-fetched-recently = Fetchat recent
repo-local-work = Arbore de lucru local
repo-reviews = Recenzii
repo-open-a-repository-to-see-its = Deschide un Depozit pentru a vedea modificările active, arborii de lucru și starea Fetch.
repo-open-a-repository = Deschide un Depozit
repo-filter-repositories-or-branches = Filtrează depozite sau ramuri
repo-no-open-repositories-match-this-filter = Nu există depozite deschise care se potrivesc acestui filtru.
repo-open-a-git-repository = Deschide un depozit Git
repo-merge-in-progress = Îmbinare în curs
repo-rebase-in-progress = Rebase în curs de desfășurare
repo-cherry-pick-in-progress = Cherry-pick în curs de desfășurare
repo-revert-in-progress = Revert în curs
repo-git-operation-in-progress = Operațiune Git în curs
repo-repository-unavailable = Depozit indisponibil
repo-repository-unavailable-showing-last-known-detail = Depozitul indisponibil. Afișarea ultimelor detalii cunoscute.
repo-working-tree-clean = Arbore de lucru curat
repo-staged-and-unstaged = Pregătite { $staged } · Nepregătite { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } worktree legat
        [few] { $count } worktrees legate
       *[other] { $count } worktrees legate
    }

repo-last-successful-fetch = Ultima fetch reușită { $time }
repo-repository-details-pending = Detalii Depozit în așteptare
repo-open-working-changes = Deschideți modificările de lucru
repo-open-working-changes-for = Deschideți schimbările de lucru pentru { $repository }
repo-there-are-no-commits-to-rebase = Nu există commit-uri pentru rebase.
repo-some-selected-commits-are-no-longer = Unele commit-uri selectate nu mai sunt în grafic. Selectați-le din nou.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick un commit de îmbinare individual pentru a alege părintele cu care să îl compare.
repo-no-commits-to-review = Nu există commituri de revizuit
repo-and-more = Și { $count } mai multe.

repo-merge-commits-excluded =
    Commit-urile de îmbinare necesită un cherry-pick individual pentru a alege un părinte. Revizuiește celelalte commit-uri selectate?

    Exclus din plan
    { $names }

repo-review-commits =
    { $count ->
        [one] Revizuiește { $count } Commit
        [few] Revizuiește { $count } Commits
       *[other] Revizuiește { $count } Commits
    }

repo-review-selected-commits = Revizuirea commit-urilor selectate

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Renumitirea modifică ID-ul acestui Commit. Revizuiește mesajul înainte de salvare. Poți anula acest lucru cu { app-undo }.
        [one] Renumirea schimbă ID-ul acestui Commit și ID-urile a { $newer } commit mai nou. Revizuiește mesajul înainte de salvare. Poți anula cu { app-undo }.
        [few] Renumirea schimbă ID-ul acestui Commit și ID-urile a { $newer } commits mai nou. Revizuiește mesajul înainte de salvare. Poți anula cu { app-undo }.
       *[other] Renumirea schimbă ID-ul acestui Commit și ID-urile a { $newer } de commits mai nou. Revizuiește mesajul înainte de salvare. Poți anula cu { app-undo }.
    }

repo-commit-message-first-line-is-the = Mesaj de commit (prima linie este rezumatul)
repo-rename-commit = Renumerează commit

repo-drop-commits-confirm =
    { $count ->
        [one] Sigur vrei să renunți la { $count } commit?
        [few] Sigur vrei să renunți la { $count } commit-uri?
       *[other] Sigur vrei să renunți la { $count } de commit-uri?
    }

repo-pick-commits-next-to-each-other = Alege commituri alăturate din ramura activă pentru a le combina într-un singur commit.
repo-pick-commits-next-to-each-other-2 = Alege commit-uri adiacente pentru a le squash.
repo-there-is-no-older-commit-to = Nu există nici un commit mai vechi în care să se facă squash.
repo-pick = Alege
repo-reword = Reword
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Editare
repo-drop = Elimină commitul
repo-interactive-cherry-pick = Cherry Pick Interactiv
repo-interactive-rebase = Rebase interactivă

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry Pick { $count } commit pe { $onto }
        [few] Cherry Pick { $count } commits pe { $onto }
       *[other] Cherry-pick { $count } de commit-uri pe { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Rearanjarea { $count } commit pe { $onto }
        [few] Rearanjarea a { $count } commit-uri pe { $onto }
       *[other] Rearanjarea a { $count } de commit-uri pe { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing { $count } commit pe începutul istoricului
        [few] Rebasing { $count } commits pe începutul istoricului
       *[other] Rebasing { $count } de commits pe începutul istoricului
    }

repo-cancel-esc = Anulează (Esc)
repo-newest-at-the-top-drag-rows = Cele mai noi în partea de sus. Glisați rândurile sau utilizați Ctrl+↑ ↓ pentru a reordona. Squash combină mesajele, Fixup păstrează mesajul anterior, iar Edit se oprește pentru modificări.
repo-skip-checks-that-git-allows-rewording = Săriți verificările pe care Git le permite să le ocolească
repo-move-down-ctrl = Mutați în jos (Ctrl+↓)
repo-move-up-ctrl = Mișcă-te în sus (Ctrl+↑)
repo-finish-editing-the-message-first = Terminați mai întâi editarea mesajului
repo-run-after-this-commit = Rulați după această commit
repo-optional-shell-command = Comanda shell opțională
repo-run = Rulează { $command }
repo-update-message = Mesaj de actualizare
repo-cancel = Anulează
repo-start-cherry-pick = Începe Cherry Pick
repo-start-rebase = Începe rebase
repo-cancel-cherry-pick = Anulează Cherry Pick
repo-cancel-rebase = Anulează Rebase
repo-reset = Resetează
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } din { $total } commit păstrat
        [few] { $kept } din { $total } commit-uri păstrate
       *[other] { $kept } din { $total } commit-uri păstrate
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } din { $total } commit păstrat · primul commit va fi ales deoarece nu are niciun commit anterior cu care să se combine
        [few] { $kept } din { $total } commit-uri păstrate · primul commit va fi ales deoarece nu are niciun commit anterior cu care să se combine
       *[other] { $kept } din { $total } commit-uri păstrate · primul commit va fi ales deoarece nu are niciun commit anterior cu care să se combine
    }

repo-failed-at = { $name } a eșuat la { $time }.
repo-last-succeeded-at = { $name } a reușit ultima dată în { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Preia tot
repo-no-matching-fetch-recorded-in-this = Nu s-a înregistrat un fetch corespunzător în această sesiune GitCraft.
repo-create-branch = Creează o ramură
repo-rename-branch = Renumerează ramură
repo-delete-branch = Ștergeți o ramură
repo-checkout = Comută
repo-set-upstream = Setați în amonte
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Îmbină
repo-abort-merge = Abortează îmbinarea
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Aplicați stash
repo-create-branch-from-stash = Creează ramură din stash
repo-discard-changes = Dispune modificări
repo-delete-file = Șterge fișierul
repo-download-lfs-object = Descărcați obiectul LFS
repo-restore-lfs-working-file = Restaurați fișierul de lucru LFS
repo-update-submodule-url = Actualizați URL-ul submodulului
repo-git-operation = Operațiunea Git
repo-staging = Staging…
repo-staging-all-changes = Staging toate modificările…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Unstage toate modificările…
repo-updating = Actualizare…
repo-fetching = Fetch…
repo-fetching-history = Fetchare istoric…
repo-pulling = Pull…
repo-pushing = Push…
repo-pushing-tag = Push tag…
repo-deleting-remote-tag = Șterge tag remot…
repo-committing = Commit…
repo-checking-out = Checkout…
repo-checking-out-remote-branch = Check-out din sucursala la distanță…
repo-merging = Îmbină…
repo-rebasing = Rebasing…
repo-downloading-lfs-object = Descărcarea obiectului LFS…
repo-restoring-lfs-working-file = Restaurarea fișierului de lucru LFS…
repo-stashing = Stash…
repo-working = Lucru…
repo-the-repository-read-stopped-unexpectedly = Citirea depozitului s-a oprit în mod neașteptat.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft a încetat să primească evenimente de schimbare a fișierelor din sistem, astfel încât modificările efectuate în afara acestuia nu pot fi afișate până când nu reîmprospătați: { $error }
repo-changes-made-outside-gitcraft-wont-show = Modificările făcute în afara GitCraft nu vor apărea până când nu reîmprospătați: { $error }
repo-the-repository-is-no-longer-open = Depozitul nu mai este deschis.
repo-choose-what-to-do-with-your = Alege ce să faci cu modificările tale necommit înainte de a verifica { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Aplică modificările: transferă editările compatibile și menține fișierele pregătite pregătite.

repo-checkout-stash-and-commit =
    { "" }

    Stash: salvează modificările pregătite, nepregătite și neînregistrate într-un stash numit.

    Commit-ul primul: rămâi pe ramura curentă și deschide panoul de Commit.

repo-checkout-discard-details =
    { "" }

    Aruncați: ștergeți modificările necommise după confirmare.

repo-local-changes-block-checkout = Modificări locale blocează checkout-ul
repo-switch-with-uncommitted-changes = Comutare cu modificări necommise?
repo-bring-changes = Adaugă modificări
repo-stash-and-continue = Stash și continuă
repo-stash-and-switch = Stash și comută
repo-commit-first = Commiteți mai întâi
repo-discard-and-switch = Discardă și schimbă
repo-discard-changes-and-switch = Să renunți la modificări și să comuți?
repo-staged-unstaged-and-untracked-changes-will = Modificările pregătite, nepregătite și neînregistrate vor fi aruncate înainte de a checkout { $target }. GitCraft păstrează o backup de recuperare.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integrează modificările din upstream-ul configurat și poate solicita să stochezi întâi modificările locale.

repo-the-remote-branch-has-commits-you =
    Ramura la distanță are commit-uri pe care tu nu le ai. Fetch { $remote } pentru a revizui ultimele referințe.{ $pull }

    Force Push trimite { $branch } la { $remote }/{ $destination }, înlocuind sfatul de la distanță revizuit, iar Git refuză actualizarea dacă sfatul se schimbă din nou.

repo-push-rejected = Push respins
repo-fetch-remote = Fetch la distanță
repo-force-push = Forțează push
repo-no-remote-to-push-to = Nu există un remote pentru push
repo-this-repository-has-no-remote-to = Acest Depozit nu are un remote pentru a push-a. Doriți să adăugați unul? Conectați o URL existentă sau creați un depozit pe un cont de găzduire conectat.
repo-add-remote = Adaugă depozit la distanță
repo-update-push-destination = Actualizați destinația push
repo-the-remote-or-push-destination-needs = Destinația remotă sau de push necesită o revizuire nouă. Fetch-uiește remote-urile, verifică destinația și commit-urile sale cele mai recente, apoi reîncearcă Push pentru a revizui starea nouă. Pull-ul te poate ghida prin stashing temporar al modificărilor locale dacă acestea blochează integrarea.
repo-fetch-remotes = Fetch Remote
repo-remote-rejected-the-push = Telecomanda a respins împingerea

repo-review-the-servers-reason-and-use =
    Examinați motivul serverului și utilizați o destinație permisă sau rezolvați cerința specificată înainte de a încerca din nou.

    { $details }

repo-open-terminal = Deschide terminalul
repo-local-changes-block-the-pull = Modificările locale blochează pull-ul
repo-stash-and-pull = Stash și Pull
repo-ssh-found-a-different-key-than = SSH a găsit o cheie diferită de cea salvată pentru această gazdă. Cereți administratorului serverului să confirme noua amprentă. Odată verificată, actualizați intrarea gazdei în fișierul dvs. SSH known_hosts și încercați din nou comanda Git.
repo-ssh-could-not-verify-the-servers = SSH nu a putut verifica identitatea serverului. Verificați amprenta așteptată cu gazda sau administratorul serverului. Reîncercați comanda Git într-un terminal și acceptați cheia numai dacă amprenta afișată se potrivește.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Amprenta raportata de SSH: { $fingerprint }

repo-ssh-host-key-changed = Cheia gazdei SSH a fost schimbată
repo-ssh-host-key-needs-verification = Cheia gazdei SSH necesită verificare

repo-working-in-repositories =
    { $count ->
        [one] Lucru în { $count } depozit…
        [few] Lucru în { $count } depozite…
       *[other] Lucru în { $count } de depozite…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Eliminat { $count } .orig fișier de rezervă
        [few] Eliminat { $count } .orig fișiere de rezervă
       *[other] Eliminat { $count } .orig fișiere de rezervă
    }

repo-squash-merge-into = Squash fuzionează { $branch } în { $into }
repo-all = Toate
repo-changes = Modificări
repo-behind = În urmă
repo-missing = Lipsește
repo-workspace = Spațiu de lucru
repo-add-from-hosting-services = Adăugați de la servicii de găzduire
repo-close = Închide
repo-search-repositories = Caută depozite
repo-clone-with = Clonează cu
repo-for-newly-added-repositories = Pentru depozitele nou adăugate
repo-no-hosting-account-is-connected-connect = Nu este conectat un cont de găzduire. Conectați GitHub, GitLab, Bitbucket sau Azure DevOps în Preferințe pentru a lista depozitele sale.
repo-loading-repositories = Încărcare depozite…
repo-no-repositories = Nu există depozite.
repo-private = Privat

repo-add-count-repositories =
    { $count ->
        [one] Adaugă { $count } depozit
        [few] Adaugă { $count } depozite
       *[other] Adaugă { $count } de depozite
    }

repo-clone-after-adding = Clona după adăugare
repo-open-integrations = Integrari deschise
repo-select-at-least-one-repository = Selectați cel puțin un depozit

repo-added-repositories-to-workspace =
    { $count ->
        [one] A fost adăugat { $count } depozit în spațiul de lucru
        [few] A fost adăugat { $count } depozite în spațiul de lucru
       *[other] Au fost adăugate { $count } de depozite în spațiul de lucru
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Acest depozit este deja în spațiul de lucru
        [few] Aceste depozite sunt deja în spațiul de lucru
       *[other] Aceste depozite sunt deja în spațiul de lucru
    }

repo-choose-where-to-clone-the-new = Alegeți unde să clonați noile depozite
repo-this-workspace-no-longer-exists = Acest spațiu de lucru nu mai există.
repo-change-workspace-colour = Schimbarea culorii spațiului de lucru
repo-workspace-colour = Culoarea spațiului de lucru
repo-colour = Culoare { $number }
repo-export = Export
repo-save-this-workspace-as-a-file = Salvați acest spațiu de lucru ca fișier pentru a partaja sau a face backup
repo-add-a-folder-a-remote-url = Adăugarea unui folder, a unui URL la distanță sau a unui depozit găzduit
repo-add-repositories = Adăugați depozite

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflict
                [few] { $count } conflicte
               *[other] { $count } de conflicte
            }
        [changes] { $count } cu modificări
        [behind] { $count } în urmă
       *[missing] { $count } lipsă
    }

repo-read-branch-and-working-copy-status = Citește din nou starea ramurii și a copiei de lucru
repo-refresh = Reîmprospătează
repo-fetch-every-cloned-repository = Fetch fiecare depozit clonat
repo-pull-all = Pull toate
repo-pull-every-cloned-repository = Pull fiecare depozit clonat
repo-open-all = Deschide toate
repo-open-every-cloned-repository-in-tabs = Deschideți fiecare depozit clonat în file
repo-clone-missing = Clona lipsește
repo-clone-the-missing-repositories-that-have = Clonează depozitele lipsă care au un remote salvat
repo-this-workspace-has-no-repositories-yet = Acest spațiu de lucru nu are încă depozite. Adăugați un folder sau un URL de remote.
repo-no-repositories-to-show = Nu există depozite să afișez.
repo-no-repositories-match-this-search-or = Nu se potrivesc depozite cu această căutare sau filtr.
repo-choose-where-to-clone-the-missing = Alegeți unde să clonați depozitele lipsă
repo-removed-the-repository-from-the-workspace = A fost eliminat depozitul din spațiul de lucru
repo-choose-where-to-clone-the-repository = Alegeți unde să clonați depozitul
repo-choose-the-repository-folder = Alegeți folderul depozitului
repo-export-workspace = Exportarea spațiului de lucru
repo-gitcraft-workspace = Spațiu de lucru GitCraft
repo-could-not-write-the-workspace = Nu s-a putut scrie spațiul de lucru: { $error }
repo-exported-the-workspace-to = A exportat spațiul de lucru la { $file }
repo-choose-a-gitcraft-workspace-file = Alege un fișier de spațiu de lucru GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Importat { $count } depozit în { $name }
        [few] Importat { $count } depozite în { $name }
       *[other] Importat { $count } de depozite în { $name }
    }

repo-remote-url = URL la distanță
repo-local-folder = Folder local
repo-add-a-local-folder-a-remote = Adăugați un folder local, un URL la distanță pentru a clona mai târziu sau depozite deja deschise în GitCraft.
repo-browse-hosted-repositories = Răsfoiește depozite găzduite…
repo-add = Adaugă
repo-enter-a-repository-url-or-path = Introduceți un URL sau o cale a depozitului, fără opțiuni de comandă
repo-is-not-a-git-repository = { $folder } nu este un depozit Git
repo-choose-a-folder-enter-a-remote = Alegeți un folder, introduceți o locație la distanță sau selectați un depozit
repo-choose-a-repository-to-add = Alegeți un depozit de adăugat
repo-no-missing-repository-has-a-saved = Niciun depozit lipsă nu are un remote salvat. Folosiți Localizează... pentru a lega un folder existent.
repo-every-repository-in-this-workspace-is = Fiecare depozit din acest spațiu de lucru este deja pe această mașină

repo-cloning-repositories =
    { $count ->
        [one] Clonarea depozitului { $count }…
        [few] Clonarea a { $count } depozite…
       *[other] Clonarea a { $count } de depozite…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Clonat { $count } din { $total } depozite, dar spațiul de lucru s-a schimbat în timp. Clonări: { $locations }
        [few] Clonat { $count } din { $total } depozite, dar spațiul de lucru s-a schimbat în timp. Clonări: { $locations }
       *[other] Clonat { $count } din { $total } depozite, dar spațiul de lucru s-a schimbat în timp. Clonări: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Clonatoare { $count } din { $total } Depozite
        [few] Clonatoare { $count } din { $total } Depozite
       *[other] Clonatoare { $count } din { $total } Depozite
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Clonatoare { $count } din { $total } Depozit. { $errors }
        [few] Clonatoare { $count } din { $total } Depozite. { $errors }
       *[other] Clonatoare { $count } din { $total } Depozite. { $errors }
    }

repo-has-a-different-origin = { $folder } are o altă origine ({ $remote })
repo-linked = { $name } legat
repo-not-cloned = Nu este clonat
repo-folder-not-found = Folderul nu a fost găsit
repo-checking = Verificare…

repo-double-click-to-open =
    { $remote }
    { $path }
    Dublu-clic pentru a deschide

repo-double-click-to-open-2 =
    { $subtitle }
    Dublu-clic pentru a deschide

repo-open-repository = Deschide depozitul
repo-fetch-repository = Fetch depozit
repo-pull-repository = Pull depozit
repo-open-in-file-manager = Deschide în managerul de fișiere
repo-remove-from-workspace = Eliminați din spațiul de lucru
repo-clone-this-repository = Clonează acest depozit
repo-clone = Clonează
repo-use-a-folder-that-already-has = Folosește un folder care are deja acest depozit
repo-locate = Localizează…
repo-unavailable = Indisponibil
repo-conflicts = Conflicte
repo-clean = Curat
repo-undo-pick = Anulează Rezoluție
repo-redo-pick = Refă rezolvarea conflictului
repo-next-unpicked = Următorul bloc nerezolvat
repo-search-output = Găsește în Output
repo-confirm-output-link = Deschideți acest link din ieșirea de conflict în browserul dvs.?
