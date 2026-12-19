# Git terminology: repository = Repositori, branch = Cabang, commit = Commit, staged files = Berkas siap di-commit.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Koneksikan GitHub, GitLab, Bitbucket dan lebih
app-open-the-launchpad = Buka Launchpad
app-ready = Siap
app-waiting-for-ai = Menanti AI…
app-stop-ai = Hentikan AI
app-cancel = Batal
app-stop-this-job = Hentikan pekerjaan ini
app-report-a-problem-or-ask-for = Laporkan masalah atau minta bantuan
app-support = Dukungan
app-zoom = Zoom
app-reset-zoom = Atur ulang zoom
app-whats-new-release-notes = Apa yang baru (catatan rilis)
app-feature-plan = Rencana fitur
app-keyboard-shortcuts = Pintasan keyboard
app-activity-log = Log Aktivitas
app-install-gitcraft-and-restart = Pasang GitCraft { $version } dan mulai ulang
app-update-to-version = Update ke v{ $version }
app-checking-update = Memeriksa untuk pembaruan…
app-update-retry-when-idle = GitCraft sedang sibuk. Klik tombol update lagi ketika operasi saat ini selesai.
app-update-unconfirmed = Rilis terbaru tidak dapat dikonfirmasi. Coba lagi sebelum memulai ulang.
app-downloading-update = Mengunduh pembaruan…
app-downloading-update-2 = Mengunduh update { $percent }%
app-installing-gitcraft-update = Memasang pembaruan GitCraft…
app-wait-for-the-update-to-finish = Tunggu sampai pembaruan selesai sebelum memulai operasi lain.
app-repositories = Repositori
app-open = Buka
app-drop-a-folder-or-file-to-open-its-repository = Jatuhkan folder atau berkas untuk membuka repositori Git-nya
app-drop-a-folder-or-file-to-add-to-the-workspace = Jatuhkan folder atau berkas untuk menambahkan repositori Git-nya ke ruang kerja
app-clone = Kloning
app-create = Buat
app-search-repositories = Cari repositori
app-favorites = Favorit
app-recent = Terbaru
app-repository-management = Kelola repositori
app-no-recent-repositories-yet = Belum ada repositori terbaru.
app-no-repositories-match = Tidak ada repositori yang cocok dengan “{ $filter }”.
app-preparing-the-sample-project = Mempersiapkan proyek contoh…
app-try-the-sample-project = Coba proyek contoh
app-connect-more-integrations = Hubungkan layanan lain
app-connect-a-hosting-or-issue-tracking = Hubungkan akun hosting kode atau pelacakan isu untuk melihat pull request dan isu di panel kiri dan Launchpad.
app-connect-integrations = Hubungkan integrasi
app-resources = Sumber daya
app-preparing = Mempersiapkan…
app-intro-tutorials = Tutorial pengantar
app-release-notes = Catatan rilis
app-documentation = Dokumentasi
app-keyboard-shortcuts-2 = Pintasan keyboard
app-feature-plan-2 = Rencana fitur
app-about-gitcraft = Tentang GitCraft
app-preparing-a-sample-repository = Mempersiapkan repositori contoh…
app-guided-sample-workflows = Arus kerja contoh yang dipandu
app-practice-in-a-disposable-local-repository = Lakukan latihan di repositori lokal yang bisa dibuang dengan berkas dan sejarahnya sendiri. Setiap aliran kerja dimulai dengan contoh baru.
app-close = Tutup
app-resume-last-sample = Lanjutkan sampel terakhir
app-resolve-a-conflict = Selesaikan konflik
app-recover-a-stash = Pulihkan stash
app-review-a-commit = Tinjau commit
app-review-the-merge-sample = Tinjau sampel penggabungan
app-the-sample-has-no-active-merge = Sampel tidak memiliki penggabungan aktif. Tinjau hasilnya di grafik atau mulai konflik baru dari Help.
app-resolve-a-merge-conflict = Selesaikan konflik penggabungan

app-the-sample-is-paused-in-a =
    Contohnya dihentikan sementara dalam penggabungan. Buka settings.txt dalam daftar berkas yang berkonflik.

    Pilih perubahan yang ingin disimpan atau sunting hasilnya langsung. Setelah konflik teratasi, pilih “{ panels-commit-and-merge }” di panel commit.

app-recover-changes-from-a-stash = Pulihkan perubahan dari stash

app-expand-stashes-and-select-draft-release =
    Buka bagian “{ panels-stashes-heading }” dan pilih “Draft release note edits” untuk melihat perubahan yang disimpan. Buka menunya dan pilih “{ commands-pop-stash }”.

    Cabang saat ini mengedit baris yang sama. Selesaikan notes.txt dari daftar berkas yang berkonflik. Periksa apakah perubahan yang dipulihkan ada sebelum menghapus stash yang disimpan.

app-select-document-the-release-checks-in =
    Pilih “Document the release checks” di grafik. Buka guide.md dari daftar berkas yang diubah untuk meninjau perbedaan.

    Aktifkan “{ panels-include-unchanged-files }” dan buka checklist.md untuk membaca versi yang tercatat dalam commit ini.

app-start-practicing = Mulai berlatih
app-close-sample-tab = Tutup tab contoh
app-dismiss-notification = Tutup notifikasi
app-copy-error-message = Salin pesan kesalahan
app-minimize = Minimalkan
app-restore = Pulihkan
app-maximize = Maksimalkan
app-save-or-discard-the-changes-to = Simpan atau buang perubahan ke { $file } terlebih dahulu.
app-wait-for-the-file-to-finish = Tunggu berkas untuk selesai menyimpan.
app-save-changes-before-closing = Simpan perubahan sebelum menutup?
app-save-changes-before-leaving = Simpan perubahan sebelum keluar?

app-your-changes-are-lost-if-you =
    { $files }

    Perubahan Anda akan hilang jika Anda tidak menyimpannya.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Simpan tidak tersedia saat GitCraft menginstal pembaruan. Buang perubahan ini, atau batalkan dan coba lagi saat instalasi selesai.

app-discard = Buang
app-save = Simpan

app-age-short =
    { $unit ->
        [year] { $count } thn
        [month] { $count } bln
        [week] { $count } mgg
        [day] { $count } hr
        [hour] { $count } j
        [minute] { $count } mnt
       *[second] { $count } dtk
    }

app-check-for-updates-checked-just-now = Periksa untuk Update · baru saja diperiksa
app-check-for-updates-checked-minutes-ago = Periksa untuk Update · diperiksa { $minutes }m lalu
app-check-for-updates = Periksa untuk Update
app-new-tab = Tab baru
app-close-tab = Tutup tab
app-reopen-closed-tab = Buka Ulang Tab Tertutup
app-clone-repo = Kloning repositori…
app-init-repo = Buat repositori…
app-open-repo = Buka repositori…
app-open-repo-in-new-window = Buka Repositori di Jendela Baru…
app-open-repo-management = Kelola repositori
app-manage-workspaces = Kelola ruang kerja…
app-open-repo-in = Buka Repositori di { $editor }
app-open-external-terminal = Buka Terminal Luar
app-open-in-file-manager = Buka dalam Manajer Berkas
app-file-history-blame = Riwayat File / Blame…
app-preferences = Preferensi…
app-sign-out = Keluar
app-exit = Keluar
app-quit = Keluar
app-redo = Ulangi
app-undo = Urungkan
app-show-left-panel = Tampilkan Panel Kiri
app-show-commit-details-panel = Tampilkan Panel Rincian Kommit
app-commit-details-below-graph = Kommit Rincian Dibawah Grafik
app-show-toolbar-labels = Tampilkan Label Toolbar
app-show-menus-in-title-bar = Tampilkan Menu di Batang Judul
app-show-terminal-panel = Tampilkan Panel Terminal
app-increase-zoom = Tingkatkan Zoom
app-decrease-zoom = Kurangi Zoom
app-reset-zoom-2 = Atur ulang Zoom
app-toggle-full-screen = Togol Layar Penuh
app-activity-log-2 = Log Aktivitas
app-command-palette = Palet Perintah
app-guided-sample-workflows-2 = Arus Kerja Contoh yang Dipandu
app-copy-diagnostics = Salin diagnostik
app-view-activity-logs = Lihat Log Aktivitas
app-view-release-notes = Lihat Catatan Rilis
app-join-discord = Bergabung dengan Discord
app-file = Berkas
app-edit = Edit
app-view = Tampilan
app-help = Bantuan
app-diagnostics-copied = Diagnostik disalin
app-version-stage-6 = Versi { $version } · Stage 6
app-a-graphical-git-client-built-with = Sebuah klien Git grafis yang dibangun dengan Rust. Setiap aksi menjalankan baris perintah Git yang sebenarnya.
app-could-not-save-preferences = Tak dapat menyimpan preferensi: { $error }
app-rebased = Rebase { $branch }
app-rebased-detached-head = Rebased terpisah HEAD
app-dismiss-rebase-result = Abaikan hasil rebase
app-compare = Bandingkan
app-compare-the-tips-before-and-after = Bandingkan tip sebelum dan setelah rebase
app-history-filters-could-not-be-applied = Filter riwayat tidak dapat diterapkan
app-this-repository-could-not-be-opened = Repositori ini tidak dapat dibuka
app-clear-history-filters = Kosongkan filter sejarah
app-try-again = Coba lagi
app-locate-folder = Temukan folder…
app-locate-the-repository-folder = Lokasikan folder repositori
app-loading-repository = Memuat repositori…
app-default-profile = Profil bawaan
app-repositories-start-screen = Repositori (layar awal)
app-launchpad = Launchpad
app-workspaces = Ruang kerja
app-new-tab-2 = Tab baru ({ $shortcut })
app-preferences-2 = Preferensi
app-notifications = Notifikasi
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Notifikasi ({ $badge } belum dibaca)
app-tabs-list = Daftar Tab
app-tabs-list-2 = Daftar Tab ({ $shortcut })
app-close-2 = Tutup { $title }
app-tab-workspaces = Ruangkerja: { $names }
app-close-tab-2 = Tutup tab
app-close-other-tabs = Tutup tab lain
app-close-tabs-to-the-right = Tutup tab ke kanan
app-rename-tab = Tukar nama tab
app-move-tab-left = Pindahkan tab ke kiri
app-move-tab-right = Pindahkan tab ke kanan
app-drag-to-resize-the-tab-escape = Seret untuk mengubah ukuran tab { $title }. Escape membatalkan. Klik dua kali untuk sesuaikan judul.
app-tab-name = Nama Tab
app-rename = Ganti nama
app-open-tabs = Buka Tab
app-closed-recently = Tertutup Baru-baru ini
app-profiles-heading = Profil
app-manage-profiles = Kelola profil…
app-accounts = Akun…
app-follow-system = Ikuti sistem
app-dark = Gelap
app-light = Terang
app-dark-high-contrast = Gelap (Kontras Tinggi)
app-light-high-contrast = Cerah (Kontras Tinggi)
app-fetch-all = Ambil semua
app-pull-fast-forward-if-possible = Pull (fast-forward jika memungkinkan)
app-pull-fast-forward-only = Pull (hanya fast-forward)
app-pull-rebase = Pull (rebase)
app-toolbar-repository = repositori
app-open-repositories = Repositori terbuka
app-toolbar-branch = cabang
app-toolbar-detached = { $sha } (terlepas)
app-filter-branches = Filter cabang
app-checkout-a-local-branch = Checkout cabang lokal
app-open-worktree = { $name } (buka worktree)
app-no-matching-branches = Tidak ada cabang yang cocok
app-create-branch-b = Buat cabang…    { $menu }+B
app-nothing-to-undo = Tidak ada yang harus dibatalkan
app-undo-2 = Batalkan { $action }
app-nothing-to-redo = Tidak ada yang perlu diulang
app-redo-2 = Ulangi { $action }
app-pull = Pull
app-pull-is-not-available-when-in = Pull tidak tersedia ketika dalam keadaan HEAD yang terpisah
app-fetch = Fetch
app-pull-options = Opsi Pull
app-select-the-default-pull-fetch-operation = Pilih operasi pull/fetch default untuk dijalankan saat mengklik tombol ini
app-set-as-default = Tetapkan sebagai default
app-push = Push
app-push-is-not-available-when-in = Push tidak tersedia ketika dalam keadaan HEAD terpisah
app-branch = Cabang
app-create-branch-b-2 = Buat cabang ({ $menu }+B)
app-stash = Stash
app-stash-changes = Stash perubahan
app-stash-options = Opsi Stash
app-stash-with-a-title = Stash dengan judul
app-stash-and-keep-staged-changes = Buat stash dan pertahankan perubahan yang disiapkan
app-stash-untracked-files-only = Simpan hanya berkas yang tidak dilacak ke stash
app-pop = Pop
app-pop-the-latest-stash = Pop stash terbaru
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Togol panel terminal (Ctrl+`)
app-actions = Tindakan
app-search = Cari
app-search-commits-f = Cari commit ({ $menu }+F)
app-fetch-all-remotes-l = Ambil dari semua repositori jarak jauh    { $menu }+L
app-fetch-more-history = Ambil riwayat lainnya…
app-add-remote = Tambah repositori jarak jauh…
app-repository-maintenance = Pemeliharaan repositori…
app-compare-commit-ranges = Bandingkan rentang commit…
app-recover-commits-from-reflog = Pulihkan commit dari reflog…
app-recover-discarded-changes = Pulihkan perubahan yang diabaikan…
app-initialize-edit-gitflow = Inisialisasi / edit Gitflow…
app-add-submodule = Tambah Submodul…
app-add-a-new-worktree = Tambah worktree baru…
app-clean-up-local-branches = Bersihkan Cabang Lokal…
app-sparse-checkout = Sparse Checkout…
app-git-lfs-enable-for-this-repository = Git LFS: aktifkan untuk repositori ini
app-git-lfs-track-a-pattern = Git LFS: lacak pola…
app-git-lfs-pull-lfs-files = Git LFS: tarik berkas LFS
app-git-lfs-review-cache-cleanup = Git LFS: cek pembersihan cache…
app-save-or-cancel-the-changes-to = Simpan atau batalkan perubahan pada berkas ini untuk mencari commit.
app-an-update-is-ready-restart-gitcraft = Sebuah pembaruan sudah siap. Mulai ulang GitCraft untuk memasangnya.
app-gitcraft-is-the-newest-version = GitCraft { $version } adalah versi terbaru.
app-could-not-check-for-updates = Tak dapat memeriksa pembaruan: { $error }
app-the-update-could-not-be-downloaded = Update tidak dapat diunduh: { $error }
app-could-not-save-preferences-before-restarting = Tak dapat menyimpan preferensi sebelum memulai ulang: { $error }
app-the-update-could-not-be-installed = Update tidak dapat diinstal: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } tidak ada di situs web yang bisa dihubungkan ke GitCraft.
app-on-remote = { $link } di remote: { $remote }
app-on-remote-2 = Di remote: { $remote }

app-month-name =
    { $month ->
        [1] Januari
        [2] Februari
        [3] Maret
        [4] April
        [5] Mei
        [6] Juni
        [7] Juli
        [8] Agustus
        [9] September
        [10] Oktober
        [11] November
       *[12] Desember
    }

app-month-short =
    { $month ->
        [1] Jan
        [2] Feb
        [3] Mar
        [4] Apr
        [5] Mei
        [6] Jun
        [7] Jul
        [8] Agu
        [9] Sep
        [10] Okt
        [11] Nov
       *[12] Des
    }

app-weekday-name =
    { $day ->
        [1] Senin
        [2] Selasa
        [3] Rabu
        [4] Kamis
        [5] Jumat
        [6] Sabtu
       *[7] Minggu
    }

app-weekday-short =
    { $day ->
        [1] Sen
        [2] Sel
        [3] Rab
        [4] Kam
        [5] Jum
        [6] Sab
       *[7] Min
    }

app-time-hours-ago = { $count } jam yang lalu
app-time-days-ago = { $count } hari yang lalu
app-time-weeks-ago = { $count } minggu yang lalu
app-time-months-ago = { $count } bulan yang lalu
app-time-years-ago = { $count } tahun yang lalu
app-time-years-or-more-ago = { $count }+ tahun yang lalu
