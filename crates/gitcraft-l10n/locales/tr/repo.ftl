repo-base-version = Temel sürüm
repo-common-ancestor = Ortak atası
repo-copy-base-version = Temel sürümü kopyala
repo-the-base-file-is-empty = Temel dosya boş.
repo-review-this-encoding-before-saving = Bu kodlamayı kaydetmeden önce gözden geçir
repo-some-original-bytes-could-not-be = Bazı orijinal baytlar dekode edilemedi. Onları korumak için doğru depo kodlamasını seçin. Bu çıkışı UTF-8'e dönüştürmek gösterilen metni saklar ve kodlanamayan baytların yerini alabilir.
repo-convert-output-to-utf-8 = Çıktıyı UTF-8’e dönüştür
repo-saved-conflict-markers-remain-to-resolve = { $file } kaydedildi; çakışma işaretçileri çözülmelidir
repo-save-this-file-as-utf-8 = Bu dosya UTF-8 olarak kaydedilir mi?
repo-the-current-encoding-cannot-preserve-all = Mevcut kodlama tüm karakterleri koruyamaz. Orijinal dosya değişmedi. Bayt sırası işareti ile UTF-8'e dönüştürülür mü?
repo-save-as-utf-8 = UTF-8 olarak kaydet
repo-loading-conflict = Çatışma yükleniyor…
repo-keep-deletion = Silmeyi koru
repo-keep-modified-file = Değiştirilmiş dosyayı tut
repo-take-current = Geçerli sürümü kullan ({ $branch })
repo-take-incoming = Gelen sürümü kullan ({ $branch })
repo-keep-current = Geçerli sürümü koru
repo-keep-incoming = Gelen sürümü koru
repo-previous-conflict = Önceki çatışma
repo-next-conflict = Sonraki çakışma
repo-conflict-of = { $total } içinden { $current } çakışma
repo-next-unresolved-file = Bir Sonraki Çözülmemiş Dosya
repo-hide-base = Temeli gizle
repo-show-base = Temeli Göster
repo-inspect-the-common-ancestor-from-gits = Git'in çatışma indeksinden ortak atayı incele
repo-no-base-added-on-both-sides = Temel yok · Her iki tarafta eklendi
repo-no-base-version = Temel sürümü yok
repo-base-preview-unavailable-for-binary-conflicts = İkili çakışmalar için temel önizleme mevcut değil

repo-files-left =
    { $count ->
        [one] { $count } dosya kaldı
       *[other] { $count } dosya kaldı
    }

repo-deleted-in-modified-in = { $deleted }'da silindi, { $modified }'da değiştirildi.
repo-this-is-a-binary-file-so = Bu bir ikili dosya, bu yüzden buradaki satırları birleştirilemez. Hangi sürümü tutacağınızı şu seçeneklerle seçin: Geçerli sürümü al veya Geliştiğini al.
repo-this-file-has-no-conflict-markers = Bu dosyada çatışma işaretleyicisi yoktur. Hangi sürümü tutmayı seçiniz, ya da dosya listesinden çözülmüş olarak işaretleyin.
repo-take-all = Hepsini al.
repo-no-lines-on-this-side = (bu tarafta çizgi yok)
repo-take-this-line = Bu çizgiyi al.
repo-conflict-markers-remain = çakışma işaretleyicileri kalıyor

repo-conflicts-left =
    { $count ->
        [one] { $count } çakışma kaldı
       *[other] { $count } çakışma kaldı
    }

repo-edited-by-hand = el ile düzenlendi
repo-all-conflicts-decided = Tüm çatışmalar çözüldü
repo-output = Çıkış
repo-create-conflict-chunks = Çakışma Parçaları Oluştur
repo-save-output = Çıkış Kaydet
repo-type-in-the-output-directly = Çıkış doğrudan yazılsın
repo-auto-resolve-with-ai = Yapay zeka ile otomatik çöz
repo-resolving = Çözülüyor…
repo-ask-the-ai-preferences-ai-to = AI ({ core-ai-settings })'e her iki tarafı da birleştirmesini sor; kaydetmeden önce sonucu kontrol et

repo-ai-confidence =
    { $confidence ->
        [high] Yüksek güven
        [medium] Orta güven
       *[low] Düşük güven
    }

repo-the-conflict-or-your-output-changed = Çıkışınız veya çelişki değişti. Eski AI önerisi uygulanmadı.
repo-the-output-was-being-saved-so = Çıktı kaydediliyordu, bu nedenle yapay zeka önerisi uygulanmadı. Kayıt bittikten sonra tekrar isteyin.
repo-the-update-is-installing-so-the-ai = GitCraft bir güncelleme yüklüyor, bu yüzden yapay zeka önerisi uygulanmadı.
repo-ai-suggestion-is-in-the-output = Yapay zeka önerisi Çıktıda - inceleyin, ardından Çıktıyı Kaydedin
repo-file-history = Dosya Tarihi
repo-close-esc = Kapat (Esc)
repo-apply-gits-blame-ignore-lists-including = Git'in suçlama görmezden gelme listelerini uygula, mevcut olduğunda .git-blame-ignore-revs dahil
repo-ignore-revisions = Revizyonları görmezden gel
repo-blame = Blame
repo-history = Geçmiş
repo-could-not-load-file-history = Dosya geçmişi yüklenemedi: { $error }
repo-retry = Tekrar Dene
repo-loading-history = Geçmişi yükle…
repo-no-commits-touch-this-file = Bu dosyayı etkileyen commit yok.
repo-working-folder-current = Çalışan dizin (mevcut)
repo-copied-from = Kopyalandı
repo-renamed-from = Yeniden adlandırıldı
repo-path-then = Yol sonra: { $path }
repo-double-click-to-view-on-the = Grafikte görüntülemek için çift tıklayın

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Grafikte görüntülemek için çift tıklayın

repo-load-older-history = Eski geçmişi yükle
repo-loading-older-history = Eski geçmişi yükle…
repo-retry-older-history = Eski geçmişi tekrar dene
repo-view-on-graph = Grafikte görüntüle
repo-loading-blame = Blame yükleniyor…
repo-loading-file-history = Dosya geçmişi yükleniyor…
repo-select-a-revision-from-this-files = Blame'ini görüntülemek için bu dosyanın yüklenmiş geçmişinden bir revizyon seçin.
repo-this-commit-is-outside-the-loaded = Bu commit yüklenen grafiğin veya mevcut filtrelerin dışında. Dosya Geçmişi hala açık.
repo-loading = Yükleniyor…
repo-this-file-exceeds-the-preview-limit = Bu dosya önizleme sınırını aşıyor. Lütfen incelemek için dış bir düzenleyicide açın.
repo-binary-file = İkili dosya

repo-blame-line-count =
    { $count ->
        [one] { $count } satır
       *[other] { $count } satır
    }

repo-copy-file-text = Dosya metnini kopyala
repo-you = Sen...
repo-blame-uncommitted = henüz commit edilmemiş

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Grafiği görmek için tıklayın

repo-not-committed-yet = Henüz onaylanmadı
repo-blame-revision-actions = Blame revizyon eylemleri
repo-view-previous-revision = Önceki revizyonu göster
repo-no-previous-revision = Önceki revizyon yok
repo-view-originating-commit = Kaynak commit'i görüntüle
repo-copy-commit-sha = Commit SHA'sını kopyala
repo-detached = Ayrılmış { $sha }
repo-no-remote = Uzaktan yönetici yok
repo-last-fetch-failed = Son fetch başarısız oldu
repo-auto-fetch-off = Otomatik fetch'i kapat
repo-fetch-pending = Bekleyenleri Getir
repo-fetch-overdue = Geçmiş Getir
repo-fetched-recently = Son zamanlarda getirildi
repo-local-work = Yerel İş
repo-reviews = İnceleme
repo-open-a-repository-to-see-its = Bir depoyu açarak çalışma değişikliklerini, çalışma ağaçlarını ve fetch durumunu görüntüleyin.
repo-open-a-repository = Bir depoyu aç
repo-filter-repositories-or-branches = Depoları veya dalları filtreleme
repo-no-open-repositories-match-this-filter = Bu filtreye uygun açık depo yok.
repo-open-a-git-repository = Git deposu aç
repo-merge-in-progress = Birleştirme devam ediyor
repo-rebase-in-progress = Rebase devam ediyor
repo-cherry-pick-in-progress = Cherry-pick devam ediyor
repo-revert-in-progress = Revert devam ediyor
repo-git-operation-in-progress = Git işlemi devam ediyor
repo-repository-unavailable = Depo mevcut değil
repo-repository-unavailable-showing-last-known-detail = Depo mevcut değil. Son bilinen ayrıntıları gösteriliyor.
repo-working-tree-clean = Çalışan ağaç temiz
repo-staged-and-unstaged = Hazırlanan { $staged } · Hazırlanmamış { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } bağlı çalışma ağacı
       *[other] { $count } bağlı çalışma ağacı
    }

repo-last-successful-fetch = Son başarılı Getir { $time }
repo-repository-details-pending = Depo detayları beklemektedir
repo-open-working-changes = Çalışan Değişiklikleri Aç
repo-open-working-changes-for = { $repository } için Açık Çalışan Değişiklikler
repo-there-are-no-commits-to-rebase = Yeniden temel alınacak commit yok.
repo-some-selected-commits-are-no-longer = Seçilen bazı commit'ler artık grafikte yok. Tekrar seçin.
repo-cherry-pick-a-merge-commit-individually = Birleştirme commit'ini tek tek cherry-pick ederek karşılaştırılacak üst düğümü seçin.
repo-no-commits-to-review = İnceleyecek commit yok
repo-and-more = Ve { $count } tane daha.

repo-merge-commits-excluded =
    Birleştirme commit'leri için bir üst düğüm seçmek üzere ayrı bir cherry-pick gerekir. Diğer seçilen commit'leri gözden geçirin?

    Plan dışı
    { $names }

repo-review-commits =
    { $count ->
        [one] { $count } Commit İncele
       *[other] { $count } Commit İncele
    }

repo-review-selected-commits = Seçilen commitleri incele

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Yeniden adlandırma bu commit'in ID'sini değiştirir. Kaydetmeden önce mesajı inceleyin. Geri alma ile bunu geri alabilirsiniz.
        [one] Yeniden adlandırma bu commit'in ID'sini ve { $newer } daha yeni commit'in ID'lerini değiştirir. Kaydetmeden önce mesajı inceleyin. Geri alma ile bunu geri alabilirsiniz.
       *[other] Yeniden adlandırma bu commit'in ID'sini ve { $newer } daha yeni commit'in ID'lerini değiştirir. Kaydetmeden önce mesajı inceleyin. Geri alma ile bunu geri alabilirsiniz.
    }

repo-commit-message-first-line-is-the = Commit mesajı (ilk satır özet)
repo-rename-commit = Commit'i yeniden adlandır

repo-drop-commits-confirm =
    { $count ->
        [one] { $count } commit'i silmek istediğinizden emin misiniz?
       *[other] { $count } commit'i silmek istediğinizden emin misiniz?
    }

repo-pick-commits-next-to-each-other = Kontrol edilen daldaki yan yana olan commit'leri sıkıştırmak için seçin.
repo-pick-commits-next-to-each-other-2 = Sıkıştırmak için yan yana olan commit'leri seçin.
repo-there-is-no-older-commit-to = İçine sıkıştırmak için daha eski bir commit yoktur.
repo-pick = Seç
repo-reword = Yeniden yaz
repo-squash = Sıkıştır
repo-fixup = Düzelt
repo-edit = Düzenle
repo-drop = Sil
repo-interactive-cherry-pick = Etkileşimli Cherry Pick
repo-interactive-rebase = Etkileşimli Yeniden Temellendirme

repo-cherry-picking-commits-onto =
    { $count ->
        [one] { $count } commit'i { $onto } üzerine Cherry Pick
       *[other] { $count } commit'i { $onto } üzerine Cherry Pick
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] { $count } commit'i { $onto } üzerine Rebase
       *[other] { $count } commit'i { $onto } üzerine Rebase
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] { $count } commit'i geçmişin başlangıcına yeniden temel alma
       *[other] { $count } commit'i geçmişin başlangıcına yeniden temel oluşturma
    }

repo-cancel-esc = İptal (Esc)
repo-newest-at-the-top-drag-rows = En yeniler üstte. Sıraları yeniden düzenlemek için satırları çekin veya Ctrl+↑ ↓ kullanın. Squash mesajları birleştirir, Fixup önceki mesajı tutar ve Edit değişiklikler için durdurur.
repo-skip-checks-that-git-allows-rewording = Git'in yeniden yazmaya izin verdiği kontrolleri atla
repo-move-down-ctrl = Aşağı taşı (Ctrl+↓)
repo-move-up-ctrl = Yukarı taşı (Ctrl+↑)
repo-finish-editing-the-message-first = Önce mesajı düzenlemeyi bitir
repo-run-after-this-commit = Bu commit'ten sonra çalıştır
repo-optional-shell-command = İhtiyaç duyulan shell komutu
repo-run = { $command }'e koş.
repo-update-message = Mesaj Güncelle
repo-cancel = İptal
repo-start-cherry-pick = Cherry Pick'i başlat
repo-start-rebase = Rebase Başlat
repo-cancel-cherry-pick = Cherry Pick iptal et
repo-cancel-rebase = Rebase'i İptal Et
repo-reset = Sıfırla
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $total } commit'ten { $kept } tutuldu
       *[other] { $total } commit'ten { $kept } tutuldu
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] Korunan commit sayısı: { $kept } / { $total } · İlk commit, birleştirilebileceği daha eski bir commit olmadığı için seçilecek
       *[other] Korunan commit sayısı: { $kept } / { $total } · İlk commit, birleştirilebileceği daha eski bir commit olmadığı için seçilecek
    }

repo-failed-at = { $name }, { $time }'de başarısız oldu.
repo-last-succeeded-at = { $name } son başarısını { $time }'de gösterdi.
repo-fetch = Getir { $remote }
repo-fetch-all = Tümünü getir
repo-no-matching-fetch-recorded-in-this = Bu GitCraft oturumunda eşleşen bir fetch kaydedilmedi.
repo-create-branch = Dal oluştur
repo-rename-branch = Dal Adı Değiştir
repo-delete-branch = Dalı sil
repo-checkout = Geçiş yap
repo-set-upstream = Yukarı akışı ayarla
repo-fetch-2 = Getir
repo-pull = Çek
repo-push = Gönder
repo-merge = Birleştir
repo-abort-merge = Birleştirmeyi iptal et
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Stash Uygula
repo-create-branch-from-stash = Stash'ten Dal Oluştur
repo-discard-changes = Değişiklikleri atla
repo-delete-file = Dosyayı sil
repo-download-lfs-object = LFS nesnesi indirin
repo-restore-lfs-working-file = LFS çalışma dosyasını geri getir
repo-update-submodule-url = Alt modül URL'sini güncelleştir
repo-git-operation = Git işlemi
repo-staging = Hazırlama…
repo-staging-all-changes = Tüm değişiklikleri hazırlama…
repo-unstaging = Hazırlamayı kaldırma…
repo-unstaging-all-changes = Tüm değişiklikler kaldırılıyor…
repo-updating = Güncelleniyor…
repo-fetching = Getirme…
repo-fetching-history = Geçmişi getirme…
repo-pulling = Çekme…
repo-pushing = Gönderme…
repo-pushing-tag = Etiketi gönderme…
repo-deleting-remote-tag = Uzak etiket siliniyor…
repo-committing = Commit etme…
repo-checking-out = Kontrol etme…
repo-checking-out-remote-branch = Uzak dalı kontrol etme…
repo-merging = Birleştirme…
repo-rebasing = Rebasing…
repo-downloading-lfs-object = LFS nesnesi indiriliyor…
repo-restoring-lfs-working-file = LFS çalışma dosyasını geri yükle…
repo-stashing = Saklama…
repo-working = Çalışıyor.…
repo-the-repository-read-stopped-unexpectedly = Depo okuması beklenmedik şekilde durdu.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft sistemden dosya değişikliği olaylarını almayı durdurdu. Yenileyene kadar dışarıda yapılan değişiklikler görünmeyebilir: { $error }
repo-changes-made-outside-gitcraft-wont-show = GitCraft dışında yapılan değişiklikler, güncellemeden önce görünmeyecek: { $error }
repo-the-repository-is-no-longer-open = Depo artık açık değil.
repo-choose-what-to-do-with-your = { $target } hedefine geçmeden önce commit edilmemiş değişikliklerinize ne yapılacağını seçin.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Değişiklikleri getirin: uyumlu düzenlemeleri taşıyın ve hazırlanmış dosyaları hazırlanmış tutun.

repo-checkout-stash-and-commit =
    { "" }

    Sakla: hazırlanmış, hazırlanmamış ve izlenmeyen çalışmaları adlandırılmış bir saklama alanına kaydedin.

    Önce commit: mevcut dalday kalın ve commit panelini açın.

repo-checkout-discard-details =
    { "" }

    At: onayladıktan sonra tamamlanmamış değişiklikleri temizleyin.

repo-local-changes-block-checkout = Yerel değişiklikler kontrolü engeller
repo-switch-with-uncommitted-changes = Commit edilmemiş değişikliklerle geçiş yapılsın mı?
repo-bring-changes = Değişiklikleri getir
repo-stash-and-continue = Sakla ve devam et
repo-stash-and-switch = Sakla ve geçiş yap
repo-commit-first = Önce Commit et
repo-discard-and-switch = At ve değiştir
repo-discard-changes-and-switch = Değişiklikleri at ve değiştir?
repo-staged-unstaged-and-untracked-changes-will = Hazırlanmış, hazırlanmamış ve izlenmeyen değişiklikler { $target } kontrol edilmeden önce atılacaktır. GitCraft bir kurtarma yedeği tutar.
repo-pull-integrates-changes-from-your-configured = { " " }Pull, yapılandırılmış upstream'den değişiklikleri entegre eder ve önce yerel düzenlemelerinizi saklamanızı isteyebilir.

repo-the-remote-branch-has-commits-you =
    Uzak dalda sahip olmadığın commit'ler var. En son referansları incelemek için { $remote }'u getir.{ $pull }

    Force Push, { $branch }'i { $remote }/{ $destination }'a gönderir, gözden geçirilen uzak ucunu değiştirir. Uzak değişiklikler tekrar yaparsa Git güncellemeyi reddeder.

repo-push-rejected = Gönder reddedildi
repo-fetch-remote = Uzak Getir
repo-force-push = Zorla gönder
repo-no-remote-to-push-to = İtilecek uzaktan erişim yok
repo-this-repository-has-no-remote-to = Bu depoda gönderecek bir uzak bağlantı yok. Bir tane eklemek ister misiniz? Mevcut bir URL'yi bağlayın veya bağlı bir barındırma hesabında bir depo oluşturun.
repo-add-remote = Uzak depo ekle
repo-update-push-destination = Gönderme hedefini güncelle
repo-the-remote-or-push-destination-needs = Uzak depo veya gönderme hedefi için yeni bir inceleme gerekiyor. Uzakları getir, hedefi ve en son commit'lerini kontrol et, ardından yeni durumu incelemek için Push'u tekrar dene. Entegrasyonu engelleyen yerel düzenlemeleri geçici olarak saklamak için Pull seni yönlendirebilir.
repo-fetch-remotes = Uzak Depoları Getir
repo-remote-rejected-the-push = Uzaktan yönlendirici itişi reddetti

repo-review-the-servers-reason-and-use =
    Sunucu nedenini gözden geçirin ve izin verilen bir hedef kullanın veya tekrar denemeden önce belirtilen gereksinimi çözün.

    { $details }

repo-open-terminal = Terminali Aç
repo-local-changes-block-the-pull = Yerel değişiklikler çekmeyi engeller
repo-stash-and-pull = Sakla ve Çek
repo-ssh-found-a-different-key-than = Bu ana bilgisayar için kaydedilen anahtardan farklı bir SSH anahtarı bulundu. Sunucu yöneticisinden yeni parmak izini onaylamasını isteyin. Doğrulandıktan sonra, SSH known_hosts dosyanızdaki ana bilgisayar girdisini güncelleyin ve Git komutunu tekrar deneyin.
repo-ssh-could-not-verify-the-servers = SSH sunucu kimliğini doğrulayamadı. Beklenen parmak izini konum veya sunucu yöneticinizle kontrol edin. Git komutu terminalde tekrar deneyin ve anahtarı sadece gösterildiği parmak izi ile eşleştiği takdirde kabul edin.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH tarafından bildirilen parmak izi: { $fingerprint }

repo-ssh-host-key-changed = SSH konak anahtarı değişti
repo-ssh-host-key-needs-verification = SSH ana bilgisayar anahtarı doğrulanmalı

repo-working-in-repositories =
    { $count ->
        [one] { $count } depoda çalışma…
       *[other] { $count } depoda çalışma…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] { $count } .orig yedek dosyası kaldırıldı
       *[other] { $count } .orig yedek dosya kaldırıldı
    }

repo-squash-merge-into = { $branch }'i { $into }'ya sıkıştırılmış birleştir
repo-all = Hepsi
repo-changes = Değişiklikler
repo-behind = Arkasından.
repo-missing = Kayıp
repo-workspace = Çalışma alanı
repo-add-from-hosting-services = Konum hizmetlerinden ekle
repo-close = Kapat
repo-search-repositories = Depolarda ara
repo-clone-with = Bu ile Klonla
repo-for-newly-added-repositories = yeni eklenen depo için
repo-no-hosting-account-is-connected-connect = Hiçbir barındırma hesabı bağlı değil. Depolarını listelemek için Tercihler'de GitHub, GitLab, Bitbucket veya Azure DevOps'u bağlayın.
repo-loading-repositories = Depolama alanları yükleniyor…
repo-no-repositories = Depo yok.
repo-private = Özel

repo-add-count-repositories =
    { $count ->
        [one] { $count } depo ekle
       *[other] { $count } depo ekle
    }

repo-clone-after-adding = Eklendikten sonra klonla
repo-open-integrations = Açık Entegrasyonlar
repo-select-at-least-one-repository = En az bir depo seçiniz

repo-added-repositories-to-workspace =
    { $count ->
        [one] Çalışma alanına { $count } depo eklendi
       *[other] Çalışma alanına { $count } depo eklendi
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Bu depo zaten çalışma alanında
       *[other] Bu depolar zaten çalışma alanında
    }

repo-choose-where-to-clone-the-new = Yeni depoları klonlamak için yeri seçin
repo-this-workspace-no-longer-exists = Bu çalışma alanı artık mevcut değil.
repo-change-workspace-colour = İş alanının rengini değiştir
repo-workspace-colour = Çalışma alanı rengi
repo-colour = { $number } rengi
repo-export = İhraç Et
repo-save-this-workspace-as-a-file = Bu çalışma alanını paylaşmak veya yedeklemek için bir dosya olarak kaydet
repo-add-a-folder-a-remote-url = Bir dizin, uzak URL veya konuk depo ekle
repo-add-repositories = Depolama alanları ekle

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } çakışma
               *[other] { $count } çakışma
            }
        [changes] { $count } ile değişiklik var
        [behind] { $count } geride
       *[missing] { $count } eksik
    }

repo-read-branch-and-working-copy-status = Dal ve çalışma-kopyası durumunu tekrar oku
repo-refresh = Yenile
repo-fetch-every-cloned-repository = Her klonlanmış depoyu Getir
repo-pull-all = Tümünü Çek
repo-pull-every-cloned-repository = Her klonlanmış depoyu çek
repo-open-all = Hepsini Aç
repo-open-every-cloned-repository-in-tabs = Her klonlanmış depoyu sekmelerde aç
repo-clone-missing = Klon kayıp
repo-clone-the-missing-repositories-that-have = Kaydedilmiş uzak bir depoya sahip eksik depoları klonla
repo-this-workspace-has-no-repositories-yet = Bu çalışma alanının henüz depolama alanı yok. Lütfen bir dizin veya uzak URL ekleyin.
repo-no-repositories-to-show = Gösterilecek depo yok.
repo-no-repositories-match-this-search-or = Bu arama veya filtreye uygun depo bulunmuyor.
repo-choose-where-to-clone-the-missing = Eksik depoların klonlanacağı yeri seçin
repo-removed-the-repository-from-the-workspace = Depo çalışma alanından kaldırıldı
repo-choose-where-to-clone-the-repository = Depoyu klonlamak için yeri seçin
repo-choose-the-repository-folder = Depo dizinini seçin
repo-export-workspace = İş alanını ihraç et
repo-gitcraft-workspace = GitCraft çalışma alanı
repo-could-not-write-the-workspace = İş alanı yazılamadı: { $error }
repo-exported-the-workspace-to = İş alanını { $file }' e ihraç et
repo-choose-a-gitcraft-workspace-file = Bir GitCraft çalışma alanı dosyası seçin

repo-imported-repositories-into =
    { $count ->
        [one] { $count } depoyu { $name }'e aktardı
       *[other] { $count } depoyu { $name }'e aktardı
    }

repo-remote-url = Uzak URL
repo-local-folder = Yerel dizin
repo-add-a-local-folder-a-remote = Bir yerel klasör, daha sonra klonlamak için uzak URL veya GitCraft'ta zaten açık depoları ekleyin.
repo-browse-hosted-repositories = Barındırılan Depoları Gözat…
repo-add = Ekle
repo-enter-a-repository-url-or-path = Komut seçenekleri olmadan depo URL' si veya yolunu girin
repo-is-not-a-git-repository = { $folder } bir Git deposu değildir
repo-choose-a-folder-enter-a-remote = Bir klasör seçin, uzak bir adresi girin veya bir depo seçin
repo-choose-a-repository-to-add = Eklenecek bir depo seç
repo-no-missing-repository-has-a-saved = Bulunamayan depoların hiçbirinde kayıtlı uzak depo yok. Mevcut bir klasörü bağlamak için “Bul…” seçeneğini kullanın.
repo-every-repository-in-this-workspace-is = Bu çalışma alanındaki her depo zaten bu makinede mevcut

repo-cloning-repositories =
    { $count ->
        [one] { $count } depo klonla…
       *[other] { $count } depo klonla…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $total } depodan { $count } klonladı, ancak çalışma alanı bu sırada değişti. Klonlar: { $locations }
       *[other] { $total } depodan { $count } klonladı, ancak çalışma alanı bu sırada değişti. Klonlar: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] { $total } depodan { $count } klonlandı
       *[other] { $total } depodan { $count } klonlandı
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] { $total } depodan { $count } klonlandı. { $errors }
       *[other] { $total } depodan { $count } klonlandı. { $errors }
    }

repo-has-a-different-origin = { $folder } farklı bir kökene sahiptir ({ $remote })
repo-linked = Bağlı { $name }
repo-not-cloned = Klonlanmamıştır
repo-folder-not-found = Dizin bulunamamıştır
repo-checking = Kontrol ediliyor…

repo-double-click-to-open =
    { $remote }
    { $path }
    Açmak için çift tıkla

repo-double-click-to-open-2 =
    { $subtitle }
    Açmak için çift tıkla

repo-open-repository = Depo aç
repo-fetch-repository = Depoyu getir
repo-pull-repository = Depoyu çek
repo-open-in-file-manager = Dosya Yöneticisi'nde Aç
repo-remove-from-workspace = İş alanından sil
repo-clone-this-repository = Bu depoyu klonla
repo-clone = Klonla
repo-use-a-folder-that-already-has = Bu depoya sahip bir dizini kullan
repo-locate = Bul…
repo-unavailable = Kullanılamıyor
repo-conflicts = Çatışma
repo-clean = Temiz
repo-undo-pick = Çözümü Geri Al
repo-redo-pick = Çözümü Tekrar Yap
repo-next-unpicked = Bir Sonraki Çözülmemiş Blok
repo-search-output = Çıkışta Bul
repo-confirm-output-link = Çakışma çıktısındaki bu bağlantıyı tarayıcınızdan açın mı?
