core-git-the-branch-commit-or-push-destination = De branch, commit of push bestemming veranderde tijdens het controleren van de remote.
core-git-force-push-requires-a-local-branch = Force push vereist een lokale branch.
core-git-the-current-branch-is-no-longer = De huidige branch is niet meer beschikbaar.
core-git-set-a-single-push-destination-for = Stel een enkele pushbestemming in voor deze branch voordat u een force push uitvoert.
core-git-this-push-mapping-requires-an-explicit = Deze pushmapping vereist een expliciete bestemming voor force push.
core-git-the-push-destination-could-not-be = De pushbestemming kon niet worden opgelost.
core-git-force-push-requires-a-branch-destination = Force push vereist een branch bestemming.
core-git-force-push-requires-one-explicitly-reviewed = Voor push forceren is één expliciet beoordeelde push-URL vereist.

core-git-enter-a-name =
    { $kind ->
        [branch] Voer een naam voor de tak in.
       *[tag] Voer een tagnaam in.
    }

core-git-unknown-git-reference-type = Onbekend Git-referentietype.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Voer een geldige branchnaam in. Git reserveert voorafgaande streepjes en enkele tekens.
       *[tag] Voer een geldige tagnaam in. Git reserveert voorloopstreepjes en enkele tekens.
    }

core-git-no-local-changes-to-save = Geen lokale wijzigingen om op te slaan
core-git-there-are-no-changes-to-discard = Er zijn geen wijzigingen om te verwerpen.
core-git-resolve-the-conflicts-in-working-changes = Los de conflicten op in Working Changes. De stash is bewaard.
core-git-pulled-successfully-but-reapplying-your-local = Succesvol getrokken, maar het opnieuw toepassen van uw lokale wijzigingen veroorzaakte conflicten.
core-git-checkout-and-restore-stashed-changes = checkout { $to } en herstel gestashed wijzigingen
core-git-undo-checkout = { $to } uitchecken
core-git-create-branch = Maak een tak aan { $name }
core-git-delete-branch = branch { $name } verwijderen
core-git-undo-rename-branch = Naam wijzigen van { $from } naar { $to }
core-git-create-tag = Tag aanmaken { $name }
core-git-undo-reset = resetten
core-git-delete-tag = Tag verwijderen { $name }
core-git-discard-changes = Wijzigingen verwijderen
core-git-undo-history-exceeds-the-storage-limit = De ongedaanmakingsgeschiedenis overschrijdt de opslaglimiet.
core-git-undo-history-is-not-a-regular-file = Ongedaan maken geschiedenis is geen gewoon bestand.
core-git-invalid-undo-storage-path = Ongeldig ongedaan maken opslagpad.
core-git-operation-branch = Branch
core-git-operation-checkout = Uitchecken
core-git-operation-cherry-pick = Cherry-picken
core-git-operation-commit = Commit
core-git-operation-configuration = Configuratie
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspecteren
core-git-operation-merge = Samenvoegen
core-git-operation-other = Andere
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Remote
core-git-operation-repository-setup = Repository instellen
core-git-operation-revert = Revert
core-git-operation-stage = Klaarzetten
core-git-operation-stash = Stash
core-git-operation-submodule = Submodule
core-git-operation-tag = Tag
core-git-operation-undo = Ongedaan maken
core-git-operation-working-changes = Werkende veranderingen
core-git-operation-worktree = Werkboom
core-git-save-undo-history = Ongedaan maken geschiedenis opslaan
core-git-cancelled = Geannuleerd
core-git-finish-or-abort-the-current-merge = Voltooi of annuleer de huidige merge, rebase of replay voordat je stasht. Zijn conflictstatus is behouden.
core-git-choose-how-to-handle-your-uncommitted = Kies hoe je met je niet-vastgelegde wijzigingen omgaat voordat je afrekent.

core-git-could-not-save-local-changes-in =
    Kon lokale wijzigingen in een stash niet opslaan.

    { $message }

core-git-could-not-verify-the-stash-git = Kan de gemaakte Git-stash niet verifiëren. Bekijk Stashes voordat u overschakelt.
core-git-your-local-changes-are-saved-in = Je lokale wijzigingen worden opgeslagen in de stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } is niet meer beschikbaar. Vernieuw de opslagplaats en probeer het opnieuw.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; bekijk en commit de gestaged wijzigingen
core-git-merged = Samengevoegd { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Het checkout-doel is niet beschikbaar. Refresh de Repository en probeer het opnieuw.
core-git-already-checked-out = Al uitgecheckt { $target }
core-git-changes-before-checking-out = Wijzigingen voor het uitchecken { $target }
core-git-checked-out = Uitchecken { $target }

core-git-local-changes-block-this-checkout =
    Lokale wijzigingen blokkeren deze checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Die remote branch is niet meer beschikbaar. Ververs de repository en probeer het opnieuw.
core-git-local-branch-does-not-track-create = Lokale branch '{ $local }' volgt '{ $remote_branch }' niet. Maak een lokaal branch met een andere naam vanaf de geselecteerde remote commit, of wijzig de upstream expliciet voordat je deze check-out.
core-git-changes-before-checking-out-2 = Wijzigingen voor het uitchecken { $remote_branch }
core-git-the-local-branch-changed-during-checkout = De lokale branch is gewijzigd tijdens checkout. Refresh en probeer het opnieuw.

core-git-the-local-branch-is-checked-out =
    { $error }

    De lokale vestiging { $local } is uitgecheckt.

core-git-the-local-branch-changed-during-the = De lokale branch is veranderd tijdens de fast-forward. Ververs en bekijk de huidige status.
core-git-checked-out-and-fast-forwarded-it = Ik checkte { $local } uit en snelde door naar { $remote_branch }
core-git-fast-forwarded-to = Snel vooruit { $local } naar { $remote_branch }
core-git-undo-fast-forward = { $branch } vooruitspoelen
core-git-checked-out-2 = Uitchecken { $local }
core-git-is-already-up-to-date-with = { $local } is al up-to-date met { $remote_branch }.
core-git-is-ahead-of = { $local } is voor { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } is afgeweken van { $remote_branch }. Samenvoegen of rebase om ze te combineren.
core-git-checked-out-3 = Uitchecken { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } is gewijzigd tijdens het afrekenen, dus { $local } was er niet aan gekoppeld, check het opnieuw uit om het te koppelen.
core-git-could-not-be-linked-to = { $message } { $local } kon niet worden gekoppeld aan { $remote_branch }: { $detail }
core-git-linked-to = Gekoppeld { $local } aan { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Kies een ouder van deze merge commit (1–{ $count }).
core-git-cherry-picked-commit = Cherry-picked commit
core-git-reverted-commit = Herstelde commit
core-git-the-selected-stash-no-longer-exists = De geselecteerde stash bestaat niet meer. Ververs de stash lijst en probeer het opnieuw.
core-git-staged = Klaargezet
core-git-unstaged = Niet klaargezet
core-git-staged-all-changes = Alle wijzigingen klaargezet
core-git-unstaged-all-changes = Alle wijzigingen niet-klaargezet
core-git-the-file-has-no-containing-folder = Het bestand heeft geen behorende map.
core-git-only-regular-files-inside-the-current = Alleen gewone bestanden in de huidige werkmap kunnen worden verwijderd.
core-git-this-file-is-no-longer-in = Dit bestand is niet langer in de werkwijzigingen. Ververs voordat je het verwijdert.
core-git-could-not-delete = Kon { $file } niet verwijderen: { $error }
core-git-deleted-from-the-working-directory = { $file } verwijderd uit de werkmap
core-git-the-working-changes-no-longer-match = De werkwijzigingen komen niet meer overeen met deze voorbeeldweergave. Controleer ze nogmaals voordat u ze verwijdert.
core-git-restored-discarded-changes = Verworpen wijzigingen hersteld
core-git-resolve-and-stage-every-conflicted-file = Los en stage elk geconflicteerd bestand voordat je committeert. Commit All kan conflicten niet automatisch oplossen.
core-git-type-a-commit-summary-first = Typ eerst een commit samenvatting
core-git-amend-commit = Commit wijzigen
core-git-undo-commit = commit
core-git-amended-previous-commit = Aangepaste vorige commit
core-git-committed = Gecommitteerd
core-git-the-pull-request-has-an-invalid = Het pull-verzoek heeft een ongeldige broncommit.
core-git-the-pull-request-changed-during-checkout = Het pullverzoek is gewijzigd tijdens het afrekenen. Vernieuw het en probeer het opnieuw.
core-git-checked-out-the-pull-requests-source = De broncommit van het pullverzoek uitgecheckt

core-git-created-branch-but-could-not-check =
    Branch { $name } aangemaakt, maar kon deze niet uitchecken.

    { $message }

core-git-created-and-checked-out = Aangemaakt en uitgecheckt { $name }
core-git-created-branch = Aangemaakt branche { $name }
core-git-the-local-branch-is-protected-or = De lokale branch is beveiligd of komt niet meer overeen met de samengevoegde commit.
core-git-deleted = { $name } verwijderd
core-git-the-remote-branch-is-no-longer = De externe branch is niet meer geconfigureerd.
core-git-the-remote-branch-name-is-invalid = De naam van de externe branch is ongeldig.
core-git-deleted-2 = { $remote_branch } verwijderd
core-git-the-branchs-upstream-changed-refresh-and = De branch is upstream gewijzigd. Ververs en probeer het opnieuw.
core-git-the-branchs-upstream-configuration-has-several = De upstream configuratie van de branch heeft meerdere ingangen. Repareer dit voordat je de remote branch verwijdert.
core-git-the-branchs-upstream-isnt-a-remote = De branch die stroomopwaarts is is geen remote branch.
core-git-pushes-to-several-or-no-addresses = { $remote } pusht naar meerdere of geen adressen. Verwijder { $remote_branch } apart.
core-git-could-not-check-s-default-branch = Kon de standaardtak van { $remote } niet controleren, dus er is niets verwijderd: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } rapporteert geen standaard branch, dus er is niets verwijderd. Verwijder { $remote_branch } apart.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } is de standaard branch van de remote, verwijder alleen { $name }, of wijzig eerst de standaard branch op de hosting service.
core-git-deleted-locally-could-not-delete = { $name } lokaal verwijderd. Kon { $remote_branch } niet verwijderen: { $message }
core-git-deleted-and = Verwijderd { $name } en { $remote_branch }
core-git-renamed-to = Hernoemd van { $old } naar { $new }
core-git-created-tag = Aangemaakt tag { $name }
core-git-deleted-tag = Verwijderde tag { $name }
core-git-choose-a-valid-tag-name = Kies een geldige tagnaam.
core-git-the-selected-remote-no-longer-exists = De geselecteerde afstandsbediening bestaat niet meer.
core-git-local-tag-no-longer-exists = Lokale tag { $name } bestaat niet meer.

core-git-pushed-tag =
    { $action ->
        [delete] tag { $name } verwijderd van { $remote }
       *[push] Tag { $name } naar { $remote } gepusht
    }

core-git-fetched-all-remotes = Alle remotes gefetcht
core-git-check-out-a-local-branch-before = Check een lokale branch uit voordat je een pull uitvoert.
core-git-set-an-upstream-branch-before-pulling = Zet een stroomopwaartse tak voordat u trekt.
core-git-pulled-fast-forward-only = Getrokken (alleen snel vooruit)
core-git-pulled-rebase = Gepulled (rebase)
core-git-pulled = Pulled
core-git-pull-local-branch = pull (lokale branch)
core-git-review-the-branch-and-destination-again = Bekijk de branch en bestemming opnieuw voordat u een force push uitvoert.
core-git-the-branch-commit-push-destination-or = De branch, commit, push-bestemming of remote tip is gewijzigd na de bevestiging.
core-git-pushed-the-reviewed-commit = De herziene commit gepusht
core-git-push-is-not-available-when-in = Push is niet beschikbaar in een losgekoppelde HEAD-status
core-git-this-repository-has-no-remote-to = Deze repository heeft geen remote om naar te pushen. Voeg er een toe.
core-git-pushed-2 = { $branch } gepusht
core-git-force-pushed = Kracht geduwd { $name }
core-git-local-branch-no-longer-exists = Lokale vestiging { $branch } bestaat niet meer.
core-git-choose-a-server-remote-for-this = Kies een server remote voor deze branch voordat je gaat pushen.
core-git-the-branch-upstream-must-point-to = De branch stroomopwaarts moet wijzen naar een remote branch.
core-git-the-branch-no-longer-exists = De branch bestaat niet meer.
core-git-the-branchs-upstream-changed-during-the = De branch van de stroomopwaartse branch is gewijzigd tijdens het ophalen.
core-git-the-branch-or-its-upstream-no = De branch of de upstream bestaat niet meer.
core-git-is-up-to-date-with = { $branch } is up-to-date met { $ref_name }
core-git-stashed-changes = Wijzigingen in de stash
core-git-finish-or-abort-the-current-git = Voltooi of annuleer de huidige Git-operatie voordat u een hunk stashes.
core-git-stashed-the-selected-changes = Stashed de geselecteerde wijzigingen
core-git-popped-stash = Stash opgehaald
core-git-applied-stash = Pas stash toe
core-git-created-from-stash = Maak { $name } aan uit stash
core-git-resolve-the-unmerged-files-before-deleting = Los de niet-samengevoegde bestanden op voordat u de stash verwijdert.
core-git-deleted-stash = Verwijderde stash
core-git-choose-a-soft-mixed-or-hard = Kies een zachte, gemengde of harde reset.
core-git-reset-branch = Branch gereset
core-git-rebase-onto = Rebase naar { $ref_name }
core-git-rebased-onto = Rebase op { $ref_name }
core-git-the-git-operation-changed-review-the = De Git-bewerking is gewijzigd. Bekijk de huidige status voordat u afbreekt.
core-git-merge-aborted = Samenvoegen afgebroken
core-git-unsupported-recovery-command = Niet-ondersteunde herstelopdracht.
core-git-git-operation-updated = Git-bewerking bijgewerkt
core-git-rebase-aborted = Rebase afgebroken
core-git-rebase-paused-amend-or-split-the = Wijzig of splits de commit en kies vervolgens 'Ga door met rebase'.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase is voortgezet
core-git-skipped-commit = Overgeslagen commit
core-git-remote-refs-changed = Remote refs gewijzigd
core-git-reset-the-current-bisect-before-starting = Reset de huidige bisect voordat u een nieuwe begint.
core-git-no-bisect-is-in-progress = Er is geen bisect in uitvoering.
core-git-finish-the-current-git-operation-and = Beëindig de huidige Git operatie en commit of stash eerst de bijgehouden wijzigingen.
core-git-choose-a-commit-for-this-bisect = Kies een commit voor deze bisect stap.
core-git-git-could-not-resolve-the-selected = Git kon de geselecteerde commit niet oplossen.
core-git-choose-a-known-good-ancestor-of = Kies een bekende goede voorouder van de slechte commit.
core-git-the-first-bad-commit-is-known = De eerste slechte commit is bekend. Reset deze bisect om te voltooien.
core-git-unknown-bisect-action = Onbekende bisect actie.
core-git-bisect-reset = Bisect gereset
core-git-bisect-updated = Bisect bijgewerkt
core-git-repository-maintenance-completed = Onderhoud van de opslagplaats voltooid
core-git-commit-graph-updated = Commit grafiek bijgewerkt
core-git-choose-a-supported-maintenance-task = Kies een ondersteunde onderhoudstaak.
core-git-choose-an-existing-remote = Kies een bestaande afstandsbediening.
core-git-this-fetch-option-is-no-longer = Deze fetch-optie is niet langer beschikbaar voor de geselecteerde remote.
core-git-fetched-repository-history = Ophaalde repository geschiedenis
core-git-fetched = Pagina { $remote } van { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } branch bijgewerkt
               *[other] { $count } branches bijgewerkt
            }
        [added]
            { $count ->
                [one] { $count } branch toegevoegd
               *[other] { $count } branches toegevoegd
            }
       *[deleted]
            { $count ->
                [one] { $count } branch verwijderd
               *[other] { $count } branches verwijderd
            }
    }

core-git-fetched-remote-branches-already-up-to = Gefetcheerd { $remote }: remote branches zijn al up-to-date
core-git-fetched-2 = { $remote } gefetchet
core-git-remote-updated = Remote bijgewerkt
core-git-removed-remote = Verwijderde afstandsbediening { $name }
core-git-worktree-created-at = Werkboom aangemaakt op { $path }
core-git-worktree-locked = Werkboom vergrendeld
core-git-worktree-unlocked = Worktree ontgrendeld
core-git-submodule-added = Submodule toegevoegd
core-git-submodules-updated = Submodules bijgewerkt
core-git-updated-the-submodule-url = Bijgewerkt de submodule URL
core-git-the-submodule-has-local-work-commit = De submodule heeft lokaal werk. Commit, stash of maak er een back-up van voordat je het verwijdert.
core-git-the-submodule-folder-contains-local-files = De submodulemap bevat lokale bestanden. Maak er een back-up van voordat je de map verwijdert.
core-git-removed-submodule = Verwijderde submodule { $path }
core-git-its-upstream-changed = { $branch } (het is stroomopwaarts veranderd)

core-git-deleted-branches =
    { $count ->
        [one] Verwijderd { $count } tak
       *[other] Verwijderde { $count } takken
    }

core-git-could-not-delete-2 = Kon niet verwijderen: { $failed }
core-git-opening-in-the-diff-tool = { $file } openen in het diff gereedschap
core-git-opening-in-the-merge-tool = { $file } openen in het samenvoeggereedschap
core-git-the-branch-changed-while-recompose-was = De branch is veranderd terwijl Recompose geopend was. Bekijk de wijzigingen nogmaals.
core-git-the-staged-files-changed-while-recompose = De klaargezette bestanden zijn gewijzigd terwijl Recompose open was. Bekijk de wijzigingen opnieuw.
core-git-the-proposed-commits-no-longer-cover = De voorgestelde commits hebben niet langer betrekking op de bestanden die opnieuw moeten worden samengesteld.
core-git-partially-composed-commits = Gedeeltelijk samengestelde commits
core-git-commit-of-completed-commits-remain-and = Commit { $number } van { $total }: { $message }. Voltooide commits blijven staan en kunnen ongedaan gemaakt worden.
core-git-the-recomposed-tree-differs-from-the = De hergeconstrueerde boom verschilt van de originele

core-git-composed-commits =
    { $count ->
        [one] { $count } samengestelde commit
       *[other] { $count } samengestelde commits
    }

core-git-created-commits =
    { $count ->
        [one] Aangemaakt { $count } commit
       *[other] Aangemaakt { $count } commits
    }

core-git-stash-the-selected-rename-by-itself = Sla alleen de geselecteerde naamswijziging op in een stash.
core-git-discard-the-selected-rename-by-itself = Verwerp alleen de geselecteerde naamswijziging.
core-git-stashed-rename-to = Stashed hernoemen naar { $destination }
core-git-stashed-1-file = 1 bestand gestashed
core-git-cannot-stash-changes-one-of-the = kan wijzigingen niet stashen - één van de bestanden heeft geen wijzigingen om te stashen.

core-git-stashed-files =
    { $count ->
        [one] { $count } bestand gestashed
       *[other] { $count } bestanden gestashed
    }

core-git-commit-or-unstage-your-staged-changes = Commit of ontstage uw klaargezette wijzigingen voordat u een gestasht bestand toepast.
core-git-stash-or-commit-the-current-changes = Stash of commit de huidige wijzigingen naar { $path } voordat u de stashed versie toepast.
core-git-took-from-the-stash = Haal { $path } uit de stash
core-git-that-change-could-not-be-found = Die wijziging kon niet worden gevonden in de commit.
core-git-could-not-revert-the-hunk-has = Kon de hunk niet terugdraaien: { $error } ({ $file } is veranderd sinds die commit)
core-git-revert-hunk-in = Terugkeren hunk in { $file }
core-git-reverted-the-change-in-it-is = De wijziging in { $file } is hersteld; het is nu een niet-gecommitteerde wijziging
core-git-the-hunk-could-not-be-reverted = De hunk kon niet worden teruggedraaid omdat { $file } sindsdien is veranderd: { $error }
core-git-patch-applied = Patch toegepast
core-git-git-lfs-enabled-for-this-repository = Git LFS ingeschakeld voor deze repository
core-git-lfs-now-tracks = LFS volgt nu { $pattern }
core-git-lfs-no-longer-tracks = LFS volgt niet langer { $pattern }
core-git-lfs-files-downloaded = LFS-bestanden gedownload
core-git-download-lfs-object = LFS-object downloaden
core-git-lfs-object-downloaded-to-the-local = LFS-object gedownload naar de lokale cache
core-git-restore-lfs-file = LFS-bestand herstellen
core-git-restored-the-lfs-working-file = Het LFS-werkbestand hersteld
core-git-cache-cleanup-requires-a-remote-that = Cache opschonen vereist een remote die Git LFS batch verificatie ondersteunt.
core-git-the-lfs-cache-changed-preview-cleanup = De LFS-cache is gewijzigd. Voorbeeldopruiming opnieuw voordat u snoeit.
core-git-git-lfs-cache-cleaned-up = Git LFS cache opgeruimd
core-git-locked = Vergrendeld { $path }
core-git-unlocked = Ontgrendeld { $path } keer
core-git-added-to-gitignore = { $pattern } toegevoegd aan .gitignore
core-git-sparse-checkout-updated = Sparse checkout bijgewerkt
core-git-sparse-checkout-turned-off = Sparse checkout uitgeschakeld
core-git-gitflow-has-been-initialized = Gitflow is geïnitialiseerd

core-git-started =
    { $kind ->
        [feature] Gestart feature '{ $name }'
        [release] Gestart release '{ $name }'
       *[hotfix] Gestart met hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Een branch of tag is gewijzigd na beoordeling. Open de Gitflow-afwerkingsvoorvertoning opnieuw.

core-git-finished =
    { $kind ->
        [feature] Afgewerkt feature '{ $name }'
        [release] Afgewerkte release '{ $name }'
       *[hotfix] Afgewerkt hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Kies een commit op de uitgecheckte branch voor de fixup.
core-git-finish-the-current-git-operation-before = Voltooi de huidige Git-bewerking voordat je een fixup-commit maakt.
core-git-fixup-commit = correctiecommit
core-git-created-fixup-commit-from-staged-changes = Fixup commit gemaakt van klaargezette wijzigingen
core-git-the-branch-tip-or-base-changed = De branch, tip of basis is veranderd nadat dit plan is opgesteld. Open de planner opnieuw en bekijk de huidige geschiedenis.
core-git-interactive-rebase = Interactieve rebase
core-git-rebase-complete = Rebase voltooid
core-git-the-rebase-paused-check-conflicts-or = Controleer op conflicten of het Git-activiteitenlogboek en ga dan verder, sla de rebase over of annuleer de rebase.
core-git-the-cherry-pick-target-changed-review = Het cherry-pick doel is gewijzigd. Bekijk de geselecteerde commits nogmaals.
core-git-interactive-cherry-pick = Interactieve cherry pick
core-git-cherry-pick-complete = Cherry pick compleet
core-git-choose-the-files-to-restore = Kies de bestanden om te herstellen.
core-git-none-of-these-files-exist-in = Geen van deze bestanden bestaat in die commit.
core-git-the-changes-were-kept-in-stashes = De wijzigingen zijn bewaard in Stashes. Kon de herstelback-up niet opslaan.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] { $count } bestand van { $commit } hersteld
       *[other] Hersteld { $count } bestanden van { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Kies de huidige of inkomende conflictinhoud.
core-git-is-no-longer-an-unresolved-file = { $path } is niet langer een onopgelost bestand. Vernieuw eerst de wijzigingen.
core-git-could-not-back-up = Kon { $path } niet back-uppen: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Kon { $path } niet herstellen: { $error }. De originele inhoud wordt bewaard op { $recovery }

core-git-took-current = Huidige genomen
core-git-took-incoming = Ik nam inkomende
core-git-marked-resolved = Gemarkeerd opgelost
core-git-marked-conflicted = Conflict gemarkeerd
core-git-conflict-content-cannot-be-decoded = Conflictinhoud bevat onleesbare bytes. Kies de repository-codering of converteer de bekeken output expliciet naar UTF-8.
core-git-saved-and-resolved = Opgeslagen en opgelost { $file }
core-git-the-branch-or-target-no-longer = De branch of target bestaat niet meer. Vernieuw de repository en probeer het opnieuw.
core-git-fast-forwarded-to-2 = Snel vooruit { $ref_name } naar { $target }
core-git-open-the-worktree-that-has-checked = Open eerst de werkboom waarin { $ref_name } is uitgecheckt voordat je deze via fast-forward bijwerkt.
core-git-cannot-be-fast-forwarded-to = { $ref_name } kan niet worden doorgestuurd naar { $target }.
core-git-upstream-removed = Upstream verwijderd
core-git-now-tracks = { $branch } volgt nu { $upstream }
core-git-stash-message-updated = Stash bericht bijgewerkt
core-git-remote-added = Afstandsbediening toegevoegd

core-git-undo-discard =
    { $what ->
        [lines] Verwijder regels in { $file }
       *[hunk] Verwijderen hunk in { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Regels klaargezet
               *[hunk] Hunk klaargezet
            }
        [unstage]
            { $what ->
                [lines] Regels niet meer klaargezet
               *[hunk] Hunk niet meer klaargezet
            }
       *[discard]
            { $what ->
                [lines] Regels weggegooid
               *[hunk] Hunk weggegooid
            }
    }
core-git-select-commits-to-cherry-pick = Selecteer commits om te cherry-picken.
core-git-this-selection-includes-a-merge-commit = Deze selectie bevat een merge commit. Cherry-pick het individueel om zijn hoofdlijn ouder te kiezen.

core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } commit cherry-picked
       *[other] { $count } commits cherry-picked
    }

core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch is verlopen. Fetch handmatig om opnieuw te proberen.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch is mislukt. Fetch handmatig voor meer informatie.
core-git-removed-stale-worktree-registration = Verwijderde verouderde worktree registratie.
core-git-this-worktree-is-no-longer-stale = Deze worktree is niet langer verouderd of de Git-koppeling is gewijzigd. Vernieuw en controleer de verwijdering opnieuw.
core-git-worktree-removed = Werkboom verwijderd.
core-git-this-worktree-or-its-branch-changed = Deze werkboom of zijn branch is gewijzigd. Ververs en bekijk de verwijdering opnieuw.
core-git-the-branchs-upstream-changed-refresh-and-2 = De upstream van de branch is gewijzigd. Refresh en bekijk de verwijdering opnieuw.
core-git-could-not-delete-3 = { $message } Kon { $branch } niet verwijderen: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Heeft { $branch } lokaal verwijderd. Kon de remote branch niet verwijderen.: { $detail }
core-git-deleted-4 = { $message } Verwijderd { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Niet-opgeloste wijzigingen hebben nog steeds aandacht nodig in Werkwijzigingen.
core-git-working-tree-is-clean = { $operation }. Werkende boom is schoon.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Bekijk Werkende Wijzigingen. { $staged_count } klaargezette en { $unstaged_count } niet-klaargezette items blijven over.
core-git-refresh-working-changes-to-verify-what = { $operation }. Refresh Werkende Wijzigingen om te verifiëren wat er overblijft.
core-git-stash-git-saved-the-local-tracked = Stash · Git heeft de lokale getrackte wijzigingen tijdelijk opgeslagen.
core-git-pull-integration-stopped-on-conflicts = Pull · Integratie gestopt bij conflicten.
core-git-pull-the-command-stopped-see-the = Pull · Het commando is gestopt. Zie de Git-uitvoer hieronder.
core-git-pull-the-branch-tip-stayed-the = Pull · De branch tip is hetzelfde gebleven.
core-git-pull-updated-the-checked-out-branch = Pull · De uitgecheckte branch bijgewerkt.
core-git-reapply-git-hit-conflicts-and-kept = · Git heeft conflicten gevonden en een kopie in Stashes bewaard.
core-git-reapply-git-hit-conflicts-look-in = Opnieuw toepassen · Git hit conflicten. Kijk in Stashes voor de bewaarde kopie.
core-git-reapply-git-restored-the-local-changes = Opnieuw toepassen · Git heeft de lokale wijzigingen hersteld.
core-git-reapply-git-did-not-report-a = · Git heeft geen melding gemaakt van een voltooid herstel.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit de klaargezette wijzigingen of haal ze uit de staging area voordat je deze naamswijziging uit de stash herstelt.
core-git-resolve-the-existing-conflicts-before-restoring = Los de bestaande conflicten op voordat je een andere stash herstelt.
core-git-the-stash-list-changed-select-the = De stashlijst is gewijzigd. Selecteer de stash opnieuw voordat u deze herstelt.
core-git-git-could-not-restore-the-original = { $success }. Git kon de oorspronkelijke staging-status niet herstellen.
core-git-cannot-discard-changes-while-is-in = Kan wijzigingen niet verwerpen terwijl "{ $path }" in gebruik is. Sluit het programma met het, en probeer het opnieuw.

core-git-git-saved-a-backup-in-stashes =
    Git heeft een back-up in Stashes opgeslagen voordat het opschonen mislukte. Sommige wijzigingen zijn mogelijk al verwijderd.
    { $message }

core-git-discarded-changes-a-backup-is-available = Verworpen wijzigingen. Een back-up is beschikbaar onder Acties.
core-git-discarded-changes-the-backup-was-kept = Wijzigingen verwijderd. De back-up is bewaard in Stashes.
core-git-return-to-the-original-branch-and = Ga terug naar de oorspronkelijke branch en commit voordat je deze actie ongedaan maakt of herhaalt; de Repository is gewijzigd.
core-git-this-branch-or-its-settings-changed = Deze branch of de instellingen ervan zijn gewijzigd na Ongedaan maken; weigeren om het te verwijderen.
core-git-the-deleted-branch-or-its-settings = De verwijderde branch of de instellingen ervan werden extern opnieuw gemaakt. Weigeren om ze te overschrijven.
core-git-the-renamed-branch-moved-or-no = De hernoemde branch is verplaatst of bestaat niet meer.
core-git-this-branch-has-changed-since-the = Deze branch is veranderd sinds de opgenomen actie; weigert zijn nieuwe commits te verwijderen.
core-git-return-to-the-created-branch-before = Ga terug naar de aangemaakte branch voordat je de creatie ongedaan maakt.
core-git-return-to-the-original-checkout-before = Keer terug naar de oorspronkelijke checkout voordat u de branch opnieuw maakt.
core-git-return-to-the-branch-and-commit = Ga terug naar de branch en commit waar deze reset werd uitgevoerd voordat je het ongedaan maakt of opnieuw doet.
core-git-stash-or-commit-your-changes-before = Stash of commit uw wijzigingen voordat u een hard reset ongedaan maakt of herhaalt.
core-git-the-working-tree-changed-after-undo = De werkboom is gewijzigd na Ongedaan maken. Verwijder de beoogde bestanden opnieuw in plaats van deze actie opnieuw uit te voeren.
core-git-check-out-another-branch-before-undoing = Check een andere branch uit voordat je deze snelle vooruitgang ongedaan maakt of opnieuw doet.
core-git-the-branch-moved-after-this-fast = De branch verplaatste zich na deze snelle vooruitgang; weigerde het ongedaan te maken of opnieuw te doen.
core-git-the-checkout-stash-is-no-longer = De checkout stash is niet langer in Stashes.
core-git-could-not-find-the-checkout-stash = Kon de checkout stash niet vinden: { $error }
core-git-the-working-tree-has-changes-or = De werkboom heeft wijzigingen of kon niet worden gecontroleerd. De stash is bewaard.
core-git-could-not-restore-the-checkout-stash = Kon de checkout stash niet herstellen. Deze is bewaard. { $message }
core-git-restored-the-stashed-changes = Gestashed wijzigingen hersteld.
core-git-restored-the-stashed-changes-review-stashes = De opgeslagen wijzigingen hersteld. Bekijk Stashes voor de opgeslagen kopie.
core-git-nothing-to-undo = Niets om ongedaan te maken
core-git-undo-successful = Ongedaan maken Succesvol: { $label }
core-git-undo-failed = Ongedaan maken mislukt: { $message }
core-git-nothing-to-redo = Geen te herstellen
core-git-redo-successful = Opnieuw succesvol: { $label }
core-git-redo-failed = Opnieuw doen mislukt: { $message }
core-git-cannot-safely-verify-a-non-utf = Een niet-UTF-8-bestandsnaam kan niet veilig worden geverifieerd voor Opnieuw.
core-git-saved-tag-target-invalid = Het opgeslagen tagdoel is ongeldig. De tag is niet gewijzigd.
core-git-persistent-undo-unavailable = Kon persistent Undo niet laden op { $path }: { $error }. De bestaande bestanden worden behouden. Herstel de opslag en start GitCraft opnieuw op voordat je de geschiedenis opslaat.
core-git-show-whitespace-changes-to-change-parts = Toon alle witruimtewijzigingen om een deel van deze diff te stage, te verwerpen, te stashen of terug te draaien.
core-git-select-paths-first = Selecteer ten minste één bestand.
core-git-resolution-saved-not-staged = { $file } opgeslagen in de werktree, maar GitCraft kon de oplossing niet stagen. Bekijk het werkbestand en de index. { $message }
core-git-keep-one-commit = Behoud minstens één commit wanneer je de hele branch herschrijft.
core-git-empty-pick = Voor deze cherry-pick zijn er geen wijzigingen meer om te committen. Kies Commit overslaan om verder te gaan.
core-git-revert-side = Terugdraaien van { $subject }
core-git-pick-paused = Cherry-pick gepauzeerd. Los de conflicten op en ga verder of sla deze commit over.
core-git-stash-path-collision = Verplaats of hernoem { $file } voordat je deze stash herstelt. Een niet-gevolgd bestand uit de stash zou een bestaand pad overschrijven.
core-git-discard-needs-history = GitCraft heeft een eerste commit nodig om een back-up van je bestanden te maken voordat je wijzigingen verwerpt. Maak eerst een commit.
core-git-push-reset-upstreams = Deze branch heeft meerdere upstreambranches. Verwijder de bestaande upstreamconfiguratie, stel één upstream in en push opnieuw.
core-git-pull-upstream-gone = De upstreambranch { $upstream } ontbreekt. Werk de externe branches bij met Fetch of kies een andere branch via Upstream instellen.
