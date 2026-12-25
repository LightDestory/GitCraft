graph-filter-branches-and-tags = Filtre dalları ve etiketler
graph-no-matching-branches-or-tags = Uyumlu dal veya etiket yok.
graph-check-out = Geçiş yap
graph-check-out-detached = Ayrık Çek
graph-check-out-2 = { $name } konumuna geç
graph-preset-name = Önden belirlenmiş isim
graph-save-graph-preset = Grafik önayarlarını kaydet
graph-save-preset = Önayarları Kaydet
graph-a-graph-preset-already-uses-that = Bir grafik önayarlaması bu ismi zaten kullanıyor.
graph-the-checked-out-commit-is-outside = Kontrol edilen commit yüklenen geçmişin dışında.
graph-go-to-checked-out-commit = Seçili Commit'e Git

graph-column-width =
    { $column ->
        [refs] Dal / Etiket sütun genişliği
        [graph] Grafik sütun genişliği
        [message] Commit Açıklaması sütun genişliği
        [author] Yazar sütun genişliği
        [date] Commit Tarihi / Saat sütun genişliği
        [sha] Sha sütun genişliği
       *[changes] Değişiklikler sütun genişliği
    }

graph-drag-or-use-the-left-and = Boyutlandırmak için sürükleyin veya Sol ve Sağ ok tuşlarını kullanın. Sıfırlamak için çift tıklayın veya Delete tuşuna basın.
graph-column-branch-tag = Dalı / etiketi
graph-go-to-the-pinned-branch = Sabitlenmiş dala Git
graph-column-commit-message = Commit iletisi
graph-column-settings = Sütun ayarları
graph-columns = Sütunlar
graph-author = Yazar
graph-branch-tag = Dalı / Etiket
graph-changes = Değişiklikler
graph-commit-date-time = Commit Tarihi / Saati
graph-commit-description = Commit Açıklaması
graph-graph = Grafik
graph-sha = Sha
graph-reset-column-widths = Sütun genişliğini geri ayarla
graph-reset-columns-to-default-layout = Sütunları varsayılan düzenine sıfırla
graph-reset-columns-to-compact-layout = Sütunları kompakt düzene sıfırla
graph-customize-this-repository = Bu depoyu özelleştir
graph-smart-branch-visibility-2 = Akıllı Dalı Görünürlüğü
graph-save-current-layout = Mevcut düzeni kaydet…
graph-use-profile-defaults = Profil varsayılanlarını kullan
graph-repository-graph-presets = Depo grafik önayarları
graph-lazy-load-commits = Grafikte Tembel Yükleme Commitler
graph-show-commit-description-in-graph = Grafikte commit açıklamasını göster
graph-hidden-branches-tags = Gizli Dallar / Etiketler
graph-show = { $name }'i Göster
graph-show-all = Hepsini göster
graph-column-author = Yazar
graph-column-commit-date-time = COMMIT TARİHİ / SAATİ
graph-column-sha = SHA
graph-column-changes = Değişiklikler
graph-clear-filters = Filtreleri Temizle
graph-edit = Düzenle
graph-committer-dates-through-utc = { $from }'den { $through }'ye kadar UTC
graph-committer-date-from-utc = { $from } UTC'den itibaren gönderici tarihi
graph-committer-date-through-utc = { $through } UTC'ye kadarki tarih
graph-filtered-history = Filtrelenmiş geçmiş
graph-filtered-history-2 = Filtreli geçmiş· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Soloing { $count } şubesi: { $names }
       *[other] { $count } şubeden oluşan Soloing: { $names }
    }

graph-stop-soloing = Tek başına durmayı Durdur
graph-first-bad-commit = İlk kötü commit { $sha }
graph-bisect-in-progress-marked-testing = İki kesik devam ediyor · { $count } işaretlendi · test ediliyor { $sha }
graph-reset-bisect = İkili aramayı bitir
graph-no-commits-yet-make-the-first = Henüz commit yok — sağdaki ilkini yapın.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Geçmiş yüklenemedi. Tekrar dene
graph-load-more-commits = Daha fazla commit yükleniyor
graph-loading-more-commits = Daha fazla commit yükleniyor…
graph-browse-branches-and-tags-on-this = Bu commit üzerindeki dalları ve etiketleri görüntüle
graph-search-branches-and-tags-on-this = Bu commit üzerindeki dalları ve etiketleri ara
graph-remote-branch = Uzak dal: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $path } çalışma ağacındaki { $count } tamamlanmamış değişiklik. Açmak için tıklayın.
       *[other] { $path } çalışma ağacındaki { $count } kaydedilmemiş değişiklik var. Açmak için tıklayın.
    }

graph-file-count = { $count } dosya
graph-search-commits-by-message-author-or = Mesaj, yazar veya sha ile commitleri ara
graph-previous-shift-enter = Önceki (Shift+Enter)
graph-next-enter = Sonraki (Enter)
graph-close-esc = Kapat (Esc)
graph-history-filters = Geçmiş filtreleri

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } eşleşme yüklendi
               *[other] { $count } eşleşme yüklendi
            }
       *[all]
            { $count ->
                [one] { $count } eşleşme
               *[other] { $count } eşleşme
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $count } yüklü eşleşmeden { $position }'i
       *[all] { $count } eşleşmeden { $position }.
    }

graph-searching-older-commits = Daha eski commitleri ara…
graph-search-older-commits = Eski commitleri ara
graph-could-not-load-older-commits = Daha eski commitler yüklenemedi

graph-pull-request =
    { "" }
    Çekme isteği #{ $number }

graph-tag = Etiket
graph-remote-branch-2 = Uzak Dal
graph-current-branch = Mevcut Dalı
graph-local-branch = Yerel Dalı
graph-upstream-is-missing-locally-fetch-with = { $upstream } yukarı akış yerel olarak eksik. Budama ile fetch yapın veya yeni bir upstream ayarlayın.
graph-no-upstream-branch-configured = Üst akış dalı yapılandırılmamış.
graph-up-to-date-with-upstream = { $upstream } için yerel referansla güncel.

graph-ahead-of-upstream =
    { $count ->
        [one] { $upstream } için yerel referansın { $count } commit ilerisinde.
       *[other] { $upstream } için yerel referansın { $count } commit ilerisinde.
    }

graph-behind-upstream =
    { $count ->
        [one] { $upstream } için yerel referansın arkasında { $count } commit.
       *[other] { $upstream } için yerel referansın arkasında { $count } commit var.
    }

graph-ahead-and-behind-upstream = { $ahead } önde ve { $behind } yerel hakem { $upstream }'ün arkasında.
graph-merging-into = { $incoming }'i { $current }'ye birleştirme
graph-rebasing-onto = { $incoming }'i { $current } üzerine yeniden temel alma (Rebasing)
graph-merge-in-progress = Birleştirme devam ediyor
graph-rebase-in-progress = Rebase devam ediyor

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick devam ediyor
        [reverting] Revert devam ediyor
        [applying-mailbox] Yama içe aktarma devam ediyor
       *[other] Git işlemi devam ediyor
    }

graph-with-merge-conflicts = { $status } — birleşme çelişkileri tespit edildi
graph-abort-merge = Birleştirmeyi iptal et

graph-abort-operation =
    { $operation ->
        [cherry-pick] Cherry-pick'i iptal et
        [revert] Revert'i iptal et
        [am] Yama İçe Aktarmayı iptal et
       *[other] Rebase'i iptal et
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Cherry-pick'i Devam Et
        [revert] Revert'i Devam Et
        [am] Yama İçe Aktarmayı Devam Et
       *[other] Rebase'i Devam Et
    }

graph-recovery = Kurtarma
graph-skip-commit = Commit'i Atla
graph-git-could-not-verify-the-merge = Git birleşmeyi doğrulayamadı. Lütfen depoyu güncelleyin ve tekrar deneyin.
graph-git-could-not-verify-the-operation = Git işlemi doğrulayamadı. Lütfen depoyu yenileyip tekrar deneyin.
graph-git-will-try-to-restore-the = Git, iş ağacını ve indeksi birleşmeden önceki haline getirmeye çalışacaktır. İş Değişikliklerini daha sonra inceleyin, özellikle birleşme yerel düzenlemelerle başlamışsa.
graph-git-will-return-the-branch-to = Git dalları yeniden-tabanlama öncesi durumuna geri döndürecektir. Yeniden-tabanlama sırasında yapılan düzenlemeler kaybolabilir. Daha sonra tekrar uygulanan herhangi bir otomatik depolama için Çalışan Değişiklikleri inceleyin.
graph-git-will-stop-this-operation-and = Git bu işlemi durduracak ve başlangıç durumuna geri dönmeye çalışacaktır. Bu işlem sırasında yapılan çatışma çözümleri kaybolabilir.
graph-the-git-operation-changed-review-the = Git işlemi değişti. Kesmeden önce mevcut durumu gözden geçirin.
