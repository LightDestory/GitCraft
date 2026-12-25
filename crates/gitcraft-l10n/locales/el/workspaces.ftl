workspaces-failed = Αποτυχία
workspaces-succeeded = Επιτυχία
workspaces-scan-for-repositories = Σάρωση για αποθετήρια

workspaces-checked-folders =
    { $count ->
        [one] Έλεγχος { $count } φακέλου
       *[other] Έλεγξε { $count } φακέλους
    }

workspaces-close = Κλείσιμο

workspaces-repositories-found =
    { $count ->
        [one] { $count } αποθετήριο βρέθηκε
       *[other] { $count } αποθετήρια βρέθηκαν
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } ομαδοποιημένο worktree
       *[other] { $count } ομαδοποιημένα worktrees
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } φάκελος δεν μπορούσε να διαβαστεί
       *[other] { $count } φάκελοι δεν μπορούσαν να διαβαστούν
    }

workspaces-filter-discovered-repositories = Φιλτράρετε τα ανακαλυφθέντα αποθετήρια
workspaces-select-visible = Επιλέξτε ορατό
workspaces-clear-visible = Καθαρίστε το ορατό
workspaces-selected-count = { $count } επιλεγμένα
workspaces-no-git-working-directories-found = Δεν βρέθηκαν Git εργασιακές διευθύνσεις.
workspaces-no-repositories-match-the-filter = Δεν υπάρχουν αποθετήρια που να ταιριάζουν με το φίλτρο.
workspaces-already-in-favorites = Ήδη στα Αγαπημένα
workspaces-review-discovered-repositories = Αποκαλύψτε αποθετήρια.
workspaces-add-to-favorites = Προσθήκη στα αγαπημένα

workspaces-added-to-favorites =
    { $count ->
        [one] Προστέθηκε { $count } αποθετήριο στα Αγαπημένα
       *[other] Προστέθηκαν { $count } αποθετήρια στα Αγαπημένα
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Προειδοποίηση: { $count } απομακρυσμένος κλάδος θα διαγραφεί. Αυτό δεν μπορεί να αναιρεθεί.
       *[other] Προειδοποίηση: { $count } απομακρυσμένοι κλάδοι θα διαγραφούν. Αυτό δεν μπορεί να αναιρεθεί.
    }

workspaces-older-than-days = Παλαιότερο από (ημέρες):
workspaces-merge-status = Κατάσταση συγχώνευσης:
workspaces-any = Οποιοδήποτε
workspaces-merged = Συγχωνευμένο
workspaces-not-merged = Δεν συγχωνεύθηκε
workspaces-remote-status = Κατάσταση απομακρυσμένου:
workspaces-has-upstream = Έχει upstream
workspaces-doesnt-have-upstream = Δεν έχει upstream
workspaces-upstream-gone = Upstream χα perdido
workspaces-compare-patches-against-the-default-branch = Συγκρίνετε τις επιδιορθώσεις με τον προεπιλεγμένο κλάδο. Ισοδύναμες επιδιορθώσει μπορεί να έχουν διαφορετικές υποβολές.
workspaces-include-squash-and-rebase-merged-changes = Περιλαμβάνετε αλλαγές που έχουν συγχώνευση squash και rebase.
workspaces-enter-the-age-in-whole-days = Εισαγάγετε την ηλικία σε ολόκληρες ημέρες.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } από { $total } έτοιμο κλάδο
       *[other] { $shown } από { $total } έτοιμα κλάδια
    }

workspaces-select-all-branches = Επιλέξτε όλα τα υποκαταστήματα

workspaces-show-excluded =
    { $action ->
        [hide] Απόκρυψη εξαιρουμένων ({ $count })
       *[show] Εμφάνιση αποκλεισμένων ({ $count })
    }

workspaces-default-branch = Προεπιλεγμένος κλάδος
workspaces-checked-out-at = Έλεγχο σε { $worktree }
workspaces-loading = Φόρτωση…
workspaces-no-branches-match-the-current-filters = Δεν υπάρχουν κλάδοι που να ταιριάζουν με τα τρέχοντα φίλτρα
workspaces-equivalent-patch = ισοδύναμο έμπλαστρο
workspaces-not-merged-2 = δεν συγχωνεύθηκε
workspaces-upstream-branch-gone = { $upstream } (χα perdido)
workspaces-none = Κανένα
workspaces-upstream = Ανάντη κλάδος
workspaces-delete-remote-option = Απομακρυσμένα
workspaces-also-delete-remote-branch = Διαγράψτε επίσης το απομακρυσμένο υποκατάστημα { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Διαγραφή { $count } κλάδου
       *[other] Διαγραφή { $count } κλάδων
    }

workspaces-clean-up-local-branches = Καθαρισμός τοπικών κλάδων
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Ενεργοποίηση
workspaces-update = Ενημέρωση
workspaces-turn-off = Απενεργοποίηση
workspaces-only-files-matching-these-patterns-stay = Μόνο τα αρχεία που ταιριάζουν σε αυτά τα μοτίβα παραμένουν στον φάκελο εργασίας (ένα ανά γραμμή, στυλ .gitignore). Όλα τα άλλα παραμένουν στο αποθετήριο.
workspaces-favorites = Αγαπημένα
workspaces-open = Άνοιγμα
workspaces-recent = Πρόσφατα
workspaces-search-repositories = Αναζήτηση αποθετηρίων
workspaces-scan-folder = Σάρωση φακέλου
workspaces-choose-a-folder-to-scan-for = Επιλέξτε έναν φάκελο για να σκανάρει για αποθετήρια Git.
workspaces-read-the-working-copy-and-branch = Διαβάστε ξανά το αντίγραφο εργασίας και την κατάσταση του κλάδου
workspaces-refresh-status = Ανανέωση κατάστασης
workspaces-fetch-all = Ανάκτηση όλων
workspaces-fetch-all-repositories = Fetch όλα τα αποθετήρια
workspaces-pull-all = Τράβα τα όλα
workspaces-pull-all-repositories = Pull όλα τα αποθετήρια
workspaces-location = Τοποθεσία
workspaces-repository = Αποθετήριο
workspaces-resize-column = Αλλαγή μεγέθους στήλης { $title }
workspaces-branch = Κλάδος
workspaces-remove-all = Αφαίρεση όλων των
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] Άνοιγμα { $count } αποθετηρίου
       *[other] Ανοίξτε { $count } αποθετήρια
    }

workspaces-no-results-found = Δεν βρέθηκαν αποτελέσματα
workspaces-none-yet = Καμία ακόμα
workspaces-git-operation-running = Εκτέλεση Git λειτουργίας
workspaces-add-repository-to-favorites = Προσθήκη αποθετηρίου στα αγαπημένα
workspaces-remove-repository-from-favorites = Αφαίρεση αποθετηρίου από τα αγαπημένα
workspaces-worktree-of = worktree του { $repository }
workspaces-fetch-repository = Fetch αποθετήριο
workspaces-open-in-file-manager = Άνοιγμα στη Διαχείριση Αρχείων
workspaces-pull-repository = Τραβήξτε το αποθετήριο
workspaces-remove-repository = Κατάργηση αποθετηρίου
workspaces-checked = Έλεγχο { $age }
workspaces-checking = Επαλήθευση…
workspaces-the-repository-is-unavailable = Το αποθετήριο είναι μη διαθέσιμο.
workspaces-conflicts = Συγκρούσεις
workspaces-clean = Χωρίς αλλαγές

workspaces-change-count =
    { $count ->
        [one] { $count } αλλαγή
       *[other] { $count } αλλαγές
    }

workspaces-repository-management = Διαχείριση αποθετηρίων
workspaces-no-repositories-to-fetch = Δεν υπάρχουν αποθετήρια για fetch
workspaces-no-repositories-to-pull = Δεν υπάρχουν αποθετήρια για να τραβήξετε
workspaces-wait-for-the-repositories-being-pulled = Περιμένετε να ολοκληρωθούν τα repositories που τραβούνται ή δόκιμαζονται
workspaces-wait-for-the-current-repository-operation = Περιμένετε μέχρι να ολοκληρωθεί η τρέχουσα λειτουργία αποθετηρίου πριν από την ανάκτηση ή την έλξη αυτής της επιλογής

workspaces-bulk-progress =
    { $action ->
        [pull] Ανάκτηση αποθετηρίων ({ $done } από { $total } ολοκληρωμένα)…
       *[fetch] Λήψη αποθετηρίων ({ $done } από { $total } ολοκληρωμένα)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. Ο φάκελος δεν περιέχει πλέον το αποθετήριο χώρου εργασίας.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Ανελήφθη { $done } από { $total } αποθετήριο
                       *[other] Ελήφθησαν αλλαγές από { $done } από τα { $total } αποθετήρια
                    }
               *[fetch]
                    { $total ->
                        [one] Λήψη { $done } από { $total } αποθετήριο
                       *[other] Ανάκτηση { $done } από { $total } αποθετήρια
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Ανελήφθησαν { $done } από { $total } αποθετήριο, { $failed } απέτυχαν
                       *[other] Ελήφθησαν αλλαγές από { $done } από τα { $total } αποθετήρια, { $failed } απέτυχαν
                    }
               *[fetch]
                    { $total ->
                        [one] Λήψη { $done } από { $total } αποθετήριο, { $failed } απέτυχε
                       *[other] Ανάκτηση { $done } από { $total } αποθετήρια, { $failed } απέτυχαν
                    }
            }
    }

workspaces-all-repositories = Όλα τα αποθετήρια
workspaces-all-operations = Όλες οι λειτουργίες
workspaces-any-result = Οποιοδήποτε αποτέλεσμα
workspaces-copy-summary = Αντιγραφή της περίληψης
workspaces-copy-the-time-operation-and-result = Αντιγράφει την ώρα, τη λειτουργία και το αποτέλεσμα για κάθε καταχώρηση που ταιριάζει. Οι εντολές, η έξοδος και οι διαδρομές αποθετηρίου παραλείπονται.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } από { $count } καταχώρηση
       *[other] { $shown } από { $count } καταχωρήσεις
    }

workspaces-no-activity-matches-these-filters = Δεν υπάρχει δραστηριότητα που να ταιριάζει με αυτά τα φίλτρα.
workspaces-no-git-activity-yet = Καμία Git δραστηριότητα ακόμα.
workspaces-command-duration = Διάρκεια εντολής
workspaces-command-took-at-least-2-seconds = Η εντολή πήρε τουλάχιστον 2 δευτερόλεπτα
workspaces-open-conflict = Ανοικτή σύγκρουση
workspaces-review-stash = Εξέταση Stash
workspaces-activity-log = Αρχείο καταγραφής δραστηριότητας
workspaces-plan-main-window = Κύρια οθόνη και καθημερινός Git
workspaces-stage-1 = Φάση 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Τάμπες, γραμμή εργαλείων, πάνελ, διάγραμμα commit · Ετοιμάσματα, commit, τροποποίηση, απορρίψεις · Κλάδοι, tags, stashes · Fetch, Pull, Push · Απύρωση / επαναφορά, αναζήτηση, ιστορικό δραστηριότητας
workspaces-plan-deeper-graph-and-diffs = Βαθύτερο γράφημα και διαφορές
workspaces-hunk-inline-split-diffs-line-staging = Hunks / inline / split diffs, staging lines, edit and save · Ιστορικό αρχείων και blame · Περισσότελες στήλες γραφήματος, μόνο / κρύψιμο κλάδων · Σύγκριση commits, φόρτωση περισσότερου ιστορικού, εικόνες diffs
workspaces-stage-2 = Φάση 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Διαδραστική rebase · Εργαλείο συγκρούσεων συγχώνευσης · Επαναδιατύπωση, squash, διαγραφή
workspaces-rewriting-history-and-conflicts = Ξαναγράφοντας την ιστορία και τις συγκρούσεις
workspaces-stage-3 = Φάση 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, worktrees, submodules · Gitflow, LFS · Διαχειριστής πιστοποιητικών, SSH, GPG · Λίστα εργασιών με προοδευτικό
workspaces-repository-management-and-accounts = Διαχείριση αποθετηρίου και λογαριασμοί
workspaces-stage-4 = Φάση 4
workspaces-command-palette-built-in-terminal-workspaces = Παλέτα εντολών · Ενσωματωμένο τερματικό · Χώροι εργασίας, προφίλ, προτιμήσεις · Θέματα
workspaces-productivity = Παραγωγικότητα
workspaces-stage-5 = Φάση 5
workspaces-online-services-ai-and-shipping = Online υπηρεσίες, AI και αποστολή
workspaces-pull-requests-issues-launchpad-cloud-patches = Αιτήματα έλξης, θέματα, Επιδιορθώσεις σύννεφων, ομάδες · Βοηθοί τεχνητής νοημοσύνης, προβολή πράκτορων · Προγράμματα εγκατάστασης και ενημερώσεις
workspaces-stage-6 = Φάση 6
workspaces-gitcraft-feature-plan = Σχέδιο χαρακτηριστικών του GitCraft
workspaces-plan-done = Ολοκληρώθηκε
workspaces-plan-in-progress = Σε εξέλιξη
workspaces-plan-planned = Προγραμματισμένο
workspaces-workspace-heading = ΧΏΡΟΣ ΕΡΓΑΣΊΑΣ
workspaces-repositories-shown = { $shown } από { $total } εμφανίζονται
workspaces-workspaces = Χώροι εργασίας
workspaces-workspace = Χώρος εργασίας
workspaces-deleted-the-workspace = Διαγράψαμε το χώρο εργασίας
workspaces-workspaces-heading = Χώροι εργασίας
workspaces-new-workspace = Νέος χώρος εργασίας
workspaces-import = Εισαγωγή
workspaces-editor-workspace-file = Αρχείο χώρου εργασίας του προγράμματος επεξεργασίας…
workspaces-gitcraft-workspace-file = Αρχείο χώρου εργασίας GitCraft…
workspaces-all-workspaces = ← Όλοι οι χώροι εργασίας
workspaces-choose-a-code-workspace-file = Επιλέξτε αρχείο .code-workspace
workspaces-editor-workspace = Χώρος εργασίας προγράμματος επεξεργασίας
workspaces-created-the-workspace = Δημιουργήθηκε ο χώρος εργασίας { $name }
workspaces-search-workspaces = Αναζήτηση χώρων εργασίας
workspaces-no-workspaces-yet-create-one-to = Δεν υπάρχουν χώροι εργασίας ακόμα. Δημιουργήστε έναν για να ομαδοποιήσετε τα αποθετήρια.
workspaces-no-workspaces-match-this-search = Δεν υπάρχουν χώροι εργασίας που να ταιριάζουν με αυτήν την αναζήτηση.

workspaces-repository-count =
    { $count ->
        [one] { $count } αποθετήριο
       *[other] { $count } αποθετήρια
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } αποθετήριο · { $missing } λείπουν
       *[other] { $count } αποθετήρια · { $missing } λείπουν
    }

workspaces-delete-workspace = Διαγραφή χώρου εργασίας
workspaces-export-workspace = Εξαγωγή χώρου εργασίας
workspaces-edit-workspace = Επεξεργασία χώρου εργασίας
workspaces-edit-the-workspace-name-and = Αλλαγή ονόματος και χρώματος του χώρου εργασίας
workspaces-save-changes = Αποθήκευση αλλαγών
workspaces-concurrent-edit = Το προφίλ ή η λίστα χώρων εργασίας άλλαξε σε άλλο παράθυρο. Ελέγξτε τον τρέχοντα χώρο εργασίας και δοκιμάστε ξανά.
workspaces-updated-the-workspace = Ενημερώθηκε ο χώρος εργασίας { $name }
workspaces-this-workspace = Αυτός ο χώρος εργασίας
workspaces-delete-the-workspace = Διαγραφή του χώρου εργασίας { $name };
workspaces-its-repositories-stay-on-disk-only = Τα αποθετήριά του παραμένουν στο δίσκο. Μόνο ο χώρος εργασίας αφαιρείται.
workspaces-cancel = Ακύρωση
workspaces-select-a-workspace-to-see-its = Επιλέξτε ένα χώρο εργασίας για να δείτε τα αποθετήρια και τις ενέργειές του.
workspaces-workspace-name = Όνομα χώρου εργασίας
workspaces-open-or-clone-some-repositories-first = Ανοίξτε ή κλωνοποιήστε πρώτα κάποια αποθετήρια ή προσθέστε τα από τον πίνακα εργαλείων του χώρου εργασίας.
workspaces-repositories = Αποθετήρια
workspaces-clear = Καθαρίστε
workspaces-select-all = Επιλέξτε όλα τα προϊόντα
workspaces-create-workspace = Δημιουργία χώρου εργασίας
