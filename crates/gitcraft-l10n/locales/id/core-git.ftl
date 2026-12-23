core-git-the-branch-commit-or-push-destination = Branch, commit atau push target berubah saat memeriksa remote.
core-git-force-push-requires-a-local-branch = Pasukan mendorong memerlukan cabang lokal.
core-git-the-current-branch-is-no-longer = Cabang saat ini tidak lagi tersedia.
core-git-set-a-single-push-destination-for = Tetapkan satu tujuan push untuk cabang ini sebelum memaksa push.
core-git-this-push-mapping-requires-an-explicit = Pemetaan push ini memerlukan tujuan eksplisit sebelum force push.
core-git-the-push-destination-could-not-be = Tujuan push tidak dapat dipecahkan.
core-git-force-push-requires-a-branch-destination = Force push memerlukan tujuan cabang.
core-git-force-push-requires-one-explicitly-reviewed = Force push memerlukan URL push yang ditinjau secara eksplisit.

core-git-enter-a-name =
    { $kind ->
        [branch] Masukkan nama cabang.
       *[tag] Masukkan nama tag.
    }

core-git-unknown-git-reference-type = Tipe referensi Git tidak diketahui.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Masukkan nama cabang yang valid. Git melarang tanda hubung di awal nama dan beberapa karakter tertentu.
       *[tag] Masukkan nama tag yang valid. Git melarang tanda hubung di awal nama dan beberapa karakter tertentu.
    }

core-git-no-local-changes-to-save = Tidak ada perubahan lokal yang akan disimpan
core-git-there-are-no-changes-to-discard = Tidak ada perubahan untuk dibuang.
core-git-resolve-the-conflicts-in-working-changes = Selesaikan konflik di Working Changes. Stash telah disimpan.
core-git-pulled-successfully-but-reapplying-your-local = Ditarik dengan sukses, tetapi menerapkan kembali perubahan lokal Anda menyebabkan konflik.
core-git-checkout-and-restore-stashed-changes = checkout { $to } dan pulihkan perubahan yang di-stash
core-git-undo-checkout = Beralih ke { $to }
core-git-create-branch = buat cabang { $name }
core-git-delete-branch = hapus cabang { $name }
core-git-undo-rename-branch = ganti nama { $from } menjadi { $to }
core-git-create-tag = buat tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = hapus tag { $name }
core-git-discard-changes = buang perubahan
core-git-undo-history-exceeds-the-storage-limit = Riwayat undo melebihi batas penyimpanan.
core-git-undo-history-is-not-a-regular-file = Sejarah membatalkan bukanlah berkas biasa.
core-git-invalid-undo-storage-path = Jalur penyimpanan undo tidak valid.
core-git-operation-branch = Cabang
core-git-operation-checkout = Beralih
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Konfigurasi
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Periksa
core-git-operation-merge = Gabungkan
core-git-operation-other = Lain
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Jarak jauh
core-git-operation-repository-setup = Pengaturan Repositori
core-git-operation-revert = Revert
core-git-operation-stage = Siapkan
core-git-operation-stash = Stash
core-git-operation-submodule = Submodul
core-git-operation-tag = Tag
core-git-operation-undo = Urungkan
core-git-operation-working-changes = Perubahan yang sedang dikerjakan
core-git-operation-worktree = Pohon kerja
core-git-save-undo-history = Simpan sejarah pembatalan
core-git-cancelled = Dibatalkan
core-git-finish-or-abort-the-current-merge = Selesaikan atau batalkan merge, rebase atau replay saat ini sebelum melakukan stashing. Status konflik telah disimpan.
core-git-choose-how-to-handle-your-uncommitted = Pilih cara menangani perubahan yang belum di-commit sebelum checkout.

core-git-could-not-save-local-changes-in =
    Tidak dapat menyimpan perubahan lokal di stash.

    { $message }

core-git-could-not-verify-the-stash-git = Tak dapat memverifikasi stash Git yang dibuat. Periksa Stashes sebelum beralih.
core-git-your-local-changes-are-saved-in = Perubahan lokal Anda disimpan di stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } tidak lagi tersedia. Segarkan repositori dan coba lagi.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; tinjau dan commit berkas siap di-commit
core-git-merged = Digabungkan { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Target checkout tidak tersedia. Segarkan repositori dan coba lagi.
core-git-already-checked-out = Sudah diperiksa keluar { $target }
core-git-changes-before-checking-out = Perubahan sebelum memeriksa keluar { $target }
core-git-checked-out = Beralih ke { $target }

core-git-local-changes-block-this-checkout =
    Perubahan lokal menghalangi checkout ini.

    { $message }

core-git-that-remote-branch-is-no-longer = Cabang jauh itu tidak lagi tersedia. Segarkan repositori dan coba lagi.
core-git-local-branch-does-not-track-create = Branch lokal '{ $local }' tidak melacak '{ $remote_branch }'. Buat cabang lokal dengan nama berbeda dari commit jauh yang dipilih, atau secara eksplisit mengubah upstreamnya sebelum memeriksanya.
core-git-changes-before-checking-out-2 = Perubahan sebelum memeriksa keluar { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Branch lokal berubah selama checkout. Ulangi dan coba lagi.

core-git-the-local-branch-is-checked-out =
    { $error }

    Cabang lokal { $local } sedang di-checkout.

core-git-the-local-branch-changed-during-the = Cabang lokal berubah selama maju cepat. Segarkan dan periksa keadaannya saat ini.
core-git-checked-out-and-fast-forwarded-it = Checkout { $local } dan melakukan fast-forward ke { $remote_branch }
core-git-fast-forwarded-to = Maju cepat { $local } ke { $remote_branch }
core-git-undo-fast-forward = Majukan { $branch }
core-git-checked-out-2 = Beralih ke { $local }
core-git-is-already-up-to-date-with = { $local } sudah up to date dengan { $remote_branch }.
core-git-is-ahead-of = { $local } lebih cepat dari { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } telah berbelok dari { $remote_branch }. Merge atau rebase untuk menggabungkan mereka.
core-git-checked-out-3 = Check out { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } berubah selama checkout, jadi { $local } tidak terhubung dengannya. Checkout lagi untuk menghubungkannya.
core-git-could-not-be-linked-to = { $message } { $local } tidak dapat dihubungkan ke { $remote_branch }: { $detail }
core-git-linked-to = Terhubung { $local } ke { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Pilih sebuah parent dari commit penggabungan ini (1–{ $count }).
core-git-cherry-picked-commit = Cherry pick commit
core-git-reverted-commit = Revert commit
core-git-the-selected-stash-no-longer-exists = Stash yang dipilih tidak ada lagi. Segarkan daftar stash dan coba lagi.
core-git-staged = Disiapkan
core-git-unstaged = Belum disiapkan
core-git-staged-all-changes = Staged semua perubahan
core-git-unstaged-all-changes = Unstaged semua perubahan
core-git-the-file-has-no-containing-folder = File tidak memiliki folder induk.
core-git-only-regular-files-inside-the-current = Hanya berkas biasa di dalam direktori kerja saat ini yang dapat dihapus.
core-git-this-file-is-no-longer-in = Berkas ini tidak lagi dalam perubahan yang sedang bekerja. Segarkan sebelum menghapusnya.
core-git-could-not-delete = Tak dapat menghapus { $file }: { $error }
core-git-deleted-from-the-working-directory = Dihapus { $file } dari direktori kerja
core-git-the-working-changes-no-longer-match = Perubahan yang sedang dilakukan tidak lagi cocok dengan pratinjau ini. Lihat lagi sebelum mengabaikannya.
core-git-restored-discarded-changes = Pulihkan perubahan yang dibuang
core-git-resolve-and-stage-every-conflicted-file = Selesaikan dan siapkan setiap berkas yang berkonflik sebelum commit. Commit All tidak dapat menyelesaikan konflik secara otomatis.
core-git-type-a-commit-summary-first = Masukkan ringkasan commit terlebih dahulu
core-git-amend-commit = Ubah commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Kommit sebelumnya yang diubah
core-git-committed = Sudah di-commit
core-git-the-pull-request-has-an-invalid = Permintaan pull memiliki commit sumber yang tidak sah.
core-git-the-pull-request-changed-during-checkout = Permintaan pull berubah selama checkout. Segarkan dan coba lagi.
core-git-checked-out-the-pull-requests-source = Dicek keluar commit sumber permintaan pull

core-git-created-branch-but-could-not-check =
    Membuat cabang { $name }, tapi tidak bisa memeriksanya.

    { $message }

core-git-created-and-checked-out = Diciptakan dan diperiksa { $name }
core-git-created-branch = Dibuat cabang { $name }
core-git-the-local-branch-is-protected-or = Branch lokal terlindungi atau tidak lagi cocok dengan commit yang digabungkan.
core-git-deleted = Dihapus { $name }
core-git-the-remote-branch-is-no-longer = Branch jauh tidak lagi dikonfigurasi.
core-git-the-remote-branch-name-is-invalid = Nama cabang jauh tidak sah.
core-git-deleted-2 = Dihapus { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Branch upstream berubah. Segarkan dan coba lagi.
core-git-the-branchs-upstream-configuration-has-several = Konfigurasi upstream cabang memiliki beberapa entri. Perbaiki sebelum menghapus cabang jauh.
core-git-the-branchs-upstream-isnt-a-remote = Upstream cabang tidak berupa cabang remote.
core-git-pushes-to-several-or-no-addresses = { $remote } mendorong ke beberapa atau tidak ada alamat. Hapus { $remote_branch } secara terpisah.
core-git-could-not-check-s-default-branch = Tak dapat memeriksa cabang default { $remote }, jadi tidak ada yang dihapus: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } tidak melaporkan cabang default, jadi tidak ada yang dihapus. Hapus { $remote_branch } secara terpisah.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } adalah cabang default dari remote. Hapus hanya { $name }, atau ganti cabang default pada layanan host terlebih dahulu.
core-git-deleted-locally-could-not-delete = { $name } dihapus secara lokal. Tidak dapat menghapus { $remote_branch }: { $message }
core-git-deleted-and = Menghapus { $name } dan { $remote_branch }
core-git-renamed-to = Diubah nama dari { $old } menjadi { $new }
core-git-created-tag = Diciptakan tag { $name }
core-git-deleted-tag = Tag dihapus { $name }
core-git-choose-a-valid-tag-name = Pilih nama tag yang valid.
core-git-the-selected-remote-no-longer-exists = Jauh yang dipilih tidak lagi ada.
core-git-local-tag-no-longer-exists = Tag lokal { $name } tidak lagi ada.

core-git-pushed-tag =
    { $action ->
        [delete] Dihapus tag { $name } dari { $remote }
       *[push] Didorong tag { $name } ke { $remote }
    }

core-git-fetched-all-remotes = Semua remote diperoleh
core-git-check-out-a-local-branch-before = Periksa cabang lokal sebelum menarik.
core-git-set-an-upstream-branch-before-pulling = Tetapkan cabang upstream sebelum menarik.
core-git-pulled-fast-forward-only = Ditarik (hanya maju-cepat)
core-git-pulled-rebase = Pull (rebase)
core-git-pulled = Pull
core-git-pull-local-branch = pull (cabang lokal)
core-git-review-the-branch-and-destination-again = Tinjau cabang dan tujuan lagi sebelum memaksa sebuah push.
core-git-the-branch-commit-push-destination-or = Branch, commit, push target atau remote tip berubah setelah konfirmasi. Lihat push lagi.
core-git-pushed-the-reviewed-commit = Didorong commit yang ditinjau
core-git-push-is-not-available-when-in = Push tidak tersedia ketika dalam keadaan HEAD terpisah
core-git-this-repository-has-no-remote-to = Repositori ini tidak memiliki remote untuk di-push. Tambahkan terlebih dahulu.
core-git-pushed-2 = Didorong { $branch }
core-git-force-pushed = Force push { $name }
core-git-local-branch-no-longer-exists = Cabang lokal { $branch } tidak ada lagi.
core-git-choose-a-server-remote-for-this = Pilih server jauh untuk cabang ini sebelum mendorong.
core-git-the-branch-upstream-must-point-to = Branch upstream harus mengarah ke cabang jauh.
core-git-the-branch-no-longer-exists = Cabang tidak lagi ada.
core-git-the-branchs-upstream-changed-during-the = Upstream cabang berubah selama fetch. Coba lagi.
core-git-the-branch-or-its-upstream-no = Cabang atau upstream-nya tidak ada lagi.
core-git-is-up-to-date-with = { $branch } adalah up-to-date dengan { $ref_name }
core-git-stashed-changes = Perubahan dalam stash
core-git-finish-or-abort-the-current-git = Selesaikan atau batalkan operasi Git saat ini sebelum stash hunk.
core-git-stashed-the-selected-changes = Stashed perubahan yang dipilih
core-git-popped-stash = Pop stash
core-git-applied-stash = Diterapakan stash
core-git-created-from-stash = Membuat { $name } dari stash
core-git-resolve-the-unmerged-files-before-deleting = Selesaikan berkas yang tidak digabungkan sebelum menghapus stash.
core-git-deleted-stash = Hapus stash
core-git-choose-a-soft-mixed-or-hard = Pilih reset lunak, campuran, atau keras.
core-git-reset-branch = Reset cabang
core-git-rebase-onto = rebase ke { $ref_name }
core-git-rebased-onto = Rebase ke { $ref_name }
core-git-the-git-operation-changed-review-the = Operasi Git berubah. Tinjau status saat ini sebelum membatalkan.
core-git-merge-aborted = Merge dibatalkan
core-git-unsupported-recovery-command = Perintah pemulihan tidak didukung.
core-git-git-operation-updated = Operasi Git diperbarui
core-git-rebase-aborted = Rebase dibatalkan
core-git-rebase-paused-amend-or-split-the = Rebase dihentikan. Ubah atau pisahkan commit, lalu pilih Lanjutkan Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase dilanjutkan
core-git-skipped-commit = Kommit dilewati
core-git-remote-refs-changed = Referensi remote berubah
core-git-reset-the-current-bisect-before-starting = Reset bisect saat ini sebelum memulai yang lain.
core-git-no-bisect-is-in-progress = Tidak ada bisect sedang berlangsung.
core-git-finish-the-current-git-operation-and = Selesaikan operasi Git saat ini dan commit atau stash perubahan yang dilacak terlebih dahulu.
core-git-choose-a-commit-for-this-bisect = Pilih commit untuk langkah bisect ini.
core-git-git-could-not-resolve-the-selected = Git tidak dapat menyelesaikan commit yang dipilih.
core-git-choose-a-known-good-ancestor-of = Pilih nenek moyang yang diketahui baik dari commit yang buruk.
core-git-the-first-bad-commit-is-known = Kommit buruk pertama diketahui. Reset bisect ini untuk selesai.
core-git-unknown-bisect-action = Aksi bisect tidak diketahui.
core-git-bisect-reset = Reset bisect
core-git-bisect-updated = Bisect diperbarui
core-git-repository-maintenance-completed = Pemeliharaan repositori selesai
core-git-commit-graph-updated = Kommit grafik diperbarui
core-git-choose-a-supported-maintenance-task = Pilih tugas pemeliharaan yang didukung.
core-git-choose-an-existing-remote = Pilih remote yang ada.
core-git-this-fetch-option-is-no-longer = Opsi fetch ini tidak tersedia lagi untuk remote yang dipilih.
core-git-fetched-repository-history = Sejarah repositori yang diperoleh
core-git-fetched = Diambil { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
               *[other] { $count } cabang diperbarui
            }
        [added]
            { $count ->
               *[other] { $count } cabang ditambahkan
            }
       *[deleted]
            { $count ->
               *[other] { $count } cabang dihapus
            }
    }

core-git-fetched-remote-branches-already-up-to = Fetch { $remote }: cabang remote sudah terbaru
core-git-fetched-2 = { $remote } telah di-fetch
core-git-remote-updated = Remote diperbarui
core-git-removed-remote = Remote { $name } dihapus
core-git-worktree-created-at = Worktree dibuat pada { $path }
core-git-worktree-locked = Worktree terkunci
core-git-worktree-unlocked = Worktree terbuka
core-git-submodule-added = Submodul ditambahkan
core-git-submodules-updated = Submodul diperbarui
core-git-updated-the-submodule-url = Diperbarui URL submodul
core-git-the-submodule-has-local-work-commit = Submodul memiliki pohon kerja lokal. Commit, stash, atau cadangkan sebelum menghapusnya.
core-git-the-submodule-folder-contains-local-files = Folder submodule berisi berkas lokal. Cadangkan sebelum menghapusnya.
core-git-removed-submodule = Submodul { $path } dihilangkan
core-git-its-upstream-changed = { $branch } (upstreamnya berubah)
core-git-deleted-branches = Dihapus { $count } cabang
core-git-could-not-delete-2 = Tidak dapat menghapus: { $failed }
core-git-opening-in-the-diff-tool = Membuka { $file } di diff tool
core-git-opening-in-the-merge-tool = Membuka { $file } di alat penggabungan
core-git-the-branch-changed-while-recompose-was = Cabang berubah saat Recompose terbuka. Lihat perubahannya lagi.
core-git-the-staged-files-changed-while-recompose = Berkas siap di-commit berubah saat Recompose terbuka. Tinjau kembali perubahannya.
core-git-the-proposed-commits-no-longer-cover = Proposal commit tidak lagi mencakup berkas untuk disusun kembali.
core-git-partially-composed-commits = sebagian terdiri dari commits
core-git-commit-of-completed-commits-remain-and = Kommit { $number } dari { $total }: { $message }. Kommit yang selesai tetap ada dan bisa dibatalkan.
core-git-the-recomposed-tree-differs-from-the = Pohon yang direkomposisikan berbeda dari aslinya
core-git-composed-commits = { $count } commit yang disusun
core-git-created-commits = Dibuat { $count } commits
core-git-stash-the-selected-rename-by-itself = Simpan hanya penggantian nama yang dipilih ke stash.
core-git-discard-the-selected-rename-by-itself = Buang rename yang dipilih secara mandiri.
core-git-stashed-rename-to = Stash rename ke { $destination }
core-git-stashed-1-file = Stash 1 berkas
core-git-cannot-stash-changes-one-of-the = tidak dapat stash perubahan - salah satu berkas tidak memiliki perubahan untuk di-stash.
core-git-stashed-files = Stash { $count } berkas
core-git-commit-or-unstage-your-staged-changes = Kommit atau unstage perubahan staged Anda sebelum menerapkan berkas stashed.
core-git-stash-or-commit-the-current-changes = Stash atau commit perubahan saat ini ke { $path } sebelum menerapkan versi stash-nya.
core-git-took-from-the-stash = Mengambil { $path } dari stash
core-git-that-change-could-not-be-found = Perubahan itu tidak dapat ditemukan dalam commit.
core-git-could-not-revert-the-hunk-has = Tidak dapat mengembalikan hunk: { $error } ({ $file } telah berubah sejak commit itu)
core-git-revert-hunk-in = revert hunk di { $file }
core-git-reverted-the-change-in-it-is = Mengembalikan perubahan di { $file }; sekarang ini adalah perubahan yang belum di-commit
core-git-the-hunk-could-not-be-reverted = Hunk tidak dapat dikembalikan karena { $file } telah berubah sejak: { $error }
core-git-patch-applied = Patch diterapkan
core-git-git-lfs-enabled-for-this-repository = Git LFS diaktifkan untuk repositori ini
core-git-lfs-now-tracks = LFS sekarang melacak { $pattern }
core-git-lfs-no-longer-tracks = LFS tidak lagi melacak { $pattern }
core-git-lfs-files-downloaded = Berkas LFS diunduh
core-git-download-lfs-object = Unduh objek LFS
core-git-lfs-object-downloaded-to-the-local = Objek LFS diunduh ke cache lokal
core-git-restore-lfs-file = Pulihkan berkas LFS
core-git-restored-the-lfs-working-file = Memulihkan berkas kerja LFS
core-git-cache-cleanup-requires-a-remote-that = Pembersihan cache memerlukan remote yang mendukung verifikasi batch Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Cache LFS berubah. Pralihat pembersihan lagi sebelum memotong.
core-git-git-lfs-cache-cleaned-up = Cache Git LFS dibersihkan
core-git-locked = Terkunci { $path }
core-git-unlocked = Membuka kunci { $path }
core-git-added-to-gitignore = Ditambahkan { $pattern } ke .gitignore
core-git-sparse-checkout-updated = Sparse checkout diperbarui
core-git-sparse-checkout-turned-off = Sparse checkout dimatikan
core-git-gitflow-has-been-initialized = Gitflow telah diinisialisasi

core-git-started =
    { $kind ->
        [feature] Dimulai fitur '{ $name }'
        [release] Dimulai rilis '{ $name }'
       *[hotfix] Dimulai hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Branch atau tag berubah setelah revisi. Buka pratinjau akhir Gitflow lagi.

core-git-finished =
    { $kind ->
        [feature] Fitur selesai '{ $name }'
        [release] Selesai rilis '{ $name }'
       *[hotfix] Hotfix '{ $name }' selesai
    }

core-git-choose-a-commit-on-the-checked = Pilih commit pada cabang yang sedang dibuka untuk diperbaiki.
core-git-finish-the-current-git-operation-before = Selesaikan operasi Git saat ini sebelum membuat commit fixup.
core-git-fixup-commit = commit fixup
core-git-created-fixup-commit-from-staged-changes = Membuat commit fixup dari berkas siap di-commit.
core-git-the-branch-tip-or-base-changed = Cabang, tip, atau base berubah setelah rencana ini disiapkan. Buka kembali planner dan tinjau riwayat saat ini.
core-git-interactive-rebase = rebase interaktif
core-git-rebase-complete = Rebase selesai
core-git-the-rebase-paused-check-conflicts-or = Rebase dihentikan. Periksa konflik atau log aktivitas Git, lalu lanjutkan, lewatkan, atau batalkan rebase.
core-git-the-cherry-pick-target-changed-review = Target cherry-pick berubah. Lihat lagi commit yang dipilih.
core-git-interactive-cherry-pick = interaktif cherry pick
core-git-cherry-pick-complete = Cherry pick selesai
core-git-choose-the-files-to-restore = Pilih berkas untuk dipulihkan.
core-git-none-of-these-files-exist-in = Tidak ada dari berkas-berkas ini yang ada dalam commit tersebut.
core-git-the-changes-were-kept-in-stashes = Perubahan disimpan di Stashes. Tidak dapat menyimpan cadangan pemulihan.: { $message }
core-git-restored-files-from = Memulihkan { $count } berkas dari { $commit }
core-git-choose-current-or-incoming-conflict-contents = Pilih konten konflik saat ini atau yang masuk.
core-git-is-no-longer-an-unresolved-file = { $path } tidak lagi berkas yang belum terpecahkan. Segarkan perubahannya terlebih dahulu.
core-git-could-not-back-up = Gagal mencadangkan { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Tidak dapat memulihkan { $path }: { $error }. Isi aslinya dipertahankan pada { $recovery }

core-git-took-current = Mengambil saat ini
core-git-took-incoming = Mengambil masuk
core-git-marked-resolved = Ditandai selesai
core-git-marked-conflicted = Ditandai konflik
core-git-conflict-content-cannot-be-decoded = Konten konflik berisi byte yang tidak dapat diuraikan. Pilih encoding repositori atau konversi output yang ditinjau secara eksplisit ke UTF-8.
core-git-saved-and-resolved = Diselamatkan dan diselesaikan { $file }
core-git-the-branch-or-target-no-longer = Cabang atau target tidak lagi ada. Segarkan repositori dan coba lagi.
core-git-fast-forwarded-to-2 = Maju cepat { $ref_name } ke { $target }
core-git-open-the-worktree-that-has-checked = Buka worktree yang memiliki { $ref_name } diperiksa keluar sebelum fast-forwarding itu.
core-git-cannot-be-fast-forwarded-to = { $ref_name } tidak bisa dimajukan ke { $target }.
core-git-upstream-removed = Upstream dihapus
core-git-now-tracks = { $branch } sekarang melacak { $upstream }
core-git-stash-message-updated = Pesan Stash diperbarui
core-git-remote-added = Jauh ditambahkan

core-git-undo-discard =
    { $what ->
        [lines] buang baris di { $file }
       *[hunk] buang hunk di { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Baris disiapkan
               *[hunk] Hunk disiapkan
            }
        [unstage]
            { $what ->
                [lines] Baris batal disiapkan
               *[hunk] Hunk batal disiapkan
            }
       *[discard]
            { $what ->
                [lines] Baris dibuang
               *[hunk] Hunk dibuang
            }
    }
core-git-select-commits-to-cherry-pick = Pilih commit untuk cherry-pick.
core-git-this-selection-includes-a-merge-commit = Pilihan ini mencakup commit gabungan. Cherry-pick secara individual untuk memilih induk mainline-nya.
core-git-cherry-picked-commits = Cherry memilih { $count } commit
core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch habis waktu. Fetch secara manual untuk mencoba lagi.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch gagal. Dapatkan secara manual untuk informasi lebih lanjut.
core-git-removed-stale-worktree-registration = Penghapusan pendaftaran worktree usang.
core-git-this-worktree-is-no-longer-stale = Pohon kerja ini tidak lagi usang atau tautan Git-nya telah berubah. Segarkan dan tinjau penghapusan lagi.
core-git-worktree-removed = Worktree dihapus.
core-git-this-worktree-or-its-branch-changed = Pohon kerja atau cabangnya telah berubah. Segarkan dan tinjau penghapusan lagi.
core-git-the-branchs-upstream-changed-refresh-and-2 = Upstream cabang telah berubah. Segarkan dan tinjau penghapusan lagi.
core-git-could-not-delete-3 = { $message } Tidak dapat menghapus { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } telah dihapus secara lokal. Tidak dapat menghapus cabang remote: { $detail }
core-git-deleted-4 = { $message } Dihapuskan { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Perubahan yang belum terselesaikan masih memerlukan perhatian di Working Changes.
core-git-working-tree-is-clean = { $operation }. pohon kerja bersih.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Tinjau Perubahan Kerja. { $staged_count } entri siap di-commit dan { $unstaged_count } entri belum disiapkan tersisa.
core-git-refresh-working-changes-to-verify-what = { $operation }. Segarkan Working Changes untuk memverifikasi apa yang tersisa.
core-git-stash-git-saved-the-local-tracked = Stash · Git menyimpan perubahan yang dilacak secara lokal sementara.
core-git-pull-integration-stopped-on-conflicts = Pull · Integrasi berhenti pada konflik.
core-git-pull-the-command-stopped-see-the = Pull · Perintah berhenti. Lihat keluaran Git di bawah.
core-git-pull-the-branch-tip-stayed-the = Pull · Tip cabang tetap sama.
core-git-pull-updated-the-checked-out-branch = Pull · Perbarui cabang yang diperiksa.
core-git-reapply-git-hit-conflicts-and-kept = Terapkan kembali · Git mengalami konflik dan menyimpan salinan di Stashes.
core-git-reapply-git-hit-conflicts-look-in = Terapkan kembali · Git mengalami konflik. Lihat di Stashes untuk salinan yang disimpan.
core-git-reapply-git-restored-the-local-changes = Reapply · Git telah memulihkan perubahan lokal.
core-git-reapply-git-did-not-report-a = Terapkan kembali · Git tidak melaporkan pemulihan yang selesai.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit atau jangan siapkan perubahan yang siap di-commit sebelum memulihkan penamaan stash ini.
core-git-resolve-the-existing-conflicts-before-restoring = Selesaikan konflik yang ada sebelum memulihkan stash lain.
core-git-the-stash-list-changed-select-the = Daftar stash telah berubah. Pilih stash lagi sebelum mengembalikannya.
core-git-git-could-not-restore-the-original = { $success }. Git tidak dapat mengembalikan keadaan staging asli.
core-git-cannot-discard-changes-while-is-in = Tidak dapat mengabaikan perubahan saat "{ $path }" sedang digunakan. Tutup program menggunakannya, lalu coba lagi.

core-git-git-saved-a-backup-in-stashes =
    Git menyimpan salinan cadangan di Stashes sebelum pembersihan gagal. Beberapa perubahan mungkin sudah dihapus.
    { $message }

core-git-discarded-changes-a-backup-is-available = Perubahan yang diabaikan. Salinan cadangan tersedia di bawah Aksi.
core-git-discarded-changes-the-backup-was-kept = Perubahan dibuang. Cadangan disimpan di Stashes.
core-git-return-to-the-original-branch-and = Kembali ke cabang asli dan commit sebelum membatalkan atau melakukan ulang aksi ini; repositori telah berubah.
core-git-this-branch-or-its-settings-changed = Cabang ini atau pengaturannya berubah setelah Undo; menolak menghapusnya.
core-git-the-deleted-branch-or-its-settings = Cabang yang dihapus atau pengaturannya telah dibuat ulang secara eksternal. Menolak untuk menulis ganti mereka.
core-git-the-renamed-branch-moved-or-no = Branch yang diberi nama baru telah dipindahkan atau tidak lagi ada.
core-git-this-branch-has-changed-since-the = Cabang ini telah berubah sejak aksi yang direkam; menolak menghapus commit-nya yang baru.
core-git-return-to-the-created-branch-before = Kembali ke cabang yang diciptakan sebelum membatalkan penciptaannya.
core-git-return-to-the-original-checkout-before = Kembali ke checkout asli sebelum membuat ulang cabang.
core-git-return-to-the-branch-and-commit = Kembali ke cabang dan commit di mana reset ini dilakukan sebelum membatalkan atau melakukannya lagi.
core-git-stash-or-commit-your-changes-before = Stash atau commit perubahan Anda sebelum membatalkan atau mengulang hard reset.
core-git-the-working-tree-changed-after-undo = Pohon kerja berubah setelah Undo. Buang berkas yang diinginkan lagi daripada melakukan aksi ini lagi.
core-git-check-out-another-branch-before-undoing = Periksa cabang lain sebelum membatalkan atau melakukan ulang ini.
core-git-the-branch-moved-after-this-fast = Branch bergerak setelah ini fast-forward; menolak untuk membatalkan atau melakukannya kembali.
core-git-the-checkout-stash-is-no-longer = Stash checkout tidak lagi ada di Stashes.
core-git-could-not-find-the-checkout-stash = Tidak dapat menemukan stash checkout: { $error }
core-git-the-working-tree-has-changes-or = Pohon kerja memiliki perubahan atau tidak dapat diperiksa. Stash telah disimpan.
core-git-could-not-restore-the-checkout-stash = Tidak dapat memulihkan stash checkout. Stash telah disimpan. { $message }
core-git-restored-the-stashed-changes = Perubahan stash telah dipulihkan.
core-git-restored-the-stashed-changes-review-stashes = Memulihkan perubahan yang tersimpan. Lihat Stashes untuk salinan yang disimpan.
core-git-nothing-to-undo = Tidak ada yang harus dibatalkan
core-git-undo-successful = Undo Berhasil: { $label }
core-git-undo-failed = Undo Gagal: { $message }
core-git-nothing-to-redo = Tidak ada yang perlu diulang
core-git-redo-successful = Redo Berhasil: { $label }
core-git-redo-failed = Gagal Melakukan Ulang: { $message }
core-git-cannot-safely-verify-a-non-utf = Tidak dapat memverifikasi nama berkas non-UTF-8 dengan aman untuk Redo.
core-git-saved-tag-target-invalid = Target tag yang disimpan tidak valid. Tag tidak berubah.
core-git-persistent-undo-unavailable = Tidak dapat memuat Undo persisten pada { $path }: { $error }. Berkas yang ada dipertahankan. Perbaiki penyimpanan dan mulai ulang GitCraft sebelum menyimpan sejarah.
core-git-show-whitespace-changes-to-change-parts = Tampilkan semua perubahan spasi untuk stage, discard, stash atau revert bagian dari diff ini.
core-git-select-paths-first = Pilih setidaknya satu berkas.
core-git-resolution-saved-not-staged = { $file } telah disimpan ke pohon kerja, tetapi GitCraft tidak dapat melakukan stage resolusi. Tinjau berkas kerja dan index. { $message }
core-git-keep-one-commit = Pertahankan setidaknya satu commit saat menulis ulang seluruh cabang.
core-git-empty-pick = Tidak ada perubahan tersisa untuk di-commit dalam cherry-pick ini. Pilih Lewati Commit untuk melanjutkan.
core-git-revert-side = Pembatalan { $subject }
core-git-pick-paused = Cherry-pick dijeda. Selesaikan konflik dan lanjutkan, atau lewati commit ini.
core-git-stash-path-collision = Pindahkan atau ganti nama { $file } sebelum memulihkan stash ini. Berkas yang tidak dilacak dalam stash akan menimpa jalur yang sudah ada.
core-git-discard-needs-history = GitCraft memerlukan commit awal untuk mencadangkan berkas Anda sebelum membuang perubahan. Buat commit terlebih dahulu.
core-git-push-reset-upstreams = Cabang ini memiliki beberapa cabang upstream. Hapus konfigurasi upstream yang ada, tetapkan satu cabang upstream, lalu lakukan push lagi.
core-git-pull-upstream-gone = Cabang upstream { $upstream } tidak ditemukan. Lakukan fetch untuk memperbarui cabang jarak jauh atau gunakan Tetapkan Upstream untuk memilih cabang lain.
