repo-base-version = Βασική έκδοση
repo-common-ancestor = Κοινός πρόγονος
repo-copy-base-version = Αντιγραφή βασικής έκδοσης
repo-the-base-file-is-empty = Το αρχείο βάσης είναι κενό.
repo-review-this-encoding-before-saving = Επανεξέταση αυτής της κωδικοποίησης πριν την αποθήκευση
repo-some-original-bytes-could-not-be = Ορισμένα αρχικά bytes δεν μπορούσαν να αποκωδικοποιηθούν. Επιλέξτε την σωστή κωδικοποίηση του αποθετηρίου για να διατηρηθούν. Η μετατροπή αυτής της εξόδου σε UTF-8 αποθηκεύει το εμφανιζόμενο κείμενο και μπορεί να αντικαταστήσει μη αποκωδικοποιήσιμα bytes.
repo-convert-output-to-utf-8 = Μετατροπή εξόδου σε UTF-8
repo-saved-conflict-markers-remain-to-resolve = Αποθηκευμένο { $file }; παραμένουν οι διαγνωστικές ετικέτες για επίλυση
repo-save-this-file-as-utf-8 = Αποθήκευση αυτού του αρχείου ως UTF-8;
repo-the-current-encoding-cannot-preserve-all = Η τρέχουσα κωδικοποίηση δεν μπορεί να διατηρήσει όλα τα χαρακτήρες. Το αρχικό αρχείο δεν έχει αλλάξει. Μετατρέψτε το σε UTF-8 με ετικέτα σειράς byte;
repo-save-as-utf-8 = Αποθήκευση ως UTF-8
repo-loading-conflict = Διένεξη φόρτωσης…
repo-keep-deletion = Διατήρηση διαγραφής
repo-keep-modified-file = Διατήρηση τροποποιημένου αρχείου
repo-take-current = Χρήση τρέχουσας έκδοσης ({ $branch })
repo-take-incoming = Χρήση εισερχόμενης έκδοσης ({ $branch })
repo-keep-current = Διατήρηση τρέχουσας
repo-keep-incoming = Διατήρηση εισερχόμενης
repo-previous-conflict = Προηγούμενη σύγκρουση
repo-next-conflict = Επόμενο συγκρουόμενο
repo-conflict-of = Συγκρουόμενο { $current } από { $total }
repo-next-unresolved-file = Επόμενο μη επιλυμένο αρχείο
repo-hide-base = Απόκρυψη βάσης
repo-show-base = Εμφάνιση βάσης
repo-inspect-the-common-ancestor-from-gits = Προβολή του κοινού προγόνου από το ευρετήριο συγκρούσεων του Git
repo-no-base-added-on-both-sides = Χωρίς βάση · Προστέθηκε και στις δύο πλευρές
repo-no-base-version = Καμία έκδοση βάσεων
repo-base-preview-unavailable-for-binary-conflicts = Η προεπισκόπηση της βάσης δεν είναι διαθέσιμη για συγκρούσεις δυαδικών αρχείων

repo-files-left =
    { $count ->
        [one] { $count } αρχείο έχει απομείνει
       *[other] { $count } αρχεία που απομένουν
    }

repo-deleted-in-modified-in = Διαγραμμένο στο { $deleted }, τροποποιημένο στο { $modified }.
repo-this-is-a-binary-file-so = Αυτό είναι ένα δυαδικό αρχείο, έτσι οι γραμμές του δεν μπορούν να συγχωνευθούν εδώ. Επιλέξτε ποια έκδοση να κρατήσετε με την επιλογή Λήψη τρέχουσα ή Λήψη εισερχόμενη.
repo-this-file-has-no-conflict-markers = Αυτό το αρχείο δεν έχει δείκτες διένεξης. Επιλέξτε ποια έκδοση να διατηρήσετε ή να την επισημάνετε ως επιλυμένη από τη λίστα αρχείων.
repo-take-all = Πάρτε τα όλα
repo-no-lines-on-this-side = (δεν υπάρχουν γραμμές σε αυτή την πλευρά)
repo-take-this-line = Πάρτε αυτή τη γραμμή
repo-conflict-markers-remain = Οι δείκτες σύγκρουσης παραμένουν

repo-conflicts-left =
    { $count ->
        [one] Απομένει { $count } διένεξη
       *[other] Απομένουν { $count } διενέξεις
    }

repo-edited-by-hand = Επεξεργασία με τη χειρός
repo-all-conflicts-decided = όλες οι συγκρούσεις αποφασίστηκαν
repo-output = Έξοδος
repo-create-conflict-chunks = Δημιουργία Τμημάτων Συγκρουμένων
repo-save-output = Αποθήκευση εξόδου
repo-type-in-the-output-directly = Πληκτρολογήστε απευθείας στην έξοδο
repo-auto-resolve-with-ai = Αυτόματη επίλυση με AI
repo-resolving = Επίλυση…
repo-ask-the-ai-preferences-ai-to = Ζητήστε από την τεχνητή νοημοσύνη ({ core-ai-settings }) να συγχωνεύσει και τις δύο πλευρές. Ελέγξτε το αποτέλεσμα πριν το αποθηκεύσετε

repo-ai-confidence =
    { $confidence ->
        [high] Υψηλή εμπιστοσύνη
        [medium] Μέτρια εμπιστοσύνη
       *[low] Χαμηλή εμπιστοσύνη
    }

repo-the-conflict-or-your-output-changed = Η σύγκρουση ή το αποτέλεσμά σας άλλαξε. Η πρόταση της τεχνητής νοημοσύνης δεν εφαρμόστηκε επειδή ήταν παρωχημένη.
repo-the-output-was-being-saved-so = Η έξοδος αποθηκεύεται, οπότε δεν εφαρμόστηκε η πρόταση της AI. Ζητήστε ξανά αφού ολοκληρωθεί η αποθήκευση.
repo-the-update-is-installing-so-the-ai = Το GitCraft εγκαθιστά ενημέρωση, οπότε δεν εφαρμόστηκε η πρόταση της AI.
repo-ai-suggestion-is-in-the-output = Η πρόταση είναι στην έξοδο - την αναθεωρήστε, στη συνέχεια αποθηκεύστε την έξοδο
repo-file-history = Ιστορικό αρχείων
repo-close-esc = Κλείσιμο (Esc)
repo-apply-gits-blame-ignore-lists-including = Εφαρμογή των λιστών αγνοούμε των Git για το blame, συμπεριλαμβανομένων των .git-blame-ignore-revs όταν υπάρχουν
repo-ignore-revisions = Παράβλεψη αναθεωρήσεων
repo-blame = Blame
repo-history = Ιστορικό
repo-could-not-load-file-history = Δεν ήταν δυνατή η φόρτωση του ιστορικού αρχείων: { $error }
repo-retry = Επαναλάβετε
repo-loading-history = Ιστορικό φόρτωσης…
repo-no-commits-touch-this-file = Καμία υποβολή δεν αγγίζει αυτό το αρχείο.
repo-working-folder-current = Φάκελος εργασίας (τρέχουσα)
repo-copied-from = Από αντιγραφή
repo-renamed-from = Μετονομάστηκε από
repo-path-then = Μονοπάτι τότε: { $path }
repo-double-click-to-view-on-the = Κάντε διπλό κλικ για να δείτε στο γράφημα

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Κάντε διπλό κλικ για να δείτε στο γράφημα

repo-load-older-history = Φόρτωση παλαιότερου ιστορικού
repo-loading-older-history = Φόρτωση παλαιότερου ιστορικού…
repo-retry-older-history = Δοκιμάστε ξανά παλαιότερο ιστορικό
repo-view-on-graph = Προβολή στο γράφημα
repo-loading-blame = Φόρτωση blame…
repo-loading-file-history = Φόρτωση ιστορικού αρχείων…
repo-select-a-revision-from-this-files = Επιλογή μιας ρεβίσας από την φορτωμένη ιστορία αυτού του αρχείου για να δείτε το blame της.
repo-this-commit-is-outside-the-loaded = Αυτή η υποβολή είναι εκτός του γραφήματος που έχει φορτωθεί ή των τρεχόντων φίλτρων του. Το Ιστορικό αρχείων είναι ακόμα ανοιχτό.
repo-loading = Φόρτωση…
repo-this-file-exceeds-the-preview-limit = Αυτό το αρχείο υπερβαίνει το όριο προεπισκόπησης. Ανοίξτε το σε εξωτερικό επεξεργαστή για να το ελέγξετε.
repo-binary-file = Βinaire αρχείο

repo-blame-line-count =
    { $count ->
        [one] { $count } γραμμή
       *[other] { $count } γραμμές
    }

repo-copy-file-text = Αντιγραφή κειμένου αρχείου
repo-you = Εσύ
repo-blame-uncommitted = Μη ολοκληρωμένα

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Κάντε κλικ για να δείτε στο γράφημα

repo-not-committed-yet = Δεν έχει δεσμευτεί ακόμα
repo-blame-revision-actions = Δράσεις Blame revision
repo-view-previous-revision = Προβολή προηγούμενης αναθεώρησης
repo-no-previous-revision = Δεν υπάρχει προηγούμενη αναθεώρηση
repo-view-originating-commit = Προέλευση Commit
repo-copy-commit-sha = Αντιγραφή SHA Commit
repo-detached = Αποσυνδεδεμένο { $sha }
repo-no-remote = Όχι απομακρυσμένο
repo-last-fetch-failed = Τελευταία αποτυχία fetch
repo-auto-fetch-off = Αυτόματη απομακρυσμένη
repo-fetch-pending = Περιμένει fetch
repo-fetch-overdue = Αποσήμαντο fetch
repo-fetched-recently = Απομακρυσμένο πρόσφατα
repo-local-work = Τοπική εργασία
repo-reviews = Αξιολογήσεις
repo-open-a-repository-to-see-its = Άνοιγμα αποθετηρίου για να δείτε τις εργασίες σας, τα worktrees και την κατάσταση fetch.
repo-open-a-repository = Άνοιγμα αποθετηρίου
repo-filter-repositories-or-branches = Φιλτράρισμα αποθετηρίων ή κλάδων
repo-no-open-repositories-match-this-filter = Δεν υπάρχουν ανοιχτά αποθετήρια που να ταιριάζουν με αυτό το φίλτρο.
repo-open-a-git-repository = Άνοιγμα αποθετηρίου Git
repo-merge-in-progress = Συγχώνευση σε εξέλιξη
repo-rebase-in-progress = Rebase σε εξέλιξη
repo-cherry-pick-in-progress = Cherry-pick σε εξέλιξη
repo-revert-in-progress = Revert σε εξέλιξη
repo-git-operation-in-progress = Σε εκτέλεση Git λειτουργίας
repo-repository-unavailable = Αποθετήριο μη διαθέσιμο
repo-repository-unavailable-showing-last-known-detail = Αποθετήριο μη διαθέσιμο. Εμφανίζονται οι τελευταίες γνωστές λεπτομέρειες.
repo-working-tree-clean = Δέντρο εργασίας καθαρό
repo-staged-and-unstaged = Έτοιμα { $staged } · Μη προετοιμασμένα { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } συνδεδεμένο δέντρο εργασίας
       *[other] { $count } συνδεδεμένα δέντρα εργασίας
    }

repo-last-successful-fetch = Τελευταία επιτυχημένη fetch { $time }
repo-repository-details-pending = Λεπτομέρειες αποθετηρίου σε εκκρεμότητα
repo-open-working-changes = Ανοιχτές αλλαγές εργασίας
repo-open-working-changes-for = Ανοιχτές Αλλαγές Εργασίας για { $repository }
repo-there-are-no-commits-to-rebase = Δεν υπάρχουν commits για rebase.
repo-some-selected-commits-are-no-longer = Μερικές επιλεγμένες υποβολές δεν εμφανίζονται πλέον στο γράφημα. Επιλέξτε τις ξανά.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick ενός merge commit ξεχωριστά για να επιλέξετε τον γονέα με τον οποίο να τον συγκρίνετε.
repo-no-commits-to-review = Δεν υπάρχουν commits για review
repo-and-more = Και { $count } ακόμα.

repo-merge-commits-excluded =
    Τα merge commits απαιτούν cherry-pick ξεχωριστά για να επιλεγεί ο γονέας. Εξέταση των άλλων επιλεγμένων commits;

    Αποκλεισμένο από το σχέδιο
    { $names }

repo-review-commits =
    { $count ->
        [one] Εξέταση { $count } Commit
       *[other] Εξέταση { $count } Commits
    }

repo-review-selected-commits = Review επιλεγμένων commits

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Η μετονομασία αλλάζει το αναγνωριστικό αυτής της υποβολής. Ελέγξτε το μήνυμα πριν την αποθήκευση. Μπορείτε να το αναιρέσετε με το κουμπί Αναίρεση.
        [one] Η μετονομασία αλλάζει το αναγνωριστικό αυτής της υποβολής και τα αναγνωριστικά { $newer } νεότερης υποβολής. Ελέγξτε το μήνυμα πριν την αποθήκευση. Μπορείτε να το αναιρέσετε με το κουμπί Αναίρεση.
       *[other] Η μετονομασία αλλάζει το αναγνωριστικό αυτής της υποβολής και τα αναγνωριστικά { $newer } νεότερων υποβολών. Ελέγξτε το μήνυμα πριν την αποθήκευση. Μπορείτε να αναιρέσετε αυτήν την ενέργεια με το κουμπί Αναίρεση.
    }

repo-commit-message-first-line-is-the = Μήνυμα υποβολής (η πρώτη γραμμή είναι η περίληψη)
repo-rename-commit = Αλλαγή ονόματος commit

repo-drop-commits-confirm =
    { $count ->
        [one] Είστε σίγουροι ότι θέλετε να διαγράψετε { $count } commit;
       *[other] Είστε σίγουροι ότι θέλετε να διαγράψετε { $count } commits;
    }

repo-pick-commits-next-to-each-other = Επιλέξτε υποβολές δίπλα-δίπλα στον κλάδο που έχει αναληφθεί για να τις συμπιέσετε.
repo-pick-commits-next-to-each-other-2 = Επιλογή commits δίπλα-δίπλα για να τα σπάσετε (squash).
repo-there-is-no-older-commit-to = Δεν υπάρχει παλαιότερη υποβολή για να συμπιέσουμε.
repo-pick = Επιλογή
repo-reword = Επαναδιατύπωση
repo-squash = Squash
repo-fixup = Διόρθωση
repo-edit = Επεξεργασία
repo-drop = Απόρριψη commit
repo-interactive-cherry-pick = Διαδραστική Cherry Pick
repo-interactive-rebase = Διαδραστική Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit σε { $onto }
       *[other] Cherry picking { $count } commits σε { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Επανατοποθέτηση { $count } υποβολής στην { $onto }
       *[other] Επανατοποθέτηση { $count } υποβολών στις { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing { $count } commit στο αρχικό σημείο ιστορίας
       *[other] Rebasing { $count } commits στο αρχικό σημείο ιστορίας
    }

repo-cancel-esc = Ακύρωση (Esc)
repo-newest-at-the-top-drag-rows = Νέστερο στην κορυφή. Κάντε κλικ στις γραμμές ή χρησιμοποιήστε Ctrl+↑ ↓ για επανατοποθέτηση. Το squash συνδυάζει τα μηνύματα, το Fixup διατηρεί το πρώτο μήνυμα και το Edit σταματά για αλλαγές.
repo-skip-checks-that-git-allows-rewording = Παράλειψη ελέγχων που επιτρέπει το Git να επαναδιατύπωσε για να παρακάμψει
repo-move-down-ctrl = Μετακίνηση προς τα κάτω (Ctrl+↓)
repo-move-up-ctrl = Κουνήσου πάνω (Ctrl+↑)
repo-finish-editing-the-message-first = Ολοκληρώστε πρώτα την επεξεργασία του μηνύματος
repo-run-after-this-commit = Εκτέλεση μετά από αυτή την υποβολή
repo-optional-shell-command = Προαιρετική εντολή κελύφους
repo-run = Εκτέλεση { $command }
repo-update-message = Ενημέρωση μηνύματος
repo-cancel = Ακύρωση
repo-start-cherry-pick = Ξεκίνησε Cherry Pick
repo-start-rebase = Ξεκίνησε Rebase
repo-cancel-cherry-pick = Ακύρωση Cherry Pick
repo-cancel-rebase = Ακύρωση Rebase
repo-reset = Επαναφορά
repo-autosquash = Αυτόματη συμπίεση

repo-commits-kept =
    { $total ->
        [one] { $kept } από { $total } commit διατηρημένο
       *[other] { $kept } από { $total } commits διατηρημένα
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } από { $total } υποβολή διατηρήθηκε · η πρώτη υποβολή θα επιλεγεί επειδή δεν έχει προηγούμενη υποβολή για να συνδυαστεί με αυτήν
       *[other] { $kept } από { $total } υποβολές διατηρήθηκαν · η πρώτη υποβολή θα επιλεγεί επειδή δεν έχει προηγούμενη υποβολή για να συνδυαστεί με αυτήν
    }

repo-failed-at = Το { $name } απέτυχε στο { $time }.
repo-last-succeeded-at = Το { $name } ολοκληρώθηκε τελευταία στις { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Ανάκτηση όλων
repo-no-matching-fetch-recorded-in-this = Δεν καταγράφηκε ταιριαστικό fetch σε αυτή τη συνεδρία GitCraft.
repo-create-branch = Δημιουργία κλάδου
repo-rename-branch = Μετονομασία κλάδου
repo-delete-branch = Διαγραφή κλάδου
repo-checkout = Μετάβαση
repo-set-upstream = Ρύθμιση upstream
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Συγχώνευση
repo-abort-merge = Ακύρωση συγχώνευσης
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Εφαρμογή Stash
repo-create-branch-from-stash = Δημιουργία branch από stash
repo-discard-changes = Απώλεια αλλαγών
repo-delete-file = Διαγραφή αρχείου
repo-download-lfs-object = Λήψη αντικειμένου LFS
repo-restore-lfs-working-file = Επαναφορά αρχείου εργασίας LFS
repo-update-submodule-url = Ενημέρωση URL υπο-αποθετηρίου
repo-git-operation = Λειτουργία Git
repo-staging = Προετοιμασία…
repo-staging-all-changes = Staging όλων των αλλαγών…
repo-unstaging = Απεστολή από Staging…
repo-unstaging-all-changes = Απεστολή όλων των αλλαγών…
repo-updating = Ενημέρωση…
repo-fetching = Ανάκτηση…
repo-fetching-history = Ανάκτηση ιστορικού…
repo-pulling = Ανάκτηση (Pull)…
repo-pushing = Σπρώχνοντας…
repo-pushing-tag = Αποστολή ετικέτας…
repo-deleting-remote-tag = Διαγραφή απομακρυσμένου tag…
repo-committing = Καταχώριση commit…
repo-checking-out = Εντοπισμός…
repo-checking-out-remote-branch = Έλεγχος απομακρυσμένου υποκαταστήματος…
repo-merging = Συγχώνευση…
repo-rebasing = Αλλαγή βάσης…
repo-downloading-lfs-object = Λήψη αντικειμένου LFS…
repo-restoring-lfs-working-file = Επαναφορά αρχείου εργασίας LFS…
repo-stashing = Προσωρινή αποθήκευση…
repo-working = Εργασία…
repo-the-repository-read-stopped-unexpectedly = Η ανάγνωση του αποθετηρίου σταμάτησε απροσδόκητα.
repo-gitcraft-stopped-receiving-file-change-events = Το GitCraft σταμάτησε να λαμβάνει γεγονότα αλλαγών αρχείων από το σύστημα, οπότε οι αλλαγές που έγιναν εκτός του μπορεί να μην εμφανιστούν μέχρι να ανανεώσετε: { $error }
repo-changes-made-outside-gitcraft-wont-show = Οι αλλαγές που έγιναν εκτός του GitCraft δεν θα εμφανιστούν μέχρι να ανανεώσετε: { $error }
repo-the-repository-is-no-longer-open = Το αποθετήριο δεν είναι πλέον ανοιχτό.
repo-choose-what-to-do-with-your = Επιλέξτε τι να κάνετε με τις μη υποβληθείσες αλλαγές σας πριν από την ανάληψη ελέγχου { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Εισαγωγή αλλαγών: μεταφορά συμβατών διορθώσεων και διατήρηση των staged files ως staged.

repo-checkout-stash-and-commit =
    { "" }

    Stash: αποθηκεύστε τα έτοιμα, μη προετοιμασμένα και μη παρακολουχούμενα αλλαγές σε ένα ονομασμένο stash.

    Commit πρώτα: παραμείνετε στον τρέχοντα κλάδο και ανοίξτε το παράθυρο commit.

repo-checkout-discard-details =
    { "" }

    Απόρριψη: διαγραφή μη υποβληθεισών αλλαγών μετά την επιβεβαίωση.

repo-local-changes-block-checkout = Τοπικές αλλαγές μπλοκάρουν checkout
repo-switch-with-uncommitted-changes = Μετάβαση με μη υποβληθείσες αλλαγές;
repo-bring-changes = Φέρτε τις αλλαγές
repo-stash-and-continue = Stash και συνέχισε
repo-stash-and-switch = Αποθήκευση σε stash και αλλαγή κλάδου
repo-commit-first = Commit πρώτα
repo-discard-and-switch = Απόρριψη αλλαγών και αλλαγή κλάδου
repo-discard-changes-and-switch = Απόρριψη αλλαγών και εναλλαγή;
repo-staged-unstaged-and-untracked-changes-will = Πριν από τη μετάβαση στο { $target } θα απορριφθούν οι αλλαγές εντός και εκτός ευρετηρίου και τα μη παρακολουθούμενα αρχεία. Το GitCraft διατηρεί αντίγραφο ασφαλείας για επαναφορά.
repo-pull-integrates-changes-from-your-configured = { " " }Το Pull ενσωματώνει αλλαγές από το ρυθμισμένο upstream σας και μπορεί να σας ζητήσει να κάνετε πρώτα stash τις τοπικές επεξεργασίες.

repo-the-remote-branch-has-commits-you =
    Το απομακρυσμένο branch έχει commits που δεν έχεις. Fetch { $remote } για να δεις τις τελευταίες αναφορές.{ $pull }

    Το Force Push στέλνει το { $branch } στο { $remote }/{ $destination }, αντικαθιστώντας την ελεγμένη κορυφή του remote. Το Git αρνείται την ενημέρωση εάν οι αλλαγές του remote αλλάξουν ξανά.

repo-push-rejected = Η ώθηση απορρίφθηκε
repo-fetch-remote = Ανάκτηση από απομακρυσμένο αποθετήριο
repo-force-push = Αναγκαστική προώθηση
repo-no-remote-to-push-to = Δεν υπάρχει τηλεχειριστήριο για να ωθήσετε
repo-this-repository-has-no-remote-to = Αυτό το αποθετήριο δεν έχει απομακρυσμένο για να κάνετε push. Θέλετε να προσθέσετε ένα; Συνδέστε μια υπάρχουσα URL ή δημιουργήστε ένα αποθετήριο σε λογαριασμό φιλοξενίας που συνδέεται.
repo-add-remote = Προσθήκη απομακρυσμένου αποθετηρίου
repo-update-push-destination = Ενημέρωση προορισμού ώθησης
repo-the-remote-or-push-destination-needs = Η απομακρυσμένη ή η προορισμός push απαιτεί μια νέα εξέταση. Fetch των remotes, ελέγξτε τον προορισμό και τις τελευταίες του commits, και στη συνέχεια δοκιμάστε ξανά το Push για να ελέγξετε την νέα κατάσταση. Το Pull σας καθοδηγεί μέσω της προσωρινής αποθήκευσης των τοπικών επεξεργασιών εάν αυτές εμποδίζουν την ενσωμάτωση.
repo-fetch-remotes = Fetch απομακρυσμένων
repo-remote-rejected-the-push = Το τηλεχειριστήριο απέρριψε την ώθηση

repo-review-the-servers-reason-and-use =
    Ελέγξτε τον λόγο του διακομιστή και χρησιμοποιήστε έναν επιτρεπόμενο προορισμό ή επιλύστε την αναφερόμενη απαίτηση πριν προσπαθήσετε ξανά.

    { $details }

repo-open-terminal = Άνοιγμα τερματικού
repo-local-changes-block-the-pull = Τοπικές αλλαγές μπλοκάρουν το pull
repo-stash-and-pull = Stash και Pull
repo-ssh-found-a-different-key-than = Το SSH εντόπισε διαφορετικό κλειδί από το αποθηκευμένο για αυτόν τον διακομιστή. Ζητήστε από τον διαχειριστή να επιβεβαιώσει το νέο αποτύπωμα. Μετά την επιβεβαίωση ενημερώστε την εγγραφή του διακομιστή στο αρχείο known_hosts του SSH και δοκιμάστε ξανά την εντολή Git.
repo-ssh-could-not-verify-the-servers = Το SSH δεν μπόρεσε να επαληθεύσει την ταυτότητα του διακομιστή. Ελέγξτε το αναμενόμενο αποτύπωμα με τον πάροχο ή τον διαχειριστή του διακομιστή. Εκτελέστε ξανά την εντολή Git σε τερματικό και αποδεχτείτε το κλειδί μόνο αν το αποτύπωμα συμφωνεί.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Fingerprint που αναφέρει το SSH: { $fingerprint }

repo-ssh-host-key-changed = Το κλειδί του διακομιστή SSH άλλαξε
repo-ssh-host-key-needs-verification = Χρειάζεται επαλήθευση του κλειδιού του διακομιστή SSH

repo-working-in-repositories =
    { $count ->
        [one] Εργασία σε { $count } αποθετήριο…
       *[other] Εργασία σε { $count } αποθετήρια…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Αφαιρέθηκε { $count } αρχείο αντιγράφων ασφαλείας .orig
       *[other] Αφαιρέθηκαν { $count } αρχεία αντιγράφων ασφαλείας .orig
    }

repo-squash-merge-into = Σκουός συγχώνευση { $branch } σε { $into }
repo-all = Όλα
repo-changes = Αλλαγές
repo-behind = Πίσω
repo-missing = Ελλείπουσα
repo-workspace = Χώρος εργασίας
repo-add-from-hosting-services = Προσθήκη από υπηρεσίες φιλοξενίας
repo-close = Κλείσιμο
repo-search-repositories = Αναζήτηση αποθετηρίων
repo-clone-with = Κλώνος με
repo-for-newly-added-repositories = για τα νεοπροστιθέμενα αποθετήρια
repo-no-hosting-account-is-connected-connect = Δεν είναι συνδεδεμένο κανένα λογαριασμό φιλοξενίας. Συνδεθείτε στο GitHub, GitLab, Bitbucket ή Azure DevOps στις Προτιμήσεις για να δούμε τα αποθετήρια σας.
repo-loading-repositories = Φόρτωση αποθετηρίων…
repo-no-repositories = Δεν υπάρχουν αποθετήρια.
repo-private = Ιδιωτικό

repo-add-count-repositories =
    { $count ->
        [one] Προσθήκη { $count } αποθετηρίου
       *[other] Προσθήκη { $count } αποθετηρίων
    }

repo-clone-after-adding = Κλώνος μετά την προσθήκη
repo-open-integrations = Ανοιχτές ενοποιήσεις
repo-select-at-least-one-repository = Επιλέξτε τουλάχιστον ένα αποθετήριο

repo-added-repositories-to-workspace =
    { $count ->
        [one] Προστέθηκε { $count } αποθετήριο στο χώρο εργασίας
       *[other] Προστέθηκαν { $count } αποθετήρια στο χώρο εργασίας
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Αυτό το αποθετήριο βρίσκεται ήδη στο χώρο εργασίας
       *[other] Αυτά τα αποθετήρια βρίσκονται ήδη στο χώρο εργασίας
    }

repo-choose-where-to-clone-the-new = Επιλέξτε πού θα κλωνοποιήσετε τα νέα αποθετήρια
repo-this-workspace-no-longer-exists = Αυτός ο χώρος εργασίας δεν υπάρχει πλέον.
repo-change-workspace-colour = Αλλαγή χρώματος χώρου εργασίας
repo-workspace-colour = Χρώμα χώρου εργασίας
repo-colour = Χρώμα { $number }
repo-export = Εξαγωγή
repo-save-this-workspace-as-a-file = Αποθηκεύστε αυτό το workspace ως αρχείο για κοινή χρήση ή ασφάλιση
repo-add-a-folder-a-remote-url = Προσθέστε έναν φάκελο, μια απομακρυσμένη URL ή ένα φιλοξενημένο αποθετήριο
repo-add-repositories = Προσθήκη αποθετηρίων

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } συγκρουση
               *[other] { $count } συγκρούσεις
            }
        [changes] { $count } με αλλαγές
        [behind] { $count } πίσω
       *[missing] { $count } χαμένοι
    }

repo-read-branch-and-working-copy-status = Ανάγνωση της κατάστασης κλάδου και αντιγράφου εργασίας ξανά
repo-refresh = Ανανέωση
repo-fetch-every-cloned-repository = Fetch κάθε αποθετήριο
repo-pull-all = Τράβα τα όλα
repo-pull-every-cloned-repository = Τραβήξτε κάθε κλωνοποιημένο αποθετήριο
repo-open-all = Ανοίξτε τα όλα
repo-open-every-cloned-repository-in-tabs = Άνοιγμα κάθε κλωνοποιημένου αποθετηρίου σε καρτέλες
repo-clone-missing = Ο κλώνος λείπει
repo-clone-the-missing-repositories-that-have = Κλώνος των αποθετηρίων που λείπουν και έχουν αποθηκευμένο απομακρυσμένο
repo-this-workspace-has-no-repositories-yet = Αυτό το workspace δεν έχει αποθετήρια ακόμα. Προσθέστε έναν φάκελο ή μια απομακρυσμένη URL.
repo-no-repositories-to-show = Δεν υπάρχουν αποθετήρια για εμφάνιση.
repo-no-repositories-match-this-search-or = Δεν υπάρχουν αποθετήρια που να ταιριάζουν με αυτή την αναζήτηση ή το φίλτρο.
repo-choose-where-to-clone-the-missing = Επιλέξτε πού να κλωνοποιήσετε τα αποθετήρια που λείπουν
repo-removed-the-repository-from-the-workspace = Αφαιρέθηκε το αποθετήριο από το χώρο εργασίας
repo-choose-where-to-clone-the-repository = Επιλέξτε πού θα κλωνοποιηθεί το αποθετήριο
repo-choose-the-repository-folder = Επιλέξτε το φάκελο αποθετηρίου
repo-export-workspace = Εξαγωγή χώρου εργασίας
repo-gitcraft-workspace = Χώρος εργασίας GitCraft
repo-could-not-write-the-workspace = Δεν κατάφερε να γράψει το workspace: { $error }
repo-exported-the-workspace-to = Εξήχθη ο χώρος εργασίας στο { $file }
repo-choose-a-gitcraft-workspace-file = Επιλέξτε αρχείο workspace GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Εισήχθη { $count } αποθετήριο σε { $name }
       *[other] Εισήχθησαν { $count } αποθετήρια σε { $name }
    }

repo-remote-url = Απομακρυσμένη διεύθυνση URL
repo-local-folder = Τοπικός φάκελος
repo-add-a-local-folder-a-remote = Προσθήκη τοπικού φακέλου, απομακρυσμένης URL για κλωνοποίηση αργότερα, ή αποθετηρίων ανοιχτών στο GitCraft.
repo-browse-hosted-repositories = Περιήγηση σε φιλοξενούμενα αποθετήρια…
repo-add = Προσθήκη
repo-enter-a-repository-url-or-path = Εισάγετε URL ή δρόμο αποθετηρίου, χωρίς επιλογές εντολών
repo-is-not-a-git-repository = Το { $folder } δεν είναι αποθετήριο Git
repo-choose-a-folder-enter-a-remote = Επιλέξτε ένα φάκελο, εισάγετε ένα απομακρυσμένο ή επιλέξτε ένα αποθετήριο
repo-choose-a-repository-to-add = Επιλέξτε ένα αποθετήριο για να προσθέσετε
repo-no-missing-repository-has-a-saved = Δεν υπάρχει αποθετήριο που έχει αποθηκευμένη απομακρυσμένη. Χρησιμοποιήστε Locate… για σύνδεση υπάρχοντος φακέλου.
repo-every-repository-in-this-workspace-is = Κάθε αποθετήριο σε αυτόν τον χώρο εργασίας βρίσκεται ήδη σε αυτόν το υπολογιστή

repo-cloning-repositories =
    { $count ->
        [one] Κλώνωση { $count } αποθετηρίου…
       *[other] Κλώνωση { $count } αποθετηρίων…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Κλάδωσε { $count } από { $total } αποθετήριο, αλλά το workspace άλλαξε κατά τη διάρκεια. Clones: { $locations }
       *[other] Κλάδω { $count } από { $total } αποθετήρια, αλλά το workspace άλλαξε κατά τη διάρκεια. Κλάδοι: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Κλωνοποιήθηκε { $count } από { $total } αποθετήριο
       *[other] Κλωνοποιημένα { $count } από { $total } αποθετήρια
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Κλωνοποιήθηκε το { $count } από { $total } αποθετήρια. { $errors }
       *[other] Κλωνοποιήθηκαν { $count } από { $total } αποθετήρια. { $errors }
    }

repo-has-a-different-origin = Το { $folder } έχει διαφορετική προέλευση ({ $remote })
repo-linked = Σύνδεσμος { $name }
repo-not-cloned = Δεν είναι κλωνοποιημένα
repo-folder-not-found = Η σελίδα δε βρέθηκε
repo-checking = Επαλήθευση…

repo-double-click-to-open =
    { $remote }
    { $path }
    Κάντε διπλό κλικ για να ανοίξετε

repo-double-click-to-open-2 =
    { $subtitle }
    Κάντε διπλό κλικ για να ανοίξετε

repo-open-repository = Άνοιγμα αποθετηρίου
repo-fetch-repository = Fetch αποθετήριο
repo-pull-repository = Τραβήξτε το αποθετήριο
repo-open-in-file-manager = Άνοιγμα στο διαχειριστή αρχείων
repo-remove-from-workspace = Κατάργηση από το χώρο εργασίας
repo-clone-this-repository = Κλώνος αυτού του αποθετηρίου
repo-clone = Κλωνοποίηση
repo-use-a-folder-that-already-has = Χρήση ενός φακέλου που έχει ήδη αυτό το αποθετήριο
repo-locate = Εντοπίστε…
repo-unavailable = Μη διαθέσιμο
repo-conflicts = Συγκρούσεις
repo-clean = Χωρίς αλλαγές
repo-undo-pick = Απώλεια Επίλυσης
repo-redo-pick = Επαναφορά Επίλυσης
repo-next-unpicked = Επόμενο μη επιλυμένο μπλοκ
repo-search-output = Βρες στην Έξοδο
repo-confirm-output-link = Άνοιγμα αυτής της σύνδεσης από την έξοδο διένεξης στο πρόγραμμα περιήγησής σας;
