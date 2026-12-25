workspaces-failed = Başarısız
workspaces-succeeded = Başarılı
workspaces-scan-for-repositories = Depoları Tara

workspaces-checked-folders =
    { $count ->
        [one] { $count } dizin kontrol edildi
       *[other] { $count } dizin kontrol edildi
    }

workspaces-close = Kapat

workspaces-repositories-found =
    { $count ->
        [one] { $count } depo bulundu
       *[other] { $count } depo bulundu
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } bağlı çalışma ağacı grubu
       *[other] { $count } bağlı çalışma ağacı grubu
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } dizin okunamamıştır
       *[other] { $count } dizin okunamamıştır
    }

workspaces-filter-discovered-repositories = Bulunan depoları filtrele
workspaces-select-visible = Görünür olanı seç
workspaces-clear-visible = Görünürlüğü Temizle
workspaces-selected-count = { $count } seçildi
workspaces-no-git-working-directories-found = Git çalışma dizini bulunamadı.
workspaces-no-repositories-match-the-filter = Filtreye uygun depo bulunmuyor.
workspaces-already-in-favorites = Favoriler arasında zaten var
workspaces-review-discovered-repositories = Keşfedilen depoları incele
workspaces-add-to-favorites = Favorilere Ekle

workspaces-added-to-favorites =
    { $count ->
        [one] Favorilere { $count } depo eklendi
       *[other] Favorilere { $count } depo eklendi
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Uyarı: { $count } uzak dal silinecek. Bu geri alınamaz.
       *[other] Uyarı: { $count } uzak dal silinecek. Bu geri alınamaz.
    }

workspaces-older-than-days = (gün)dan Eskisi:
workspaces-merge-status = Birleştirme durumu:
workspaces-any = Herhangi
workspaces-merged = Birleştirildi
workspaces-not-merged = Birleştirilmedi
workspaces-remote-status = Uzak durum:
workspaces-has-upstream = Yukarı akıntısı var.
workspaces-doesnt-have-upstream = Üst akışı yok
workspaces-upstream-gone = Üst akışı kayboldu
workspaces-compare-patches-against-the-default-branch = Öntanımlı dal ile kıyasla. Eşdeğer yamalar farklı gönderimlere sahip olabilir.
workspaces-include-squash-and-rebase-merged-changes = Squash ve rebase birleşik değişiklikleri dahil et
workspaces-enter-the-age-in-whole-days = Yaşı tam gün olarak girin.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $total } uygun daldan { $shown }
       *[other] { $total } uygun daldan { $shown }
    }

workspaces-select-all-branches = Tüm dalları seç

workspaces-show-excluded =
    { $action ->
        [hide] Hariç tutulanları Gizle ({ $count })
       *[show] Hariç tutulanları Göster ({ $count })
    }

workspaces-default-branch = Öntanımlı dal
workspaces-checked-out-at = { $worktree }'da açıldı
workspaces-loading = Yükleniyor…
workspaces-no-branches-match-the-current-filters = Mevcut filtrelere uyan hiçbir dal yok
workspaces-equivalent-patch = eşdeğer yama
workspaces-not-merged-2 = birleştirilmedi
workspaces-upstream-branch-gone = { $upstream } (kayıp)
workspaces-none = Hiçbiri
workspaces-upstream = Üst Akış
workspaces-delete-remote-option = Uzak
workspaces-also-delete-remote-branch = Ayrıca uzak dalı { $upstream }'i de sil

workspaces-delete-branches =
    { $count ->
        [one] { $count } dalı sil
       *[other] { $count } dalı sil
    }

workspaces-clean-up-local-branches = Yerel dalları temizle
workspaces-sparse-checkout = Seyrek Kontrol
workspaces-turn-on = Aç
workspaces-update = Güncelle
workspaces-turn-off = Kapat
workspaces-only-files-matching-these-patterns-stay = Sadece bu örneklere uyan dosyalar çalışma dizininde kalır (satır başına bir, .gitignore tarzı). Geri kalan her şey depoda kalır.
workspaces-favorites = Favoriler
workspaces-open = Aç
workspaces-recent = Son kullanılanlar
workspaces-search-repositories = Depolarda ara
workspaces-scan-folder = Klasörü Tara
workspaces-choose-a-folder-to-scan-for = Git depolama alanları için taranacak bir klasör seçin
workspaces-read-the-working-copy-and-branch = Çalışan kopya ve dalı durumunu tekrar oku
workspaces-refresh-status = Durumu Yenile
workspaces-fetch-all = Tümünü getir
workspaces-fetch-all-repositories = tüm depoları getir
workspaces-pull-all = Tümünü Çek
workspaces-pull-all-repositories = tüm depoları çek
workspaces-location = Konum
workspaces-repository = Depo
workspaces-resize-column = { $title }. sütun yeniden boyutlandır
workspaces-branch = Dal
workspaces-remove-all = Hepsini sil
workspaces-fetch = Getir { $count }

workspaces-open-repositories =
    { $count ->
        [one] { $count } depo Aç
       *[other] { $count } depo Aç
    }

workspaces-no-results-found = Sonuç bulunmadı
workspaces-none-yet = Henüz yok
workspaces-git-operation-running = Git işlemi çalışıyor
workspaces-add-repository-to-favorites = Depoyu favorilere ekle
workspaces-remove-repository-from-favorites = Depoyu favorilerden kaldır
workspaces-worktree-of = { $repository }'nin çalışma ağacı
workspaces-fetch-repository = Depoyu getir
workspaces-open-in-file-manager = Dosya Yöneticisi'nde Aç
workspaces-pull-repository = Depoyu çek
workspaces-remove-repository = Depoyu sil
workspaces-checked = Kontrol edildi { $age }
workspaces-checking = Kontrol ediliyor…
workspaces-the-repository-is-unavailable = Depo kullanılamıyor.
workspaces-conflicts = Çatışma
workspaces-clean = Temiz

workspaces-change-count =
    { $count ->
        [one] { $count } değişim
       *[other] { $count } değişiklik
    }

workspaces-repository-management = Depo yönetimi
workspaces-no-repositories-to-fetch = getirilecek depo yok
workspaces-no-repositories-to-pull = Çekilecek depo yok
workspaces-wait-for-the-repositories-being-pulled = Depolama alanlarının çekilmesi veya alınmasının bitmesini bekle
workspaces-wait-for-the-current-repository-operation = Bu seçkini almak veya çekmeden önce mevcut depo işleminin bitmesini bekle

workspaces-bulk-progress =
    { $action ->
        [pull] Depolar çekiliyor ({ $done } tamamlandı / { $total } toplam)…
       *[fetch] Depolar getiriliyor ({ $done } tamamlandı / { $total } toplam)…
    }

workspaces-skipped-the-folder-no-longer-contains = Atlandı { $path }. Dizin artık çalışma alanının deposunu içermiyor.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $total } depodan { $done } çekildi
                       *[other] { $total } depodan { $done } çekildi
                    }
               *[fetch]
                    { $total ->
                        [one] { $total } depodan { $done } getirildi
                       *[other] { $total } depodan { $done } getirildi
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $total } depodan { $done } çekildi; { $failed } başarısız oldu
                       *[other] { $total } depodan { $done } çekildi; { $failed } başarısız oldu
                    }
               *[fetch]
                    { $total ->
                        [one] { $total } depodan { $done } tanesi getirildi. Başarısız: { $failed }
                       *[other] { $total } depodan { $done } tanesi getirildi. Başarısız: { $failed }
                    }
            }
    }

workspaces-all-repositories = Tüm depolar
workspaces-all-operations = Tüm işlemler
workspaces-any-result = Herhangi bir sonuç
workspaces-copy-summary = Özet kopyala
workspaces-copy-the-time-operation-and-result = Her eşleşen giriş için zamanı, işlemi ve sonucu kopyala. Komut, çıkış ve depo yolları göz ardı edilir.

workspaces-entries-shown =
    { $count ->
        [one] Toplam { $count } kayıttan { $shown } tanesi gösteriliyor
       *[other] { $count } girdiden { $shown }.
    }

workspaces-no-activity-matches-these-filters = Bu filtrelere uygun bir aktivite yok.
workspaces-no-git-activity-yet = Henüz Git aktivitesi yok.
workspaces-command-duration = Komut süresi
workspaces-command-took-at-least-2-seconds = Komut en az 2 saniye sürdü
workspaces-open-conflict = Çakışmayı Aç
workspaces-review-stash = Stash İncele
workspaces-activity-log = Etkinlik Kaydı
workspaces-plan-main-window = Ana pencere ve günlük Git
workspaces-stage-1 = Aşama 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Sekmeler, araç çubuğu, paneller, commit grafiği · Hazırla, commit et, düzenle, atla · Dallar, etiketler, saklamalar · Getir, çek, gönder · Geri al / tekrar yap, ara, etkinlik kaydı
workspaces-plan-deeper-graph-and-diffs = Daha derin grafik ve farklar
workspaces-hunk-inline-split-diffs-line-staging = Parça / satır içi / bölünmüş diff'ler, satır hazırlama, düzenle ve kaydet · Dosya geçmişi ve blame · Daha fazla grafik sütunu, tekil / gizle dallar · Commit'leri karşılaştır, daha fazla geçmiş yükle, görüntü diff'leri
workspaces-stage-2 = Aşama 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Interaktif rebase · Birleştirme çatışması aracı · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = Tarih ve çatışmaları yeniden yazmak
workspaces-stage-3 = Aşama 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Uzaklar, çalışma ağaçları, alt modüller · Gitflow, LFS · Kimlik Bilgisi Yöneticisi, SSH, GPG · İlerleme ile iş kuyruğu
workspaces-repository-management-and-accounts = Depo yönetimi ve hesaplar
workspaces-stage-4 = Aşama 4
workspaces-command-palette-built-in-terminal-workspaces = Komut paleti · İçerik terminali · İş alanları, profiller, tercihler · Temalar
workspaces-productivity = Verimlilik
workspaces-stage-5 = Aşama 5
workspaces-online-services-ai-and-shipping = Çevrimiçi hizmetler, yapay zeka ve gönderim
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, issues, Launchpad · Cloud patches, teams · AI helpers, Agents view · Kurulum ve güncellemeler
workspaces-stage-6 = Aşama 6
workspaces-gitcraft-feature-plan = GitCraft özellik planı
workspaces-plan-done = Tamamlandı
workspaces-plan-in-progress = Devam ediyor
workspaces-plan-planned = Planlandı
workspaces-workspace-heading = ÇALIŞMA ALANI
workspaces-repositories-shown = { $shown } / { $total } gösterildi
workspaces-workspaces = Çalışma alanları
workspaces-workspace = Çalışma alanı
workspaces-deleted-the-workspace = İş alanı silindi
workspaces-workspaces-heading = Çalışma alanları
workspaces-new-workspace = Yeni çalışma alanı
workspaces-import = İthalat
workspaces-editor-workspace-file = Düzenleyici çalışma alan dosyası…
workspaces-gitcraft-workspace-file = GitCraft çalışma alanı dosyası…
workspaces-all-workspaces = Tüm çalışma alanları
workspaces-choose-a-code-workspace-file = Bir .code-workspace dosyası seçin
workspaces-editor-workspace = Düzenleyici çalışma alanı
workspaces-created-the-workspace = { $name } çalışma alanını yarattı
workspaces-search-workspaces = İş alanlarını ara
workspaces-no-workspaces-yet-create-one-to = Henüz çalışma alanları yok. Depolama alanlarını gruplamak için bir tane yaratın.
workspaces-no-workspaces-match-this-search = Bu arama ile eşleşen çalışma alanları bulunmuyor.

workspaces-repository-count =
    { $count ->
        [one] { $count } depo
       *[other] { $count } depo
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } depo · { $missing } eksik
       *[other] { $count } depo · { $missing } eksik
    }

workspaces-delete-workspace = İş alanını sil
workspaces-export-workspace = İş alanını ihraç et
workspaces-edit-workspace = İş alanını düzenle
workspaces-edit-the-workspace-name-and = İş alanının adını ve rengini değiştir
workspaces-save-changes = Değişiklikleri Kaydet
workspaces-concurrent-edit = Başka bir pencerede profil veya iş alanı listesi değişti. Geçerli iş alanını kontrol edip tekrar deneyin.
workspaces-updated-the-workspace = { $name } iş alanı güncellendi
workspaces-this-workspace = bu çalışma alanı
workspaces-delete-the-workspace = { $name } çalışma alanını silmek ister misin?
workspaces-its-repositories-stay-on-disk-only = Depolama alanları diskte kalır. Sadece çalışma alanı silinir.
workspaces-cancel = İptal
workspaces-select-a-workspace-to-see-its = Depolama alanları ve eylemlerini görmek için bir çalışma alanı seçin.
workspaces-workspace-name = İş alanının adı
workspaces-open-or-clone-some-repositories-first = Önce bazı depoları açın veya klonlayın, ya da onları çalışma alanının kontrol panelinden ekleyin.
workspaces-repositories = Depolar
workspaces-clear = Temizle
workspaces-select-all = Hepsini Seç
workspaces-create-workspace = İş alanını oluştur
