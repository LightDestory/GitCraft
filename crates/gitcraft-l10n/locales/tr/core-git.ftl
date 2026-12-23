core-git-the-branch-commit-or-push-destination = Uzak depoyu kontrol ederken dal, commit veya gönderim hedefi değişti.
core-git-force-push-requires-a-local-branch = Force push için yerel bir dal gereklidir.
core-git-the-current-branch-is-no-longer = Mevcut dal artık mevcut değil.
core-git-set-a-single-push-destination-for = Bir itme zorunlu olmadan önce bu dal için tek bir itme hedefi belirleyin.
core-git-this-push-mapping-requires-an-explicit = Bu push eşlemesi, force push'tan önce açık bir hedef gerektirir.
core-git-the-push-destination-could-not-be = Gönderim hedefi çözümlenemedi.
core-git-force-push-requires-a-branch-destination = Force push bir dal hedefi gerektirir.
core-git-force-push-requires-one-explicitly-reviewed = Zorla itme, açıkça gözden geçirilmiş bir itme URL'si gerektirir.

core-git-enter-a-name =
    { $kind ->
        [branch] Bir dal adı gir.
       *[tag] Bir etiket adı giriniz.
    }

core-git-unknown-git-reference-type = Bilinmeyen Git referans türü.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Geçerli bir dal adı giriniz. Git başlangıç çizgileri ve bazı karakterleri saklamaktadır.
       *[tag] Geçerli bir etiket adı giriniz. Git başlangıç çizgileri ve bazı karakterleri saklar.
    }

core-git-no-local-changes-to-save = Kaydedilecek yerel değişiklik yok
core-git-there-are-no-changes-to-discard = Atılacak değişiklik yok.
core-git-resolve-the-conflicts-in-working-changes = Çalışma Değişikliklerindeki çakışmaları çözün. Stash korundu.
core-git-pulled-successfully-but-reapplying-your-local = Başarıyla çekildi, fakat yerel değişikliklerinizi tekrar uygulamak çelişkilere neden oldu.
core-git-checkout-and-restore-stashed-changes = { $to } konumuna checkout yapın ve saklanmış değişiklikleri geri yükleyin.
core-git-undo-checkout = { $to } konumuna geç
core-git-create-branch = { $name }. dal oluştur
core-git-delete-branch = { $name }. dalını sil.
core-git-undo-rename-branch = { $from }' in adını { $to }' ye değiştir
core-git-create-tag = etiket yarat { $name }
core-git-undo-reset = sıfırla
core-git-delete-tag = { $name } etiketini sil
core-git-discard-changes = Değişiklikleri iptal et
core-git-undo-history-exceeds-the-storage-limit = Geçmişi geri alma depolama limitini aşıyor.
core-git-undo-history-is-not-a-regular-file = Geri alma geçmişi düzenli bir dosya değildir.
core-git-invalid-undo-storage-path = Geçersiz geri alma depolama yolu.
core-git-operation-branch = Dal
core-git-operation-checkout = Geçiş yap
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Yapılandırma
core-git-operation-fetch = Getir
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = İncele
core-git-operation-merge = Birleştir
core-git-operation-other = Diğerleri
core-git-operation-patch = Yama
core-git-operation-pull = Çek
core-git-operation-push = Gönder
core-git-operation-rebase = Rebase
core-git-operation-remote = Uzak
core-git-operation-repository-setup = Depo kurulumu
core-git-operation-revert = Geri al
core-git-operation-stage = Hazırla
core-git-operation-stash = Sakla
core-git-operation-submodule = Alt modül
core-git-operation-tag = Etiket
core-git-operation-undo = Geri al
core-git-operation-working-changes = Çalışan değişiklikler
core-git-operation-worktree = Çalışma ağacı
core-git-save-undo-history = Geri alma geçmişini kaydet
core-git-cancelled = İptal edildi
core-git-finish-or-abort-the-current-merge = Stash'tan önce mevcut merge, rebase veya replay işlemini tamamlayın veya iptal edin. Çakışma durumu korundu.
core-git-choose-how-to-handle-your-uncommitted = Checkout yapmadan önce kaydetmediğiniz değişiklikleri nasıl ele alacağınıza karar verin.

core-git-could-not-save-local-changes-in =
    Yerel değişiklikleri bir stash'a kaydedilemedi.

    { $message }

core-git-could-not-verify-the-stash-git = Oluşturulan stash'i Git doğrulanamadı. Değiştirmeden önce Stash'leri gözden geçirin.
core-git-your-local-changes-are-saved-in = Yerel değişiklikler { $name } içinde saklandı.
core-git-is-no-longer-available-refresh-the = { $ref_name } artık kullanılamaz. Depoyu güncelleyin ve tekrar deneyin.
core-git-squashed-review-and-commit-the-staged = { $ref_name } sıkıştırıldı; hazırlanan değişiklikleri inceleyin ve commit edin
core-git-merged = { $ref_name } Birleştirildi
core-git-the-checkout-target-is-unavailable-refresh = Çekme hedefi mevcut değil. Depoyu yenileyin ve tekrar deneyin.
core-git-already-checked-out = Çoktan çıktım { $target }
core-git-changes-before-checking-out = Çıkarmadan önceki değişiklikler { $target }
core-git-checked-out = { $target } kontrol edildi

core-git-local-changes-block-this-checkout =
    Yerel değişiklik bu kontrolü engelliyor.

    { $message }

core-git-that-remote-branch-is-no-longer = O uzak dal artık mevcut değil. Depoyu güncelleyin ve tekrar deneyin.
core-git-local-branch-does-not-track-create = Yerel dal '{ $local }' '{ $remote_branch }' takip etmiyor. Seçilen uzak commit'ten farklı bir isimle yerel dal oluşturun veya kontrol etmeden önce üst akışını açıkça değiştirin.
core-git-changes-before-checking-out-2 = Çıkarmadan önceki değişiklikler { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Checkout sırasında yerel dal değişti. Yenileyin ve tekrar deneyin.

core-git-the-local-branch-is-checked-out =
    { $error }

    Yerel şube { $local }'de kontrol edildi.

core-git-the-local-branch-changed-during-the = Yerel dal hızlı ilerleme sırasında değişti. Güncelle ve mevcut durumunu gözden geçir.
core-git-checked-out-and-fast-forwarded-it = { $local } kontrol edildi ve { $remote_branch }'e fast-forward edildi
core-git-fast-forwarded-to = Hızlı ilerleme { $local }'den { $remote_branch }'ye.
core-git-undo-fast-forward = hızlı ilerleme { $branch }
core-git-checked-out-2 = { $local } kontrol edildi
core-git-is-already-up-to-date-with = { $local }, { $remote_branch } ile çoktan güncel.
core-git-is-ahead-of = { $local }, { $remote_branch }'nin önünde.
core-git-has-diverged-from-merge-or-rebase = { $local } { $remote_branch }' den ayrıldı. Birleştirmek için birleştir veya yeniden temellendir.
core-git-checked-out-3 = { $local } kontrol edildi. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } sırasında değişti, bu yüzden { $local } ona bağlanmadı. Bağlamak için tekrar checkout yapın.
core-git-could-not-be-linked-to = { $message } { $local } '{ $remote_branch }' ile ilişkilendirilemedi: { $detail }
core-git-linked-to = { $local }'den { $remote_branch }'ye bağlandı. { $message }
core-git-choose-a-parent-of-this-merge = Bu birleştirme commit'inin bir ebeveynini seçin (1–{ $count }).
core-git-cherry-picked-commit = Commit seçildi
core-git-reverted-commit = Commit geri alındı
core-git-the-selected-stash-no-longer-exists = Seçilen stash artık mevcut değil. Stash listesini yenileyin ve tekrar deneyin.
core-git-staged = Hazırlanan
core-git-unstaged = Hazırlanmamış
core-git-staged-all-changes = Tüm değişiklikler hazırlanıldı
core-git-unstaged-all-changes = Tüm değişiklikler hazırlanmamış
core-git-the-file-has-no-containing-folder = Dosyanın bir içeren klasörü yok.
core-git-only-regular-files-inside-the-current = Sadece mevcut çalışma dizini içindeki düzenli dosyalar silinebilir.
core-git-this-file-is-no-longer-in = Bu dosya artık çalışma değişimlerinde değil. Silmeden önce yeniden yükleyin.
core-git-could-not-delete = Silme işlemi başarısız oldu { $file }: { $error }
core-git-deleted-from-the-working-directory = { $file } çalışma dizininden silinmiş
core-git-the-working-changes-no-longer-match = Çalışan değişiklikler artık bu önizleme ile uyumlu değil. İptal etmeden önce tekrar gözden geçirin.
core-git-restored-discarded-changes = Atılan değişiklikler geri yüklendi
core-git-resolve-and-stage-every-conflicted-file = Commit etmeden önce her çakışmalı dosyayı çözün ve hazırlayın. Commit All otomatik olarak çakışmaları çözemez.
core-git-type-a-commit-summary-first = Önce bir commit özeti yazın
core-git-amend-commit = Commit'i düzelt
core-git-undo-commit = commit
core-git-amended-previous-commit = Önceki commit değiştirildi
core-git-committed = Commit edildi
core-git-the-pull-request-has-an-invalid = Çekme isteği geçersiz bir kaynak commit içeriyor.
core-git-the-pull-request-changed-during-checkout = Çekme isteği sırasında değişiklik oldu. Yenileyin ve tekrar deneyin.
core-git-checked-out-the-pull-requests-source = Çekme isteğinin kaynak commit'ini kontrol ettin.

core-git-created-branch-but-could-not-check =
    { $name } dalı oluşturuldu, ancak kontrol edilemedi.

    { $message }

core-git-created-and-checked-out = Yaratılmış ve kontrol edilmiş { $name }
core-git-created-branch = { $name }. şube oluşturuldu
core-git-the-local-branch-is-protected-or = Yerel dal korumalı veya birleştirilen commit ile eşleşmiyor.
core-git-deleted = { $name } silindi
core-git-the-remote-branch-is-no-longer = Uzak dal artık ayarlanmamış.
core-git-the-remote-branch-name-is-invalid = Uzak dalı adı geçersiz.
core-git-deleted-2 = { $remote_branch } Silindi
core-git-the-branchs-upstream-changed-refresh-and = Dalın üst akışı değişti. Yenile ve tekrar dene.
core-git-the-branchs-upstream-configuration-has-several = Dalın üst düzey yapılandırmasında birkaç girdi var. Uzak dalı silmeden önce bunu düzeltin.
core-git-the-branchs-upstream-isnt-a-remote = Dalın üst akışı bir uzak dal değil.
core-git-pushes-to-several-or-no-addresses = { $remote } birden fazla veya hiç adrese gönderme yapmıyor. { $remote_branch }'i ayrı olarak silin.
core-git-could-not-check-s-default-branch = { $remote }'in varsayılan dalını kontrol edemedim, bu yüzden hiçbir şey silinmedi: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } varsayılan bir dal bildirmiyor, bu yüzden hiçbir şey silinmedi. { $remote_branch }'i ayrı olarak silin.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } uzak deponun varsayılan dalıdır. Yalnızca { $name }'i silin veya barındırma hizmetindeki varsayılan dalı önce değiştirin.
core-git-deleted-locally-could-not-delete = { $name } yerel olarak silindi. { $remote_branch } silinemedi.: { $message }
core-git-deleted-and = { $name } ve { $remote_branch }'yi sildi.
core-git-renamed-to = { $old }'den { $new }'ye değiştirildi
core-git-created-tag = { $name } etiketi oluşturuldu
core-git-deleted-tag = Etiket { $name } silinmiş.
core-git-choose-a-valid-tag-name = Lütfen geçerli bir etiket adı seçin.
core-git-the-selected-remote-no-longer-exists = Seçilen uzak artık mevcut değil.
core-git-local-tag-no-longer-exists = Yerel { $name } etiketi artık mevcut değil.

core-git-pushed-tag =
    { $action ->
        [delete] { $remote } üzerinden { $name } etiketi silindi
       *[push] { $name } etiketini { $remote } üzerine gönderildi
    }

core-git-fetched-all-remotes = Tüm uzaktan erişimler alındı
core-git-check-out-a-local-branch-before = Çekmeden önce yerel bir dalı kontrol et.
core-git-set-an-upstream-branch-before-pulling = Pull yapmadan önce bir upstream dal ayarlayın.
core-git-pulled-fast-forward-only = Çekildi (sadece fast-forward)
core-git-pulled-rebase = Çekildi (rebase)
core-git-pulled = Çekildi
core-git-pull-local-branch = pull (yerel dal)
core-git-review-the-branch-and-destination-again = Zorla göndermeden önce dalı ve hedefi tekrar gözden geçir.
core-git-the-branch-commit-push-destination-or = Onaydan sonra dal, commit, gönderim hedefi veya uzak uç noktası değişti. Gönderimi tekrar gözden geçir.
core-git-pushed-the-reviewed-commit = Gözden geçirilen commit gönderildi
core-git-push-is-not-available-when-in = İtme, ayrılmış HEAD durumunda kullanılamaz
core-git-this-repository-has-no-remote-to = Bu depoda göndermek için bir uzak yok. Önce bir tane ekle.
core-git-pushed-2 = İtilmiş { $branch }
core-git-force-pushed = { $name } zorla gönderildi
core-git-local-branch-no-longer-exists = Yerel şube { $branch } artık mevcut değildir.
core-git-choose-a-server-remote-for-this = Push yapmadan önce bu dal için bir uzak sunucu deposu seçin.
core-git-the-branch-upstream-must-point-to = Upstream dal uzak bir dalı işaret etmeli.
core-git-the-branch-no-longer-exists = Dal artık mevcut değil.
core-git-the-branchs-upstream-changed-during-the = Fetch sırasında dalın üst akışı değişti. Tekrar dene.
core-git-the-branch-or-its-upstream-no = Dal ya da onun üst akımı artık mevcut değildir.
core-git-is-up-to-date-with = { $branch }, { $ref_name } ile güncel.
core-git-stashed-changes = Saklanan değişiklikler
core-git-finish-or-abort-the-current-git = Bir hunk'ı saklamadan önce mevcut Git işlemini tamamlayın veya iptal edin.
core-git-stashed-the-selected-changes = Seçilen değişiklikler saklandı
core-git-popped-stash = Stash geri alındı
core-git-applied-stash = Uygulanan stash
core-git-created-from-stash = Stash'ten { $name } oluşturuldu
core-git-resolve-the-unmerged-files-before-deleting = Saklamayı silmeden önce birleştirilmemiş dosyaları çözün.
core-git-deleted-stash = Stash silindi
core-git-choose-a-soft-mixed-or-hard = Yumuşak, karışık veya sert sıfırlama seçin.
core-git-reset-branch = Dalı sıfırla
core-git-rebase-onto = { $ref_name } üzerine yeniden temel oluştur
core-git-rebased-onto = { $ref_name } üzerine yeniden temel oluşturuldu
core-git-the-git-operation-changed-review-the = Git işlemi değişti. Kesmeden önce mevcut durumu gözden geçirin.
core-git-merge-aborted = Birleştirme iptal edildi
core-git-unsupported-recovery-command = Desteklenmeyen kurtarma komutu.
core-git-git-operation-updated = Git işlemi güncellendi
core-git-rebase-aborted = Yeniden temel oluşturma iptal edildi
core-git-rebase-paused-amend-or-split-the = Rebase durdu. Commit'i düzenleyin veya bölün, ardından Continue Rebase'i seçin.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Yeniden temel oluşturma devam ediyor
core-git-skipped-commit = Commit atlandı
core-git-remote-refs-changed = Uzak referanslar değiştirildi
core-git-reset-the-current-bisect-before-starting = Başlamadan önce mevcut bisect'i sıfırla.
core-git-no-bisect-is-in-progress = Bisect işlemi devam etmiyor.
core-git-finish-the-current-git-operation-and = Önce devam eden Git işlemini tamamlayın ve izlenen değişiklikleri commit edin veya stash’e alın.
core-git-choose-a-commit-for-this-bisect = Bu bisect adımı için bir commit seçin.
core-git-git-could-not-resolve-the-selected = Seçilen commit çözülemedi.
core-git-choose-a-known-good-ancestor-of = Kötü bir commit'in bilinen iyi bir atasını seçin.
core-git-the-first-bad-commit-is-known = İlk hatalı commit biliniyor. Bu bisect'i bitirmek için sıfırla.
core-git-unknown-bisect-action = Bilinmeyen bisect işlemi.
core-git-bisect-reset = Bisect sıfırlama
core-git-bisect-updated = Bisect güncellendi
core-git-repository-maintenance-completed = Depo bakımı tamamlandı
core-git-commit-graph-updated = Commit grafiği güncellendi
core-git-choose-a-supported-maintenance-task = Desteklenen bir bakım görevi seçin.
core-git-choose-an-existing-remote = Mevcut bir uzaktan kumandayı seç.
core-git-this-fetch-option-is-no-longer = Bu fetch seçeneği seçilen uzak için artık mevcut değil.
core-git-fetched-repository-history = Depo geçmişi alındı
core-git-fetched = { $remote }: { $changes } alınmıştır

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } dal güncellendi
               *[other] { $count } dal güncellendi
            }
        [added]
            { $count ->
                [one] { $count } dal eklendi
               *[other] { $count } dal eklendi
            }
       *[deleted]
            { $count ->
                [one] { $count } dal silindi
               *[other] { $count } dal silindi
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote } getirildi: uzak dallar zaten güncel
core-git-fetched-2 = { $remote } getirildi
core-git-remote-updated = Uzak güncellendi
core-git-removed-remote = Uzak { $name } kaldırıldı
core-git-worktree-created-at = { $path } konumunda çalışma ağacı oluşturuldu
core-git-worktree-locked = Çalışma ağacı kilitli
core-git-worktree-unlocked = Çalışma ağacı kilidi açıldı
core-git-submodule-added = Alt modül eklendi
core-git-submodules-updated = Alt modüller güncellendi
core-git-updated-the-submodule-url = Alt modül URL' si güncellendi
core-git-the-submodule-has-local-work-commit = Alt modülün yerel çalışma ağacı var. Kaldırmadan önce commit edin, saklayın veya yedekleyin.
core-git-the-submodule-folder-contains-local-files = Alt modül klasörü yerel dosyalar içeriyor. Kaldırmadan önce yedekleyin.
core-git-removed-submodule = Alt modül { $path } kaldırıldı
core-git-its-upstream-changed = { $branch } (upstream'i değişti)

core-git-deleted-branches =
    { $count ->
        [one] { $count } dal silindi
       *[other] { $count } dal silindi
    }

core-git-could-not-delete-2 = Silme başarısız oldu: { $failed }
core-git-opening-in-the-diff-tool = { $file }'ı diff aracında açıyor
core-git-opening-in-the-merge-tool = { $file }'ı birleştirme aracında açılıyor
core-git-the-branch-changed-while-recompose-was = Recompose açıkken dal değişti. Değişiklikleri tekrar gözden geçirin.
core-git-the-staged-files-changed-while-recompose = Recompose açıkken hazırlanmış dosyalar değişti. Değişiklikleri tekrar gözden geçirin.
core-git-the-proposed-commits-no-longer-cover = Önerilen commit'ler yeniden oluşturulacak dosyaları kapsamadı.
core-git-partially-composed-commits = kısmen oluşturulmuş commit'ler
core-git-commit-of-completed-commits-remain-and = { $total } içinden { $number } Commit: { $message }. Tamamlanan commit'ler kalır ve geri alınabilir.
core-git-the-recomposed-tree-differs-from-the = Yeniden oluşturulan ağaç orijinalden farklı

core-git-composed-commits =
    { $count ->
        [one] { $count } oluşturulmuş commit
       *[other] { $count } oluşturulmuş commit
    }

core-git-created-commits =
    { $count ->
        [one] { $count } commit oluşturuldu
       *[other] { $count } commit oluşturuldu
    }

core-git-stash-the-selected-rename-by-itself = Seçilen yeniden adlandırmayı sakla
core-git-discard-the-selected-rename-by-itself = Seçilen yeniden adlandırmayı tek başına yok sayın.
core-git-stashed-rename-to = Yeniden adlandırmayı { $destination } olarak sakla
core-git-stashed-1-file = 1 dosya saklandı
core-git-cannot-stash-changes-one-of-the = Değişiklikler stash’e alınamıyor. Dosyalardan birinde stash’e alınacak değişiklik yok.

core-git-stashed-files =
    { $count ->
        [one] { $count } dosya saklandı
       *[other] { $count } dosya saklandı
    }

core-git-commit-or-unstage-your-staged-changes = Bir saklanmış dosyayı uygulamadan önce hazırlanmış değişikliklerinizi commit edin veya hazırlamadan çıkarın.
core-git-stash-or-commit-the-current-changes = { $path }'teki mevcut değişiklikleri, saklanmış sürümünü uygulamadan önce sakla veya commit et.
core-git-took-from-the-stash = Saklamadan { $path } alındı
core-git-that-change-could-not-be-found = O değişiklik commit'te bulunamadı.
core-git-could-not-revert-the-hunk-has = Hunk geri alınamadı: { $error } ({ $file }, o commit'ten bu yana değişti)
core-git-revert-hunk-in = { $file }'daki hunk'ı geri al
core-git-reverted-the-change-in-it-is = { $file }'daki değişikliği geri aldım; artık henüz commit edilmemiş bir değişiklik
core-git-the-hunk-could-not-be-reverted = Bu parça geri çevrilemedi çünkü { $file } o zamandan beri değişti.: { $error }
core-git-patch-applied = Yama uygulandı
core-git-git-lfs-enabled-for-this-repository = Bu depo için Git LFS etkinleştirildi
core-git-lfs-now-tracks = LFS şimdi { $pattern }'i takip ediyor.
core-git-lfs-no-longer-tracks = LFS artık { $pattern }'i takip etmiyor
core-git-lfs-files-downloaded = LFS dosyaları indirildi
core-git-download-lfs-object = LFS nesnesi indirin
core-git-lfs-object-downloaded-to-the-local = LFS nesnesi yerel önbelleğe indirildi
core-git-restore-lfs-file = LFS dosyasını geri getir
core-git-restored-the-lfs-working-file = LFS çalışma dosyasını geri getirdi
core-git-cache-cleanup-requires-a-remote-that = Önbellek temizliği Git LFS parti doğrulamasını destekleyen bir uzaktan erişim gerektirir.
core-git-the-lfs-cache-changed-preview-cleanup = LFS önbelleği değiştirildi. Temizlemeden önce tekrar önizleme yapın.
core-git-git-lfs-cache-cleaned-up = Git LFS önbelleği temizlendi
core-git-locked = Kilitli { $path }
core-git-unlocked = Kilidi açıldı { $path }
core-git-added-to-gitignore = { $pattern } .gitignore'a eklendi
core-git-sparse-checkout-updated = Sparse checkout güncellendi
core-git-sparse-checkout-turned-off = Sparse checkout kapatıldı
core-git-gitflow-has-been-initialized = Gitflow başlatıldı

core-git-started =
    { $kind ->
        [feature] Özellik '{ $name }' başlatıldı
        [release] Sürüm '{ $name }' başlatıldı
       *[hotfix] Hızlı düzeltme '{ $name }' başlatıldı
    }

core-git-a-branch-or-tag-changed-after = İncelemeden sonra bir dal veya etiket değişti. Gitflow bitirme önizlemesini tekrar açın.

core-git-finished =
    { $kind ->
        [feature] Özellik '{ $name }' tamamlandı
        [release] Sürüm '{ $name }' tamamlandı
       *[hotfix] Hotfix '{ $name }' tamamlandı
    }

core-git-choose-a-commit-on-the-checked = Düzeltmek için kontrol edilen daldaki bir commit seçin.
core-git-finish-the-current-git-operation-before = Düzeltme gönderimi oluşturmadan önce mevcut Git işlemini bitir.
core-git-fixup-commit = düzeltme commit'i
core-git-created-fixup-commit-from-staged-changes = Hazırlanan değişikliklerden fixup commit oluşturuldu
core-git-the-branch-tip-or-base-changed = Bu plan hazırlanırken dal, tip veya baz değişti. Planlayıcıyı yeniden açın ve mevcut geçmişi gözden geçirin.
core-git-interactive-rebase = etkileşimli yeniden temellendirme
core-git-rebase-complete = Rebase tamamlandı
core-git-the-rebase-paused-check-conflicts-or = Rebase durdu. Çakışmaları veya Git aktivite kaydını kontrol et, ardından rebase'i devam ettir, atla veya iptal et.
core-git-the-cherry-pick-target-changed-review = Cherry-pick hedefi değişti. Seçilen commit'leri tekrar gözden geçir.
core-git-interactive-cherry-pick = interaktif cherry pick
core-git-cherry-pick-complete = Cherry pick tamamlandı
core-git-choose-the-files-to-restore = Geri yüklenecek dosyaları seçin.
core-git-none-of-these-files-exist-in = Bu dosyaların hiçbiri o commit'te mevcut değil.
core-git-the-changes-were-kept-in-stashes = Değişiklikler Stash'larda tutuldu. Geri yükleme yedeğini kaydedilemedi: { $message }

core-git-restored-files-from =
    { $count ->
        [one] { $commit }'den { $count } dosya geri getirildi
       *[other] { $commit }'den { $count } dosya geri getirildi
    }

core-git-choose-current-or-incoming-conflict-contents = Mevcut veya gelen çatışma içeriklerini seç.
core-git-is-no-longer-an-unresolved-file = { $path } artık çözülmemiş bir dosya değil. Önce dosyadaki değişiklikleri yenileyin.
core-git-could-not-back-up = { $path } yedeklenemedi: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    { $path }: { $error } geri döndürülemedi. Orijinal içerik { $recovery }'te tutuldu

core-git-took-current = Mevcut alındı
core-git-took-incoming = Gelen alındı
core-git-marked-resolved = Çözüldü olarak işaretlendi
core-git-marked-conflicted = Çakışmalı işaretlendi
core-git-conflict-content-cannot-be-decoded = Çakışma içeriği çözümlenemez baytlar içeriyor. Depo kodlamasını seçin veya gözden geçirilen çıktıyı açıkça UTF-8'e dönüştürün.
core-git-saved-and-resolved = { $file } kaydedildi ve çözüldü.
core-git-the-branch-or-target-no-longer = Dal ya da hedef artık mevcut değil. Depoyu yenileyip tekrar deneyin.
core-git-fast-forwarded-to-2 = Hızlı ilerleme { $ref_name }'den { $target }'ye.
core-git-open-the-worktree-that-has-checked = Fast-forward yapmadan önce { $ref_name } kontrol edilen çalışma ağacını aç.
core-git-cannot-be-fast-forwarded-to = { $ref_name }'den { $target }'ye hızlı ilerlenemez.
core-git-upstream-removed = Üst akış kaldırıldı
core-git-now-tracks = { $branch } şimdi { $upstream }'yi takip ediyor.
core-git-stash-message-updated = Saklama mesajı güncellendi
core-git-remote-added = Uzak eklendi

core-git-undo-discard =
    { $what ->
        [lines] { $file }'de satırları at
       *[hunk] { $file }'de parçayı at
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Satırlar hazırlandı
               *[hunk] Parça hazırlandı
            }
        [unstage]
            { $what ->
                [lines] Satırlar hazırlıktan çıkarıldı
               *[hunk] Parça hazırlıktan çıkarıldı
            }
       *[discard]
            { $what ->
                [lines] Satırlar atıldı
               *[hunk] Parça atıldı
            }
    }
core-git-select-commits-to-cherry-pick = Cherry-pick için commit'leri seçin.
core-git-this-selection-includes-a-merge-commit = Bu seçim bir merge commit içeriyor. Ana dal ebeğini seçmek için tek tek cherry-pick et.

core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } commit cherry-pick edildi
       *[other] { $count } commit cherry-pick edildi
    }

core-git-auto-fetch-timed-out-fetch-manually = Otomatik getirme zaman aşımına uğradı. Tekrar denemek için manuel olarak getirin.
core-git-auto-fetch-failed-fetch-manually-for = Otomatik getirme başarısız oldu. Daha fazla bilgi için manuel olarak getirin.
core-git-removed-stale-worktree-registration = Eski çalışma ağacı kaydı kaldırıldı.
core-git-this-worktree-is-no-longer-stale = Bu çalışma ağacı artık eski değil veya Git bağlantısı değişti. Kaldırma işlemini tekrar yenile ve gözden geçir.
core-git-worktree-removed = Çalışma ağacı kaldırıldı.
core-git-this-worktree-or-its-branch-changed = Bu çalışma ağacı veya dal değişti. Kaldırma işlemini tekrar yenile ve gözden geçir.
core-git-the-branchs-upstream-changed-refresh-and-2 = Daldaki upstream değişti. Kaldırmayı tekrar yenileyin ve gözden geçirin.
core-git-could-not-delete-3 = { $message } { $branch } silinemedi: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } yerel olarak { $branch } silindi. Uzak dalı silemedi: { $detail }
core-git-deleted-4 = { $message } silinmiş { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Çalışan Değişikliklerde çözülmemiş değişiklikler hala dikkat gerektiriyor.
core-git-working-tree-is-clean = { $operation }. Çalışma ağacı temiz.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Çalışan Değişiklikleri İncele. { $staged_count } hazırlanmış ve { $unstaged_count } hazırlanmamış giriş kalmıştır.
core-git-refresh-working-changes-to-verify-what = { $operation }. Çalışan Değişiklikleri yenileyin, ne kaldığını doğrulamak için.
core-git-stash-git-saved-the-local-tracked = Sakla · Git yerel takip edilen değişiklikleri geçici olarak kaydetti.
core-git-pull-integration-stopped-on-conflicts = Pull · Çatışmalarda entegrasyon durdu.
core-git-pull-the-command-stopped-see-the = Pull · Komut durdu. Aşağıdaki Git çıktısına bakın.
core-git-pull-the-branch-tip-stayed-the = Pull · Dal ucu aynı kaldı.
core-git-pull-updated-the-checked-out-branch = Pull · Çekilmiş dalı güncelledi.
core-git-reapply-git-hit-conflicts-and-kept = Reapply · Git çatışmalara çarptı ve Stashes'te bir kopya tuttu.
core-git-reapply-git-hit-conflicts-look-in = Tekrar Uygula · Git çatışma yaşadı. Saklanmış kopyayı Saklamalarda (Stashes) bulun.
core-git-reapply-git-restored-the-local-changes = Reapply · Git yerel değişiklikleri geri yükledi.
core-git-reapply-git-did-not-report-a = Tekrar Uygula · Git tamamlanmış bir geri yüklemeyi rapor etmemiştir.
core-git-pull = Çek· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Bu saklanmış yeniden adlandırmayı geri yüklemeden önce hazırlanmış değişikliklerinizi commit edin veya hazırlamayı iptal edin.
core-git-resolve-the-existing-conflicts-before-restoring = Başka bir saklamayı geri yüklemeden önce mevcut çatışmaları çözün.
core-git-the-stash-list-changed-select-the = Saklama listesi değişti. Geri yüklemeden önce saklamayı tekrar seçin.
core-git-git-could-not-restore-the-original = { $success }. Git orijinal hazırlama durumunu geri yükleyemedi.
core-git-cannot-discard-changes-while-is-in = "{ $path }" kullanılırken değişiklikleri atılamaz. Programı onu kullanarak kapatın, sonra tekrar deneyin.

core-git-git-saved-a-backup-in-stashes =
    Git temizleme başarısız olmadan önce Stashes'e bir yedek kaydetmiştir. Bazı değişiklikler çoktan kaldırılmış olabilir.
    { $message }

core-git-discarded-changes-a-backup-is-available = Değişiklikler atılmış. Bir yedek kopyası Eylemler altında mevcuttur.
core-git-discarded-changes-the-backup-was-kept = Değişiklikler atıldı. Yedek Saklamalarda (Stashes) tutuldu.
core-git-return-to-the-original-branch-and = Depo değişti. Bu işlemi geri almadan veya yinelemeden önce özgün dala ve commit’e dönün.
core-git-this-branch-or-its-settings-changed = Bu dal veya ayarları Geri Al'dan sonra değiştirildi; silmeyi reddetti.
core-git-the-deleted-branch-or-its-settings = Sililmiş dal veya onun ayarları dışarıdan yeniden yaratıldı. Üzerlerine yazmayı reddediyorum.
core-git-the-renamed-branch-moved-or-no = Yeni adı verilen dal taşındı veya artık mevcut değil.
core-git-this-branch-has-changed-since-the = Bu dal, kaydedilen eylemden bu yana değişti; yeni commit'leri silmeyi reddediyor.
core-git-return-to-the-created-branch-before = Dalın oluşturulmasını geri almadan önce oluşturulan dala dönün.
core-git-return-to-the-original-checkout-before = Dal oluşturmayı yeniden yapmadan önceki orijinal checkout'a dönün.
core-git-return-to-the-branch-and-commit = Bu sıfırlamadan önce geri almayı veya yeniden yapmayı iptal etmeden önce bu sıfırlamanın yapıldığı dala ve commit'e dönün.
core-git-stash-or-commit-your-changes-before = Hard reset'i geri almadan veya yeniden yapmadan önce değişikliklerinizi saklayın (stash) veya commit edin.
core-git-the-working-tree-changed-after-undo = Undo'dan sonra çalışma ağacı değişti. Bu işlemi yeniden yapmak yerine amaçlanan dosyaları tekrar atın.
core-git-check-out-another-branch-before-undoing = Bu hızlı ilerlemeyi geri almadan veya tekrar yapmadan önce başka bir daldan kontrol edin.
core-git-the-branch-moved-after-this-fast = Bu fast-forward işleminden sonra dal hareket etti; geri almayı veya yeniden yapmayı reddediyor.
core-git-the-checkout-stash-is-no-longer = Checkout stash artık Stashes'ta bulunmuyor.
core-git-could-not-find-the-checkout-stash = Checkout stash bulunamadı: { $error }
core-git-the-working-tree-has-changes-or = Çalışma ağacında değişiklikler var veya kontrol edilemedi. Stash saklandı.
core-git-could-not-restore-the-checkout-stash = Checkout stash geri yüklenemedi. Saklandı. { $message }
core-git-restored-the-stashed-changes = Saklanan değişiklikler geri yüklendi.
core-git-restored-the-stashed-changes-review-stashes = Saklanan değişiklikler geri yüklendi. Kaydedilmiş kopyayı Stashes'ta inceleyin.
core-git-nothing-to-undo = Geri alınacak bir şey yok
core-git-undo-successful = Geri Al Başarı: { $label }
core-git-undo-failed = Geri Alma Başarısız Oldu: { $message }
core-git-nothing-to-redo = Tekrar yapacak bir şey yok
core-git-redo-successful = Tekrar Başarılı: { $label }
core-git-redo-failed = Tekrar Başarısız: { $message }
core-git-cannot-safely-verify-a-non-utf = Redo için UTF-8 olmayan bir dosya adı güvenli bir şekilde doğrulanamaz.
core-git-saved-tag-target-invalid = Kaydedilen etiket hedefi geçersizdir. Etiket değiştirilmedi.
core-git-persistent-undo-unavailable = { $path }: { $error }'de kalıcı geri alma yüklenemedi. Mevcut dosyalar korunuyor. Depolamayı düzeltin ve geçmişi kaydetmeden önce GitCraft'ı yeniden başlatın.
core-git-show-whitespace-changes-to-change-parts = Bu diff'in bir kısmını stage, discard, stash veya revert için tüm boşluk değişikliklerini gösterin.
core-git-select-paths-first = Lütfen en az bir dosya seçin.
core-git-resolution-saved-not-staged = { $file } çalışma ağacına kaydedildi, ancak GitCraft çözümü stage edemedi. Çalışma dosyasını ve indeksi inceleyin. { $message }
core-git-keep-one-commit = Dalın tamamını yeniden yazarken en az bir commit’i koruyun.
core-git-empty-pick = Bu cherry-pick işleminde kaydedilecek değişiklik kalmadı. İlerlemek için Commit'i Atla’yı seçin.
core-git-revert-side = { $subject } commit’ini geri alma
core-git-pick-paused = Cherry-pick duraklatıldı. Çakışmaları çözüp devam edin veya bu commit’i atlayın.
core-git-stash-path-collision = Bu stash’i geri yüklemeden önce { $file } dosyasını taşıyın veya yeniden adlandırın. Stash’teki izlenmeyen bir dosya mevcut bir yolun üzerine yazacak.
core-git-discard-needs-history = GitCraft’ın değişiklikleri atmadan önce dosyalarınızı yedekleyebilmesi için ilk commit gerekir. Önce bir commit oluşturun.
core-git-push-reset-upstreams = Bu dalın birden fazla üst akışı var. Mevcut üst akış yapılandırmasını kaldırın, tek bir üst akış belirleyin ve yeniden gönderin.
core-git-pull-upstream-gone = { $upstream } üst akışı bulunamadı. Uzak dalları yenilemek için getirme işlemi yapın veya Üst Akışı Ayarla ile başka bir dal seçin.
