graph-filter-branches-and-tags = Φιλτράρετε κλάδους και ετικέτες
graph-no-matching-branches-or-tags = Δεν υπάρχουν κλάδοι ή ετικέτες που να ταιριάζουν.
graph-check-out = Μετάβαση
graph-check-out-detached = Μετακίνηση σε απομονωμένο
graph-check-out-2 = Ελέγξτε έξω { $name }
graph-preset-name = Όνομα προρύθμισης
graph-save-graph-preset = Αποθήκη προεπιλογής γραφήματος
graph-save-preset = Αποθήκευση προκαθορισμένου
graph-a-graph-preset-already-uses-that = Μια προκαθορισμένη γραφική παράσταση χρησιμοποιεί ήδη αυτό το όνομα.
graph-the-checked-out-commit-is-outside = Ο επιλεγμένος Commit βρίσκεται εκτός της φορτωμένης ιστορίας.
graph-go-to-checked-out-commit = Πήγαινε στο Επιλεγμένο Commit

graph-column-width =
    { $column ->
        [refs] Πλάτος στηλών Κλάδου / Tag
        [graph] Πλάτος στηλών γραφήματος
        [message] Πλάτος στηλών Περιγραφής Commit
        [author] Πλάτος στηλών συγγραφέα
        [date] Πλάτος στηλών Ημερομηνίας / Ώρας Commit
        [sha] Πλάτος στηλών Sha
       *[changes] Πλάτος στηλών αλλαγών
    }

graph-drag-or-use-the-left-and = Σύρετε ή χρησιμοποιήστε το αριστερό και το δεξί βέλος για αλλαγή μεγέθους. Κάντε διπλό κλικ ή πατήστε Delete για επαναφορά.
graph-column-branch-tag = ΚΛΆΔΟΣ / ΕΤΙΚΈΤΑ
graph-go-to-the-pinned-branch = Μετάβαση στο καρφιτσωμένο κλάδο
graph-column-commit-message = Μήνυμα commit
graph-column-settings = Ρυθμίσεις στήλης
graph-columns = Στήλες
graph-author = Συντάκτης
graph-branch-tag = Κλάδος / Ετικέτα
graph-changes = Αλλαγές
graph-commit-date-time = Ημερομηνία / Ώρα Commit
graph-commit-description = Περιγραφή Commit
graph-graph = Γράφημα
graph-sha = Sha
graph-reset-column-widths = Επαναφορά πλατών στηλών
graph-reset-columns-to-default-layout = Επαναφορά στηλών στην προεπιλεγμένη διάταξη
graph-reset-columns-to-compact-layout = Επαναφορά στη συμπιεσμένη διάταξη
graph-customize-this-repository = Προσαρμογή αυτού του αποθετηρίου
graph-smart-branch-visibility-2 = Έξυπνη ορατότητα υποκαταστήματος
graph-save-current-layout = Αποθήκευση τρέχουσας διάταξης…
graph-use-profile-defaults = Χρήση προεπιλεγμένων προφίλ
graph-repository-graph-presets = Προεπιλογές Αποθετηρίου
graph-lazy-load-commits = Αργή Φόρτωση Commits στο Graph
graph-show-commit-description-in-graph = Εμφάνιση περιγραφής υποβολής στο γράφημα
graph-hidden-branches-tags = Κρυφά κλαδιά / Ετικέτες
graph-show = Εμφάνιση { $name }
graph-show-all = Εμφάνιση όλων των
graph-column-author = Συντάκτης
graph-column-commit-date-time = ΗΜΕΡΟΜΗΝΙΑ / ΩΡΑ COMMIT
graph-column-sha = SHA
graph-column-changes = Αλλαγές
graph-clear-filters = Καθαρισμός φίλτρων
graph-edit = Επεξεργασία
graph-committer-dates-through-utc = Ημερομηνίες καταχωριστή από { $from } έως και { $through } UTC
graph-committer-date-from-utc = Ημερομηνία commit από { $from } UTC
graph-committer-date-through-utc = Ημερομηνία commit μέσω { $through } UTC
graph-filtered-history = Το φιλτραρισμένο ιστορικό
graph-filtered-history-2 = Φιλτραρισμένο ιστορικό · { $detail }

graph-soloing-branches =
    { $count ->
        [one] Σόλο { $count } υποκατάστημα: { $names }
       *[other] Σόλοινγκ { $count } υποκαταστήματα: { $names }
    }

graph-stop-soloing = Σταμάτα να κάνεις σόλο
graph-first-bad-commit = Πρώτο κακό Commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect σε εξέλιξη · { $count } επισημισμένα · δοκιμάζοντας { $sha }
graph-reset-bisect = Τερματισμός διχοτόμησης
graph-no-commits-yet-make-the-first = Δεν υπάρχουν ακόμα commit. Δημιουργήστε το πρώτο στα δεξιά.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Δεν ήταν δυνατή η φόρτωση του ιστορικού.
graph-load-more-commits = Φόρτωση περισσότερων commits
graph-loading-more-commits = Φόρτωση περισσότερων commits…
graph-browse-branches-and-tags-on-this = Περιήγηση σε κλάδους και tags σε αυτό το Commit
graph-search-branches-and-tags-on-this = Αναζήτηση κλάδων και tags σε αυτό το Commit
graph-remote-branch = Απομακρυσμένο υποκατάστημα: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } αλλαγή χωρίς commit στο δέντρο εργασίας στη διαδρομή { $path }. Κάντε κλικ για άνοιγμα.
       *[other] { $count } αλλαγές χωρίς commit στο δέντρο εργασίας στη διαδρομή { $path }. Κάντε κλικ για άνοιγμα.
    }

graph-file-count =
    { $count ->
        [one] { $count } αρχείο
       *[other] { $count } αρχεία
    }

graph-search-commits-by-message-author-or = Αναζήτηση commit με βάση το μήνυμα, τον συγγραφέα ή το sha
graph-previous-shift-enter = Προηγούμενο (Shift+Enter)
graph-next-enter = Επόμενο (Πλήκτρο εισόδου)
graph-close-esc = Κλείσιμο (Esc)
graph-history-filters = Φίλτρα ιστορικού

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } φορτωμένο ταιριασμό
               *[other] { $count } φορτωμένοι ταιριασμοί
            }
       *[all]
            { $count ->
                [one] { $count } ταιριασμός
               *[other] { $count } αντιστοιχίες
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } από { $count } φορτωμένα αποτελέσματα
       *[all] { $position } από { $count } αποτελέσματα
    }

graph-searching-older-commits = Αναζήτηση παλαιότερων commits…
graph-search-older-commits = Αναζήτηση παλαιότερων commits
graph-could-not-load-older-commits = Δεν έγινε δυνατό να φορτωθούν παλαιότεροι commits

graph-pull-request =
    { "" }
    Αίτημα έλξης #{ $number }

graph-tag = Ετικέτα
graph-remote-branch-2 = Απομακρυσμένο υποκατάστημα
graph-current-branch = Το τρέχον υποκατάστημα
graph-local-branch = Τοπικό υποκατάστημα
graph-upstream-is-missing-locally-fetch-with = Το { $upstream } του worktree δεν υπάρχει τοπικά. Fetch με pruning ή ρυθμίστε νέο upstream.
graph-no-upstream-branch-configured = Δεν έχει ρυθμιστεί κανένας κλάδος ανώτερου επιπέδου.
graph-up-to-date-with-upstream = Ενημερωμένο με το τοπικό ref για το { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit μπροστά από το τοπικό αναφορά για { $upstream }.
       *[other] { $count } commits μπροστά από το τοπικό αναφορά για { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit πίσω από το τοπικό αναφορά για { $upstream }.
       *[other] { $count } commits πίσω από το τοπικό ref για { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } μπροστά και { $behind } πίσω από το τοπικό για { $upstream }.
graph-merging-into = Συγχώνευση { $incoming } σε { $current }
graph-rebasing-onto = Επανατοποθέτηση { $incoming } στο { $current }
graph-merge-in-progress = Συγχώνευση σε εξέλιξη
graph-rebase-in-progress = Rebase σε εξέλιξη

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick σε εξέλιξη
        [reverting] Revert σε εξέλιξη
        [applying-mailbox] Εισαγωγή patch σε εξέλιξη
       *[other] Σε εκτέλεση Git λειτουργίας
    }

graph-with-merge-conflicts = { $status } — Ανιχνεύθηκαν συγκρούσεις συγχώνευσης
graph-abort-merge = Ακύρωση συγχώνευσης

graph-abort-operation =
    { $operation ->
        [cherry-pick] Αποβολή Cherry-pick
        [revert] Αποβολή Revert
        [am] Αποβολή Patch Import
       *[other] Αποβολή Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Συνέχιση Cherry-pick
        [revert] Συνέχιση Revert
        [am] Συνέχιση Patch Import
       *[other] Συνέχιση Rebase
    }

graph-recovery = Ανάκτηση
graph-skip-commit = Αγνοήστε Commit
graph-git-could-not-verify-the-merge = Το Git δεν κατάφερε να επαληθεύσει τη συγχώνευση. Επεξεργαστείτε ξανά το αποθετήριο και δοκιμάστε ξανά.
graph-git-could-not-verify-the-operation = Το Git δεν μπόρεσε να επαληθεύσει τη λειτουργία. Ανανεώστε το αποθετήριο και προσπαθήστε ξανά.
graph-git-will-try-to-restore-the = Το Git θα προσπαθήσει να επαναφέρει τον index και το working tree από πριν τη συγχώνευση. Ελέγξτε τις Αλλαγές στο Working Changes μετά, ειδικά αν η συγχώνευση ξεκίνησε με τοπικές αλλαγές.
graph-git-will-return-the-branch-to = Το Git θα επιστρέψει το branch στην προ-rebase κορυφή του. Οι αλλαγές που έγιναν κατά το rebase μπορεί να χαθούν. Ελέγξτε τις Working Changes μετά για οποιοδήποτε επαναεφαρμοσμένο autostash.
graph-git-will-stop-this-operation-and = Το Git θα σταματήσει αυτήν την λειτουργία και θα προσπαθήσει να επαναφέρει την αρχική του κατάσταση. Οι λύσεις συγκρούσεων που έγιναν κατά τη διάρκεια της λειτουργίας μπορεί να χαθούν.
graph-the-git-operation-changed-review-the = Η λειτουργία του Git άλλαξε. Ελέγξτε την τρέχουσα κατάσταση πριν ακυρώσετε.
