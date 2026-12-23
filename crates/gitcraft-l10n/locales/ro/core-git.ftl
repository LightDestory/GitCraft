core-git-the-branch-commit-or-push-destination = Destinația ramurii, commit sau push-ului a fost schimbată în timp ce se verifica remotul.
core-git-force-push-requires-a-local-branch = Forța de împingere necesită o ramură locală.
core-git-the-current-branch-is-no-longer = Ramura curentă nu mai este disponibilă.
core-git-set-a-single-push-destination-for = Setează o singură destinație push pentru această ramură înainte de un push forțat.
core-git-this-push-mapping-requires-an-explicit = Această mapare push necesită o destinație explicită înainte de force push.
core-git-the-push-destination-could-not-be = Destinația push nu a putut fi rezolvată.
core-git-force-push-requires-a-branch-destination = Forța de împingere necesită o destinație de ramură.
core-git-force-push-requires-one-explicitly-reviewed = Force push necesită o URL de push explicit revizuită.

core-git-enter-a-name =
    { $kind ->
        [branch] Introdu un nume de ramură.
       *[tag] Introdu un nume de etichetă.
    }

core-git-unknown-git-reference-type = Tip de referință Git necunoscut.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Introduceți un nume valid pentru ramură. Git rezervă liniuțele de început și unele caractere.
       *[tag] Introduceți un nume valid de etichetă. Git rezervă liniuțele de început și unele caractere.
    }

core-git-no-local-changes-to-save = Nu există modificări locale de salvat
core-git-there-are-no-changes-to-discard = Nu există modificări de eliminat.
core-git-resolve-the-conflicts-in-working-changes = Rezolvă conflictele în Working Changes. Stash-ul a fost păstrat.
core-git-pulled-successfully-but-reapplying-your-local = A fost tras cu succes, dar reaplicarea modificărilor locale a cauzat conflicte.
core-git-checkout-and-restore-stashed-changes = checkout { $to } și restorează modificările stash-ului
core-git-undo-checkout = Comută la { $to }
core-git-create-branch = Creează sucursală { $name }
core-git-delete-branch = Ştergeţi sucursala { $name }
core-git-undo-rename-branch = Redenumirea { $from } la { $to }
core-git-create-tag = Creează tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = Ștergeți eticheta { $name }
core-git-discard-changes = Aruncă modificările
core-git-undo-history-exceeds-the-storage-limit = Istoricul de anulare depășește limita de stocare.
core-git-undo-history-is-not-a-regular-file = Istoricul de anulare nu este un fișier obișnuit.
core-git-invalid-undo-storage-path = Calea de stocare undo invalidă.
core-git-operation-branch = Ramură
core-git-operation-checkout = Comută
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configurare
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspectează
core-git-operation-merge = Îmbină
core-git-operation-other = Altele
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = La distanță
core-git-operation-repository-setup = Configurarea depozitului
core-git-operation-revert = Revert
core-git-operation-stage = Pregătește
core-git-operation-stash = Stash
core-git-operation-submodule = Submodul
core-git-operation-tag = Etichetă
core-git-operation-undo = Anulează acțiunea
core-git-operation-working-changes = Modificări în curs
core-git-operation-worktree = Arbore de lucru
core-git-save-undo-history = Salvează istoria undo
core-git-cancelled = Anulat
core-git-finish-or-abort-the-current-merge = Finalizează sau abortează îmbinarea, rebase-ul sau replay-ul înainte de stash. Starea de conflict a fost păstrată.
core-git-choose-how-to-handle-your-uncommitted = Alege cum să tratezi modificările neincluse într-un commit înainte de checkout.

core-git-could-not-save-local-changes-in =
    Nu a putut salva modificările locale într-un stash.

    { $message }

core-git-could-not-verify-the-stash-git = Nu s-a putut verifica stash-ul Git creat. Revizuiți Stashes înainte de a comuta.
core-git-your-local-changes-are-saved-in = Modificările locale sunt salvate în stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } nu mai este disponibil. Reîmprospătați depozitul și încercați din nou.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; revizuiește și commită fișierele pregătite
core-git-merged = Fuzionat în { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Cea țintă de checkout nu este disponibilă. Reîmprospătește depozitul și încearcă din nou.
core-git-already-checked-out = Deja verificat { $target }
core-git-changes-before-checking-out = Modificări înainte de check-out { $target }
core-git-checked-out = Verificat { $target }

core-git-local-changes-block-this-checkout =
    Schimbările locale blochează acest checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Ramura la distanță nu mai este disponibilă. Reîmprospătați depozitul și încercați din nou.
core-git-local-branch-does-not-track-create = Ramura locală '{ $local }' nu urmărește '{ $remote_branch }'. Creează o ramură locală cu un nume diferit din commit-ul remot selectat, sau modifică explicit upstream-ul înainte de a face checkout.
core-git-changes-before-checking-out-2 = Modificări înainte de check-out { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Ramura locală s-a schimbat în timpul operației de checkout. Reîmprospătează și încearcă din nou.

core-git-the-local-branch-is-checked-out =
    { $error }

    Sucursala locală { $local } este verificată.

core-git-the-local-branch-changed-during-the = Ramura locală s-a schimbat în timpul derulării înainte. Reîmprospătați și revizuiți starea sa curentă.
core-git-checked-out-and-fast-forwarded-it = Checkout-uit '{ $local }' și l-ai făcut fast-forward la { $remote_branch }
core-git-fast-forwarded-to = Fast-forward-uit '{ $local }' la { $remote_branch }
core-git-undo-fast-forward = Avansează { $branch } prin fast-forward
core-git-checked-out-2 = Verificat { $local }
core-git-is-already-up-to-date-with = { $local } este deja la zi cu { $remote_branch }.
core-git-is-ahead-of = { $local } este înaintea { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } a divergit de la { $remote_branch }. Îmbinați sau rebase pentru a le combina.
core-git-checked-out-3 = Am plecat { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } s-a schimbat în timpul procesului de checkout, astfel încât { $local } nu a fost legat de acesta.
core-git-could-not-be-linked-to = { $message } { $local } nu a putut fi legat de { $remote_branch }: { $detail }
core-git-linked-to = Legat de { $local } la { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Alegeți un părinte al acestei commit-uri de îmbinare (1–{ $count }).
core-git-cherry-picked-commit = Commit Cherry-pickat
core-git-reverted-commit = Commit Revertat
core-git-the-selected-stash-no-longer-exists = Stash-ul selectat nu mai există. Reîmprospătește lista stash-urilor și încearcă din nou.
core-git-staged = Pregătite
core-git-unstaged = Nepregătite
core-git-staged-all-changes = Stagează toate schimbările
core-git-unstaged-all-changes = Unstagează toate schimbările
core-git-the-file-has-no-containing-folder = Fișierul nu are un folder părinte.
core-git-only-regular-files-inside-the-current = Numai fișierele obișnuite din directorul de lucru curent pot fi șterse.
core-git-this-file-is-no-longer-in = Acest fișier nu mai este în fișierele de lucru. Reîmprospătați înainte de a-l șterge.
core-git-could-not-delete = Nu s-a putut sterge { $file }: { $error }
core-git-deleted-from-the-working-directory = Șters { $file } din directorul de lucru
core-git-the-working-changes-no-longer-match = Modificările de lucru nu mai corespund acestei previzualizări. Revizuiți-le din nou înainte de a le elimina.
core-git-restored-discarded-changes = Modificări restaurate respinse
core-git-resolve-and-stage-every-conflicted-file = Rezolvă și pregătește fiecare fișier în conflict înainte de a commita. Commit All nu poate rezolva conflictele automat.
core-git-type-a-commit-summary-first = Tastați mai întâi un rezumat al comiterii
core-git-amend-commit = Modifică ultimul commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Modificarea commit-ului anterior
core-git-committed = Commitat
core-git-the-pull-request-has-an-invalid = Cererea de pull are o sursă de commit invalidă.
core-git-the-pull-request-changed-during-checkout = Cererea de integrare a fost modificată în timpul checkout-ului. Reîmprospătește-o și încearcă din nou.
core-git-checked-out-the-pull-requests-source = A verificat commit-ul sursei solicitării de tragere

core-git-created-branch-but-could-not-check =
    A creat ramura { $name }, dar nu a putut să o verifice.

    { $message }

core-git-created-and-checked-out = Creat și verificat { $name }
core-git-created-branch = Creat sucursala { $name }
core-git-the-local-branch-is-protected-or = Ramura locală este protejată sau nu mai corespunde cu commit-ul fuzionat.
core-git-deleted = Șters { $name }
core-git-the-remote-branch-is-no-longer = Ramura la distanță nu mai este configurată.
core-git-the-remote-branch-name-is-invalid = Numele filialei la distanță este nevalid.
core-git-deleted-2 = Șters { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Ramificația a fost modificată în amonte. Reîmprospătați și încercați din nou.
core-git-the-branchs-upstream-configuration-has-several = Configurația ascendentă a ramurii are mai multe intrări. Remediați-o înainte de a șterge ramura la distanță.
core-git-the-branchs-upstream-isnt-a-remote = Ramificația din amonte nu este o ramură la distanță.
core-git-pushes-to-several-or-no-addresses = { $remote } push-e către mai multe sau nicio adresă. Șterge { $remote_branch } separat.
core-git-could-not-check-s-default-branch = Nu a putut verifica ramura implicită a lui { $remote }, deci nimic nu a fost șters: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } nu raportează o ramură implicită, deci nimic nu a fost șters. Ștergeți { $remote_branch } separat.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } este ramura implicită a remote-ului. Șterge doar { $name }, sau schimbă ramura implicită pe serviciul de găzduire întâi.
core-git-deleted-locally-could-not-delete = Șters { $name } local. Nu s-a putut șterge { $remote_branch }: { $message }
core-git-deleted-and = Șterse { $name } și { $remote_branch }
core-git-renamed-to = Redenumită { $old } până în { $new }
core-git-created-tag = Tag creat { $name }
core-git-deleted-tag = Șterge eticheta { $name }
core-git-choose-a-valid-tag-name = Alege un nume de etichetă valid.
core-git-the-selected-remote-no-longer-exists = Telecomanda selectată nu mai există.
core-git-local-tag-no-longer-exists = Etichetă locală { $name } nu mai există.

core-git-pushed-tag =
    { $action ->
        [delete] Șterge eticheta { $name } din { $remote }
       *[push] Push-ul etichetei { $name } pe { $remote }
    }

core-git-fetched-all-remotes = A fost preluat toate telecomenzile
core-git-check-out-a-local-branch-before = Verificați o sucursală locală înainte de a trage.
core-git-set-an-upstream-branch-before-pulling = Setați o ramură în amonte înainte de tragere.
core-git-pulled-fast-forward-only = Pull-ul (doar fast-forward)
core-git-pulled-rebase = Pullat (rebase)
core-git-pulled = Pullat
core-git-pull-local-branch = pull (ramură locală)
core-git-review-the-branch-and-destination-again = Revizuiți din nou ramura și destinația înainte de a forța o împingere.
core-git-the-branch-commit-push-destination-or = Ramificația, commit-ul, destinația push sau sfatul la distanță s-au schimbat după confirmare.
core-git-pushed-the-reviewed-commit = A împins commit-ul revizuit
core-git-push-is-not-available-when-in = Push nu este disponibil atunci când este într-o stare detașată HEAD
core-git-this-repository-has-no-remote-to = Acest depozit nu are un remot pentru a push-a. Adaugă unul întâi.
core-git-pushed-2 = Push { $branch }
core-git-force-pushed = Forța împinsă { $name }
core-git-local-branch-no-longer-exists = Sucursala locală { $branch } nu mai există.
core-git-choose-a-server-remote-for-this = Alegeți un server la distanță pentru această ramură înainte de a împinge.
core-git-the-branch-upstream-must-point-to = Ramificația din amonte trebuie să indice spre o ramură la distanță.
core-git-the-branch-no-longer-exists = Ramura nu mai există.
core-git-the-branchs-upstream-changed-during-the = Upstream-ul ramurii s-a schimbat în timpul fetch-ului. Încearcă din nou.
core-git-the-branch-or-its-upstream-no = Ramura sau ascendentul ei nu mai există.
core-git-is-up-to-date-with = { $branch } este la curent cu { $ref_name }
core-git-stashed-changes = Modificări salvate în stash
core-git-finish-or-abort-the-current-git = Finalizează sau abortează operațiunea Git curentă înainte de a stash-a un hunk.
core-git-stashed-the-selected-changes = Stashat modificările selectate
core-git-popped-stash = Pop Stash
core-git-applied-stash = Aplicat Stash
core-git-created-from-stash = Creat { $name } din Stash
core-git-resolve-the-unmerged-files-before-deleting = Rezolvați fișierele neîmbinate înainte de a șterge stash.
core-git-deleted-stash = Șters Stash
core-git-choose-a-soft-mixed-or-hard = Alege o resetare soft, mixtă sau hard.
core-git-reset-branch = Resetează ramura
core-git-rebase-onto = Rebase pe { $ref_name }
core-git-rebased-onto = Rebased pe { $ref_name }
core-git-the-git-operation-changed-review-the = Operațiunea Git s-a schimbat. Revizuiți starea curentă înainte de a întrerupe.
core-git-merge-aborted = Îmbină anulat
core-git-unsupported-recovery-command = Comandă de recuperare nevalidă.
core-git-git-operation-updated = Operația Git a fost actualizată
core-git-rebase-aborted = Rebase anulat
core-git-rebase-paused-amend-or-split-the = Modifică sau scindează confirmarea, apoi alege Continuă rebase-ul.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase continuat
core-git-skipped-commit = Săsătorit commit
core-git-remote-refs-changed = Referințele la distanță au fost schimbate
core-git-reset-the-current-bisect-before-starting = Resetați bisecția curentă înainte de a începe alta.
core-git-no-bisect-is-in-progress = Nu există nici o bisecție în curs.
core-git-finish-the-current-git-operation-and = Termină operația Git curentă și comite sau stashează modificările urmărite mai întâi.
core-git-choose-a-commit-for-this-bisect = Alege un commit pentru acest pas bisect
core-git-git-could-not-resolve-the-selected = Git nu a putut rezolva commit-ul selectat.
core-git-choose-a-known-good-ancestor-of = Alegeți un strămoș cunoscut-bun al commitului rău.
core-git-the-first-bad-commit-is-known = Primul commit greșit este cunoscut. Resetați acest bisect pentru a termina.
core-git-unknown-bisect-action = Acțiune necunoscută de bisect.
core-git-bisect-reset = Resetare bisect
core-git-bisect-updated = Bisect a fost actualizat
core-git-repository-maintenance-completed = Mentenanța depozitului a fost finalizată
core-git-commit-graph-updated = Commite grafic actualizat
core-git-choose-a-supported-maintenance-task = Alegeți o activitate de întreținere acceptată.
core-git-choose-an-existing-remote = Alege o telecomandă existentă.
core-git-this-fetch-option-is-no-longer = Această opțiune de fetch nu mai este disponibilă pentru remotul selectat.
core-git-fetched-repository-history = Fetchat istoria depozitului
core-git-fetched = Fetch de la { $remote } finalizat: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } sucursală actualizată
                [few] { $count } sucursale actualizate
               *[other] { $count } de sucursale actualizate
            }
        [added]
            { $count ->
                [one] { $count } ramură adăugată
                [few] { $count } ramuri adăugate
               *[other] { $count } de sucursale adăugate
            }
       *[deleted]
            { $count ->
                [one] { $count } ramură ștearsă
                [few] { $count } ramuri șterse
               *[other] { $count } de sucursale șterse
            }
    }

core-git-fetched-remote-branches-already-up-to = Fetched { $remote }: ramuri la distanță deja la zi
core-git-fetched-2 = Fetchat { $remote }
core-git-remote-updated = Remote actualizat
core-git-removed-remote = Eliminat telecomanda { $name }
core-git-worktree-created-at = Creat worktree la { $path }
core-git-worktree-locked = Worktree blocat
core-git-worktree-unlocked = Worktree deblocat
core-git-submodule-added = Submodul adăugat
core-git-submodules-updated = Submodule actualizate
core-git-updated-the-submodule-url = Actualizat URL-ul submodulului
core-git-the-submodule-has-local-work-commit = Submodul are în lucru local. Commit, stash sau salvează-l înainte de a-l elimina.
core-git-the-submodule-folder-contains-local-files = Folderul submodule conține fișiere locale. Backup-urile înainte de a-l elimina.
core-git-removed-submodule = Eliminat submodulul { $path }
core-git-its-upstream-changed = { $branch } (a fost modificată în amonte)

core-git-deleted-branches =
    { $count ->
        [one] Șters { $count } ramură
        [few] Șters { $count } ramuri
       *[other] Șters { $count } de sucursale
    }

core-git-could-not-delete-2 = Nu s-a putut sterge: { $failed }
core-git-opening-in-the-diff-tool = Deschiderea { $file } în instrumentul diff
core-git-opening-in-the-merge-tool = Deschidere { $file } în instrumentul de îmbinare
core-git-the-branch-changed-while-recompose-was = Ramificația s-a schimbat în timp ce Recompunerea era deschisă. Revizuiți din nou modificările.
core-git-the-staged-files-changed-while-recompose = Fișierele pregătite au fost modificate în timp ce Recompose era deschis. Revizuiește din nou modificările.
core-git-the-proposed-commits-no-longer-cover = Commit-urile propuse nu mai acoperesc fișierele de recompozit.
core-git-partially-composed-commits = Commituri parțial compuse
core-git-commit-of-completed-commits-remain-and = Commiterea { $number } din { $total }: { $message }. Comitetele finalizate rămân și pot fi anulate.
core-git-the-recomposed-tree-differs-from-the = Copacul recompus diferă de original

core-git-composed-commits =
    { $count ->
        [one] { $count } commit compus
        [few] { $count } commit-uri compuse
       *[other] { $count } de commit-uri compuse
    }

core-git-created-commits =
    { $count ->
        [one] Creat { $count } commit
        [few] A creat { $count } commit-uri
       *[other] A creat { $count } de commit-uri
    }

core-git-stash-the-selected-rename-by-itself = Stashat redenumirea selectată singură.
core-git-discard-the-selected-rename-by-itself = Elimină redenumirea selectată de la sine.
core-git-stashed-rename-to = Stashat redenumire la { $destination }
core-git-stashed-1-file = Stashat 1 fișier
core-git-cannot-stash-changes-one-of-the = Nu se poate stashă modificările - unul dintre fișiere nu are modificări pentru a fi stashat.

core-git-stashed-files =
    { $count ->
        [one] Stashat { $count } fișier
        [few] Stashat { $count } fișiere
       *[other] Stashat { $count } fișiere
    }

core-git-commit-or-unstage-your-staged-changes = Commită sau nepregătește modificările tale pregătite înainte de a aplica un fișier stashat.
core-git-stash-or-commit-the-current-changes = Stashă sau Commită modificările curente din { $path } înainte de a aplica versiunea sa stashată.
core-git-took-from-the-stash = Am luat { $path } din stash
core-git-that-change-could-not-be-found = Această modificare nu a putut fi găsită în commit.
core-git-could-not-revert-the-hunk-has = Nu a putut reveni la bucată: { $error } ({ $file } s-a schimbat de la acea comitere)
core-git-revert-hunk-in = Revenirea lui Hunk în { $file }
core-git-reverted-the-change-in-it-is = Revertizat modificarea în { $file }; aceasta este acum o modificare necomitetată
core-git-the-hunk-could-not-be-reverted = Piesa nu a putut fi inversată deoarece { $file } s-a schimbat de atunci: { $error }
core-git-patch-applied = Patch aplicat
core-git-git-lfs-enabled-for-this-repository = Git LFS activat pentru acest depozit
core-git-lfs-now-tracks = LFS urmărește acum { $pattern }
core-git-lfs-no-longer-tracks = LFS nu mai urmărește { $pattern }
core-git-lfs-files-downloaded = Fișiere LFS descărcate
core-git-download-lfs-object = Descărcați obiectul LFS
core-git-lfs-object-downloaded-to-the-local = Obiect LFS descărcat în cache-ul local
core-git-restore-lfs-file = Restaurarea fișierului LFS
core-git-restored-the-lfs-working-file = Restaurarea fișierului de lucru LFS
core-git-cache-cleanup-requires-a-remote-that = Curățarea cache-ului necesită o telecomandă care acceptă verificarea loturilor Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Cache-ul LFS a fost modificat. Previzualizați curățarea din nou înainte de tăiere.
core-git-git-lfs-cache-cleaned-up = Cache Git LFS curățat
core-git-locked = { $path } blocat
core-git-unlocked = Deblocat { $path } de ori
core-git-added-to-gitignore = Adăugat { $pattern } la .gitignore
core-git-sparse-checkout-updated = Sparse checkout actualizat
core-git-sparse-checkout-turned-off = Sparse checkout dezactivat
core-git-gitflow-has-been-initialized = Gitflow a fost inițializat

core-git-started =
    { $kind ->
        [feature] Caracteristică pornită '{ $name }'
        [release] Lansarea a început '{ $name }'
       *[hotfix] A început hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = O ramură sau o etichetă modificată după revizuire. Deschideți din nou previzualizarea finală Gitflow.

core-git-finished =
    { $kind ->
        [feature] Funcționalitate '{ $name }' finalizată
        [release] Lansare '{ $name }' finalizată
       *[hotfix] Hotfix '{ $name }' finalizat
    }

core-git-choose-a-commit-on-the-checked = Alege un commit din ramura verificată pentru a corecta.
core-git-finish-the-current-git-operation-before = Terminați operația Git curentă înainte de a crea un commit de remediere.
core-git-fixup-commit = commit de corectare
core-git-created-fixup-commit-from-staged-changes = Creat fixup commit din fișierele pregătite
core-git-the-branch-tip-or-base-changed = Ramura, tip sau bază a schimbat după ce a fost pregătit acest plan. Deschideți din nou planificatorul și revizuiți istoricul actual.
core-git-interactive-rebase = Rebase interactivă
core-git-rebase-complete = Rebase finalizat
core-git-the-rebase-paused-check-conflicts-or = Rebase-ul s-a oprit. Verifică conflictele sau jurnalul activității Git, apoi continuă, sări sau abortează rebase-ul.
core-git-the-cherry-pick-target-changed-review = Ținta cherry-pick s-a schimbat. Revizuiți din nou commit-urile selectate.
core-git-interactive-cherry-pick = cherry-pick interactiv
core-git-cherry-pick-complete = Cherry pick complet
core-git-choose-the-files-to-restore = Alegeți fișierele de restaurat.
core-git-none-of-these-files-exist-in = Niciunul dintre aceste fișiere nu există în acel commit.
core-git-the-changes-were-kept-in-stashes = Modificările au fost păstrate în Stash-uri. Nu s-a putut salva backup-ul de restaurare.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Restaurat { $count } fișier din { $commit }
        [few] Restaurat { $count } fișiere de la { $commit }
       *[other] Restaurat { $count } de fișiere de la { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Alegeți conținutul conflictului curent sau venitor.
core-git-is-no-longer-an-unresolved-file = { $path } nu mai este un fișier nerezolvat. Reîmprospătați modificările sale mai întâi.
core-git-could-not-back-up = Nu s-a putut face backup-ul { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Nu s-a putut restaura { $path }: { $error }. Conținutul original este păstrat la { $recovery }

core-git-took-current = Am luat curentul
core-git-took-incoming = Am luat intrările
core-git-marked-resolved = Marcat rezolvat
core-git-marked-conflicted = Marcat conflict
core-git-conflict-content-cannot-be-decoded = Conținutul conflictului conține date nedecodabile. Alegeți codificarea depozitului sau convertiți explicit ieșirea revizuită în UTF-8.
core-git-saved-and-resolved = Salvate și rezolvate { $file }
core-git-the-branch-or-target-no-longer = Ramura sau ținta nu mai există. Reîmprospătați depozitul și încercați din nou.
core-git-fast-forwarded-to-2 = Fast-forward-uit { $ref_name } la { $target }
core-git-open-the-worktree-that-has-checked = Deschide arborul de lucru care are { $ref_name } checkoutat înainte de a face fast-forward.
core-git-cannot-be-fast-forwarded-to = { $ref_name } nu poate fi rapid-forward la { $target }.
core-git-upstream-removed = În amonte eliminat
core-git-now-tracks = { $branch } acum urmărește { $upstream }
core-git-stash-message-updated = Mesajul stash actualizat
core-git-remote-added = A fost adăugată telecomanda

core-git-undo-discard =
    { $what ->
        [lines] Discardă linii în { $file }
       *[hunk] Discardă hunk în { $file }
    }

core-git-select-commits-to-cherry-pick = Selectează commituri pentru cherry-pick.
core-git-this-selection-includes-a-merge-commit = Această selecție include o commit de îmbinare. Cherry-pick-o individual pentru a alege părintele său principal.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry-pickat { $count } commit
        [few] Cherry-pickat { $count } commituri
       *[other] Cherry-pickat { $count } commituri
    }

core-git-auto-fetch-timed-out-fetch-manually = Fetch automat a expirat. Faceți Fetch manual pentru a reîncerca.
core-git-auto-fetch-failed-fetch-manually-for = Fetch automat a eșuat. Faceți Fetch manual pentru mai multe informații.
core-git-removed-stale-worktree-registration = Eliminat înregistrarea worktree veche.
core-git-this-worktree-is-no-longer-stale = Acest arbore de lucru nu mai este vechi sau link-ul Git a fost schimbat. Reîmprospătește și revizuiește din nou eliminarea.
core-git-worktree-removed = Worktree eliminat.
core-git-this-worktree-or-its-branch-changed = Acest arbore de lucru sau ramura sa a fost modificată. Reîmprospătește și revizuiește din nou eliminarea.
core-git-the-branchs-upstream-changed-refresh-and-2 = Ramificația ascendentă s-a schimbat. Reîmprospătați și revizuiți din nou ștergerea.
core-git-could-not-delete-3 = { $message } Imposibil de șters { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } șters local. Nu s-a putut șterge ramura remotă: { $detail }
core-git-deleted-4 = { $message } Șters { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Schimbările nerezolvate încă necesită atenţie în Schimbări de lucru.
core-git-working-tree-is-clean = { $operation }. Arborele de lucru este curat.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Revizuiește Modificările în curs. Rămân { $staged_count } elemente pregătite și { $unstaged_count } elemente nepregătite.
core-git-refresh-working-changes-to-verify-what = { $operation }. Reîmprospătați Schimbările de lucru pentru a verifica ce rămâne.
core-git-stash-git-saved-the-local-tracked = Stash · Git a salvat temporar modificările urmărite locale.
core-git-pull-integration-stopped-on-conflicts = Trage · Integrarea a fost oprită pe conflicte.
core-git-pull-the-command-stopped-see-the = Pull · Comanda s-a oprit. Vezi ieșirea Git de mai jos.
core-git-pull-the-branch-tip-stayed-the = Trage · Vârful ramurii a rămas același.
core-git-pull-updated-the-checked-out-branch = Pull · Actualizat ramura verificată.
core-git-reapply-git-hit-conflicts-and-kept = · Git a lovit conflicte și a păstrat o copie în Stashes.
core-git-reapply-git-hit-conflicts-look-in = Reaplicare · Git a lovit conflicte. Uită-te în Stashes pentru copia păstrată.
core-git-reapply-git-restored-the-local-changes = Reaplicare · Git a restaurat modificările locale.
core-git-reapply-git-did-not-report-a = · Git nu a raportat o restaurare finalizată.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit sau nepregăti modificările tale pregătite înainte de a restaura acest nume stash.
core-git-resolve-the-existing-conflicts-before-restoring = Rezolva conflictele existente înainte de a restaura o altă stash.
core-git-the-stash-list-changed-select-the = Lista Stash-urilor s-a schimbat. Selectează din nou stash-ul înainte de a-l restaura.
core-git-git-could-not-restore-the-original = { $success }. Git nu a putut restabili starea inițială de staging.
core-git-cannot-discard-changes-while-is-in = Nu se pot elimina modificările în timp ce „{ $path }” este în uz. Închideți programul care îl utilizează, apoi încercați din nou.

core-git-git-saved-a-backup-in-stashes =
    Git a salvat o copie de rezervă în Stashes înainte de curățare a eșuat. Unele modificări pot fi deja eliminate.
    { $message }

core-git-discarded-changes-a-backup-is-available = Modificările eliminate. O copie de rezervă este disponibilă în Acțiuni.
core-git-discarded-changes-the-backup-was-kept = Modificări descartate. Backup-ul a fost menținut în Stash-uri.
core-git-return-to-the-original-branch-and = Depozitul s-a schimbat. Revino la ramura și la commitul inițial înainte de a anula sau a reface această acțiune.
core-git-this-branch-or-its-settings-changed = Această ramură sau setările sale au fost modificate după Undo; refuzăm ștergerea ei.
core-git-the-deleted-branch-or-its-settings = Ramura ștearsă sau setările sale au fost recreate extern. Refuzul de a le suprascrie.
core-git-the-renamed-branch-moved-or-no = Ramura redenumită a fost mutată sau nu mai există.
core-git-this-branch-has-changed-since-the = Această ramură s-a schimbat de la acțiunea înregistrată; refuzând să șteargă noile sale commit-uri.
core-git-return-to-the-created-branch-before = Returnați-vă la ramura creată înainte de a anula crearea acesteia.
core-git-return-to-the-original-checkout-before = Reveniți la checkout-ul original înainte de a reface crearea ramurii.
core-git-return-to-the-branch-and-commit = Întoarce-te la ramura și commit-ul unde a fost efectuată această resetare înainte de a o anula sau reface.
core-git-stash-or-commit-your-changes-before = Stash sau commit modificările tale înainte de a anula sau reface un hard reset.
core-git-the-working-tree-changed-after-undo = Arborele de lucru s-a schimbat după anulare. Aruncați din nou fișierele dorite în loc să refaceți această acțiune.
core-git-check-out-another-branch-before-undoing = Verifică o altă ramură înainte de a anula sau reface această derulare rapidă.
core-git-the-branch-moved-after-this-fast = Ramura s-a mutat după acest fast-forward; refuzând să anuleze sau să refacă.
core-git-the-checkout-stash-is-no-longer = Stash-ul de checkout nu mai este în Stash-uri.
core-git-could-not-find-the-checkout-stash = Nu s-a putut găsi stash-ul de checkout: { $error }
core-git-the-working-tree-has-changes-or = Arborul de lucru are modificări sau nu poate fi verificat. Stash-ul a fost menținut.
core-git-could-not-restore-the-checkout-stash = Nu s-a putut restaura stash-ul de checkout. A fost păstrat. { $message }
core-git-restored-the-stashed-changes = Restaurat modificările stash-ului.
core-git-restored-the-stashed-changes-review-stashes = Am restaurat modificările stash-uite. Vizualizați Stash-urile pentru copia salvată.
core-git-nothing-to-undo = Nimic de anulat
core-git-undo-successful = Anulează cu succes: { $label }
core-git-undo-failed = Anulare Eșuată: { $message }
core-git-nothing-to-redo = Nu mai există nimic de refăcut
core-git-redo-successful = Refacere cu succes: { $label }
core-git-redo-failed = Reîncercare Eșuată: { $message }
core-git-cannot-safely-verify-a-non-utf = Nu se poate verifica în siguranță un nume de fișier non-UTF-8 pentru Redo.
core-git-saved-tag-target-invalid = Ţinta etichetei salvate nu este validă. Etichetă nu a fost modificată.
core-git-persistent-undo-unavailable = Nu s-a putut încărca persistentul Undo la { $path }: { $error }. Fișierele existente sunt păstrate. Remediați stocarea și reporniți GitCraft înainte de a salva istoricul.
core-git-show-whitespace-changes-to-change-parts = Afișați toate modificările de spațiu pentru a stage, discarda, stash-ul sau a anula o parte a acestui diff.
core-git-select-paths-first = Selectați cel puțin un fișier.
core-git-resolution-saved-not-staged = { $file } a fost salvat în arborul de lucru, dar GitCraft nu a putut stage rezolvarea. Vizualizați fișierul de lucru și indexul. { $message }
core-git-keep-one-commit = Păstrează cel puțin un commit când rescrii întreaga ramură.
core-git-empty-pick = Nu au mai rămas modificări de înregistrat pentru acest cherry-pick. Alege „Sări peste Commit” pentru a merge mai departe.
core-git-revert-side = Anularea modificărilor din { $subject }
core-git-pick-paused = Operația cherry-pick este întreruptă. Rezolvă conflictele și continuă sau omite acest commit.
core-git-stash-path-collision = Mută sau redenumește { $file } înainte de a restaura acest stash. Un fișier neurmărit din stash ar suprascrie o cale existentă.
core-git-discard-needs-history = GitCraft are nevoie de un commit inițial pentru a crea o copie de rezervă a fișierelor înainte de a renunța la modificări. Creează mai întâi un commit.
core-git-push-reset-upstreams = Această ramură are mai multe ramuri în amonte. Elimină configurația actuală, setează o singură ramură în amonte și încearcă din nou să trimiți modificările.
core-git-pull-upstream-gone = Lipsește ramura din amonte { $upstream }. Preia actualizările ramurilor la distanță sau folosește Setează în amonte pentru a alege alta.
