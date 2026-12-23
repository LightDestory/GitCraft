panels-ai-notes = Yapay zeka notları ({ $count })
panels-local-branches = Yerel dallar
panels-remotes = Uzak depolar
panels-worktrees = Çalışma ağaçları
panels-stashes = Saklanan değişiklikler
panels-patches = Yamalar
panels-pull-requests = Çekme istekleri
panels-issues = Sorunlar
panels-teams-and-conflict-prevention = Ekipler ve ihtilaf önleme
panels-tags = Etiketler
panels-submodules = Alt Modüller
panels-sidebar-sections = Kenar çubuğu bölümleri
panels-choose-which-sections-appear-and-set = Hangi bölümlerin görüneceğini seçin ve sıralarını ayarlayın. Aktif uyarılar bir bölümü geri getirebilir.

panels-move-section =
    { $direction ->
        [up] { $section }'i yukarı çek.
       *[down] { $section }'i aşağıya çek.
    }

panels-reset-to-default = Öntanımlıya Dön
panels-done = Tamamlandı
panels-collapse-panel-ctrl-j = Paneli Daralt (Ctrl+J)
panels-agents = Ajanlar.
panels-list = Liste
panels-loading = Yükleniyor…
panels-viewing = Görüntüleme
panels-customize-sidebar-sections = Yan çubuklar kısmını kişiselleştir
panels-filter-ctrl-alt-f = Filtrele (Ctrl + Alt + f)
panels-clean-up-local-branches = Yerel dalları temizle
panels-local-heading = Yerel
panels-add-a-remote = Bir uzaktan ekle
panels-remote-heading = Uzak
panels-fetch = Getir { $remote }
panels-remote-details-for = { $remote } için uzaktan ayrıntılar
panels-open-remote = Uzaktakini Aç: { $remote }
panels-hide-all-remote-branches = Tüm { $remote } dalını gizle
panels-show-all-remote-branches = Tüm { $remote } dalını göster
panels-remove = { $remote } kaldır
panels-add-a-new-worktree = Yeni bir çalışma ağacı ekle
panels-worktrees-heading = Çalışma ağaçları
panels-main-worktree = ana çalışma ağacı
panels-open-worktree = Çalışma ağacını aç
panels-lock-worktree = Çalışma ağacını kilitle
panels-unlock-worktree = Çalışma ağacını kilidi aç
panels-remove-worktree = Çalışma ağacını kaldır
panels-remove-worktree-and-delete-branch = Çalışma ağacını kaldır ve dalı sil…
panels-gitflow-settings = Gitflow ayarları
panels-start-feature = Özelliği Başlat
panels-start-hotfix = Hotfix'i Başlat
panels-start-release = Sürümü Başlat

panels-right-click-to-finish-gitflow =
    { $kind ->
        [feature] Bu özelliği bitirmek için sağ tıklayın
        [release] Bu sürümü bitirmek için sağ tıklayın
       *[hotfix] Bu hotfix'i bitirmek için sağ tıklayın
    }

panels-finish = { $branch }'i bitir.
panels-stop-tracking = İzlemeyi durdur { $pattern }
panels-another-user = Başka bir kullanıcı
panels-you = Sen...
panels-locked-by = { $owner } tarafından kilitlendi.
panels-unlock = Kilidi aç { $file }
panels-force-unlock = Kilidi zorla aç
panels-force-unlock-2 = Kilidi Zorla Aç
panels-force-unlock-this-file = Bu dosyayı zorla aç?
panels-remove-the-git-lfs-lock-on = { $file } üzerindeki Git LFS kilidini kaldırın mı?
panels-could-not-verify-git-lfs-locks = Git LFS kilitleri doğrulanamadı.
panels-no-patterns-tracked-yet-right-click = Henüz hiçbir patern izlenmedi. LFS ile türünü izlemek için bir dosyaya sağ tıklayın.
panels-stashes-heading = Saklanan değişiklikler
panels-patches-heading = YAMALAR
panels-save-uncommitted-changes-as-a-patch = Gönderilmemiş değişiklikleri bir yama olarak kaydet…
panels-apply-a-patch-file = Bir yamaş dosyası uygula…
panels-share-a-private-patch = Özel bir patch paylaş…
panels-teams-heading = Takımlar
panels-checking-for-conflicts = Çakışma kontrolü…
panels-conflict-prevention-is-off-for-this = Bu depo için çatışma önleme kapalı.
panels-merge-target = Hedef { $target }'ı birleştir
panels-last-checked = Son kontrol: { $time }
panels-no-conflicts-in-the-committed-changes = Değişikliklerde çatışma yok.
panels-potential-conflicts-in-committed-changes-pick = Gönderilen değişikliklerde potansiyel çatışmalar. İki ipucunu karşılaştırmak için bir dosya seçin.
panels-compare = Karşılaştır
panels-compare-with = { $file } ile { $target }'yi karşılaştır.
panels-compare-2 = { $file } karşılaştır
panels-tags-heading = Etiketler
panels-add-submodule = Alt Modül Ekle
panels-submodules-heading = Alt Modüller
panels-this-submodule-is-in-sync-with = Bu alt modül depo ile senkronizedir.
panels-this-submodule-is-out-of-sync = Bu alt modül deponuzla senkronize değil.
panels-your-submodule-directory-has-not-been = Alt modül dizininiz başlatılmadı.
panels-this-submodule-has-a-conflict = Bu alt modülde bir çakışma var.
panels-inspect-submodule = Alt modülü İncele
panels-open-submodule = Alt modül aç: { $path }
panels-initialize = { $path } başlat
panels-update = { $path } güncelle
panels-delete-this-submodule = Bu alt modülü sil
panels-remove-2 = Kaldır
panels-remove-local-changes-must-be-committed = { $path }'i kaldır? Yerel değişiklikler önce commit edilmeli, stash yapılmalı veya yedeklenmelidir.
panels-remove-this-submodule = Bu alt modülü kaldır?
panels-upstream-gone = Üst akış yok
panels-hide-in-the-graph = Grafikte gizle
panels-show-in-the-graph = Grafikte göster
panels-the-upstream-branch-no-longer-exists = Üst akış dalı { $upstream } yerel olarak artık mevcut değil. Budama ile getir veya yeni bir üst akış ayarlayın.
panels-checked-out = Seçildi
panels-double-click-to-open-its-worktree = Çalışma ağacını açmak için çift tıklayın
panels-double-click-to-check-out-and = Yerel dalı kontrol etmek ve eğer geride ise hızlı ilerletmek için çift tıklayın
panels-double-click-to-checkout = Checkout yapmak için çift tıklayın

panels-hide-all =
    { $what ->
        [local] Tüm yerel dalları gizle
        [remote] Tüm uzaktan kumandaları gizle
       *[tag] Tüm etiketleri gizle
    }

panels-show-all =
    { $what ->
        [local] Tüm yerel dalları göster
        [remote] Tüm uzaktan kumandaları göster
       *[tag] Tüm etiketleri göster
    }

panels-local = Yerel
panels-remote = Uzak
panels-pull-requests-2 = Çekme istekleri
panels-teams = Takımlar
panels-expand-panel-ctrl-j = Paneli Genişlet (Ctrl+J)
panels-focus-section = { $section } bölümüne odaklan
panels-restore-sidebar-sections = Yan çubuğu bölümlerini geri getir
panels-no-matching-files = Uyumlu dosya yok.
panels-this-folder-is-empty = Bu dizin boş.
panels-loading-files = Dosyalar yükleniyor…
panels-all-changes = Tüm değişiklikler
panels-tracked-changes-only = Sadece izlenen değişiklikler
panels-keep-staged-changes = Hazırlanan değişiklikleri koru
panels-untracked-files-only = Yalnızca izlenmeyen dosyalar
panels-include-staged-unstaged-and-untracked-files = Hazırlanan, hazırlanmamış ve izlenmeyen dosyaları dahil et.
panels-new-untracked-files-stay-in-the = Yeni izlenmeyen dosyalar çalışma klasöründe kalır.
panels-stash-changes-and-new-files-while = Hazırlanan değişiklikleri yerinde tutarak değişiklikleri ve yeni dosyaları stash'la.
panels-leave-tracked-edits-and-the-index = İzlenmiş düzenlemeleri ve indeksi yerinde bırak.

panels-a-file-with-staged-and-unstaged =
    { "" }
    Hazırlanan ve hazırlanmamış değişikliklere sahip bir dosya her iki sayıda da görünür.

panels-discard-summary =
    { $count ->
        [one] { $count } dosya etkilendi
       *[other] { $count } dosya etkilendi
    }

    Hazırlanan  { $staged }
    Hazırlanmamış  { $unstaged }
    İzlenmeyen  { $untracked }{ $overlap }

    Dosyaları kurtarmak için İşlemlerde Geri Al veya yedeklemeyi atla kullanın.

panels-resolve-the-files-to-keep-the = Yeniden uygulanan değişiklikleri korumak için dosyaları çözün.
panels-stash-pop-stopped-on-conflicts = Stash çatışma nedeniyle durdu
panels-stash-apply-stopped-on-conflicts = Stash uygulaması çatışma nedeniyle durdu
panels-resolve-the-files-on-the-new = Yeni dalın dosyalarını çöz.
panels-stash-branch-stopped-on-conflicts = Stash dalı çatışma nedeniyle durdu
panels-pull-completed-with-autostash-conflicts = Otomatik saklama çakışmalarıyla tamamlanan Çek.
panels-the-upstream-changes-are-on-the = Üst akış değişiklikleri daldadır. Git'in yeniden uyguladığı yerel değişiklikleri çözün.
panels-other-conflicts-remain = Diğer ihtilaflar devam ediyor
panels-stash-conflicts-resolved = Stash çatışmaları çözüldü

panels-recovery-summary =
    { $scope ->
        [stash] Saklanmış yollar · { $unresolved } çözülmemiş · { $staged } hazırlanmış · { $unstaged } hazırlanmamış
       *[conflict] Çakışma yolları · { $unresolved } çözülmemiş · { $staged } hazırlanmış · { $unstaged } hazırlanmamış
    }

panels-retained-stash = Saklanan stash · { $sha }· { $message }
panels-check-stashes-for-the-copy-git = Çakışmadan sonra Git'in kaydettiği kopyayı Saklamaları kontrol edin.
panels-the-original-stash-is-absent-from = Orijinal saklama mevcut saklama listesinden yok.

panels-review-resolved-stash-paths =
    { $count ->
        [one] Saklamayı commit etmeden veya silmeden önce { $count } çözülmüş yolu ve başka herhangi bir yeniden uygulanmış değişikliği gözden geçirin.
       *[other] Saklamayı commit etmeden veya silmeden önce { $count } çözülmüş yolu ve başka herhangi bir yeniden uygulanmış değişikliği gözden geçirin.
    }

panels-review-stash = Stash İncele
panels-dismiss = Kapat
panels-partially-staged = Kısmen hazırlanmış
panels-partially-staged-2 = { $path } (Kısmen hazırlanmış)

panels-partially-staged-this-file-has-staged =
    { "" }
    Kısmen hazırlanmış · Bu dosyanın hazırlanmış ve hazırlanmamış değişiklikleri var.

panels-collapse-all = Tümünü Daralt
panels-expand-all = Hepsini Genişlet

panels-file-changes-in-working-directory =
    { $count ->
        [one] İş dizininde { $count } dosya değişikliği
       *[other] Çalışan dizininde { $count } dosya değişikliği
    }

panels-view-changes = Değişiklikleri Göster
panels-back-to-history = Tarihe Geri Dön
panels-move-to-bottom = En alta taşı
panels-move-to-right = Sağa taşı
panels-recompose-with-ai = Yapay Zeka ile Yeniden Oluştur
panels-sorted-by-path-click-to-sort = Yollara göre sıralanmış (durumlara göre sıralamak için tıklayınız)
panels-sorted-by-status-click-to-sort = Duruma göre sıralanmış (yola göre sıralamak için tıklayınız)
panels-path = Yol
panels-tree = Ağaç
panels-resolve-the-conflicts-or-abort-the = Değişiklikleri atmadan önce çatışmaları çözün veya işlemi iptal edin.
panels-checking-discard = Atlamak için değişiklikleri kontrol etme…
panels-review-discard = İptal Et
panels-discard-all = Tüm değişiklikleri at
panels-discard-all-changes = Tüm değişiklikler atılsın mı?
panels-cannot-preview-discard = İptal etme önizlemesi yapılamıyor
panels-check-again = Tekrar Kontrol Et
panels-close = Kapat
panels-pulled-branch = Dal çekildi
panels-stashed-local-changes = Yerel değişiklikler saklandı
panels-current-changes = Mevcut değişiklikler
panels-stashed-changes = Saklanan değişiklikler
panels-discard-all-changes-2 = Tüm değişiklikleri at

panels-file-changes-on-branch =
    { $count ->
        [one] { $count } dosya değiştirildi
       *[other] { $count } dosya değişikliği
    }

panels-compose-commits-with-ai = Yapay zeka ile commit oluştur
panels-conflicts-in-progress = Çatışmalar devam ediyor

panels-file-conflicts-were-found =
    { $count ->
        [one] Bir dosya çatışması tespit edildi
       *[other] { $count } dosya çatışması bulundu
    }

panels-conflicted-files = Çatışma Dosyaları ({ $count })
panels-mark-all-resolved = Tümünü Çözülmüş İşaretle
panels-current = Mevcut
panels-incoming = Gelen
panels-take-current = Geçerli sürümü kullan ({ $branch })
panels-take-incoming = Gelen sürümü kullan ({ $branch })
panels-open-in-the-merge-tool = Birleştirme aracı içinde aç
panels-mark-resolved = Çözülmüş İşaretle
panels-filter-changed-files = Değiştirilen dosyaları filtreleme
panels-clear = Temizle
panels-files-shown-of-total = { $label } ({ $total }'den { $shown })
panels-unstaged-files = Hazırlanmamış dosyalar
panels-stage-all-including-hidden = Filtre ile gizlenen dosyalar dahil tüm değişiklikleri hazırlayın
panels-stage-all = Tümünü hazırla
panels-stage-all-changes = Tümünü hazırla
panels-no-unstaged-changes = Hazırlanmamış değişiklik yok
panels-no-unstaged-files-match-the-filter = Filtreyle eşleşen hazırlanmamış dosya yok
panels-working-directory-clean = Çalışma dizini temiz
panels-stage-file = Dosyayı hazırla
panels-staged-files = Hazırlanan dosyalar
panels-unstage-all-including-hidden = Filtre ile gizlenen dosyalar dahil tüm değişiklikleri hazırlamayı iptal edin
panels-unstage-all = Tümünü hazırlıktan çıkar
panels-unstage-all-changes = Tümünü hazırlıktan çıkar
panels-unstage-file = Dosyayı hazırlıktan çıkar
panels-no-staged-files-match-the-filter = Filtreyle eşleşen hazırlanmış dosya yok
panels-commit = Commit
panels-patch = Yama
panels-stash = Sakla
panels-amend-previous-commit-option = Önceki commit'i değiştir
panels-generate-a-commit-message-with-ai = Yapay zeka ile commit mesajı oluştur
panels-review-ai-context = AI Kontekstini İnceleme…
panels-could-not-generate-a-commit-message = Bir commit mesajı oluşturulamadı. { $error }
panels-copy-error = Kopyalama hatası
panels-ai-settings = AI Ayarları
panels-share-your-uncommitted-changes-as-a = Kodu bir dalya göndermeden, kaydetmediğiniz değişiklikleri bir .patch dosyası olarak paylaşın. İzlenmeyen dosyalar önce hazırlanmalıdır. Herkes bunu GitCraft veya git apply ile uygulayabilir.
panels-stash-title = Stash başlığı
panels-name-the-stash-with-ai = Stash'e yapay zeka ile isim ver
panels-commit-options = Commit seçenekleri
panels-compose-with-ai = Yapay Zeka ile Oluştur
panels-split-your-changes-into-focused-commits = Değişikliklerinizi yapay zeka ile odaklanmış commit'lere ayırın
panels-explain-the-working-changes-with-ai = Çalışan değişiklikleri yapay zeka ile açıklayın
panels-unavailable = Kullanılamıyor
panels-git-default-key = Git varsayılan anahtarı
panels-off = Kapalı
panels-author = Yazar · { $author }
panels-this-amend-keeps-as-the-author = Bu değişiklik { $author }'i yazar olarak tutar.
panels-signing = İmzalıyor · { $signing }

panels-effective-git-signing-configuration-for-this =
    Bu çalışma ağacı için etkili Git imzalama yapılandırması
    { $signing }

panels-reading-git-identity = Git kimliği okunur…
panels-push-after-committing = Commit ettikten sonra gönder
panels-co-authors = Ortak Yazarlar:
panels-adds-a-co-authored-by-line = Her kişi için bir Co-authored-by satırı ekler (birden çok kişiyi virgülle ayırın)
panels-name-email = Adı <email>, …
panels-skip-git-hooks = Git hook'larını atla
panels-add-a-signed-off-by-trailer = Git kimliğinizi kullanarak bir Signed-off-by trailer ekle
panels-sign-off-dco = Kaynak beyanı ekle (DCO, Signed-off-by)
panels-amend-message-only = Yalnızca mesajı düzenle
panels-staged-unstaged-stay = { $staged } hazırlanmış · { $unstaged } hazırlanmamış kalır
panels-commit-includes-the-staged-changes-unstaged = Commit, hazırlanmış değişiklikleri içerir. Hazırlanmamış düzenlemeler ve izlenmeyen dosyalar çalışma klasöründe kalır.
panels-scope = Kapsam
panels-waiting-for-git = Git bekleniyor
panels-no-tracked-changes-for-a-patch = Bir yamalar için izlenen değişiklikler yok
panels-save-patch = Yama Kaydet
panels-no-changes-in-this-scope = Bu alan için değişiklik yok

panels-stash-changes-to-files =
    { $count ->
        [one] Değişiklikleri { $count } Dosyaya Sakla
       *[other] Değişiklikleri { $count } Dosyaya Sakla
    }

panels-resolve-conflicts-to-commit =
    { $count ->
        [one] { $count } Çatışmayı Commit'e Çöz
       *[other] { $count } Çatışmayı Commit'e Çöz
    }

panels-commit-and-merge = Commit Et ve Birleştir
panels-no-changes-to-commit = Commit'e Değişiklik Yok
panels-stage-files-to-commit = Dosyaları Commit İçin Hazırla
panels-type-a-message-to-commit = Commit İçin Bir Mesaj Yaz
panels-amend-previous-commit = Önceki Commit'i Değiştir
panels-amend-previous-commit-and-push = Önceki Commit'i Değiştir ve Gönder

panels-commit-changes-to-files =
    { $count ->
        [one] { $count } dosyadaki değişiklikleri commit et
       *[other] { $count } dosyadaki değişiklikleri commit et
    }

panels-commit-changes-to-files-and-push =
    { $count ->
        [one] Değişiklikleri { $count } Dosyaya Commit Et ve Gönder
       *[other] Değişiklikleri { $count } Dosyaya Commit Et ve Gönder
    }

panels-wait-for-the-running-commit-to = Tekrar commit etmeden önce çalışan commit'in bitmesini bekleyin.
panels-resolve-and-stage-every-conflicted-file = Commit etmeden önce her çakışmalı dosyayı çözün ve hazırlayın.
panels-amend-a-published-commit = Yayınlanmış bir commit'i değiştir?
panels-this-commit-is-already-on-its = Bu commit zaten üst dalına (upstream branch) bağlıdır. Düzenleme yapmak kimliğini değiştirir ve zorla gönderme (force push) gerektirebilir.
panels-amend-commit = Commit'i düzelt
panels-filter-visible-files = Görünür dosyaları filtreleme
panels-retry-folder-load = Klasör yüklemesini tekrar dene
panels-submodule-at = { $commit } üzerinde alt modül
panels-this-path-contains-bytes-outside-utf = Bu yol UTF-8 dışındaki baytları içerir ve açılamaz.
panels-loading-commit = Commit Yükleniyor…
panels-commit-label = Commit:
panels-copy-commit-sha = commit sha'sını kopyala
panels-close-esc = Kapat (Esc)
panels-explain-this-commit-with-ai = Bu commit'i yapay zeka ile açıkla
panels-verified-signature = İmza doğrulandı
panels-bad-signature = Kötü imza
panels-valid-signature-unknown-trust = Geçerli imza, güvenilirliği bilinmiyor
panels-expired-signature = İmzanın süresi doldu
panels-signature-key-expired = İmza anahtarı geçersiz oldu
panels-signature-key-revoked = İmza anahtarı iptal edildi
panels-signature-could-not-be-checked = İmza doğrulanamadı
panels-authored-date = { $date } tarafından yazıldı
panels-based-on = Buna dayanarak
panels-parent = Üst
panels-more-parents = +{ $count } daha fazla
panels-compare-with-2 = Karşılaştır
panels-parent-2 = Üst { $number } · { $sha }
panels-delete-reviewed-stash = Gözden Geçirilmiş Stash'i Sil
panels-delete-the-saved-copy-after-reviewing = Kayıtlı kopyayı dosyalarını inceledikten sonra sil
panels-resolve-the-conflicts-first = Önce çatışmaları çöz.
panels-modified-count = { $count } değiştirildi
panels-added-count = + { $count } eklendi
panels-deleted-count = − { $count } silindi
panels-files = Dosyalar
panels-include-unchanged-files = Değişmeyen dosyaları da dahil et
panels-browse-every-file-in-this-commit = Bu commit'teki her dosyayı, değiştirmemiş dosyalar dahil gözden geçirin
panels-loading-files-2 = Dosyalar yükleniyor…
panels-no-file-changes-to-show = Gösterilecek dosya değişiklikleri yok.
panels-the-stash-or-conflict-state-changed = Saklanan stash veya çakışma durumu değişti. Silmeden önce tekrar gözden geçirin.
panels-delete-the-saved-stash-after-reviewing = Yeniden uygulanan dosyaları gözden geçirdikten sonra kaydedilmiş stash { $sha } ({ $message }) dosyasını silmek istiyor musunuz?
panels-delete-reviewed-stash-2 = Gözden Geçirilmiş stash'i sil?
panels-delete-stash = Stash'i Sil
panels-resolve-the-current-conflicts-before-deleting = Kaydedilmiş stash'i silmeden önce mevcut çakışmaları çözün.
panels-compare-with-upstream = Yukarı akıntı ile karşılaştır
panels-viewing-diff-between-a-commit-and = Bir commit ile WIP arasındaki diff'i görüntüleme
panels-combined-changes = Birleştirilmiş değişiklikler
panels-viewing-diff-between-2-commits = 2 commit arasındaki diff'i görüntüle
panels-close-comparison-esc = Karşılaştırmayı kapatın (Esc)
panels-from = Gönderici
panels-to = İki
panels-working-directory = Çalışan dizin
panels-copy = { $sha } kopyala.
panels-the-upstream-is-a-local-branch = Yukarı akıntı yerel bir daldır.
panels-comparison-uses-a-snapshot-of-fetch = Karşılaştırma { $remote } snapshot'unu kullanır. İstek anındaki Getir durumu: { $status }
panels-swap-endpoints = Uç noktalarını değiştir

panels-files-changed =
    { $count ->
        [one] { $count } dosya değiştirildi
       *[other] { $count } dosya değiştirildi
    }

panels-clear-selection-esc = Seçimi temizle (Esc)
panels-selected-commit-actions = Seçilen commit eylemleri
panels-interactive-rebase = Etkileşimli Yeniden Temellendirme

panels-drop-commits =
    { $count ->
        [one] { $count } commit sil
       *[other] { $count } commit sil
    }

panels-commits-selected =
    { $count ->
        [one] { $count } commit seçili
       *[other] { $count } commit seçili
    }

panels-select-consecutive-commits-to-see-their = Değişikliklerin birleşimini görmek için birbiri ardına gelen gönderimleri seçiniz.
panels-commit-summary = Commit özeti
panels-description = Açıklama
panels-no-spelling-suggestions = Heceleme önerileri yok
