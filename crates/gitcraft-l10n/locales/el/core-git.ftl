core-git-the-branch-commit-or-push-destination = Ο προορισμός κλάδου, υποβολής ή ώθησης άλλαξε ενώ ελέγχετε το απομακρυσμένο.
core-git-force-push-requires-a-local-branch = Το force push απαιτεί τοπικό κλάδο.
core-git-the-current-branch-is-no-longer = Το τρέχον υποκατάστημα δεν είναι πλέον διαθέσιμο.
core-git-set-a-single-push-destination-for = Ορίστε μια μοναδική προορισμό push για αυτόν τον κλάδο πριν κάνετε forced push.
core-git-this-push-mapping-requires-an-explicit = Αυτή η push mapping απαιτεί έναν ρητό προορισμό πριν το force push.
core-git-the-push-destination-could-not-be = Δεν ήταν δυνατή η επίλυση του προορισμού ώθησης.
core-git-force-push-requires-a-branch-destination = Το force push απαιτεί προορισμό κλάδου.
core-git-force-push-requires-one-explicitly-reviewed = Η αναγκαστική push απαιτεί μία ρητά επιλεγμένη URL push.

core-git-enter-a-name =
    { $kind ->
        [branch] Εισαγάγετε ένα όνομα κλάδου.
       *[tag] Εισαγάγετε ένα όνομα ετικέτας.
    }

core-git-unknown-git-reference-type = Άγνωστος τύπος αναφοράς Git.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Εισάγετε ένα έγκυρο όνομα κλάδου. Το Git διατηρεί τα αρχικά δashes και ορισμένα χαρακτήρες.
       *[tag] Εισάγετε ένα έγκυρο όνομα tag. Το Git διατηρεί τα αρχικά δashes και ορισμένα χαρακτήρες.
    }

core-git-no-local-changes-to-save = Δεν υπάρχουν τοπικές αλλαγές για αποθήκευση
core-git-there-are-no-changes-to-discard = Δεν υπάρχουν αλλαγές για απόρριψη.
core-git-resolve-the-conflicts-in-working-changes = Λύστε τις συγκρούσεις στα Εργασιακά Αλλαγές. Ο Stash διατηρήθηκε.
core-git-pulled-successfully-but-reapplying-your-local = Εξήχθη με επιτυχία, αλλά η εκ νέου εφαρμογή των τοπικών αλλαγών σας προκάλεσε διενέξεις.
core-git-checkout-and-restore-stashed-changes = checkout { $to } και αποκαταστήστε τις αποθηκευμένες αλλαγές.
core-git-undo-checkout = Ολοκλήρωση αγοράς { $to }
core-git-create-branch = δημιουργία υποκαταστήματος { $name }
core-git-delete-branch = διαγραφή κλάδου { $name }
core-git-undo-rename-branch = μετονομασία { $from } σε { $to }
core-git-create-tag = δημιουργία tag { $name }
core-git-undo-reset = επαναφορά
core-git-delete-tag = Διαγραφή ετικέτας { $name }
core-git-discard-changes = Απώλεια αλλαγών
core-git-undo-history-exceeds-the-storage-limit = Το ιστορικό αναίρεσης υπερβαίνει το όριο αποθήκευσης.
core-git-undo-history-is-not-a-regular-file = Το ιστορικό αναίρεσης δεν είναι ένα κανονικό αρχείο.
core-git-invalid-undo-storage-path = Παράμετρος αποθήκευσης undo μη έγκυρος.
core-git-operation-branch = Κλάδος
core-git-operation-checkout = Μετάβαση
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Διαμόρφωση
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Εξέταση
core-git-operation-merge = Συγχώνευση
core-git-operation-other = Άλλα
core-git-operation-patch = Έμπλαστρο
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Απομακρυσμένα
core-git-operation-repository-setup = Ρύθμιση αποθετηρίου
core-git-operation-revert = Revert
core-git-operation-stage = Προετοιμασία
core-git-operation-stash = Stash
core-git-operation-submodule = Υπομονάδα
core-git-operation-tag = Ετικέτα
core-git-operation-undo = Αναίρεση
core-git-operation-working-changes = Εργασίες
core-git-operation-worktree = Δέντρο εργασίας
core-git-save-undo-history = Αποθήκευση ιστορικού αναίρεσης
core-git-cancelled = Ακυρώθηκε
core-git-finish-or-abort-the-current-merge = Ολοκληρώστε ή ακυρώστε τη τρέχουσα συγχώνευση, rebase ή επανάληψη πριν το stash. Διατηρήθηκε το κράτος συγκρούσεων του.
core-git-choose-how-to-handle-your-uncommitted = Επιλέξτε πώς να διαχειριστείτε τις μη αποθηκευμένες αλλαγές σας πριν το checkout.

core-git-could-not-save-local-changes-in =
    Δεν έγινε αποθήκευση των τοπικών αλλαγών στο stash.

    { $message }

core-git-could-not-verify-the-stash-git = Δεν έγινε επαλήθευση του Git Stash που δημιουργήθηκε. Ελέγξτε τα Stashes πριν αλλάξετε.
core-git-your-local-changes-are-saved-in = Οι τοπικές σας αλλαγές αποθηκεύτηκαν στο stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } δεν είναι πλέον διαθέσιμο. Ανανεώστε το αποθετήριο και προσπαθήστε ξανά.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; ελέγξτε και κάντε commit τα έτοιμα αρχεία.
core-git-merged = Συγχωνεύτηκε το { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Ο προορισμός ανάληψης ελέγχου δεν είναι διαθέσιμος. Ανανεώστε το αποθετήριο και προσπαθήστε ξανά.
core-git-already-checked-out = Έχετε ήδη κάνει έλεγχο { $target }
core-git-changes-before-checking-out = Αλλαγές πριν από την αναχώρηση { $target }
core-git-checked-out = Έλεγχος { $target }

core-git-local-changes-block-this-checkout =
    Οι τοπικές αλλαγές εμποδίζουν αυτήν την ανάληψη ελέγχου.

    { $message }

core-git-that-remote-branch-is-no-longer = Αυτός ο απομακρυσμένος κλάδος δεν είναι πλέον διαθέσιμος. Ανανεώστε το αποθετήριο και προσπαθήστε ξανά.
core-git-local-branch-does-not-track-create = Ο τοπικός κλάδος '{ $local }' δεν ακολουθεί το '{ $remote_branch }'. Δημιουργήστε έναν τοπικό κλάδο με διαφορετικό όνομα από το επιλεγμένο απομακρυσμένο commit, ή αλλάξτε ρητά το upstream του πριν το κάνετε checkout.
core-git-changes-before-checking-out-2 = Αλλαγές πριν από την αναχώρηση { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Το τοπικό υποκατάστημα άλλαξε κατά την ολοκλήρωση της αγοράς. Ανανεώστε και δοκιμάστε ξανά.

core-git-the-local-branch-is-checked-out =
    { $error }

    Το τοπικό υποκατάστημα { $local } έχει κλείσει.

core-git-the-local-branch-changed-during-the = Ο τοπικός κλάδος άλλαξε κατά τη διάρκεια της γρήγορης προώθησης. Ανανεώστε και ελέγξτε την τρέχουσα κατάσταση του.
core-git-checked-out-and-fast-forwarded-it = Έλεγξα το { $local } και το προώθησα στο { $remote_branch }
core-git-fast-forwarded-to = Γρήγορη προώθηση { $local } έως { $remote_branch }
core-git-undo-fast-forward = Γρήγορη προώθηση του { $branch }
core-git-checked-out-2 = Έλεγχος { $local }
core-git-is-already-up-to-date-with = Το τοπικό κλάδο { $local } είναι ήδη ενημερωμένος με το { $remote_branch }.
core-git-is-ahead-of = Το { $local } είναι μπροστά από το { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = Το { $local } έχει απο diverge από το { $remote_branch }. Συγχώνευση ή rebase για να τα συνδυάσετε.
core-git-checked-out-3 = Έλεγχος { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } άλλαξε κατά την ολοκλήρωση της αγοράς, έτσι το { $local } δεν ήταν συνδεδεμένο με αυτό.
core-git-could-not-be-linked-to = { $message } { $local } δεν μπορούσε να συνδεθεί με { $remote_branch }: { $detail }
core-git-linked-to = Συνδέεται με { $local } έως { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Επιλέξτε ένα γονικό αρχείο αυτής της υποβολής συγχώνευσης (1–{ $count }).
core-git-cherry-picked-commit = Εφαρμογή commit
core-git-reverted-commit = Έγινε αναίρεση του commit
core-git-the-selected-stash-no-longer-exists = Το επιλεγμένο stash δεν υπάρχει πλέον. Επεξεργαστείτε τη λίστα Stashes και δοκιμάστε ξανά.
core-git-staged = Έτοιμα
core-git-unstaged = Μη προετοιμασμένα
core-git-staged-all-changes = Έτοιμα όλα τα αλλαγμένα
core-git-unstaged-all-changes = Μη προετοιμασμένα όλα τα αλλαγμένα
core-git-the-file-has-no-containing-folder = Το αρχείο δεν βρίσκεται σε φάκελο.
core-git-only-regular-files-inside-the-current = Μόνο τα κανονικά αρχεία μέσα στον τρέχοντα κατάλογο εργασίας μπορούν να διαγραφούν.
core-git-this-file-is-no-longer-in = Αυτό το αρχείο δεν είναι πλέον στις αλλαγές εργασίας. Ανανεώστε πριν το διαγράψετε.
core-git-could-not-delete = Δεν ήταν δυνατή η διαγραφή { $file }: { $error }
core-git-deleted-from-the-working-directory = Διαγράφηκε το { $file } από τον κατάλογο εργασίας
core-git-the-working-changes-no-longer-match = Οι αλλαγές εργασίας δεν ταιριάζουν πλέον με αυτήν την προεπισκόπηση. Ελέγξτε τις ξανά πριν τις απορρίψετε.
core-git-restored-discarded-changes = Επαναφορά απορριφθέντων αλλαγών
core-git-resolve-and-stage-every-conflicted-file = Λύστε και κάντε stage κάθε συγκρουσμένο αρχείο πριν κάνετε commit. Το Commit All δεν μπορεί να λύσει συγκρούσεις αυτόματα.
core-git-type-a-commit-summary-first = Πρώτα πληκτρολογήστε μια περίληψη commit
core-git-amend-commit = Τροποποίηση commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Αλλαγή προηγούμενου commit
core-git-committed = Δεσμευμένο
core-git-the-pull-request-has-an-invalid = Το αίτημα έλξης έχει μια μη έγκυρη υποβολή πηγής.
core-git-the-pull-request-changed-during-checkout = Το αίτημα έλξης άλλαξε κατά τη διάρκεια του ολοκλήρωσης της αγοράς. Ανανεώστε το και προσπαθήστε ξανά.
core-git-checked-out-the-pull-requests-source = Έλεγξετε το αρχικό commit της αιτήματος συγχώνευσης

core-git-created-branch-but-could-not-check =
    Δημιουργήθηκε το υποκατάστημα { $name }, αλλά δεν μπορούσε να το πάρει.

    { $message }

core-git-created-and-checked-out = Δημιουργήθηκε και ελέγχθηκε { $name }
core-git-created-branch = Δημιουργήθηκε υποκατάστημα { $name }
core-git-the-local-branch-is-protected-or = Ο τοπικός κλάδος είναι προστατευμένος ή δεν ταιριάζει πλέον με τη συγχωνευμένη υποβολή.
core-git-deleted = Διαγράφηκε { $name }
core-git-the-remote-branch-is-no-longer = Το απομακρυσμένο υποκατάστημα δεν έχει πλέον ρυθμιστεί.
core-git-the-remote-branch-name-is-invalid = Ο όρος του απομακρυσμένου κλάδου είναι άχρηστος.
core-git-deleted-2 = Διαγράφηκε { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Ο κλάδος του ανώτερου ρεύματος άλλαξε. Ανανεώστε και προσπαθήστε ξανά.
core-git-the-branchs-upstream-configuration-has-several = Η διαμόρφωση του κλάδου έχει πολλές καταχωρήσεις. Διορθώστε την πριν διαγράψετε τον απομακρυσμένο κλάδο.
core-git-the-branchs-upstream-isnt-a-remote = Ο κλάδος που βρίσκεται πάνω δεν είναι απομακρυσμένος κλάδος.
core-git-pushes-to-several-or-no-addresses = { $remote } ωθεί σε πολλές ή καμία διεύθυνση. Διαγράψτε το { $remote_branch } ξεχωριστά.
core-git-could-not-check-s-default-branch = Δεν ήταν δυνατός ο έλεγχος του προεπιλεγμένου κλάδου του { $remote }, επομένως δεν διαγράφηκε τίποτα: { $message }
core-git-doesnt-report-a-default-branch-so = Το { $remote } δεν αναφέρει έναν προεπιλεγμένο κλάδο, οπότε τίποτα δεν διαγράφηκε. Διαγράψτε το { $remote_branch } ξεχωριστά.
core-git-is-the-remotes-default-branch-delete = Το { $remote_branch } είναι ο προεπιλεγμένος κλάδος του απομακρυσμένου. Διαγράψτε μόνο το { $name }, ή αλλάξτε τον προεπιλεγμένο κλάδο στον φιλοξενούμενο πρώτα.
core-git-deleted-locally-could-not-delete = Διαγράφηκε το { $name } τοπικά. Δεν έγινε δυνατό να διαγραφεί το { $remote_branch }: { $message }
core-git-deleted-and = Διαγραμμένο { $name } και { $remote_branch }
core-git-renamed-to = Μετονομάστηκε { $old } έως { $new }
core-git-created-tag = Δημιουργήθηκε ετικέτα { $name }
core-git-deleted-tag = Διαγραμμένη ετικέτα { $name }
core-git-choose-a-valid-tag-name = Επιλέξτε ένα έγκυρο όνομα ετικέτας.
core-git-the-selected-remote-no-longer-exists = Το επιλεγμένο τηλεχειριστήριο δεν υπάρχει πλέον.
core-git-local-tag-no-longer-exists = Η τοπική ετικέτα { $name } δεν υπάρχει πλέον.

core-git-pushed-tag =
    { $action ->
        [delete] Διαγραμμένο tag { $name } από { $remote }
       *[push] Έγινε push της ετικέτας { $name } στο { $remote }
    }

core-git-fetched-all-remotes = Έλεγξε όλα τα απομακρυσμένα
core-git-check-out-a-local-branch-before = Ελέγξτε ένα τοπικό υποκατάστημα πριν τραβήξετε.
core-git-set-an-upstream-branch-before-pulling = Ορίστε ένα κλάδο κατάντη πριν τραβήξετε.
core-git-pulled-fast-forward-only = Τραβηγμένο (μόνο γρήγορη προώθηση)
core-git-pulled-rebase = Έλεγξε (rebase)
core-git-pulled = Έλεγξε
core-git-pull-local-branch = pull (τοπικός κλάδος)
core-git-review-the-branch-and-destination-again = Επανεξέταστε τον κλάδο και τον προορισμό πριν κάνετε forced push.
core-git-the-branch-commit-push-destination-or = Ο κλάδος, η υποβολή, ο προορισμός ώθησης ή η απομακρυσμένη συμβουλή άλλαξαν μετά την επιβεβαίωση.
core-git-pushed-the-reviewed-commit = Έγινε push του ελεγμένου commit
core-git-push-is-not-available-when-in = Το Push δεν είναι διαθέσιμο όταν βρίσκεστε σε κατάσταση detached HEAD
core-git-this-repository-has-no-remote-to = Αυτό το αποθετήριο δεν έχει απομακρυσμένο για push. Προσθέστε ένα πρώτα.
core-git-pushed-2 = Έγινε push του κλάδου { $branch }
core-git-force-pushed = Έγινε αναγκαστικό push του { $name }
core-git-local-branch-no-longer-exists = Ο τοπικός κλάδος { $branch } δεν υπάρχει πλέον.
core-git-choose-a-server-remote-for-this = Επιλέξτε έναν απομακρυσμένο διακομιστή για αυτόν τον κλάδο πριν την ώθηση.
core-git-the-branch-upstream-must-point-to = Ο κλάδος που βρίσκεται σε ανώτερο επίπεδο πρέπει να δείχνει σε έναν απομακρυσμένο κλάδο.
core-git-the-branch-no-longer-exists = Το υποκατάστημα δεν υπάρχει πλέον.
core-git-the-branchs-upstream-changed-during-the = Ο upstream του κλάδου άλλαξε κατά τη διάρκεια του fetch. Δοκιμάστε ξανά.
core-git-the-branch-or-its-upstream-no = Ο κλάδος ή ο ανώτερος κλάδος του δεν υπάρχει πλέον.
core-git-is-up-to-date-with = Ο { $branch } είναι ενημερωμένος με το { $ref_name }
core-git-stashed-changes = Προσωρινά αποθηκευμένες αλλαγές
core-git-finish-or-abort-the-current-git = Ολοκληρώστε ή ακυρώστε την τρέχουσα λειτουργία Git πριν κάνετε stash ενός hunk.
core-git-stashed-the-selected-changes = Stashed τα επιλεγμένα αλλαγμένα
core-git-popped-stash = Έβγαλε stash
core-git-applied-stash = Εφάρμοσε stash
core-git-created-from-stash = Δημιούργησε { $name } από stash
core-git-resolve-the-unmerged-files-before-deleting = Λύστε τα μη συγχωνευμένα αρχεία πριν διαγράψετε το stash.
core-git-deleted-stash = Διαγράψτε stash
core-git-choose-a-soft-mixed-or-hard = Επιλέξτε μια ομαλή, μικτή ή σκληρή επαναφορά.
core-git-reset-branch = Επαναφορά κλάδου
core-git-rebase-onto = rebase σε { $ref_name }
core-git-rebased-onto = Βασισμένο σε { $ref_name }
core-git-the-git-operation-changed-review-the = Η λειτουργία του Git άλλαξε. Ελέγξτε την τρέχουσα κατάσταση πριν ακυρώσετε.
core-git-merge-aborted = Η συγχώνευση ματαιώθηκε
core-git-unsupported-recovery-command = Μη υποστηριζόμενη εντολή ανάκτησης.
core-git-git-operation-updated = Ενημερώθηκε λειτουργία Git
core-git-rebase-aborted = Το rebase ματαιώθηκε
core-git-rebase-paused-amend-or-split-the = Rebase παγωμένος. Αλλάξτε ή χωρίστε το commit, στη συνέχεια επιλέξτε Συνέχιση Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Συνέχιση rebase
core-git-skipped-commit = Το commit παραλείφθηκε
core-git-remote-refs-changed = Αλλάχθηκαν απομακρυσμένα refs
core-git-reset-the-current-bisect-before-starting = Επαναφορά της τρέχουσας διχοτόμησης πριν από την έναρξη μιας άλλης.
core-git-no-bisect-is-in-progress = Δεν υπάρχει διχοτόμηση σε εξέλιξη.
core-git-finish-the-current-git-operation-and = Ολοκληρώστε την τρέχουσα λειτουργία Git και κάντε commit ή stash των παρακολουθούμενων αλλαγών πρώτα.
core-git-choose-a-commit-for-this-bisect = Επιλέξτε μια υποβολή για αυτό το βήμα διαίρεσης.
core-git-git-could-not-resolve-the-selected = Το Git δεν μπόρεσε να επιλύσει την επιλεγμένη υποβολή.
core-git-choose-a-known-good-ancestor-of = Επιλέξτε ένα προγονικό commit που γνωρίζετε ότι λειτουργεί σωστά.
core-git-the-first-bad-commit-is-known = Η πρώτη κακή υποβολή είναι γνωστή. Επαναφέρετε αυτή τη διχοτόμηση για να τελειώσετε.
core-git-unknown-bisect-action = Άγνωστη διχοτομική δράση.
core-git-bisect-reset = Επαναφορά bisect
core-git-bisect-updated = Ενημερώθηκε Bisect
core-git-repository-maintenance-completed = Η συντήρηση του αποθετηρίου ολοκληρώθηκε
core-git-commit-graph-updated = Ενημερώθηκε ο γράφος commits
core-git-choose-a-supported-maintenance-task = Επιλέξτε μια υποστηριζόμενη εργασία συντήρησης.
core-git-choose-an-existing-remote = Επιλέξτε ένα υπάρχον τηλεχειριστήριο.
core-git-this-fetch-option-is-no-longer = Αυτή η επιλογή ανάκτησης δεν είναι πλέον διαθέσιμη για το επιλεγμένο απομακρυσμένο αποθετήριο.
core-git-fetched-repository-history = Έχθηκε αποσύρεση ιστορικού αποθετηρίου
core-git-fetched = Αποτελέσματα αναζήτησης - { $remote } έως { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } υποκατάστημα ενημερώθηκε
               *[other] { $count } υποκαταστήματα ενημερώθηκαν
            }
        [added]
            { $count ->
                [one] { $count } κλάδος προστέθηκε
               *[other] Προστέθηκαν { $count } υποκαταστήματα
            }
       *[deleted]
            { $count ->
                [one] { $count } κλάδος διαγράφηκε
               *[other] { $count } κλάδοι διαγράφηκαν
            }
    }

core-git-fetched-remote-branches-already-up-to = Ολοκληρώθηκε η ανάκτηση από το { $remote }. Οι απομακρυσμένοι κλάδοι είναι ήδη ενημερωμένοι
core-git-fetched-2 = Έχθηκε αποσύρεση { $remote }
core-git-remote-updated = Το απομακρυσμένο ενημερώθηκε
core-git-removed-remote = Αφαιρέθηκε το τηλεχειριστήριο { $name }
core-git-worktree-created-at = Δημιουργήθηκε worktree στο { $path }
core-git-worktree-locked = Worktree κλειδωμένο
core-git-worktree-unlocked = Worktree ξεκλειδωμένο
core-git-submodule-added = Προστέθηκε υπομονάδα
core-git-submodules-updated = Οι υπομονάδες ενημερώθηκαν
core-git-updated-the-submodule-url = Ενημερώθηκε URL του υπομοδύλου
core-git-the-submodule-has-local-work-commit = Το submodule έχει τοπικά δέντρα εργασίας. Κάντε commit, stash ή κάντε backup πριν το αφαιρέσετε.
core-git-the-submodule-folder-contains-local-files = Ο φάκελος υπομονάδων περιέχει τοπικά αρχεία. Δημιουργήστε αντίγραφα ασφαλείας τους πριν την αφαίρεση.
core-git-removed-submodule = Αφαιρέθηκε η υποενότητα { $path }
core-git-its-upstream-changed = { $branch } (αλλάχθηκε το upstream)

core-git-deleted-branches =
    { $count ->
        [one] Διαγράφηκε { $count } κλάδος
       *[other] Διαγράφηκαν { $count } κλάδοι
    }

core-git-could-not-delete-2 = Δεν ήταν δυνατή η διαγραφή: { $failed }
core-git-opening-in-the-diff-tool = Άνοιγμα του { $file } στο εργαλείο σύγκρισης
core-git-opening-in-the-merge-tool = Άνοιγμα { $file } στο εργαλείο συγχώνευσης
core-git-the-branch-changed-while-recompose-was = Ο κλάδος άλλαξε ενώ η Επανασύνθεση ήταν ανοιχτή. Ελέγξτε ξανά τις αλλαγές.
core-git-the-staged-files-changed-while-recompose = Οι έτοιμες αρχεία άλλαξαν ενώ ήταν ανοιχτό το Recompose. Επανεξέταστε τις αλλαγές.
core-git-the-proposed-commits-no-longer-cover = Οι προτεινόμενες υποβολές δεν καλύπτουν πλέον τα αρχεία που θα ανασυντεθούν.
core-git-partially-composed-commits = Μερικά συνδυασμένα commits
core-git-commit-of-completed-commits-remain-and = Commit { $number } από { $total }: { $message }. Τα ολοκληρωμένα commit διατηρούνται και μπορούν να αναιρεθούν με την εντολή «{ app-undo }».
core-git-the-recomposed-tree-differs-from-the = Το ανασυνθεμένο δέντρο διαφέρει από το πρωτότυπο

core-git-composed-commits =
    { $count ->
        [one] { $count } συνδυασμένος commit
       *[other] { $count } συνδυασμένα commits
    }

core-git-created-commits =
    { $count ->
        [one] Δημιουργήθηκε { $count } commit
       *[other] Δημιουργήθηκαν { $count } commits
    }

core-git-stash-the-selected-rename-by-itself = Stash το επιλεγμένο rename αυτόματα.
core-git-discard-the-selected-rename-by-itself = Απόρριψη της επιλεγμένης μετονομασίας από μόνη της.
core-git-stashed-rename-to = Stashed rename σε { $destination }
core-git-stashed-1-file = Stashed 1 αρχείο
core-git-cannot-stash-changes-one-of-the = Δεν μπορείτε να κάνετε stash αλλαγές - ένα από τα αρχεία δεν έχει αλλαγές για να γίνει stash.

core-git-stashed-files =
    { $count ->
        [one] Stashed { $count } αρχείο
       *[other] Stashed { $count } αρχεία
    }

core-git-commit-or-unstage-your-staged-changes = Κάντε commit ή μη προετοιμάστε τις έτοιμες αλλαγές σας πριν εφαρμόσετε ένα αρχείο stash.
core-git-stash-or-commit-the-current-changes = Κάντε stash ή commit τις τρέχουσες αλλαγές στο { $path } πριν εφαρμόσετε την stash version του.
core-git-took-from-the-stash = Πράκτομαι { $path } από το stash
core-git-that-change-could-not-be-found = Αυτή η αλλαγή δεν βρέθηκε στο Commit.
core-git-could-not-revert-the-hunk-has = Δεν υπέστη επιτυχία στην αναστροφή του hunk: { $error } ({ $file } άλλαξε από αυτόν τον commit)
core-git-revert-hunk-in = revert hunk σε { $file }
core-git-reverted-the-change-in-it-is = Ανέστρεψε την αλλαγή στο { $file }. Είναι τώρα μια μη υποβληθείσα αλλαγή
core-git-the-hunk-could-not-be-reverted = Το κομμάτι δεν θα μπορούσε να αναστραφεί επειδή { $file } έχει αλλάξει από τότε: { $error }
core-git-patch-applied = Το έμπλαστρο εφαρμόζεται
core-git-git-lfs-enabled-for-this-repository = Το Git LFS είναι ενεργοποιημένο για αυτό το αποθετήριο
core-git-lfs-now-tracks = Το LFS παρακολουθεί πλέον το μοτίβο { $pattern }
core-git-lfs-no-longer-tracks = Το LFS δεν παρακολουθεί πλέον το μοτίβο { $pattern }
core-git-lfs-files-downloaded = Έγινε λήψη των αρχείων LFS
core-git-download-lfs-object = Λήψη αντικειμένου LFS
core-git-lfs-object-downloaded-to-the-local = Το αντικείμενο LFS αποθηκεύτηκε στην τοπική προσωρινή μνήμη
core-git-restore-lfs-file = Επαναφορά αρχείου LFS
core-git-restored-the-lfs-working-file = Έγινε επαναφορά του αρχείου εργασίας LFS
core-git-cache-cleanup-requires-a-remote-that = Η καθαρισμός του cache απαιτεί ένα remote που υποστηρίζει batch verification του Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Η προσωρινή μνήμη LFS άλλαξε. Ελέγξτε ξανά την προεπισκόπηση του καθαρισμού πριν από τη διαγραφή.
core-git-git-lfs-cache-cleaned-up = Καθαρισμός cache Git LFS
core-git-locked = Κλειδωμένη { $path }
core-git-unlocked = Ξεκλειδωμένο { $path }
core-git-added-to-gitignore = Προστέθηκε { $pattern } στο .gitignore
core-git-sparse-checkout-updated = Ενημερώθηκε sparse checkout
core-git-sparse-checkout-turned-off = Απενεργοποιήθηκε sparse checkout
core-git-gitflow-has-been-initialized = Ο Gitflow έχει inicializarse

core-git-started =
    { $kind ->
        [feature] Έναρξη λειτουργίας '{ $name }'
        [release] Έναρξη έκδοσης '{ $name }'
       *[hotfix] Έναρξη hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Αλλάχθηκε κλάδος ή tag μετά την έλεγχο. Ανοίξτε ξανά την προεπισκόπηση του Gitflow finish.

core-git-finished =
    { $kind ->
        [feature] Ολοκλήρωση λειτουργίας '{ $name }'
        [release] Ολοκλήρωση έκδοσης '{ $name }'
       *[hotfix] Ολοκλήρωση hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Επιλέξτε ένα Commit στον εξεταζόμενο κλάδο για διόρθωση.
core-git-finish-the-current-git-operation-before = Ολοκληρώστε την τρέχουσα Git λειτουργία πριν δημιουργήσετε commit fixup.
core-git-fixup-commit = διορθωτικό commit
core-git-created-fixup-commit-from-staged-changes = Δημιουργήθηκε fixup commit από έτοιμα αρχεία
core-git-the-branch-tip-or-base-changed = Ο κλάδος, η κορυφή του ή η βάση άλλαξε μετά την κατάρτιση του σχεδίου. Ανοίξτε ξανά τον σχεδιαστή και ελέγξτε το τρέχον ιστορικό.
core-git-interactive-rebase = διαδραστική rebase
core-git-rebase-complete = Rebase ολοκληρώθηκε
core-git-the-rebase-paused-check-conflicts-or = Ο rebase σταμάτησε. Ελέγξτε συγκρούσεις ή το ιστορικό δραστηριότητας του Git, μετά συνεχίστε, παραλείψτε ή ακυρώστε τον rebase.
core-git-the-cherry-pick-target-changed-review = Ο στόχος του cherry-pick άλλαξε. Επανεξετάστε τα επιλεγμένα commits.
core-git-interactive-cherry-pick = διαδραστική cherry pick
core-git-cherry-pick-complete = Cherry pick ολοκληρώθηκε
core-git-choose-the-files-to-restore = Επιλέξτε τα αρχεία που θέλετε να επαναφέρετε.
core-git-none-of-these-files-exist-in = Κανένα από αυτά τα αρχεία δεν υπάρχει σε αυτή την υποβολή.
core-git-the-changes-were-kept-in-stashes = Οι αλλαγές διατηρήθηκαν στα stash. Δεν ήταν δυνατή η αποθήκευση του αντιγράφου ασφαλείας για επαναφορά: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Αποκαταστάθηκε { $count } αρχείο από { $commit }
       *[other] Αποκαταστάθηκαν { $count } αρχεία από { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Επιλέξτε τρέχον ή εισερχόμενο περιεχόμενο διένεξης.
core-git-is-no-longer-an-unresolved-file = { $path } δεν είναι πλέον ένα μη επιλυμένο αρχείο. Ανανεώστε πρώτα τις αλλαγές του.
core-git-could-not-back-up = Δεν έγινε δυνατό backup του { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Δεν ήταν δυνατή η επαναφορά { $path }: { $error }. Τα αρχικά περιεχόμενα διατηρούνται στο { $recovery }

core-git-took-current = Λήψη τρέχουσας
core-git-took-incoming = Λήψη εισερχόμενης
core-git-marked-resolved = Επισημάνθηκε ως επιλυμένο
core-git-marked-conflicted = Εντοπίστηκε συγκρουση
core-git-conflict-content-cannot-be-decoded = Το περιεχόμενο του συγκρούσματος περιέχει μη αποκωδικοποιήσιτα bytes. Επιλέξτε την κωδικοποίηση του αποθετηρίου ή μετατρέψτε ρητά την εξεταζόμενη έξοδο σε UTF-8.
core-git-saved-and-resolved = Αποθηκεύτηκε και επιλύθηκε { $file }
core-git-the-branch-or-target-no-longer = Ο κλάδος ή ο προορισμός δεν υπάρχει πλέον. Ανανεώστε το αποθετήριο και προσπαθήστε ξανά.
core-git-fast-forwarded-to-2 = Γρήγορη προώθηση { $ref_name } έως { $target }
core-git-open-the-worktree-that-has-checked = Ανοίξτε το worktree που έχει επιλεγμένο { $ref_name } πριν το fast-forwarding.
core-git-cannot-be-fast-forwarded-to = Το { $ref_name } δεν μπορεί να προωθηθεί γρήγορα στο { $target }.
core-git-upstream-removed = Αφαιρέθηκε από το upstream
core-git-now-tracks = Το { $branch } τώρα ακολουθεί το { $upstream }
core-git-stash-message-updated = Ενημερώθηκε μήνυμα stash
core-git-remote-added = Το απομακρυσμένο προστέθηκε

core-git-undo-discard =
    { $what ->
        [lines] Απώλεια γραμμών σε { $file }
       *[hunk] Απώλεια hunk σε { $file }
    }

core-git-select-commits-to-cherry-pick = Επιλέξτε commits για cherry-pick.
core-git-this-selection-includes-a-merge-commit = Αυτή η επιλογή περιλαμβάνει ένα merge commit. Δημιουργήστε το cherry-pick ξεχωριστά για να επιλέξετε τον κύριο γονέα του.

core-git-cherry-picked-commits =
    { $count ->
        [one] Επιλεγμένο { $count } Commit
       *[other] Επιλεγμένα { $count } commits
    }

core-git-auto-fetch-timed-out-fetch-manually = Ο αυτόματος fetch εξάντλησε τον χρόνο. Διάστεψτε χειροκίνητα για επανάληψη.
core-git-auto-fetch-failed-fetch-manually-for = Ο αυτόματος fetch αποτύχει. Διάστεψτε χειροκίνητα για περισσότερες πληροφορίες.
core-git-removed-stale-worktree-registration = Αφαιρέθηκε παλιά καταχώρηση worktree.
core-git-this-worktree-is-no-longer-stale = Αυτό το worktree δεν είναι πλέον παλιο ή άλλαξε το Git link του. Επεξεργαστείτε και ελέγξτε ξανά την αφαίρεση.
core-git-worktree-removed = Αφαιρέθηκε worktree.
core-git-this-worktree-or-its-branch-changed = Το δέντρο εργασίας ή ο κλάδος του άλλαξε. Κάντε ανανέωση και ελέγξτε ξανά την αφαίρεση.
core-git-the-branchs-upstream-changed-refresh-and-2 = Ο κλάδος του ανώτερου κλάδου άλλαξε. Ανανεώστε και ελέγξτε ξανά την αφαίρεση.
core-git-could-not-delete-3 = { $message } Δεν ήταν δυνατή η διαγραφή { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Διαγράφηκε τοπικά. { $branch } Δεν ήταν δυνατή η διαγραφή του απομακρυσμένου κλάδου: { $detail }
core-git-deleted-4 = { $message } Διαγράφηκε { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Οι ανεπίλυτες αλλαγές χρειάζονται ακόμα προσοχή στις Αλλαγές Εργασίας.
core-git-working-tree-is-clean = { $operation }. Το δέντρο εργασίας είναι καθαρό.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Ελέγξτε Αλλαγές Εργασίας. Παραμένουν { $staged_count } έτοιμα και { $unstaged_count } μη προετοιμασμένα στοιχεία.
core-git-refresh-working-changes-to-verify-what = { $operation }. Επεξεργασία των Εργασιών προς Εργασία για επαλήθευση του τι παραμένει.
core-git-stash-git-saved-the-local-tracked = Stash · Το Git αποθηκεύει προσωρινά τις τοπικές παρακολούμενες αλλαγές.
core-git-pull-integration-stopped-on-conflicts = Τραβήξτε · Η ενσωμάτωση σταμάτησε σε συγκρούσεις.
core-git-pull-the-command-stopped-see-the = Pull · Η εντολή σταμάτησε. Δείτε την έξοδο του Git παρακάτω.
core-git-pull-the-branch-tip-stayed-the = Τραβήξτε · Η άκρη του κλαδιού παρέμεινε η ίδια.
core-git-pull-updated-the-checked-out-branch = Pull · Ενημερώθηκε ο επιλεγμένος κλάδος.
core-git-reapply-git-hit-conflicts-and-kept = Επανα εφαρμογή · Το Git έπ [] συγκρούσεις και έμεινε ένα αντίγραφο στο Stashes.
core-git-reapply-git-hit-conflicts-look-in = Επανα εφαρμογή · Το Git έπρεπε συγκρουστεί. Αναζητήστε την διατηρημένη αντιγραφή στα Stashes.
core-git-reapply-git-restored-the-local-changes = Reapply · Το Git επαναφέρα τις τοπικές αλλαγές.
core-git-reapply-git-did-not-report-a = Reapply · Το Git δεν αναφέρει ολοκληρωμένη επαναφορά.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Δημιουργήστε Commit ή μη προετοιμάστε τις έτοιμες αλλαγές πριν επαναφορά αυτό το rename Stash.
core-git-resolve-the-existing-conflicts-before-restoring = Λύστε τις υπάρχουσες συγκρούσεις πριν την επαναφορά άλλου stash.
core-git-the-stash-list-changed-select-the = Η λίστα Stashes άλλαξε. Επιλέξτε ξανά το stash πριν την επαναφορά του.
core-git-git-could-not-restore-the-original = { $success }. Το Git δεν κατάφερε να επαναφέρει το αρχικό κατάσταση staging.
core-git-cannot-discard-changes-while-is-in = Δεν είναι δυνατή η απόρριψη των αλλαγών ενώ χρησιμοποιείται το "{ $path }". Κλείστε το πρόγραμμα που το χρησιμοποιεί και, στη συνέχεια, προσπαθήστε ξανά.

core-git-git-saved-a-backup-in-stashes =
    Το Git αποθήκευσε αντίγραφο ασφαλείας στα Stashes πριν αποτύχει η εκκαθάριση. Ορισμένες αλλαγές ενδέχεται να έχουν ήδη αφαιρεθεί.
    { $message }

core-git-discarded-changes-a-backup-is-available = Οι αλλαγές απορρίφθηκαν. Υπάρχει αντίγραφο ασφαλείας στις Ενέργειες.
core-git-discarded-changes-the-backup-was-kept = Οι αλλαγές απορρίφθηκαν. Το αντίγραφο ασφαλείας διατηρήθηκε στα Stashes.
core-git-return-to-the-original-branch-and = Επιστρέψτε στον αρχικό κλάδο και υποβάλετε πριν αναιρέσετε ή επαναλάβετε αυτή την ενέργεια· το αποθετήριο έχει αλλάξει.
core-git-this-branch-or-its-settings-changed = Αυτός ο κλάδος ή οι ρυθμίσεις του άλλαξαν μετά το Undo. Απόρριψη της διαγραφής του.
core-git-the-deleted-branch-or-its-settings = Ο διαγραμμένος κλάδος ή οι ρυθμίσεις του δημιουργήθηκαν εκ νέου εξωτερικά. Αρνείται να τα αντικαταστήσει.
core-git-the-renamed-branch-moved-or-no = Ο περ ονομάστηκε κλάδος μεταφέρθηκε ή δεν υπάρχει πλέον.
core-git-this-branch-has-changed-since-the = Αυτός ο κλάδος έχει αλλάξει από την καταγεγραμμένη ενέργεια· αρνείται να διαγράψει τις νέες υποβολές του.
core-git-return-to-the-created-branch-before = Επιστροφή στον δημιουργημένο κλάδο πριν την ακύρωση της δημιουργίας του.
core-git-return-to-the-original-checkout-before = Επιστροφή στο αρχικό checkout πριν την επαναφορά της δημιουργίας κλάδου.
core-git-return-to-the-branch-and-commit = Επιστροφή στον κλάδο και το Commit όπου έγινε αυτή η επαναφορά πριν την ακύρωση ή επανάληψη.
core-git-stash-or-commit-your-changes-before = Stash ή commit τις αλλαγές σας πριν την ακύρωση ή επαναφορά ενός hard reset.
core-git-the-working-tree-changed-after-undo = Το δέντρο εργασίας άλλαξε μετά την Αναίρεση. Απορρίψτε τα αρχεία που θέλετε ξανά αντί να επαναλάβετε αυτήν την ενέργεια.
core-git-check-out-another-branch-before-undoing = Επιλέξτε άλλο κλάδο πριν την ακύρωση ή επανάληψη αυτής της fast-forward.
core-git-the-branch-moved-after-this-fast = Ο κλάδος μετακινήθηκε μετά από αυτό το γρήγορο πέρασμα προς τα εμπρός, αρνούμενος να το αναιρέσει ή να το επαναλάβει.
core-git-the-checkout-stash-is-no-longer = Το checkout stash δεν βρίσκεται πλέον στα Stashes.
core-git-could-not-find-the-checkout-stash = Δεν βρέθηκε το stash του checkout.: { $error }
core-git-the-working-tree-has-changes-or = Το working tree έχει αλλαγές ή δεν μπορούσε να ελεγχθεί. Ο stash διατηρήθηκε.
core-git-could-not-restore-the-checkout-stash = Δεν έγινε ανάκτηση του checkout stash. Διατηρήθηκε. { $message }
core-git-restored-the-stashed-changes = Επαναφέρθηκαν οι αλλαγές του stash.
core-git-restored-the-stashed-changes-review-stashes = Ανάκτηση των αποθηκευμένων αλλαγών. Ελέγξτε τα Stashes για την αποθηκευμένη αντιγραφή.
core-git-nothing-to-undo = Τίποτα να αναιρέσω
core-git-undo-successful = Αναίρεση επιτυχής: { $label }
core-git-undo-failed = Η αναίρεση απέτυχε: { $message }
core-git-nothing-to-redo = Δεν υπάρχει τίποτα να κάνεις ξανά
core-git-redo-successful = Επιτυχής επανάληψη: { $label }
core-git-redo-failed = Αποτυχία επανεκτέλεσης: { $message }
core-git-cannot-safely-verify-a-non-utf = Δεν μπορεί να επαληθευτεί με ασφάλεια ο όρος αρχείου μη-UTF-8 για Redo.
core-git-saved-tag-target-invalid = Ο αποθηκευμένος προορισμός ετικέτας δεν είναι έγκυρος. Η ετικέτα δεν έχει αλλάξει.
core-git-persistent-undo-unavailable = Δεν κατάφερε να φορτωθεί το διαρκές Undo στο { $path }: { $error }. Τα υπάρχοντα αρχεία διατηρούνται. Διορθώστε την αποθήκευση και επανεκκινήστε το GitCraft πριν αποθηκεύσετε την ιστορία.
core-git-show-whitespace-changes-to-change-parts = Εμφάνιση όλων των αλλαγών περιespacio των stage, discard, stash ή revert μέρος αυτού του diff.
core-git-select-paths-first = Επιλέξτε τουλάχιστον ένα αρχείο.
core-git-resolution-saved-not-staged = Αποθηκεύτηκε το { $file } στο working tree, αλλά το GitCraft δεν κατάφερε να κάνουν stage την επίλυση. Ελέγξτε το working file και τον index. { $message }
core-git-keep-one-commit = Διατηρήστε τουλάχιστον μία υποβολή όταν ξαναγράφετε ολόκληρο τον κλάδο.
core-git-empty-pick = Δεν απομένουν αλλαγές για υποβολή σε αυτό το cherry-pick. Επιλέξτε Αγνοήστε Commit για να προχωρήσετε.
core-git-revert-side = Αναίρεση του { $subject }
core-git-pick-paused = Το cherry-pick τέθηκε σε παύση. Επιλύστε τις διενέξεις και συνεχίστε ή παραλείψτε αυτή την υποβολή.
core-git-stash-path-collision = Μετακινήστε ή μετονομάστε το { $file } πριν επαναφέρετε αυτό το stash. Ένα μη παρακολουθούμενο αρχείο του θα αντικαθιστούσε μια υπάρχουσα διαδρομή.
core-git-discard-needs-history = Για να δημιουργήσει αντίγραφα ασφαλείας των αρχείων σας πριν από την απόρριψη, το GitCraft χρειάζεται μια αρχική υποβολή. Κάντε πρώτα μια υποβολή.
core-git-push-reset-upstreams = Αυτός ο κλάδος έχει πολλούς ανάντη κλάδους. Καταργήστε την υπάρχουσα ρύθμιση, ορίστε έναν ανάντη κλάδο και δοκιμάστε ξανά την ώθηση.
core-git-pull-upstream-gone = Λείπει ο ανάντη κλάδος { $upstream }. Κάντε ανάκτηση για να ενημερώσετε τους απομακρυσμένους κλάδους ή επιλέξτε άλλον με την εντολή «Ρύθμιση Upstream».
