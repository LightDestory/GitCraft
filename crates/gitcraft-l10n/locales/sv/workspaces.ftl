workspaces-failed = Misslyckades
workspaces-succeeded = Framgångsrikt
workspaces-scan-for-repositories = Skanna för arkiv

workspaces-checked-folders =
    { $count ->
        [one] Kontrollerade { $count } mapp
       *[other] Kontrollerade { $count } mappar
    }

workspaces-close = Stäng

workspaces-repositories-found =
    { $count ->
        [one] { $count } förråd hittades
       *[other] { $count } förråd hittades
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } länkat arbetsträd grupperat
       *[other] { $count } länkade arbetsträd grupperade
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } mapp kunde inte läsas
       *[other] { $count } mappar kunde inte läsas
    }

workspaces-filter-discovered-repositories = Filtrera upptäckta förråd
workspaces-select-visible = Välj synligt
workspaces-clear-visible = Rensa synliga
workspaces-selected-count = { $count } utvalda
workspaces-no-git-working-directories-found = Inga Git-arbetskataloger hittades.
workspaces-no-repositories-match-the-filter = Inga arkiv matchar filtret.
workspaces-already-in-favorites = Redan i Favoriter
workspaces-review-discovered-repositories = Granska upptäckta förråd
workspaces-add-to-favorites = Lägg till i favoriter

workspaces-added-to-favorites =
    { $count ->
        [one] Lägg till { $count } arkiv till Favoriter
       *[other] Lägg till { $count } arkiv till Favoriter
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Varning: { $count } fjärrförgrening kommer att raderas. Detta kan inte ångras.
       *[other] Varning: { $count } fjärrgrenar kommer att raderas. Detta kan inte ångras.
    }

workspaces-older-than-days = Äldre än (dagar):
workspaces-merge-status = Sammanslagningsstatus:
workspaces-any = Alla
workspaces-merged = Sammanslagna
workspaces-not-merged = Inte sammanslagna
workspaces-remote-status = Fjärrstatus:
workspaces-has-upstream = Har uppströms
workspaces-doesnt-have-upstream = Har inte uppströms
workspaces-upstream-gone = Uppström borta
workspaces-compare-patches-against-the-default-branch = Jämför patchar mot standardgrenen. Likvärdiga patchar kan ha olika commits.
workspaces-include-squash-and-rebase-merged-changes = Inkludera squash- och rebase-sammanslagna ändringar
workspaces-enter-the-age-in-whole-days = Ange åldern i hela dagar.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } av { $total } berättigad filial
       *[other] { $shown } av { $total } godkända filialer
    }

workspaces-select-all-branches = Välj alla grenar

workspaces-show-excluded =
    { $action ->
        [hide] Dölj exkluderat ({ $count })
       *[show] Visa exkluderat ({ $count })
    }

workspaces-default-branch = Standardgren
workspaces-checked-out-at = Checkat ut i { $worktree }
workspaces-loading = Laddar…
workspaces-no-branches-match-the-current-filters = Inga grenar matchar de aktuella filtren
workspaces-equivalent-patch = motsvarande patch
workspaces-not-merged-2 = inte sammanslagna
workspaces-upstream-branch-gone = { $upstream } (borta)
workspaces-none = Ingen
workspaces-upstream = Uppströms
workspaces-delete-remote-option = Fjärrarkiv
workspaces-also-delete-remote-branch = Ta också bort fjärrgren { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Ta bort { $count } gren
       *[other] Ta bort { $count } grenar
    }

workspaces-clean-up-local-branches = Rensa lokala grenar
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Slå på
workspaces-update = Uppdatering
workspaces-turn-off = Stäng av
workspaces-only-files-matching-these-patterns-stay = Endast filer som matchar dessa mönster stannar kvar i arbetskatalogen (en per rad, .gitignore-stil), allt annat finns kvar i förrådet.
workspaces-favorites = Favoriter
workspaces-open = Öppna
workspaces-recent = Senaste
workspaces-search-repositories = Sök efter arkiv
workspaces-scan-folder = Skanna mapp
workspaces-choose-a-folder-to-scan-for = Välj en mapp att söka efter Git-arkiv i
workspaces-read-the-working-copy-and-branch = Läs arbetskopian och grenstatusen igen
workspaces-refresh-status = Uppdatera status
workspaces-fetch-all = Hämta allt
workspaces-fetch-all-repositories = Hämta alla repository
workspaces-pull-all = Kör pull för alla
workspaces-pull-all-repositories = Hämta och integrera alla repository
workspaces-location = Plats
workspaces-repository = Arkiv
workspaces-resize-column = Ändra storlek på { $title } kolumn
workspaces-branch = Gren
workspaces-remove-all = Ta bort alla
workspaces-fetch = Hämta { $count }

workspaces-open-repositories =
    { $count ->
        [one] Öppna { $count } förråd
       *[other] Öppna { $count } förråd
    }

workspaces-no-results-found = Inga resultat hittades
workspaces-none-yet = Ingen ännu
workspaces-git-operation-running = Git-operation pågår
workspaces-add-repository-to-favorites = Lägg till förråd i favoriter
workspaces-remove-repository-from-favorites = Ta bort arkiv från Favoriter
workspaces-worktree-of = Arbetsträd för { $repository }
workspaces-fetch-repository = Hämta repository
workspaces-open-in-file-manager = Öppna i filhanteraren
workspaces-pull-repository = Hämta repository
workspaces-remove-repository = Ta bort förvar
workspaces-checked = Kontrollerade { $age }
workspaces-checking = Kontrollerar…
workspaces-the-repository-is-unavailable = Arkivet är otillgängligt.
workspaces-conflicts = Konflikter
workspaces-clean = Inga ändringar

workspaces-change-count =
    { $count ->
        [one] { $count } ändring
       *[other] { $count } ändringar
    }

workspaces-repository-management = Hantera arkiv
workspaces-no-repositories-to-fetch = Inga arkiv att hämta
workspaces-no-repositories-to-pull = Inga arkiv att hämta och integrera
workspaces-wait-for-the-repositories-being-pulled = Vänta tills arkiven som hämtas eller hämtas är klara
workspaces-wait-for-the-current-repository-operation = Vänta tills den aktuella lagringsåtgärden är klar innan du hämtar eller drar detta val

workspaces-bulk-progress =
    { $action ->
        [pull] Hämta arkiv ({ $done } av { $total } klara)…
       *[fetch] Hämta arkiv ({ $done } av { $total } klara)…
    }

workspaces-skipped-the-folder-no-longer-contains = Hoppat över { $path }. Mappen innehåller inte längre arbetsytans lagringsplats.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Hämtat { $done } av { $total } förråd
                       *[other] Hämtat { $done } av { $total } förråd
                    }
               *[fetch]
                    { $total ->
                        [one] Hämtat { $done } av { $total } förråd
                       *[other] Hämtat { $done } av { $total } förråd
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Hämtade { $done } från { $total } förråd; { $failed } misslyckades
                       *[other] Hämtade { $done } av { $total } förråd; { $failed } misslyckades
                    }
               *[fetch]
                    { $total ->
                        [one] Hämtade { $done } av { $total } förråd; { $failed } misslyckades
                       *[other] Hämtade { $done } av { $total } förråd; { $failed } misslyckades
                    }
            }
    }

workspaces-all-repositories = Alla förråd
workspaces-all-operations = Alla operationer
workspaces-any-result = Alla resultat
workspaces-copy-summary = Kopiera sammanfattning
workspaces-copy-the-time-operation-and-result = Kopiera tid, operation och resultat för varje matchande post.Kommandon, utdata och sökvägar till förvar utelämnas.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } av { $count } post
       *[other] { $shown } av { $count } poster
    }

workspaces-no-activity-matches-these-filters = Ingen aktivitet matchar dessa filter.
workspaces-no-git-activity-yet = Ingen Git-aktivitet ännu.
workspaces-command-duration = Kommando­varaktighet
workspaces-command-took-at-least-2-seconds = Kommandot tog minst 2 sekunder
workspaces-open-conflict = Öppna konflikt
workspaces-review-stash = Lämna omdöme om Stash
workspaces-activity-log = Aktivitetslogg för SQL
workspaces-plan-main-window = Huvudfönstret och vardagligt Git
workspaces-stage-1 = Steg 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Flikar, verktygsfält, paneler, commit-graf · Förbered, inchecka, ändra, kassera · Grenar, taggar, lägg undan · Hämta, hämta och integrera, skicka · Återställ / upprepa, sök, aktivitetslogg
workspaces-plan-deeper-graph-and-diffs = Djupare graf och diffs
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inlines / splittade diffar, radstaging, redigera och spara · Filhistorik och blame · Fler grafkolumner, ensam / dölj grenar · Jämför incheckningar, ladda mer historik, bilddiffar
workspaces-stage-2 = Steg 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktiv rebase · Konfliktlösare för merge · Omskriv, squash, ta bort
workspaces-rewriting-history-and-conflicts = Omskrivning av historia och konflikter
workspaces-stage-3 = Steg 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, arbetsträd, submoduler · Gitflow, LFS · Kredentialhanterare, SSH, GPG · Jobbkö med framsteg
workspaces-repository-management-and-accounts = Arkivhantering och konton
workspaces-stage-4 = Steg 4
workspaces-command-palette-built-in-terminal-workspaces = Kommandopalett · Inbyggd terminal · Arbetsytor, profiler, inställningar · Teman
workspaces-productivity = Produktivitet
workspaces-stage-5 = Steg 5
workspaces-online-services-ai-and-shipping = Onlinetjänster, AI och frakt
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull-förfrågningar, problem, Launchpad · Molnpatchar, team · AI-hjälpare, Agents-vy · Installationsprogram och uppdateringar
workspaces-stage-6 = Steg 6
workspaces-gitcraft-feature-plan = GitCraft funktionsplan
workspaces-plan-done = Klart
workspaces-plan-in-progress = Pågår
workspaces-plan-planned = Planerat
workspaces-workspace-heading = ARBETSYTA
workspaces-repositories-shown = { $shown } av { $total } visade
workspaces-workspaces = Arbetsytor
workspaces-workspace = Arbetsyta
workspaces-deleted-the-workspace = Raderat arbetsytan
workspaces-workspaces-heading = Arbetsytor
workspaces-new-workspace = Ny arbetsyta
workspaces-import = Importera
workspaces-editor-workspace-file = Redigerarens arbetsyta…
workspaces-gitcraft-workspace-file = GitCraft-arbetsyta…
workspaces-all-workspaces = ← Alla arbetsytor
workspaces-choose-a-code-workspace-file = Välj en .code-workspace-fil
workspaces-editor-workspace = Arbetsytan för redigerare
workspaces-created-the-workspace = Skapade { $name }-arbetsytan
workspaces-search-workspaces = Sök efter arbetsytor
workspaces-no-workspaces-yet-create-one-to = Inga arbetsytor ännu. Skapa en för att gruppera förråd.
workspaces-no-workspaces-match-this-search = Inga arbetsytor matchar denna sökning.

workspaces-repository-count =
    { $count ->
        [one] { $count } förråd
       *[other] { $count } förråd
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } förråd · { $missing } saknas
       *[other] { $count } arkiv · { $missing } saknas
    }

workspaces-delete-workspace = Ta bort arbetsyta
workspaces-export-workspace = Exportera arbetsytan
workspaces-edit-workspace = Redigera arbetsyta
workspaces-edit-the-workspace-name-and = Ändra arbetsytans namn och färg
workspaces-save-changes = Spara ändringar
workspaces-concurrent-edit = Profilen eller listan över arbetsytor ändrades i ett annat fönster. Kontrollera den aktuella arbetsytan och försök igen.
workspaces-updated-the-workspace = Uppdaterade { $name }-arbetsytan
workspaces-this-workspace = den här arbetsytan
workspaces-delete-the-workspace = Ta bort { $name }-arbetsytan?
workspaces-its-repositories-stay-on-disk-only = Dess arkiv förblir på disken. Endast arbetsytan tas bort.
workspaces-cancel = Avbryt
workspaces-select-a-workspace-to-see-its = Välj en arbetsyta för att se dess lagringsplatser och åtgärder.
workspaces-workspace-name = Namn på arbetsyta
workspaces-open-or-clone-some-repositories-first = Öppna eller klona några lagringsplatser först, eller lägg till dem från arbetsytans instrumentpanel.
workspaces-repositories = Arkiv
workspaces-clear = Rensa
workspaces-select-all = Välj alla
workspaces-create-workspace = Skapa en arbetsyta
