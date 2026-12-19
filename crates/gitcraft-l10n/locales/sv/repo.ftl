repo-base-version = Basversion
repo-common-ancestor = Gemensam förfader
repo-copy-base-version = Kopiera basversion
repo-the-base-file-is-empty = Basfilen är tom.
repo-review-this-encoding-before-saving = Granska denna kodning innan du sparar
repo-some-original-bytes-could-not-be = Vissa ursprungliga byte kunde inte avkodas. Välj rätt kodning för arkivet för att bevara dem. Om du konverterar denna utdata till UTF-8 sparas den visade texten och kan ersätta okodade byte.
repo-convert-output-to-utf-8 = Konvertera utdata till UTF-8
repo-saved-conflict-markers-remain-to-resolve = Sparade { $file }; konfliktmarkörer återstår att lösa
repo-save-this-file-as-utf-8 = Spara den här filen som UTF-8?
repo-the-current-encoding-cannot-preserve-all = Den nuvarande kodningen kan inte bevara alla tecken. Originalfilen är oförändrad. Konvertera till UTF-8 med byte-ordningsmärke?
repo-save-as-utf-8 = Spara som UTF-8
repo-loading-conflict = Laddar konflikt…
repo-keep-deletion = Behåll borttagning
repo-keep-modified-file = Behåll ändrad fil
repo-take-current = Använd aktuell version ({ $branch })
repo-take-incoming = Använd inkommande version ({ $branch })
repo-keep-current = Behåll aktuell
repo-keep-incoming = Behåll inkommande
repo-previous-conflict = Tidigare konflikt
repo-next-conflict = Nästa konflikt
repo-conflict-of = Konflikt { $current } av { $total }
repo-next-unresolved-file = Nästa olösta fil
repo-hide-base = Dölj bas
repo-show-base = Visa bas
repo-inspect-the-common-ancestor-from-gits = Inspektera den gemensamma förfadern från Gits konfliktindex
repo-no-base-added-on-both-sides = Ingen bas · Läggs till på båda sidor
repo-no-base-version = Ingen basversion
repo-base-preview-unavailable-for-binary-conflicts = Basförhandsgranskning inte tillgänglig för binära konflikter

repo-files-left =
    { $count ->
        [one] { $count } fil kvar
       *[other] { $count } filer kvar
    }

repo-deleted-in-modified-in = Strykt { $deleted }, ändrad { $modified }.
repo-this-is-a-binary-file-so = Detta är en binär fil, så dess rader kan inte slås samman här. Välj vilken version som ska behållas med Ta nuvarande eller Ta inkommande.
repo-this-file-has-no-conflict-markers = Den här filen har inga konfliktmarkörer. Välj vilken version du vill behålla, eller markera den som löst från fillistan.
repo-take-all = Ta alla
repo-no-lines-on-this-side = (inga rader på denna sida)
repo-take-this-line = Ta den här linjen
repo-conflict-markers-remain = konfliktmarkörer kvarstår

repo-conflicts-left =
    { $count ->
        [one] { $count } konflikt kvar
       *[other] { $count } konflikter kvar
    }

repo-edited-by-hand = redigerat för hand
repo-all-conflicts-decided = alla konflikter lösta
repo-output = Utgång
repo-create-conflict-chunks = Skapa Konfliktblock
repo-save-output = Spara utdata
repo-type-in-the-output-directly = Skriv in utdata direkt
repo-auto-resolve-with-ai = Automatisk lösning med AI
repo-resolving = Lösning…
repo-ask-the-ai-preferences-ai-to = Be AI ({ core-ai-settings }) att slå ihop båda sidorna; kontrollera resultatet innan du sparar

repo-ai-confidence =
    { $confidence ->
        [high] Hög grad av förtroende
        [medium] Medelhög konfidensnivå
       *[low] Lågt förtroende
    }

repo-the-conflict-or-your-output-changed = Konflikten eller din utdata ändrades. Det föråldrade AI-förslaget användes inte.
repo-the-output-was-being-saved-so = Utgången sparades, så AI-förslaget tillämpades inte. Fråga igen när sparandet är klart.
repo-the-update-is-installing-so-the-ai = GitCraft installerar en uppdatering, så AI-förslaget tillämpas inte.
repo-ai-suggestion-is-in-the-output = AI-förslag finns i utdata - granska det och spara sedan utdata
repo-file-history = Filhistorik
repo-close-esc = Stäng (Esc)
repo-apply-gits-blame-ignore-lists-including = Applicera Gits skuld ignorera listor, inklusive .git-blame-ignore-revs när de finns
repo-ignore-revisions = Ignorera revisioner
repo-blame = Blame
repo-history = Historik
repo-could-not-load-file-history = Det gick inte att läsa in filhistoriken: { $error }
repo-retry = Försök igen
repo-loading-history = Laddar historik…
repo-no-commits-touch-this-file = Inga commits berör denna fil.
repo-working-folder-current = Arbetsmapp (current)
repo-copied-from = Kopierad från
repo-renamed-from = Omrenamnad från
repo-path-then = Sökväg då: { $path }
repo-double-click-to-view-on-the = Dubbelklicka för att se på grafen

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Dubbelklicka för att se på grafen

repo-load-older-history = Ladda äldre historik
repo-loading-older-history = Laddar äldre historik…
repo-retry-older-history = Försök igen äldre historik
repo-view-on-graph = Visa på graf
repo-loading-blame = Laddar blame…
repo-loading-file-history = Laddar filhistorik…
repo-select-a-revision-from-this-files = Välj en revision från denna files laddade historik för att se dess blame.
repo-this-commit-is-outside-the-loaded = Denna commit ligger utanför den inlästa grafen eller dess nuvarande filter. Filhistoriken är fortfarande öppen.
repo-loading = Laddar…
repo-this-file-exceeds-the-preview-limit = Den här filen överskrider förhandsgranskningsgränsen. Öppna den i en extern redigerare för att granska den.
repo-binary-file = Binär fil

repo-blame-line-count =
    { $count ->
        [one] { $count } rad
       *[other] { $count } rader
    }

repo-copy-file-text = Kopiera filtext
repo-you = Du
repo-blame-uncommitted = Ej committad

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Klicka för att se på grafen

repo-not-committed-yet = Inte bekräftat ännu
repo-blame-revision-actions = Blame-revisionåtgärder
repo-view-previous-revision = Visa föregående revision
repo-no-previous-revision = Ingen tidigare revision
repo-view-originating-commit = Visa ursprunglig commit
repo-copy-commit-sha = Kopiera commit SHA
repo-detached = Fristående hus { $sha }
repo-no-remote = Ingen fjärrkontroll
repo-last-fetch-failed = Senaste fetch misslyckades
repo-auto-fetch-off = Auto-fetch av
repo-fetch-pending = Fetch väntar
repo-fetch-overdue = Fetch försenad
repo-fetched-recently = Hämtat nyligen
repo-local-work = Lokalt arbete
repo-reviews = Översyner
repo-open-a-repository-to-see-its = Öppna ett arkiv för att se dess arbetsändringar, arbetsträd och hämtningsstatus.
repo-open-a-repository = Öppna ett arkiv
repo-filter-repositories-or-branches = Filtrera förråd eller grenar
repo-no-open-repositories-match-this-filter = Inga öppna förråd matchar detta filter.
repo-open-a-git-repository = Öppna en Git-lagringsplats
repo-merge-in-progress = Slå ihop pågår
repo-rebase-in-progress = Rebase pågår
repo-cherry-pick-in-progress = Cherry-pick pågår
repo-revert-in-progress = Revert pågår
repo-git-operation-in-progress = Git-operation pågår
repo-repository-unavailable = Förråd otillgängligt
repo-repository-unavailable-showing-last-known-detail = Arkiv inte tillgängligt. Visar senaste kända detaljer.
repo-working-tree-clean = Arbetande träd ren
repo-staged-and-unstaged = Förberedda { $staged } · Oförberedda { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } länkat arbetsträd
       *[other] { $count } länkat arbetsträd
    }

repo-last-successful-fetch = Senaste framgångsrika fetch { $time }
repo-repository-details-pending = Repository detaljer väntar
repo-open-working-changes = Öppna arbetsförändringar
repo-open-working-changes-for = Öppna arbetsförändringar för { $repository }
repo-there-are-no-commits-to-rebase = Det finns inga incheckningar att rebasera.
repo-some-selected-commits-are-no-longer = Vissa markerade commits finns inte längre i grafen. Markera dem igen.
repo-cherry-pick-a-merge-commit-individually = Cherry-picka en merge-incheckning individuellt för att välja föräldern att jämföra med.
repo-no-commits-to-review = Inga incheckningar att granska
repo-and-more = Och { $count } till.

repo-merge-commits-excluded =
    Merge-commits behöver en individuell cherry-pick för att välja en överordnad commit. Granska de andra valda commits?

    Uteslutna från planen
    { $names }

repo-review-commits =
    { $count ->
        [one] Granska { $count } Incheckning
       *[other] Granska { $count } Incheckningar
    }

repo-review-selected-commits = Granska valda commits

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Omnamnande ändrar denna inchecknings ID. Granska meddelandet innan du sparar. Du kan ångra detta med Ångra.
        [one] Omnamnande ändrar denna inchecknings ID och ID:n för { $newer } nyare incheckning. Granska meddelandet innan du sparar. Du kan ångra detta med Ångra.
       *[other] Omnamnande ändrar denna inchecknings ID och ID:n för { $newer } nyare incheckningar. Granska meddelandet innan du sparar. Du kan ångra detta med Ångra.
    }

repo-commit-message-first-line-is-the = Incheckningsmeddelande (första raden är sammanfattningen)
repo-rename-commit = Byt namn på commit

repo-drop-commits-confirm =
    { $count ->
        [one] Är du säker på att ta bort { $count } incheckning?
       *[other] Är du säker på att ta bort { $count } incheckningar?
    }

repo-pick-commits-next-to-each-other = Plocka commits bredvid varandra på den utcheckade grenen för att krossa dem.
repo-pick-commits-next-to-each-other-2 = Plocka begår bredvid varandra för att krossa dem.
repo-there-is-no-older-commit-to = Det finns ingen äldre commit att squasha in i.
repo-pick = Välj
repo-reword = Omskriv
repo-squash = Slå ihop (squash)
repo-fixup = Fixup
repo-edit = Redigera
repo-drop = Ta bort
repo-interactive-cherry-pick = Interaktiv Cherry Pick
repo-interactive-rebase = Interaktivt Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry plockar { $count } commit på { $onto }
       *[other] Cherry plockar { $count } commits till { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Omplacerar { $count } commit till { $onto }
       *[other] Omplacerar { $count } commits till { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasa { $count } incheckning till början av historiken
       *[other] Rebasa { $count } incheckningar till början av historiken
    }

repo-cancel-esc = Avbryt (Esc)
repo-newest-at-the-top-drag-rows = Dra rader eller använd Ctrl+↑ ↓ för att ändra ordning. Squash kombinerar meddelanden, Fixup behåller det tidigare meddelandet och Edit pausar för ändringar.
repo-skip-checks-that-git-allows-rewording = Hoppa över kontroller som Git tillåter omformulering för att förbigå
repo-move-down-ctrl = Flytta ner (Ctrl+↓)
repo-move-up-ctrl = Flytta upp (Ctrl+↑)
repo-finish-editing-the-message-first = Slutför redigering av meddelandet först
repo-run-after-this-commit = Kör efter denna commit
repo-optional-shell-command = Valfritt skalkommando
repo-run = Kör { $command }
repo-update-message = Uppdatera meddelande
repo-cancel = Avbryt
repo-start-cherry-pick = Börja Cherry Pick
repo-start-rebase = Starta Rebase
repo-cancel-cherry-pick = Avbryt Cherry Pick
repo-cancel-rebase = Avbryt Rebase
repo-reset = Återställ
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } av { $total } commit bevarade
       *[other] { $kept } av { $total } commits bevarade
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } av { $total } commit behålls · den första commiten kommer att väljas eftersom den inte har någon tidigare commit att kombinera med
       *[other] { $kept } av { $total } commits behålls · den första commiten kommer att väljas eftersom den inte har någon tidigare commit att kombinera med
    }

repo-failed-at = { $name } misslyckades vid { $time }.
repo-last-succeeded-at = { $name } lyckades senast vid { $time }.
repo-fetch = Hämta { $remote }
repo-fetch-all = Hämta allt
repo-no-matching-fetch-recorded-in-this = Inga matchande hämtningar registrerade i denna GitCraft-session.
repo-create-branch = Skapa gren
repo-rename-branch = Byt namn på gren
repo-delete-branch = Ta bort gren
repo-checkout = Checka ut
repo-set-upstream = Ställ in uppströms
repo-fetch-2 = Hämta
repo-pull = Hämta och integrera
repo-push = Skicka
repo-merge = Slå ihop
repo-abort-merge = Avbryt sammanslagning
repo-rebase = Rebase
repo-commit = Incheckning
repo-pop-stash = Stash pop
repo-apply-stash = Applicera stash
repo-create-branch-from-stash = Skapa gren från stash
repo-discard-changes = Släng ändringar
repo-delete-file = Ta bort fil
repo-download-lfs-object = Ladda ner LFS-objekt
repo-restore-lfs-working-file = Återställ LFS-arbetsfil
repo-update-submodule-url = Uppdatera undermodul URL
repo-git-operation = Git- operation
repo-staging = Staging…
repo-staging-all-changes = Staging alla ändringar…
repo-unstaging = Ej förbereda filer…
repo-unstaging-all-changes = Avplanering av alla ändringar…
repo-updating = Uppdaterar…
repo-fetching = Hämta…
repo-fetching-history = Hämta historik…
repo-pulling = Hämta och integrera…
repo-pushing = Skicka…
repo-pushing-tag = Skicka tagg…
repo-deleting-remote-tag = Radera fjärrtagg…
repo-committing = Incheckning…
repo-checking-out = Checka ut…
repo-checking-out-remote-branch = Växla till fjärrgren…
repo-merging = Slå ihop…
repo-rebasing = Rebasa…
repo-downloading-lfs-object = Laddar ner LFS-objekt…
repo-restoring-lfs-working-file = Återställ LFS arbetsfil…
repo-stashing = Lägg undan…
repo-working = Arbete…
repo-the-repository-read-stopped-unexpectedly = Läsningen av förrådet stoppades oväntat.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft slutade ta emot filändringshändelser från systemet, så ändringar som görs utanför det kanske inte visas förrän du uppdaterar: { $error }
repo-changes-made-outside-gitcraft-wont-show = Ändringar som görs utanför GitCraft kommer inte att visas förrän du uppdaterar: { $error }
repo-the-repository-is-no-longer-open = Arkivet är inte längre öppet.
repo-choose-what-to-do-with-your = Välj vad du vill göra med dina okommissionerade ändringar innan du checkar ut { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Ta med ändringar: överför kompatibla redigeringar och behåll förberedda filer förberedda.

repo-checkout-stash-and-commit =
    { "" }

    Lägg undan: spara förberedda, oförberedda och icke-spårade ändringar i en namngiven stash.

    Incheckning först: stanna på den aktuella Grenen och öppna incheckningspanelen.

repo-checkout-discard-details =
    { "" }

    Kasta: rensa okommissionerade ändringar efter bekräftelse.

repo-local-changes-block-checkout = Lokala ändringar blockerar utcheckning
repo-switch-with-uncommitted-changes = Växla med oförberedda ändringar?
repo-bring-changes = Ta in ändringar
repo-stash-and-continue = Lägg undan och fortsätt
repo-stash-and-switch = Lägg undan och växla
repo-commit-first = Gör en commit först
repo-discard-and-switch = Kasta och byt
repo-discard-changes-and-switch = Slänga ändringar och byta?
repo-staged-unstaged-and-untracked-changes-will = Förberedda, oförberedda och icke-spårade ändringar kommer att kastas bort innan du checkar ut { $target }. GitCraft behåller en återhämtningsbackup.
repo-pull-integrates-changes-from-your-configured = { " " }Hämta och integrera ändringar från din konfigurerade upstream och kan be dig att först lägga undan lokala redigeringar.

repo-the-remote-branch-has-commits-you =
    Den fjärrgrenen har incheckningar du inte har. Hämta { $remote } för att granska de senaste referenserna.{ $pull }

    Force Push skickar { $branch } till { $remote }/{ $destination }, ersätter den granskade remota spetsen. Git vägrar uppdateringen om den remota ändras igen.

repo-push-rejected = Skickning avvisad
repo-fetch-remote = Hämta fjärr
repo-force-push = Tvinga push
repo-no-remote-to-push-to = Inget fjärr att skicka till
repo-this-repository-has-no-remote-to = Detta Arkiv har ingen fjärr att skicka till. Vill du lägga till en? Anslut en befintlig URL eller skapa ett Arkiv på ett anslutet värd-konto.
repo-add-remote = Lägg till fjärrarkiv
repo-update-push-destination = Uppdatera push-mål
repo-the-remote-or-push-destination-needs = Den remota eller destinationsmålet behöver en ny granskning. Hämta remoter, kontrollera destinationen och dess senaste incheckningar, och försök sedan Push igen för att granska det nya tillståndet. Pull kan vägleda dig genom att tillfälligt lägga undan lokala redigeringar om de blockerar integrationen.
repo-fetch-remotes = Hämta fjärr
repo-remote-rejected-the-push = Fjärrkontrollen avvisade pushen

repo-review-the-servers-reason-and-use =
    Granska serverns orsak och använd en tillåten destination eller lös det angivna kravet innan du försöker igen.

    { $details }

repo-open-terminal = Öppna terminal
repo-local-changes-block-the-pull = Lokala ändringar blockerar hämta och integrera
repo-stash-and-pull = Lägg undan och hämta och integrera
repo-ssh-found-a-different-key-than = SSH hittade en annan nyckel än den som sparats för den här värddatorn. Be serveradministratören att bekräfta det nya fingeravtrycket. När det har verifierats, uppdatera värddatorns post i din SSH-fil known_hosts och försök med Git-kommandot igen.
repo-ssh-could-not-verify-the-servers = SSH kunde inte verifiera serverns identitet. Kontrollera det förväntade fingeravtrycket med din värd eller serveradministratör. Försök med Git-kommandot igen i en terminal och acceptera nyckeln endast om fingeravtryckets visning stämmer överens.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Fingeravtryck rapporterat av SSH: { $fingerprint }

repo-ssh-host-key-changed = SSH-värdnyckeln ändrades
repo-ssh-host-key-needs-verification = SSH-värdnyckeln behöver verifieras

repo-working-in-repositories =
    { $count ->
        [one] Arbeta i { $count } arkiv…
       *[other] Arbeta i { $count } arkiv…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Borttagen { $count } .orig backup-fil
       *[other] Borttagen { $count } .orig backup-filer
    }

repo-squash-merge-into = Squash slå samman { $branch } till { $into }
repo-all = Alla
repo-changes = Ändringar
repo-behind = Bakom
repo-missing = Saknas
repo-workspace = Arbetsyta
repo-add-from-hosting-services = Lägg till från värdtjänst
repo-close = Stäng
repo-search-repositories = Sök efter arkiv
repo-clone-with = Klona med
repo-for-newly-added-repositories = för nyligen tillagda förråd
repo-no-hosting-account-is-connected-connect = Inget värd-konto är anslutet. Anslut GitHub, GitLab, Bitbucket eller Azure DevOps i Inställningar för att lista dess Arkiv.
repo-loading-repositories = Läser in förråd…
repo-no-repositories = Inga förråd.
repo-private = Privat

repo-add-count-repositories =
    { $count ->
        [one] Lägg till { $count } arkiv
       *[other] Lägg till { $count } arkiv
    }

repo-clone-after-adding = Klona efter att ha lagt till
repo-open-integrations = Öppna integrationer
repo-select-at-least-one-repository = Välj minst ett Arkiv

repo-added-repositories-to-workspace =
    { $count ->
        [one] Tillagde { $count } förråd till arbetsytan
       *[other] Tillagde { $count } förråd till arbetsytan
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Det här arkivet finns redan på arbetsytan
       *[other] Dessa arkiv finns redan på arbetsytan
    }

repo-choose-where-to-clone-the-new = Välj var du vill klona de nya förråden
repo-this-workspace-no-longer-exists = Denna arbetsyta finns inte längre.
repo-change-workspace-colour = Ändra arbetsytans färg
repo-workspace-colour = Arbetsytans färg
repo-colour = Färg { $number }
repo-export = Exportera
repo-save-this-workspace-as-a-file = Spara den här arbetsytan som en fil för att dela eller säkerhetskopiera
repo-add-a-folder-a-remote-url = Lägg till en mapp, en fjärr-URL eller ett värd-Arkiv
repo-add-repositories = Lägg till förråd

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } konflikt
               *[other] { $count } konflikter
            }
        [changes] { $count } med ändringar
        [behind] { $count } efter
       *[missing] { $count } saknas
    }

repo-read-branch-and-working-copy-status = Läs gren- och arbetskopiastatus igen
repo-refresh = Uppdatera
repo-fetch-every-cloned-repository = Hämta varje klonad repository
repo-pull-all = Kör pull för alla
repo-pull-every-cloned-repository = Kör pull för varje klonat arkiv
repo-open-all = Öppna alla
repo-open-every-cloned-repository-in-tabs = Öppna varje klonat förråd i flikar
repo-clone-missing = Klon saknas
repo-clone-the-missing-repositories-that-have = Klona de saknade förråden som har en sparad fjärr
repo-this-workspace-has-no-repositories-yet = Detta arbetsutrymme har inga Arkiv ännu. Lägg till en mapp eller en fjärr-URL.
repo-no-repositories-to-show = Inga förråd att visa.
repo-no-repositories-match-this-search-or = Inga Arkiv matchar denna sökning eller filter.
repo-choose-where-to-clone-the-missing = Välj var du vill klona de saknade förråden
repo-removed-the-repository-from-the-workspace = Ta bort Arkivet från arbetsutrymmet
repo-choose-where-to-clone-the-repository = Välj var du vill klona lagringsplatsen
repo-choose-the-repository-folder = Välj förvarsmapp
repo-export-workspace = Exportera arbetsytan
repo-gitcraft-workspace = GitCraft-arbetsyta
repo-could-not-write-the-workspace = Det gick inte att skriva till arbetsytan: { $error }
repo-exported-the-workspace-to = Exporterade arbetsytan till { $file }
repo-choose-a-gitcraft-workspace-file = Välj en GitCraft-arbetsyta

repo-imported-repositories-into =
    { $count ->
        [one] Importerade { $count } arkiv till { $name }
       *[other] Importerade { $count } arkiv till { $name }
    }

repo-remote-url = Fjärr- URL
repo-local-folder = Lokal mapp
repo-add-a-local-folder-a-remote = Lägg till en lokal mapp, en fjärr-URL att klona senare, eller Arkiv som redan är öppna i GitCraft.
repo-browse-hosted-repositories = Bläddra i värdbaserade förråd…
repo-add = Lägg till
repo-enter-a-repository-url-or-path = Ange en URL eller sökväg till lagringsplatsen, utan kommandoalternativ
repo-is-not-a-git-repository = { $folder } är inte ett Git-arkiv
repo-choose-a-folder-enter-a-remote = Välj en mapp, ange en fjärrplats eller välj en lagringsplats
repo-choose-a-repository-to-add = Välj ett arkiv att lägga till
repo-no-missing-repository-has-a-saved = Inget saknat Arkiv har en sparad fjärr. Använd Lokalisera… för att länka en befintlig mapp.
repo-every-repository-in-this-workspace-is = Varje förråd i denna arbetsyta finns redan på denna maskin

repo-cloning-repositories =
    { $count ->
        [one] Kloning av { $count } förråd…
       *[other] Kloning av { $count } förråd…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Klonade { $count } av { $total } arkiv, men arbetsytan ändrades under tiden. Kloner: { $locations }
       *[other] Klonade { $count } av { $total } arkiv, men arbetsytan ändrades under tiden. Kloner: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Klonade { $count } av { $total } förråd
       *[other] Klonade { $count } av { $total } förråd
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Klonade { $count } av { $total } arkiv. { $errors }
       *[other] Klonade { $count } av { $total } arkiv. { $errors }
    }

repo-has-a-different-origin = { $folder } har ett annat ursprung ({ $remote })
repo-linked = Länkad { $name }
repo-not-cloned = Inte klonad
repo-folder-not-found = Sidan hittades inte
repo-checking = Kontrollerar…

repo-double-click-to-open =
    { $remote }
    { $path }
    Dubbelklicka för att öppna

repo-double-click-to-open-2 =
    { $subtitle }
    Dubbelklicka för att öppna

repo-open-repository = Öppna arkiv
repo-fetch-repository = Hämta repository
repo-pull-repository = Hämta repository
repo-open-in-file-manager = Öppna i filhanteraren
repo-remove-from-workspace = Ta bort från arbetsytan
repo-clone-this-repository = Klona detta förråd
repo-clone = Klona
repo-use-a-folder-that-already-has = Använd en mapp som redan har denna lagringsplats
repo-locate = Lokalisera…
repo-unavailable = Ej tillgänglig
repo-conflicts = Konflikter
repo-clean = Inga ändringar
repo-undo-pick = Ångra upplösning
repo-redo-pick = Gör om upplösning
repo-next-unpicked = Nästa olösta block
repo-search-output = Hitta i Utmatning
repo-confirm-output-link = Öppna denna länk från konfliktutdata i din webbläsare?
