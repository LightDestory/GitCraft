core-git-the-branch-commit-or-push-destination = Gren-, commit- eller push-destinationen ändrades medan fjärrkontrollen kontrollerades.
core-git-force-push-requires-a-local-branch = Force push kräver en lokal gren.
core-git-the-current-branch-is-no-longer = Den aktuella grenen är inte längre tillgänglig.
core-git-set-a-single-push-destination-for = Ställ in en enda push-destination för den här grenen innan du tvingar en push.
core-git-this-push-mapping-requires-an-explicit = Denna push-mappning kräver en explicit destination innan force push.
core-git-the-push-destination-could-not-be = Det gick inte att lösa push-målet.
core-git-force-push-requires-a-branch-destination = Tvinga push kräver en gren destination.
core-git-force-push-requires-one-explicitly-reviewed = Tvinga push kräver en explicit granskad push-URL.

core-git-enter-a-name =
    { $kind ->
        [branch] Ange ett filialnamn.
       *[tag] Ange ett taggnamn.
    }

core-git-unknown-git-reference-type = Okänd Git-referenstyp.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Ange ett giltigt grennamn. Git reserverar inledande bindestreck och vissa tecken.
       *[tag] Ange ett giltigt taggnamn. Git reserverar inledande bindestreck och vissa tecken.
    }

core-git-no-local-changes-to-save = Inga lokala ändringar att spara
core-git-there-are-no-changes-to-discard = Det finns inga ändringar att kasta bort.
core-git-resolve-the-conflicts-in-working-changes = Lös konflikterna i Arbetsändringar. Stashet har behållits.
core-git-pulled-successfully-but-reapplying-your-local = Hämtades framgångsrikt, men att återanvända dina lokala ändringar orsakade konflikter.
core-git-checkout-and-restore-stashed-changes = checkout { $to } och återställ lagrade ändringar
core-git-undo-checkout = Till kassan { $to }
core-git-create-branch = skapa gren { $name }
core-git-delete-branch = ta bort gren { $name }
core-git-undo-rename-branch = byta namn på { $from } till { $to }
core-git-create-tag = skapa tagg { $name }
core-git-undo-reset = återställ
core-git-delete-tag = ta bort tagg { $name }
core-git-discard-changes = Kasta bort ändringar
core-git-undo-history-exceeds-the-storage-limit = Ångra historiken överskrider lagringsgränsen.
core-git-undo-history-is-not-a-regular-file = Ångra historik är inte en vanlig fil.
core-git-invalid-undo-storage-path = Ogiltig lagringsväg för undo.
core-git-operation-branch = Gren
core-git-operation-checkout = Checka ut
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Incheckning
core-git-operation-configuration = Konfiguration
core-git-operation-fetch = Hämta
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspektera
core-git-operation-merge = Slå ihop
core-git-operation-other = Övrigt
core-git-operation-patch = Patch
core-git-operation-pull = Hämta och integrera
core-git-operation-push = Skicka
core-git-operation-rebase = Rebase
core-git-operation-remote = Fjärrarkiv
core-git-operation-repository-setup = Repository-inställning
core-git-operation-revert = Revertera
core-git-operation-stage = Förbered
core-git-operation-stash = Lägg undan
core-git-operation-submodule = Undermodul
core-git-operation-tag = Tagg
core-git-operation-undo = Ångra
core-git-operation-working-changes = Arbetsändringar
core-git-operation-worktree = Arbetsträd
core-git-save-undo-history = Spara ångra historik
core-git-cancelled = Avbruten
core-git-finish-or-abort-the-current-merge = Slutför eller avbryt den aktuella merge, rebase eller replay innan stashing. Dess konfliktstatus har behållits.
core-git-choose-how-to-handle-your-uncommitted = Välj hur du vill hantera dina ej bekräftade ändringar innan du går till kassan.

core-git-could-not-save-local-changes-in =
    Det gick inte att spara lokala ändringar i en stash.

    { $message }

core-git-could-not-verify-the-stash-git = Kunde inte verifiera Stashet Git skapade. Granska Stashes innan du byter.
core-git-your-local-changes-are-saved-in = Dina lokala ändringar sparas i stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } är inte längre tillgänglig. Uppdatera lagringsplatsen och försök igen.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; granska och commit de förberedda ändringarna
core-git-merged = Slå ihop { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Utcheckningsmålet är otillgängligt. Uppdatera arkivet och försök igen.
core-git-already-checked-out = Redan utcheckat { $target }
core-git-changes-before-checking-out = Ändringar innan du checkar ut { $target }
core-git-checked-out = Utcheckat { $target }

core-git-local-changes-block-this-checkout =
    Lokala ändringar blockerar denna utcheckning.

    { $message }

core-git-that-remote-branch-is-no-longer = Den fjärrgrenen är inte längre tillgänglig. Uppdatera förrådet och försök igen.
core-git-local-branch-does-not-track-create = Lokal gren '{ $local }' följer inte '{ $remote_branch }'. Skapa en lokal gren med ett annat namn från den valda fjärr-incheckningen, eller ändra dess upstream explicit innan du checkar ut den.
core-git-changes-before-checking-out-2 = Ändringar innan du checkar ut { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Den lokala filialen ändrades under betalningen. Uppdatera och försök igen.

core-git-the-local-branch-is-checked-out =
    { $error }

    Den lokala grenen { $local } är incheckad.

core-git-the-local-branch-changed-during-the = Den lokala grenen ändrades under snabbspolningen. Uppdatera och granska dess nuvarande tillstånd.
core-git-checked-out-and-fast-forwarded-it = Checkat ut { $local } och fast-forwardat till { $remote_branch }
core-git-fast-forwarded-to = Fast-forwardat { $local } till { $remote_branch }
core-git-undo-fast-forward = snabbspolning framåt { $branch }
core-git-checked-out-2 = Utcheckat { $local }
core-git-is-already-up-to-date-with = { $local } är redan uppdaterad med { $remote_branch }.
core-git-is-ahead-of = { $local } är före { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } har divergerat från { $remote_branch }. Slå ihop eller rebase för att kombinera dem.
core-git-checked-out-3 = Utcheckning { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } ändrades under utcheckningen, så { $local } var inte länkad till den, checka ut den igen för att länka den.
core-git-could-not-be-linked-to = { $message } { $local } kunde inte länkas till { $remote_branch }: { $detail }
core-git-linked-to = Länkad { $local } till { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Välj en överordnad commit för denna merge-commit (1–{ $count }).
core-git-cherry-picked-commit = Cherry plockade commit
core-git-reverted-commit = Återställd incheckning
core-git-the-selected-stash-no-longer-exists = Den valda lägg undan existerar inte längre. Uppdatera lägg undanlistan och försök igen.
core-git-staged = Förberedda
core-git-unstaged = Oförberedda
core-git-staged-all-changes = Förberedde alla ändringar
core-git-unstaged-all-changes = Oförberedde alla ändringar
core-git-the-file-has-no-containing-folder = Filen har ingen innehållande mapp.
core-git-only-regular-files-inside-the-current = Endast vanliga filer i den aktuella arbetskatalogen kan raderas.
core-git-this-file-is-no-longer-in = Den här filen finns inte längre i de aktiva ändringarna. Uppdatera innan du raderar den.
core-git-could-not-delete = Kunde inte ta bort { $file }: { $error }
core-git-deleted-from-the-working-directory = Raderat { $file } från arbetskatalogen
core-git-the-working-changes-no-longer-match = De aktuella ändringarna stämmer inte längre överens med den här förhandsgranskningen. Granska dem igen innan du kastar dem.
core-git-restored-discarded-changes = Återställda bortkastade ändringar
core-git-resolve-and-stage-every-conflicted-file = Lös och förbered alla konflikterade filer innan du incheckar. Commit All kan inte lösa konflikter automatiskt.
core-git-type-a-commit-summary-first = Skriv en commit-sammanfattning först
core-git-amend-commit = Ändra incheckning
core-git-undo-commit = incheckning
core-git-amended-previous-commit = Ändrad föregående commit
core-git-committed = Incheckad
core-git-the-pull-request-has-an-invalid = Pull-begäran har en ogiltig källbekräftelse.
core-git-the-pull-request-changed-during-checkout = Pull-begäran ändrades under utcheckningen. Uppdatera den och försök igen.
core-git-checked-out-the-pull-requests-source = Incheckade pull requestens källincheckning

core-git-created-branch-but-could-not-check =
    Skapades gren { $name }, men kunde inte checka ut den.

    { $message }

core-git-created-and-checked-out = Skapad och utcheckad { $name }
core-git-created-branch = Skapad gren { $name }
core-git-the-local-branch-is-protected-or = Den lokala grenen är skyddad eller matchar inte längre den sammanslagna commiten.
core-git-deleted = Borttagen { $name }
core-git-the-remote-branch-is-no-longer = Fjärrförgreningen är inte längre konfigurerad.
core-git-the-remote-branch-name-is-invalid = Namnet på fjärrförgreningen är ogiltigt.
core-git-deleted-2 = Borttagen { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Uppströmsgrenen har ändrats. Uppdatera och försök igen.
core-git-the-branchs-upstream-configuration-has-several = Grenens uppströmskonfiguration har flera poster. Rätta till det innan du tar bort fjärrgrenen.
core-git-the-branchs-upstream-isnt-a-remote = Grenens uppströms är inte en fjärrgren.
core-git-pushes-to-several-or-no-addresses = { $remote } skickar till flera eller inga adresser. Ta bort { $remote_branch } separat.
core-git-could-not-check-s-default-branch = Kunde inte kontrollera { $remote }: s standardgren, så ingenting togs bort: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } rapporterar inte en standardgren, så ingenting togs bort. Ta bort { $remote_branch } separat.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } är fjärrserverns standardgren. Radera endast { $name }, eller ändra standardgrenen på värdservicen först.
core-git-deleted-locally-could-not-delete = { $name } raderas lokalt. Kunde inte ta bort { $remote_branch }: { $message }
core-git-deleted-and = Strykt { $name } och { $remote_branch }
core-git-renamed-to = Namnändrad från { $old } till { $new }
core-git-created-tag = Skapad tagg { $name }
core-git-deleted-tag = Borttagen tagg { $name }
core-git-choose-a-valid-tag-name = Välj ett giltigt taggnamn.
core-git-the-selected-remote-no-longer-exists = Den valda fjärrkontrollen finns inte längre.
core-git-local-tag-no-longer-exists = Lokal tagg { $name } finns inte längre.

core-git-pushed-tag =
    { $action ->
        [delete] Borttagen tagg { $name } från { $remote }
       *[push] Tryckta taggar { $name } till { $remote }
    }

core-git-fetched-all-remotes = Hämtat alla fjärrkontroller
core-git-check-out-a-local-branch-before = Kolla in en lokal gren innan du drar.
core-git-set-an-upstream-branch-before-pulling = Ställ in en uppströms gren innan du drar.
core-git-pulled-fast-forward-only = Hämtad (fast-forward endast)
core-git-pulled-rebase = Hämtad och integrerad (rebase)
core-git-pulled = Hämtad
core-git-pull-local-branch = pull (lokal gren)
core-git-review-the-branch-and-destination-again = Granska grenen och destinationen igen innan du tvingar en push.
core-git-the-branch-commit-push-destination-or = Grenen, incheckningen, push-destinationen eller fjärrspetsen har ändrats efter bekräftelse. Granska push igen.
core-git-pushed-the-reviewed-commit = Pushade den granskade commiten
core-git-push-is-not-available-when-in = Push är inte tillgängligt när det är i ett frikopplat HEAD-tillstånd
core-git-this-repository-has-no-remote-to = Detta arkiv har ingen fjärr att skicka till. Lägg till en först.
core-git-pushed-2 = Skickat { $branch }
core-git-force-pushed = Tvingat skickat { $name }
core-git-local-branch-no-longer-exists = Lokal gren { $branch } existerar inte längre.
core-git-choose-a-server-remote-for-this = Välj en fjärrserver för denna gren innan du skickar.
core-git-the-branch-upstream-must-point-to = Grenen uppströms måste peka på en fjärrgren.
core-git-the-branch-no-longer-exists = Grenen existerar inte längre.
core-git-the-branchs-upstream-changed-during-the = Grenens upstream ändrades under hämtningen. Försök igen.
core-git-the-branch-or-its-upstream-no = Grenen eller dess uppströmsgren existerar inte längre.
core-git-is-up-to-date-with = { $branch } är uppdaterad med { $ref_name }
core-git-stashed-changes = Undanlagda ändringar
core-git-finish-or-abort-the-current-git = Slutför eller avbryt den aktuella Git-operationen innan du lägger undan en hunk.
core-git-stashed-the-selected-changes = Läggt undan de valda ändringarna
core-git-popped-stash = Ta upp läggd undan
core-git-applied-stash = Applicerad stash
core-git-created-from-stash = Skapad { $name } från stash
core-git-resolve-the-unmerged-files-before-deleting = Lös de ointegrerade filerna innan du tar bort lägg undan.
core-git-deleted-stash = Borttagen stash
core-git-choose-a-soft-mixed-or-hard = Välj en mjuk, blandad eller hård återställning.
core-git-reset-branch = Återställ gren
core-git-rebase-onto = Rebase till { $ref_name }
core-git-rebased-onto = Rebase till { $ref_name }
core-git-the-git-operation-changed-review-the = Git-åtgärden ändrades. Granska det aktuella läget innan du avbryter.
core-git-merge-aborted = Slå ihop avbruten
core-git-unsupported-recovery-command = Återställningskommando som inte stöds.
core-git-git-operation-updated = Git-operation uppdaterad
core-git-rebase-aborted = Rebase avbruten
core-git-rebase-paused-amend-or-split-the = Rebase pausad. Ändra eller dela upp incheckningen, sedan välj Fortsätt Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase fortsatte
core-git-skipped-commit = Hoppad incheckning
core-git-remote-refs-changed = Fjärrrefs ändrades
core-git-reset-the-current-bisect-before-starting = Återställ den aktuella bisektionen innan du startar en ny.
core-git-no-bisect-is-in-progress = Inget bisect pågår.
core-git-finish-the-current-git-operation-and = Slutför den aktuella Git-operationen och inchecka eller lägg undan spårade ändringar först.
core-git-choose-a-commit-for-this-bisect = Välj en commit för detta steg.
core-git-git-could-not-resolve-the-selected = Git kunde inte lösa den valda commiten.
core-git-choose-a-known-good-ancestor-of = Välj en känd god förfader till den dåliga commiten.
core-git-the-first-bad-commit-is-known = Den första dåliga commiten är känd. Återställ denna bisektionskod för att avsluta.
core-git-unknown-bisect-action = Okänd bisektionsåtgärd.
core-git-bisect-reset = Bisect återställd
core-git-bisect-updated = Bisect uppdaterad
core-git-repository-maintenance-completed = Arkivunderhåll slutfört
core-git-commit-graph-updated = Commit graf uppdaterad
core-git-choose-a-supported-maintenance-task = Välj en underhållsaktivitet som stöds.
core-git-choose-an-existing-remote = Välj en befintlig fjärrkontroll.
core-git-this-fetch-option-is-no-longer = Denna hämtningsalternativ är inte längre tillgängligt för den valda fjärren.
core-git-fetched-repository-history = Hämtat arkivhistorik
core-git-fetched = Hämtat { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } gren uppdaterad
               *[other] { $count } filialer uppdaterade
            }
        [added]
            { $count ->
                [one] { $count } gren tillagd
               *[other] { $count } grenar tillagda
            }
       *[deleted]
            { $count ->
                [one] { $count } gren borttagen
               *[other] { $count } grenar raderade
            }
    }

core-git-fetched-remote-branches-already-up-to = Hämtade { $remote }: fjärrgrenar är redan uppdaterade
core-git-fetched-2 = Hämtat { $remote }
core-git-remote-updated = Remote uppdaterad
core-git-removed-remote = Borttagen fjärrkontroll { $name }
core-git-worktree-created-at = Arbetsträd skapat på { $path }
core-git-worktree-locked = Arbetsträd låst
core-git-worktree-unlocked = Arbetsträd upplåst
core-git-submodule-added = Undermodul tillagd
core-git-submodules-updated = Undermoduler uppdaterade
core-git-updated-the-submodule-url = Uppdaterad undermodul URL
core-git-the-submodule-has-local-work-commit = Undermodulen har lokalt arbete. Bekräfta, stash, eller säkerhetskopiera den innan du tar bort den.
core-git-the-submodule-folder-contains-local-files = Mappen för undermodulen innehåller lokala filer. Säkerhetskopiera dem innan du tar bort den.
core-git-removed-submodule = Borttagen undermodul { $path }
core-git-its-upstream-changed = { $branch } (ändrades uppströms)

core-git-deleted-branches =
    { $count ->
        [one] Raderad { $count } gren
       *[other] Raderat { $count } grenar
    }

core-git-could-not-delete-2 = Kunde inte ta bort: { $failed }
core-git-opening-in-the-diff-tool = Öppna { $file } i diff-verktyget
core-git-opening-in-the-merge-tool = Öppna { $file } i sammanfogningsverktyget
core-git-the-branch-changed-while-recompose-was = Grenen ändrades medan Recompose var öppen. Granska ändringarna igen.
core-git-the-staged-files-changed-while-recompose = De förberedda filerna ändrades medan Recompose var öppen. Granska ändringarna igen.
core-git-the-proposed-commits-no-longer-cover = De föreslagna commits täcker inte längre filerna som ska återkomponeras.
core-git-partially-composed-commits = delvis sammansatta commits
core-git-commit-of-completed-commits-remain-and = Incheckning { $number } av { $total }: { $message }. Slutförda incheckningar finns kvar och kan ångras.
core-git-the-recomposed-tree-differs-from-the = Det omkomponerade trädet skiljer sig från originalet

core-git-composed-commits =
    { $count ->
        [one] { $count } sammansatt commit
       *[other] { $count } sammansatta commits
    }

core-git-created-commits =
    { $count ->
        [one] Skapat { $count } commit
       *[other] Skapat { $count } commits
    }

core-git-stash-the-selected-rename-by-itself = Lägg undan den valda omnamnandet själv.
core-git-discard-the-selected-rename-by-itself = Kassera den valda omnamnendringen själv.
core-git-stashed-rename-to = Stashed byta namn till { $destination }
core-git-stashed-1-file = Lägg undan 1 fil
core-git-cannot-stash-changes-one-of-the = Kan inte lägga undan ändringar - en av filerna har inga ändringar att lägga undan.

core-git-stashed-files =
    { $count ->
        [one] Lägg undan { $count } fil
       *[other] Lägg undan { $count } filer
    }

core-git-commit-or-unstage-your-staged-changes = Gör en commit av de förberedda ändringarna eller ta bort dem från indexet innan du tillämpar en fil från en stash.
core-git-stash-or-commit-the-current-changes = Lägg undan eller commita de aktuella ändringarna i { $path } innan du applicerar dess lagrade version.
core-git-took-from-the-stash = Hämtade { $path } från läggandet
core-git-that-change-could-not-be-found = Den ändringen kunde inte hittas i commiten.
core-git-could-not-revert-the-hunk-has = Kunde inte återställa hunk: { $error } ({ $file } har ändrats sedan den commit)
core-git-revert-hunk-in = återställa hunk i { $file }
core-git-reverted-the-change-in-it-is = Återställde ändringen i { $file }; det är nu en oincheckad ändring
core-git-the-hunk-could-not-be-reverted = Denna bit kunde inte återställas eftersom { $file } har ändrats sedan: { $error }
core-git-patch-applied = Patch applicerad
core-git-git-lfs-enabled-for-this-repository = Git LFS aktiverat för detta förråd
core-git-lfs-now-tracks = LFS spårar nu { $pattern }
core-git-lfs-no-longer-tracks = LFS spårar inte längre { $pattern }
core-git-lfs-files-downloaded = LFS-filer hämtade
core-git-download-lfs-object = Ladda ner LFS-objekt
core-git-lfs-object-downloaded-to-the-local = LFS-objekt hämtas till den lokala cachen
core-git-restore-lfs-file = Återställ LFS-fil
core-git-restored-the-lfs-working-file = Återställd LFS-arbetsfilen
core-git-cache-cleanup-requires-a-remote-that = Cache rensning kräver en fjärrkontroll som stöder Git LFS batch verifiering.
core-git-the-lfs-cache-changed-preview-cleanup = LFS-cachen ändrades. Förhandsgranska rengöring igen innan beskärning.
core-git-git-lfs-cache-cleaned-up = Git LFS cache rensat upp
core-git-locked = Låst { $path }
core-git-unlocked = Olåst { $path } gånger
core-git-added-to-gitignore = Tillagd { $pattern } till .gitignore
core-git-sparse-checkout-updated = Sparse kassan uppdaterad
core-git-sparse-checkout-turned-off = Sparse checkout avstängd
core-git-gitflow-has-been-initialized = Gitflow har initierats

core-git-started =
    { $kind ->
        [feature] Startat funktion '{ $name }'
        [release] Startat release '{ $name }'
       *[hotfix] Startade hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = En gren eller tagg har ändrats efter granskning. Öppna Gitflows förhandsgranskning av slutförandet igen.

core-git-finished =
    { $kind ->
        [feature] Slutförd funktion '{ $name }'
        [release] Slutförd release '{ $name }'
       *[hotfix] Slutförd hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Välj en commit på den utcheckade grenen för att fixa upp.
core-git-finish-the-current-git-operation-before = Avsluta den aktuella Git-åtgärden innan du skapar en fixup-commit.
core-git-fixup-commit = Fixup incheckning
core-git-created-fixup-commit-from-staged-changes = Skapade fixup commit från förberedda filer
core-git-the-branch-tip-or-base-changed = Grenen, spetsen eller basen ändrades efter att denna plan förbereddes. Öppna igen planeraren och granska den aktuella historiken.
core-git-interactive-rebase = Interaktiv rebase
core-git-rebase-complete = Rebase klar
core-git-the-rebase-paused-check-conflicts-or = Rebase pausades. Kontrollera konflikter eller Git-aktivitetsloggen, sedan fortsätt, hoppa över eller avbryt rebasen.
core-git-the-cherry-pick-target-changed-review = Cherry-pick-målet har ändrats. Granska de valda commitsen igen.
core-git-interactive-cherry-pick = Interaktiv cherry pick
core-git-cherry-pick-complete = Cherry pick fullständig
core-git-choose-the-files-to-restore = Välj de filer du vill återställa.
core-git-none-of-these-files-exist-in = Ingen av dessa filer finns i den commiten.
core-git-the-changes-were-kept-in-stashes = Ändringarna bevarades i Stashes. Det gick inte att spara återställningssäkerhetskopian: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Återställd { $count } fil från { $commit }
       *[other] Återställde { $count } filer från { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Välj nuvarande eller inkommande konfliktinnehåll.
core-git-is-no-longer-an-unresolved-file = { $path } är inte längre en olöst fil. Uppdatera dess ändringar först.
core-git-could-not-back-up = Kunde inte backa upp { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Det gick inte att återställa { $path }: { $error }. Ursprungligt innehåll bevaras vid { $recovery }

core-git-took-current = Tog nuvarande
core-git-took-incoming = Tog inkommande
core-git-marked-resolved = Märkt som löst
core-git-marked-conflicted = Märkt som konflikt
core-git-conflict-content-cannot-be-decoded = Konfliktinnehållet innehåller oavkodbara bytes. Välj dess repositorieskodning eller konvertera det granskade resultatet explicit till UTF-8.
core-git-saved-and-resolved = Sparade och lösta { $file }
core-git-the-branch-or-target-no-longer = Grenen eller målet existerar inte längre. Uppdatera repositoryt och försök igen.
core-git-fast-forwarded-to-2 = Fast-forwardat { $ref_name } till { $target }
core-git-open-the-worktree-that-has-checked = Öppna arbetsträdet som har { $ref_name } incheckat innan du fast-forwardar det.
core-git-cannot-be-fast-forwarded-to = { $ref_name } kan inte snabbspolas fram till { $target }.
core-git-upstream-removed = Uppströms borttagen
core-git-now-tracks = { $branch } spårar nu { $upstream }
core-git-stash-message-updated = Stash meddelande uppdaterat
core-git-remote-added = Fjärrkontroll tillagd

core-git-undo-discard =
    { $what ->
        [lines] Kasta bort rader i { $file }
       *[hunk] Kasta bort hunk i { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Rader förberedda
               *[hunk] Hunk förberedd
            }
        [unstage]
            { $what ->
                [lines] Rader inte längre förberedda
               *[hunk] Hunk inte längre förberedd
            }
       *[discard]
            { $what ->
                [lines] Rader kasserade
               *[hunk] Hunk kasserad
            }
    }
core-git-select-commits-to-cherry-pick = Välj incheckningar att cherry-picka.
core-git-this-selection-includes-a-merge-commit = Denna val inkluderar en merge commit. Cherry-picka den individuellt för att välja dess huvudförälder.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry-pickade { $count } incheckning
       *[other] Cherry-pickade { $count } incheckningar
    }

core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch löpte ut. Hämta manuellt för att försöka igen.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch misslyckades. Hämta manuellt för mer information.
core-git-removed-stale-worktree-registration = Borttagen gammal arbetsträdregistrering.
core-git-this-worktree-is-no-longer-stale = Detta arbetsträd är inte längre föråldrat eller dess Git-länk har ändrats. Uppdatera och granska borttagningen igen.
core-git-worktree-removed = Arbetsträd borttaget.
core-git-this-worktree-or-its-branch-changed = Detta arbetsträd eller dess gren har ändrats. Uppdatera och granska borttagningen igen.
core-git-the-branchs-upstream-changed-refresh-and-2 = Förgreningens uppströms-version har ändrats. Uppdatera och granska borttagningen igen.
core-git-could-not-delete-3 = { $message } Kunde inte ta bort { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Raderad { $branch } lokalt. Det gick inte att ta bort fjärrförgreningen: { $detail }
core-git-deleted-4 = { $message } Strykt { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Olösta ändringar behöver fortfarande uppmärksamhet i Working Changes.
core-git-working-tree-is-clean = { $operation }. Arbetsträdet är rent.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Granska Arbetsändringar. { $staged_count } förberedda och { $unstaged_count } oförberedda poster kvarstår.
core-git-refresh-working-changes-to-verify-what = { $operation }. Uppdatera Arbetsändringar för att verifiera vad som återstår.
core-git-stash-git-saved-the-local-tracked = Lägg undan · Git sparade lokala spårade ändringar temporärt.
core-git-pull-integration-stopped-on-conflicts = Pull · Integration stoppades på konflikter.
core-git-pull-the-command-stopped-see-the = Pull · Kommandot stoppades. Se Git-utdata nedan.
core-git-pull-the-branch-tip-stayed-the = Pull · Grenens spets förblev densamma.
core-git-pull-updated-the-checked-out-branch = Pull · Uppdaterade den utcheckade grenen.
core-git-reapply-git-hit-conflicts-and-kept = · Git slog konflikter och behöll en kopia i Stashes.
core-git-reapply-git-hit-conflicts-look-in = · Git-träffkonflikter. Titta i Stashes efter den behållna kopian.
core-git-reapply-git-restored-the-local-changes = · Git återställde de lokala ändringarna.
core-git-reapply-git-did-not-report-a = · Git rapporterade inte en slutförd återställning.
core-git-pull = Hämta och integrera· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit eller uteslut dina förberedda filer innan du återställer denna lagrade omnamn.
core-git-resolve-the-existing-conflicts-before-restoring = Lös de befintliga konflikterna innan du återställer en annan stash.
core-git-the-stash-list-changed-select-the = Stash-listan har ändrats. Välj stash igen innan du återställer den.
core-git-git-could-not-restore-the-original = { $success }. Git kunde inte återställa den ursprungliga förberedda tillståndet.
core-git-cannot-discard-changes-while-is-in = Kan inte förkasta ändringar medan "{ $path }" används. Stäng programmet som använder det och försök igen.

core-git-git-saved-a-backup-in-stashes =
    Git sparade en säkerhetskopia i Stashes innan rensningen misslyckades. Vissa ändringar kan redan ha tagits bort.
    { $message }

core-git-discarded-changes-a-backup-is-available = En säkerhetskopia finns tillgänglig under Åtgärder.
core-git-discarded-changes-the-backup-was-kept = Ändringar kasserade. Reserven behölls i Stashes.
core-git-return-to-the-original-branch-and = Gå tillbaka till den ursprungliga grenen och commit innan du ångrar eller gör om denna åtgärd; förrådet har ändrats.
core-git-this-branch-or-its-settings-changed = Denna gren eller dess inställningar har ändrats efter Ångra; vägrar att radera den.
core-git-the-deleted-branch-or-its-settings = Den borttagna grenen eller dess inställningar återskapades externt. Vägrade skriva över dem.
core-git-the-renamed-branch-moved-or-no = Den omnamnade grenen har flyttats eller existerar inte längre.
core-git-this-branch-has-changed-since-the = Denna gren har ändrats sedan den registrerade åtgärden; vägrar att radera sina nya commits.
core-git-return-to-the-created-branch-before = Återgå till den skapade grenen innan du ångrar dess skapande.
core-git-return-to-the-original-checkout-before = Återgå till den ursprungliga kassan innan du gör om skapandet av grenen.
core-git-return-to-the-branch-and-commit = Gå tillbaka till grenen och den commit där återställningen utfördes innan du ångrar eller gör om den.
core-git-stash-or-commit-your-changes-before = Stash eller commit dina ändringar innan du ångrar eller gör om en hard reset.
core-git-the-working-tree-changed-after-undo = Arbetskopian ändrades efter ”{ app-undo }”. Kassera de avsedda filerna på nytt i stället för att göra om åtgärden.
core-git-check-out-another-branch-before-undoing = Kolla in en annan gren innan du ångrar eller gör om denna snabbspolning.
core-git-the-branch-moved-after-this-fast = Grenen flyttade efter denna snabbspolning; den vägrade att ångra eller göra om det.
core-git-the-checkout-stash-is-no-longer = Checkout-stash är inte längre i Stashes.
core-git-could-not-find-the-checkout-stash = Kunde inte hitta checkouten läggning: { $error }
core-git-the-working-tree-has-changes-or = Arbetsträdet har ändringar eller kunde inte kontrolleras. Stash behölls.
core-git-could-not-restore-the-checkout-stash = Kunde inte återställa checkout-stash. Den behölls. { $message }
core-git-restored-the-stashed-changes = Återställde de lagda ändringarna.
core-git-restored-the-stashed-changes-review-stashes = Återställde de lagrade ändringarna. Granska Stashes för den sparade kopian.
core-git-nothing-to-undo = Inget att ångra
core-git-undo-successful = Ångra lyckad: { $label }
core-git-undo-failed = Ångra misslyckades: { $message }
core-git-nothing-to-redo = Inget att göra om
core-git-redo-successful = Återställning lyckades: { $label }
core-git-redo-failed = Försök igen: { $message }
core-git-cannot-safely-verify-a-non-utf = Kan inte säkert verifiera ett filnamn som inte är UTF-8 för Redo.
core-git-saved-tag-target-invalid = Det sparade taggmålet är ogiltigt. Taggen har inte ändrats.
core-git-persistent-undo-unavailable = Det gick inte att läsa in beständig Ångra vid { $path }: { $error }. De befintliga filerna bevaras. Åtgärda lagringen och starta om GitCraft innan du sparar historiken.
core-git-show-whitespace-changes-to-change-parts = Visa alla vita utskiftningar för att stage, kasta bort, lägga undan eller återställa en del av denna diff.
core-git-select-paths-first = Välj minst en fil.
core-git-resolution-saved-not-staged = { $file } sparades i arbetsordningen, men GitCraft kunde inte stage lösningen. Granska arbetsfilen och indexet. { $message }
core-git-keep-one-commit = Behåll minst en incheckning när du skriver om hela grenen.
core-git-empty-pick = Det finns inga fler ändringar att checka in för denna cherry-pick. Välj Hoppa över Incheckning för att gå vidare.
core-git-revert-side = Återställning av { $subject }
core-git-pick-paused = Cherry-pick har pausats. Lös konflikterna och fortsätt eller hoppa över den här incheckningen.
core-git-stash-path-collision = Flytta eller byt namn på { $file } innan du återställer denna stash. En ospårad fil i den skulle skriva över en befintlig sökväg.
core-git-discard-needs-history = GitCraft behöver en första incheckning för att säkerhetskopiera dina filer innan du förkastar ändringarna. Gör en incheckning först.
core-git-push-reset-upstreams = Den här grenen har flera uppströmsgrenar. Ta bort den befintliga uppströmskonfigurationen, ange en enda uppströmsgren och försök skicka igen.
core-git-pull-upstream-gone = Uppströmsgrenen { $upstream } saknas. Hämta för att uppdatera fjärrgrenarna eller välj en annan gren med Ställ in uppströms.
