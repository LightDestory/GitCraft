graph-filter-branches-and-tags = Penapis cabang dan tag
graph-no-matching-branches-or-tags = Tidak ada cabang atau tag yang cocok.
graph-check-out = Beralih
graph-check-out-detached = Checkout Terputus
graph-check-out-2 = Periksa { $name }
graph-preset-name = Nama preset
graph-save-graph-preset = Simpan preset grafik
graph-save-preset = Simpan Praset
graph-a-graph-preset-already-uses-that = Sebuah preset grafik sudah menggunakan nama itu.
graph-the-checked-out-commit-is-outside = Kommit yang diperiksa keluar berada di luar sejarah yang dimuat.
graph-go-to-checked-out-commit = Pergi ke Kommit yang Dicheckout

graph-column-width =
    { $column ->
        [refs] Lebar kolom cabang / tag
        [graph] Lebar kolom grafik
        [message] Lebar kolom deskripsi commit
        [author] Lebar kolom penulis
        [date] Lebar kolom Tanggal / Waktu Kommit
        [sha] Sha lebar kolom
       *[changes] Ubah lebar kolom
    }

graph-drag-or-use-the-left-and = Seret, atau gunakan tombol panah kiri dan kanan, untuk mengubah ukuran. Klik dua kali atau tekan Delete untuk menetapkan kembali.
graph-column-branch-tag = CABANG / TAG
graph-go-to-the-pinned-branch = Pergi ke cabang yang dipinjam
graph-column-commit-message = Pesan commit
graph-column-settings = Pengaturan Kolom
graph-columns = Kolom
graph-author = Penulis
graph-branch-tag = Cabang / Tag
graph-changes = Perubahan
graph-commit-date-time = Tarikh / Waktu Kommit
graph-commit-description = Deskripsi Kommit
graph-graph = Grafik
graph-sha = Sha
graph-reset-column-widths = Atur ulang lebar kolom
graph-reset-columns-to-default-layout = Reset kolom ke tata letak default
graph-reset-columns-to-compact-layout = Reset kolom ke tata letak kompak
graph-customize-this-repository = Sesuaikan repositori ini
graph-smart-branch-visibility-2 = Ketersediaan Cabang Cerdas
graph-save-current-layout = Simpan tata letak saat ini…
graph-use-profile-defaults = Gunakan profil default
graph-repository-graph-presets = Praset grafik repositori
graph-lazy-load-commits = Lazy Load Commits dalam Grafik
graph-show-commit-description-in-graph = Tampilkan deskripsi commit pada grafik
graph-hidden-branches-tags = Branches / Tags Tersembunyi
graph-show = Tunjukkan { $name }
graph-show-all = Tampilkan semua
graph-column-author = Penulis
graph-column-commit-date-time = Tarikh / Waktu Kommit
graph-column-sha = SHA
graph-column-changes = Perubahan
graph-clear-filters = Kosongkan filter
graph-edit = Edit
graph-committer-dates-through-utc = Committer tanggal { $from } sampai { $through } UTC
graph-committer-date-from-utc = Tanggal committer dari { $from } UTC
graph-committer-date-through-utc = Tanggal committer hingga { $through } UTC
graph-filtered-history = Sejarah yang disaring
graph-filtered-history-2 = Sejarah yang disaring· { $detail }
graph-soloing-branches = Soloing { $count } cabang: { $names }
graph-stop-soloing = Berhenti soloing
graph-first-bad-commit = Pertama buruk commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect dalam proses · { $count } ditandai · pengujian { $sha }
graph-reset-bisect = Akhiri bisect
graph-no-commits-yet-make-the-first = Belum ada commit — buat yang pertama di sebelah kanan.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Tak dapat memuat sejarah. Coba lagi
graph-load-more-commits = Muatkan commit lebih banyak
graph-loading-more-commits = Memuat commit lebih banyak…
graph-browse-branches-and-tags-on-this = Lihat cabang dan tag pada commit ini
graph-search-branches-and-tags-on-this = Cari cabang dan tag pada commit ini
graph-remote-branch = Branch jauh: { $name }
graph-worktree-uncommitted-changes = Ada { $count } perubahan yang belum di-commit di pohon kerja di { $path }. Klik untuk membukanya.
graph-file-count = { $count } berkas
graph-search-commits-by-message-author-or = Cari commit berdasarkan pesan, penulis atau sha
graph-previous-shift-enter = Sebelumnya (Shift+Enter)
graph-next-enter = Selanjutnya (Enter)
graph-close-esc = Tutup (Esc)
graph-history-filters = Sejarah filter

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
               *[other] { $count } kecocokan dimuat
            }
       *[all]
            { $count ->
               *[other] { $count } kecocokan
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } dari { $count } pertandingan yang dimuat
       *[all] { $position } dari { $count } hasil
    }

graph-searching-older-commits = Mencari commit yang lebih tua…
graph-search-older-commits = Cari commit yang lebih tua
graph-could-not-load-older-commits = Tak dapat memuat commit yang lebih tua

graph-pull-request =
    { "" }
    Pull request #{ $number }

graph-tag = Tag
graph-remote-branch-2 = Branch Jauh
graph-current-branch = Branch Saat Ini
graph-local-branch = Branch Lokal
graph-upstream-is-missing-locally-fetch-with = { $upstream } atas hilang secara lokal. Fetch dengan pruning atau atur upstream baru.
graph-no-upstream-branch-configured = Tidak ada cabang upstream yang dikonfigurasi.
graph-up-to-date-with-upstream = Sampai dengan referensi lokal untuk { $upstream }.
graph-ahead-of-upstream = { $count } commits di depan ref lokal untuk { $upstream }.
graph-behind-upstream = { $count } commits di belakang ref lokal untuk { $upstream }.
graph-ahead-and-behind-upstream = { $ahead } di depan dan { $behind } di belakang ref lokal untuk { $upstream }.
graph-merging-into = Menggabungkan { $incoming } menjadi { $current }
graph-rebasing-onto = Melakukan rebase { $incoming } ke atas { $current }
graph-merge-in-progress = Penggabungan sedang berlangsung
graph-rebase-in-progress = Rebase sedang berlangsung

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick sedang berlangsung
        [reverting] Revert sedang berlangsung
        [applying-mailbox] Impor Patch sedang berlangsung
       *[other] Operasi Git sedang berlangsung
    }

graph-with-merge-conflicts = { $status } — konflik penggabungan dideteksi
graph-abort-merge = Batalkan Gabungkan

graph-abort-operation =
    { $operation ->
        [cherry-pick] Batalkan Cherry-pick
        [revert] Batalkan Revert
        [am] Batalkan Impor Patch
       *[other] Batalkan Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Lanjutkan Cherry-pick
        [revert] Lanjutkan Revert
        [am] Lanjutkan Impor Patch
       *[other] Lanjutkan Rebase
    }

graph-recovery = Pemulihan
graph-skip-commit = Lewati Commit
graph-git-could-not-verify-the-merge = Git tidak dapat memverifikasi penggabungan. Segarkan repositori dan coba lagi.
graph-git-could-not-verify-the-operation = Git tidak dapat memverifikasi operasi. Segarkan repositori dan coba lagi.
graph-git-will-try-to-restore-the = Git akan mencoba untuk memulihkan indeks dan pohon kerja dari sebelum penggabungan. Tinjau Perubahan Kerja setelahnya, terutama jika penggabungan dimulai dengan penyuntingan lokal.
graph-git-will-return-the-branch-to = Git akan mengembalikan cabang ke tip pra-rebase. Perubahan yang dilakukan selama rebase dapat hilang. Tinjau Perubahan Bekerja setelahnya untuk autostash yang diterapkan kembali.
graph-git-will-stop-this-operation-and = Git akan menghentikan operasi ini dan mencoba mengembalikan keadaan awal. Resolusi konflik yang dibuat selama operasi dapat hilang.
graph-the-git-operation-changed-review-the = Operasi Git berubah. Tinjau status saat ini sebelum membatalkan.
