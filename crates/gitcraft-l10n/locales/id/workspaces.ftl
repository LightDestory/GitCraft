workspaces-failed = Gagal
workspaces-succeeded = Berhasil
workspaces-scan-for-repositories = Pindai repositori
workspaces-checked-folders = Diperiksa { $count } folder
workspaces-close = Tutup
workspaces-repositories-found = { $count } repositori ditemukan
workspaces-linked-worktrees-grouped = { $count } worktree terhubung dikelompokkan
workspaces-folders-could-not-be-read = { $count } folder tidak dapat dibaca
workspaces-filter-discovered-repositories = Saring repositori yang ditemukan
workspaces-select-visible = Pilih yang terlihat
workspaces-clear-visible = Bersihkan yang terlihat
workspaces-selected-count = { $count } dipilih
workspaces-no-git-working-directories-found = Tidak ada direktori kerja Git yang ditemukan.
workspaces-no-repositories-match-the-filter = Tidak ada repositori yang cocok dengan filter.
workspaces-already-in-favorites = Sudah di Favorit
workspaces-review-discovered-repositories = Tinjau repositori yang ditemukan
workspaces-add-to-favorites = Tambah ke Favorit
workspaces-added-to-favorites = Tambah { $count } repositori ke Favorit
workspaces-remote-branches-will-be-deleted = Peringatan: { $count } cabang jauh akan dihapus. Hal ini tidak dapat dibatalkan.
workspaces-older-than-days = Lebih tua dari (hari):
workspaces-merge-status = Status penggabungan:
workspaces-any = Semua
workspaces-merged = Digabungkan
workspaces-not-merged = Tidak digabungkan
workspaces-remote-status = Status jauh:
workspaces-has-upstream = Memiliki upstream
workspaces-doesnt-have-upstream = Tidak memiliki upstream
workspaces-upstream-gone = Upstream hilang
workspaces-compare-patches-against-the-default-branch = Bandingkan patch dengan cabang default. Patch yang sama mungkin memiliki commit yang berbeda.
workspaces-include-squash-and-rebase-merged-changes = Termasuk perubahan squash- dan rebase-merged
workspaces-enter-the-age-in-whole-days = Masukkan usia dalam hari penuh.
workspaces-eligible-branches-shown = { $shown } dari { $total } cabang yang layak
workspaces-select-all-branches = Pilih semua cabang

workspaces-show-excluded =
    { $action ->
        [hide] Sembunyikan yang dieksklusifkan ({ $count })
       *[show] Tampilkan yang dieksklusifkan ({ $count })
    }

workspaces-default-branch = Branch default
workspaces-checked-out-at = Di-checkout di { $worktree }
workspaces-loading = Memuat…
workspaces-no-branches-match-the-current-filters = Tidak ada cabang yang cocok dengan filter saat ini
workspaces-equivalent-patch = patch setara
workspaces-not-merged-2 = tidak digabungkan
workspaces-upstream-branch-gone = { $upstream } (hilang)
workspaces-none = Tidak ada
workspaces-upstream = Upstream
workspaces-delete-remote-option = Jarak jauh
workspaces-also-delete-remote-branch = Juga hapus cabang jauh { $upstream }
workspaces-delete-branches = Hapus { $count } cabang
workspaces-clean-up-local-branches = Bersihkan Cabang Lokal
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = Aktifkan
workspaces-update = Perbarui
workspaces-turn-off = Matikan
workspaces-only-files-matching-these-patterns-stay = Hanya berkas yang cocok dengan pola ini yang tetap berada di folder kerja (satu per baris, gaya .gitignore). Segalanya masih berada di repositori.
workspaces-favorites = Favorit
workspaces-open = Buka
workspaces-recent = Terbaru
workspaces-search-repositories = Cari repositori
workspaces-scan-folder = Folder Pemindaian
workspaces-choose-a-folder-to-scan-for = Pilih folder untuk dipindai untuk repositori Git
workspaces-read-the-working-copy-and-branch = Baca kembali salinan kerja dan status cabang
workspaces-refresh-status = Segarkan status
workspaces-fetch-all = Ambil semua
workspaces-fetch-all-repositories = Fetch semua repositori
workspaces-pull-all = Pull semua
workspaces-pull-all-repositories = Tarik semua repositori
workspaces-location = Lokasi
workspaces-repository = Repositori
workspaces-resize-column = Ukuran ulang kolom { $title }
workspaces-branch = Cabang
workspaces-remove-all = Hapus semua
workspaces-fetch = Fetch { $count }
workspaces-open-repositories = Buka { $count } repositori
workspaces-no-results-found = Tidak ada hasil yang ditemukan
workspaces-none-yet = Belum ada
workspaces-git-operation-running = Operasi Git sedang berjalan
workspaces-add-repository-to-favorites = Tambahkan repositori ke Favorit
workspaces-remove-repository-from-favorites = Buang repositori dari favorit
workspaces-worktree-of = worktree dari { $repository }
workspaces-fetch-repository = Fetch repositori
workspaces-open-in-file-manager = Buka dalam Manajer Berkas
workspaces-pull-repository = Pull repositori
workspaces-remove-repository = Hapus repositori
workspaces-checked = Diperiksa { $age }
workspaces-checking = Memeriksa…
workspaces-the-repository-is-unavailable = Repositori tidak tersedia.
workspaces-conflicts = Konflik
workspaces-clean = Bersih
workspaces-change-count = { $count } perubahan
workspaces-repository-management = Kelola repositori
workspaces-no-repositories-to-fetch = Tidak ada repositori untuk diperoleh
workspaces-no-repositories-to-pull = Tidak ada repositori untuk ditarik
workspaces-wait-for-the-repositories-being-pulled = Tunggu repositori yang sedang di-pull atau di-fetch selesai
workspaces-wait-for-the-current-repository-operation = Tunggu operasi repositori saat ini selesai sebelum mengambil atau menarik seleksi ini

workspaces-bulk-progress =
    { $action ->
        [pull] Mengambil repositori ({ $done } dari { $total } selesai)…
       *[fetch] Mengambil repositori ({ $done } dari { $total } selesai)…
    }

workspaces-skipped-the-folder-no-longer-contains = Dilewati { $path }. Folder tidak lagi berisi repositori ruang kerja.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                       *[other] Ditarik { $done } dari { $total } repositori
                    }
               *[fetch]
                    { $total ->
                       *[other] Diambil { $done } dari { $total } repositori
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                       *[other] Ditarik { $done } dari { $total } repositori; { $failed } gagal
                    }
               *[fetch]
                    { $total ->
                       *[other] Diambil { $done } dari { $total } repositori; { $failed } gagal
                    }
            }
    }

workspaces-all-repositories = Semua repositori
workspaces-all-operations = Semua operasi
workspaces-any-result = Hasil apapun
workspaces-copy-summary = Salin Ringkasan
workspaces-copy-the-time-operation-and-result = Salin waktu, operasi dan hasil untuk setiap entri yang cocok. Perintah, keluaran dan path repositori diabaikan.
workspaces-entries-shown = { $shown } dari { $count } entri
workspaces-no-activity-matches-these-filters = Tidak ada aktivitas yang cocok dengan filter ini.
workspaces-no-git-activity-yet = Belum ada aktivitas Git.
workspaces-command-duration = Durasi perintah
workspaces-command-took-at-least-2-seconds = Perintah memakan waktu setidaknya 2 detik
workspaces-open-conflict = Buka Konflik
workspaces-review-stash = Tinjau Stash
workspaces-activity-log = Log Aktivitas
workspaces-plan-main-window = Jendela utama dan Git sehari-hari
workspaces-stage-1 = Tahap 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Tab, toolbar, panel, commit graph · Stage, commit, amend, discard · Branches, tags, stashes · Fetch, pull, push · Undo / redo, search, activity log
workspaces-plan-deeper-graph-and-diffs = Grafik dan diff lebih dalam
workspaces-hunk-inline-split-diffs-line-staging = Hunk / inline / split diffs, line staging, edit dan simpan · Sejarah berkas dan blame · Kolom grafik lebih banyak, solo / hide branches · Bandingkan commit, muat lebih banyak sejarah, gambar diffs
workspaces-stage-2 = Tahap 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interaktif · Merge conflict tool · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = Menulis ulang riwayat dan konflik
workspaces-stage-3 = Tahap 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, worktrees, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · Antrean pekerjaan dengan progres
workspaces-repository-management-and-accounts = Manajemen repositori dan akun
workspaces-stage-4 = Tahap 4
workspaces-command-palette-built-in-terminal-workspaces = Palet perintah · Terminal tertanam · Ruang kerja, profil, preferensi · Tema
workspaces-productivity = Produktivitas
workspaces-stage-5 = Tahap 5
workspaces-online-services-ai-and-shipping = Layanan daring, AI dan pengiriman
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull request, issue, Launchpad · Cloud patch, teams · AI helpers, Agents view · Installers dan update
workspaces-stage-6 = Tahap 6
workspaces-gitcraft-feature-plan = Rencana fitur GitCraft
workspaces-plan-done = Selesai
workspaces-plan-in-progress = Sedang dikerjakan
workspaces-plan-planned = Direncanakan
workspaces-workspace-heading = RUANG KERJA
workspaces-repositories-shown = { $shown } dari { $total } ditampilkan
workspaces-workspaces = Ruang kerja
workspaces-workspace = Ruang kerja
workspaces-deleted-the-workspace = Hapus ruang kerja
workspaces-workspaces-heading = Ruang kerja
workspaces-new-workspace = Ruangkerja baru
workspaces-import = Impor
workspaces-editor-workspace-file = Berkas editor ruang kerja…
workspaces-gitcraft-workspace-file = Berkas ruang kerja GitCraft…
workspaces-all-workspaces = Semua ruang kerja
workspaces-choose-a-code-workspace-file = Pilih berkas .code-workspace
workspaces-editor-workspace = Penyunting ruang kerja
workspaces-created-the-workspace = Membuat ruang kerja { $name }
workspaces-search-workspaces = Cari ruang kerja
workspaces-no-workspaces-yet-create-one-to = Belum ada ruang kerja. Buat satu untuk mengkelompokkan repositori.
workspaces-no-workspaces-match-this-search = Tidak ada ruang kerja yang cocok dengan pencarian ini.
workspaces-repository-count = { $count } repositori
workspaces-repository-count-missing = { $count } repositori · { $missing } hilang
workspaces-delete-workspace = Hapus ruang kerja
workspaces-export-workspace = Ekspor ruang kerja
workspaces-edit-workspace = Edit ruang kerja
workspaces-edit-the-workspace-name-and = Ubah nama dan warna ruang kerja
workspaces-save-changes = Simpan Perubahan
workspaces-concurrent-edit = Profil atau daftar ruang kerja berubah di jendela lain. Periksa ruang kerja saat ini dan coba lagi.
workspaces-updated-the-workspace = Ruang kerja { $name } telah diperbarui
workspaces-this-workspace = ruang kerja ini
workspaces-delete-the-workspace = Hapus ruang kerja { $name }?
workspaces-its-repositories-stay-on-disk-only = Repositorinya tetap ada di disk. Hanya ruang kerja yang dihapus.
workspaces-cancel = Batal
workspaces-select-a-workspace-to-see-its = Pilih ruang kerja untuk melihat repositori dan aksinya.
workspaces-workspace-name = Nama ruang kerja
workspaces-open-or-clone-some-repositories-first = Buka atau klon beberapa repositori terlebih dahulu, atau tambahkan mereka dari dashboard ruang kerja.
workspaces-repositories = Repositori
workspaces-clear = Bersihkan
workspaces-select-all = Pilih semua
workspaces-create-workspace = Buat ruang kerja
