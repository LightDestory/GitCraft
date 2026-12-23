panels-ai-notes = یادداشت‌های هوش مصنوعی ({ $count })
panels-local-branches = شاخه‌های محلی
panels-remotes = مخزن‌های راه دور
panels-worktrees = درخت‌های کاری
panels-stashes = تغییرات موقت
panels-patches = وصله‌ها
panels-pull-requests = درخواست‌های ادغام
panels-issues = مسائل
panels-teams-and-conflict-prevention = تیم‌ها و پیشگیری از درگیری‌ها
panels-tags = برچسب‌ها
panels-submodules = زیرماژول‌ها
panels-sidebar-sections = بخشهای نوار جانبی
panels-choose-which-sections-appear-and-set = انتخاب قسمتهایی که ظاهر می‌شوند و تنظیم ترتیب آن‌ها. هشدارهای فعال می‌توانند یک بخش را برگردانند.

panels-move-section =
    { $direction ->
        [up] { $section } رو ببر بالا
       *[down] { $section } رو ببر پایین
    }

panels-reset-to-default = بازگرداندن به پیش‌فرض
panels-done = انجام شد
panels-collapse-panel-ctrl-j = جمع کردن پنل (Ctrl+J)
panels-agents = عامل
panels-list = فهرست
panels-loading = در حال بارگذاری…
panels-viewing = مشاهده
panels-customize-sidebar-sections = سفارشی‌سازی بخشهای نوار جانبی
panels-filter-ctrl-alt-f = پالایۀ & جدید‌ (Ctrl + Alt + f)
panels-clean-up-local-branches = مرتب‌سازی شاخه‌های محلی
panels-local-heading = محلی
panels-add-a-remote = افزودن دور
panels-remote-heading = راه دور
panels-fetch = واکشی { $remote }
panels-remote-details-for = جزئيات دورافتاده براي { $remote }
panels-open-remote = باز کردن راه دور: { $remote }
panels-hide-all-remote-branches = پنهان کردن تمام شاخه‌های { $remote }
panels-show-all-remote-branches = نمایش تمام شاخه‌های { $remote }
panels-remove = حذف { $remote }
panels-add-a-new-worktree = افزودن یک درخت کاری جدید
panels-worktrees-heading = درخت‌های کاری
panels-main-worktree = درخت کاری main
panels-open-worktree = باز کردن درخت کاری
panels-lock-worktree = قفل کردن درخت کاری
panels-unlock-worktree = باز کردن قفل درخت کاری
panels-remove-worktree = حذف درخت کاری
panels-remove-worktree-and-delete-branch = حذف درخت کاری و حذف شاخه…
panels-gitflow-settings = تنظیمات Gitflow
panels-start-feature = شروع ویژگی
panels-start-hotfix = آغاز Hotfix
panels-start-release = شروع انتشار

panels-right-click-to-finish-gitflow =
    { $kind ->
        [feature] راست کلیک کنید تا این ویژگی را تمام کنید
        [release] راست کلیک کنید تا این نسخه را تمام کنید
       *[hotfix] راست کلیک کنید تا این حوتفیکس را تمام کنید
    }

panels-finish = اتمام { $branch }
panels-stop-tracking = توقف ردیابی { $pattern }
panels-another-user = کاربر دیگر
panels-you = تو
panels-locked-by = { $owner } قفل شده
panels-unlock = باز کردن قفل { $file }
panels-force-unlock = باز کردن اجباری قفل
panels-force-unlock-2 = باز کردن اجباری قفل
panels-force-unlock-this-file = قفل اجباری این فایل؟
panels-remove-the-git-lfs-lock-on = قفل Git LFS روی { $file } را حذف کنید؟
panels-could-not-verify-git-lfs-locks = نتوانستیم قفل‌های Git LFS را تأیید کنیم.
panels-no-patterns-tracked-yet-right-click = هنوز هیچ الگویی ردیابی نشده است. برای ردیابی نوع پروندۀ با LFS ، بر روی پروندۀ راست کلیک کنید.
panels-stashes-heading = تغییرات موقت
panels-patches-heading = وصله‌ها
panels-save-uncommitted-changes-as-a-patch = ذخیره تغییرات تکمیل نشده به صورت پچ…
panels-apply-a-patch-file = اعمال فایل وصله…
panels-share-a-private-patch = به اشتراک‌گذاری یک پچ خصوصی…
panels-teams-heading = تیم‌ها
panels-checking-for-conflicts = بررسی برای تضادها…
panels-conflict-prevention-is-off-for-this = جلوگیری از تداخل برای این مخزن خاموش است.
panels-merge-target = ادغام هدف { $target }
panels-last-checked = آخرین بررسی { $time }
panels-no-conflicts-in-the-committed-changes = هیچ تداخلی در تغییرات کامیت شده وجود ندارد.
panels-potential-conflicts-in-committed-changes-pick = تضادهای بالقوه در تغییرات تحویل‌شده. یک پروندۀ مقایسه‌کننده را برگزینید.
panels-compare = مقایسه
panels-compare-with = مقایسه { $file } با { $target }
panels-compare-2 = مقایسه { $file }
panels-tags-heading = برچسب‌ها
panels-add-submodule = افزودن زیرماژول
panels-submodules-heading = زیرماژول‌ها
panels-this-submodule-is-in-sync-with = این زیرمخزن با مخزن شما همگام است.
panels-this-submodule-is-out-of-sync = این زیرمخزن با مخزن شما همگام نیست.
panels-your-submodule-directory-has-not-been = دایرکتوری زیرمخزن شما مقداردهی اولیه نشده است.
panels-this-submodule-has-a-conflict = این زیرماژول در تضاد است.
panels-inspect-submodule = بازرسی زیرماژول
panels-open-submodule = باز کردن زیرماژول: { $path }
panels-initialize = مقداردهی اولیه { $path }
panels-update = به‌روزرسانی { $path }
panels-delete-this-submodule = حذف این زیرماژول
panels-remove-2 = برداشتن
panels-remove-local-changes-must-be-committed = { $path } را حذف کنید؟ تغییرات محلی باید ابتدا کامیت، ذخیره موقت یا پشتیبان‌گیری شوند.
panels-remove-this-submodule = حذف این زیرماژول؟
panels-upstream-gone = upstream از بین رفت
panels-hide-in-the-graph = مخفی کردن در گراف
panels-show-in-the-graph = نمایش در نمودار
panels-the-upstream-branch-no-longer-exists = شاخهٔ بالادستی { $upstream } دیگر به‌صورت محلی وجود ندارد. با گزینهٔ prune واکشی کنید یا شاخهٔ بالادستی تازه‌ای تعیین کنید.
panels-checked-out = چک‌اوت شده
panels-double-click-to-open-its-worktree = دابل کلیک برای باز کردن درخت کاری آن
panels-double-click-to-check-out-and = دابل کلیک کنید تا شاخه محلی را بررسی کرده و در صورت عقب بودن، فست فوروارد کنید.
panels-double-click-to-checkout = دابل کلیک برای چک‌اوت

panels-hide-all =
    { $what ->
        [local] پنهان کردن تمام شاخه‌های محلی
        [remote] مخازن راه دور را مخفی کن
       *[tag] پنهان کردن همه تگ‌ها
    }

panels-show-all =
    { $what ->
        [local] نمایش تمام شاخه‌های محلی
        [remote] نمایش تمام مخازن راه دور
       *[tag] نمایش همه تگ‌ها
    }

panels-local = محلی
panels-remote = راه دور
panels-pull-requests-2 = درخواست‌های ادغام
panels-teams = تیم‌ها
panels-expand-panel-ctrl-j = باز کردن پنل (Ctrl+J)
panels-focus-section = تمرکز بر روی بخش { $section }
panels-restore-sidebar-sections = بازگرداندن بخشهای نوار کناری
panels-no-matching-files = هیچ پرونده تطابقی وجود ندارد.
panels-this-folder-is-empty = این پوشه خالی است.
panels-loading-files = در حال بارگذاری فایل‌ها…
panels-all-changes = همه تغییرات
panels-tracked-changes-only = فقط تغییرات ردیابی‌شده
panels-keep-staged-changes = حفظ تغییرات آماده‌شده
panels-untracked-files-only = فقط پرونده‌های ردیابی‌نشده
panels-include-staged-unstaged-and-untracked-files = فایل‌های آماده، آماده‌نشده و ردیابی‌نشده را شامل شود.
panels-new-untracked-files-stay-in-the = فایل‌های ردیابی‌نشده جدید در پوشه کاری باقی می‌مانند.
panels-stash-changes-and-new-files-while = تغییرات و فایل‌های جدید را ذخیره موقت کنید در حالی که تغییرات آماده را در جای خود نگه می‌دارید.
panels-leave-tracked-edits-and-the-index = ویرایش‌های ردیابی شده و ایندکس را در جای خود نگه دارید.

panels-a-file-with-staged-and-unstaged =
    { "" }
    فایلی که دارای تغییرات آماده و آماده‌نشده است در هر دو شمارش ظاهر می‌شود.

panels-discard-summary =
    { $count ->
        [one] { $count } فایل تحت تأثیر
       *[other] { $count } فایل تحت تأثیر
    }

    آماده  { $staged }
    آماده‌نشده  { $unstaged }
    ردیابی‌نشده  { $untracked }{ $overlap }

    برای بازیابی فایل‌ها از Undo یا پشتیبان‌گیری دور انداخته در Actions استفاده کنید.

panels-resolve-the-files-to-keep-the = حل پرونده‌ها برای نگه داشتن تغییرات اعمال شده مجدداً.
panels-stash-pop-stopped-on-conflicts = پاپ استاش در صورت تداخل متوقف شد
panels-stash-apply-stopped-on-conflicts = اعمال استاش در صورت تداخل متوقف شد
panels-resolve-the-files-on-the-new = حل پرونده ها در شاخه جدید.
panels-stash-branch-stopped-on-conflicts = شاخه استاش در صورت تداخل متوقف شد
panels-pull-completed-with-autostash-conflicts = Pull با تداخل‌های autostash تکمیل شد
panels-the-upstream-changes-are-on-the = تغییرات بالادست در شاخه هستند. تغییرات محلی که Git دوباره اعمال کرد را حل کنید.
panels-other-conflicts-remain = تداخلات دیگر باقی مانده‌اند
panels-stash-conflicts-resolved = تداخلات استاش حل شدند

panels-recovery-summary =
    { $scope ->
        [stash] مسیرهای ذخیره موقت · { $unresolved } حل نشده · { $staged } آماده · { $unstaged } آماده‌نشده
       *[conflict] مسیرهای تداخل · { $unresolved } حل نشده · { $staged } آماده · { $unstaged } آماده‌نشده
    }

panels-retained-stash = استاش حفظ شده · { $sha }· { $message }
panels-check-stashes-for-the-copy-git = Stashes را برای کپی‌ای که Git پس از تداخل ذخیره کرده است بررسی کنید.
panels-the-original-stash-is-absent-from = Stash اصلی از لیست Stash فعلی حذف شده است.

panels-review-resolved-stash-paths =
    { $count ->
        [one] قبل از کامیت یا حذف استاش، { $count } مسیر حل شده و هرگونه تغییر اعمال شده دیگر را بررسی کنید.
       *[other] قبل از کامیت یا حذف استاش، { $count } مسیر حل شده و هرگونه تغییرات اعمال شده دیگر را بررسی کنید.
    }

panels-review-stash = بررسی استاش
panels-dismiss = رد کردن
panels-partially-staged = تا حدی آماده
panels-partially-staged-2 = { $path } (تا حدی آماده)

panels-partially-staged-this-file-has-staged =
    { "" }
    جزئی آماده شده · این فایل دارای تغییرات آماده شده و آماده‌نشده است.

panels-collapse-all = جمع کردن همه
panels-expand-all = گسترش همه

panels-file-changes-in-working-directory =
    { $count ->
        [one] { $count } فایل تغییر در دایرکتوری کاری
       *[other] { $count } فایل تغییر در دایرکتوری کاری
    }

panels-view-changes = نمایش تغییرات
panels-back-to-history = برگرد به تاریخچه
panels-move-to-bottom = به پایین منتقل کردن
panels-move-to-right = حرکت به راست
panels-recompose-with-ai = بازسازی با هوش مصنوعی
panels-sorted-by-path-click-to-sort = مرتب‌شده بر اساس مسیر) برای مرتب‌سازی بر اساس وضعیت کلیک کنید (
panels-sorted-by-status-click-to-sort = مرتب‌شده بر اساس وضعیت) برای مرتب‌سازی بر اساس مسیر کلیک کنید (
panels-path = مسیر
panels-tree = درخت
panels-resolve-the-conflicts-or-abort-the = حل تضادها یا لغو عملیات قبل از دور انداختن تغییرات.
panels-checking-discard = بررسی تغییرات برای دور انداختن…
panels-review-discard = رد کردن بازبینی
panels-discard-all = حذف همۀ
panels-discard-all-changes = همه تغییرات را دور بیاندازم؟
panels-cannot-preview-discard = نمی‌توان پیش‌نمایش را حذف کرد
panels-check-again = دوباره بررسی کنید
panels-close = بستن
panels-pulled-branch = شاخه دریافت شده
panels-stashed-local-changes = تغییرات محلی استاش شده
panels-current-changes = تغییرات جاری
panels-stashed-changes = تغییرات ذخیره‌شدهٔ موقت
panels-discard-all-changes-2 = نادیده گرفتن همهٔ تغییرات

panels-file-changes-on-branch =
    { $count ->
        [one] { $count } تغییر فایل در
       *[other] { $count } تغییر فایل در
    }

panels-compose-commits-with-ai = نوشتن commit با AI
panels-conflicts-in-progress = تداخلات در حال انجام

panels-file-conflicts-were-found =
    { $count ->
        [one] تداخل در یک فایل یافت شد
       *[other] { $count } تداخل فایل یافت شد
    }

panels-conflicted-files = فایل‌های دارای تداخل ({ $count })
panels-mark-all-resolved = نشان‌دار کردن همۀ حل‌شده‌ها
panels-current = جاری
panels-incoming = ورودی
panels-take-current = استفاده از نسخهٔ فعلی ({ $branch })
panels-take-incoming = استفاده از نسخهٔ ورودی ({ $branch })
panels-open-in-the-merge-tool = باز کردن در ابزار ادغام
panels-mark-resolved = علامت‌گذاری به عنوان حل شده
panels-filter-changed-files = پالایۀ پرونده‌های تغییریافته
panels-clear = پاک کردن
panels-files-shown-of-total = { $label } ({ $shown } از { $total })
panels-unstaged-files = پرونده‌های آماده‌نشده
panels-stage-all-including-hidden = تمام تغییرات، از جمله فایل‌های پنهان شده توسط فیلتر را آماده کنید
panels-stage-all = آماده‌سازی همه
panels-stage-all-changes = آماده‌سازی همه
panels-no-unstaged-changes = تغییر آماده‌نشده‌ای وجود ندارد
panels-no-unstaged-files-match-the-filter = هیچ فایل آماده‌نشده‌ای با فیلتر مطابقت ندارد
panels-working-directory-clean = پوشهٔ کاری تمیز است
panels-stage-file = آماده‌سازی پرونده
panels-staged-files = پرونده‌های آماده
panels-unstage-all-including-hidden = تمام تغییرات، از جمله فایل‌های پنهان شده توسط فیلتر را آماده‌نشده کنید
panels-unstage-all = لغو آماده‌سازی همه
panels-unstage-all-changes = لغو آماده‌سازی همه
panels-unstage-file = لغو آماده‌سازی پرونده
panels-no-staged-files-match-the-filter = هیچ پرونده آماده‌ای با فیلتر مطابقت ندارد
panels-commit = کامیت
panels-patch = پچ
panels-stash = ذخیرهٔ موقت
panels-amend-previous-commit-option = تغییر commit قبلی
panels-generate-a-commit-message-with-ai = ایجاد یک پیام commit با AI
panels-review-ai-context = بازبینی متن AI…
panels-could-not-generate-a-commit-message = نتوانست پیام commit را تولید کند. { $error }
panels-copy-error = خطای رونوشت
panels-ai-settings = تنظیمات AI
panels-share-your-uncommitted-changes-as-a = تغییرات تکمیل نشده خود را به صورت فایل .patch به اشتراک بگذارید، بدون ارسال شاخه. فایل‌های ردیابی نشده باید ابتدا آماده شوند. هر کسی می‌تواند آن را با GitCraft یا git apply اعمال کند.
panels-stash-title = عنوان ذخیره موقت
panels-name-the-stash-with-ai = نامگذاری ذخیره موقت با هوش مصنوعی
panels-commit-options = گزینه‌های کامیت
panels-compose-with-ai = ترکیب با هوش مصنوعی
panels-split-your-changes-into-focused-commits = تقسیم تغییرات شما به commitهای متمرکز با هوش مصنوعی
panels-explain-the-working-changes-with-ai = توضیح تغییرات کار با هوش مصنوعی
panels-unavailable = در دسترس نیست
panels-git-default-key = کلید پیش‌فرض Git
panels-off = خاموش
panels-author = نویسنده · { $author }
panels-this-amend-keeps-as-the-author = با این اصلاح، { $author } همچنان نویسنده می‌ماند.
panels-signing = امضا · { $signing }

panels-effective-git-signing-configuration-for-this =
    پیکربندی امضای Git مؤثر برای این درخت کاری
    { $signing }

panels-reading-git-identity = خواندن هویت Git…
panels-push-after-committing = ارسال پس از کامیت
panels-co-authors = نویسندگان همکار:
panels-adds-a-co-authored-by-line = برای هر نفر یک سطر Co-authored-by اضافه می‌کند (افراد را با ویرگول جدا کنید)
panels-name-email = نام <email>، …
panels-skip-git-hooks = رد کردن هوک‌های گیت
panels-add-a-signed-off-by-trailer = افزودن سطر Signed-off-by با هویت Git شما
panels-sign-off-dco = افزودن تأییدیهٔ منشأ (DCO, Signed-off-by)
panels-amend-message-only = ویرایش فقط پیام
panels-staged-unstaged-stay = { $staged } آماده شده · { $unstaged } آماده‌نشده باقی می‌مانند
panels-commit-includes-the-staged-changes-unstaged = کامیت شامل تغییرات آماده شده است. ویرایش‌های آماده‌نشده و فایل‌های ردیابی نشده در پوشه کاری باقی می‌مانند.
panels-scope = دامنه
panels-waiting-for-git = منتظر Git
panels-no-tracked-changes-for-a-patch = تغییرات دنبال‌شده برای یک پچ وجود ندارد
panels-save-patch = ذخیره پچ
panels-no-changes-in-this-scope = هیچ تغییری در این محدوده

panels-stash-changes-to-files =
    { $count ->
        [one] ذخیره تغییرات در { $count } فایل
       *[other] ذخیره تغییرات در { $count } فایل
    }

panels-resolve-conflicts-to-commit =
    { $count ->
        [one] حل { $count } تضاد برای کامیت
       *[other] حل { $count } تضاد برای کامیت
    }

panels-commit-and-merge = commit و ادغام
panels-no-changes-to-commit = تغییراتی برای کامیت وجود ندارد
panels-stage-files-to-commit = آماده‌سازی فایل‌ها برای کامیت
panels-type-a-message-to-commit = پیامی را برای commit تایپ کنید
panels-amend-previous-commit = تغییر commit قبلی
panels-amend-previous-commit-and-push = تغییر commit و push قبلی

panels-commit-changes-to-files =
    { $count ->
        [one] کامیت تغییرات در { $count } فایل
       *[other] کامیت تغییرات در { $count } فایل
    }

panels-commit-changes-to-files-and-push =
    { $count ->
        [one] کامیت تغییرات در { $count } فایل و ارسال
       *[other] کامیت تغییرات در { $count } فایل و ارسال
    }

panels-wait-for-the-running-commit-to = منتظر بمان تا commit در حال اجرا قبل از commit دوباره به پایان برسد.
panels-resolve-and-stage-every-conflicted-file = قبل از کامیت، هر فایل درگیر را حل کرده و آماده کنید.
panels-amend-a-published-commit = تغییر یک commit منتشر شده؟
panels-this-commit-is-already-on-its = این commit از قبل در شاخۀ بالادستی خود قرار دارد. تغییر آن شناسه آن را تغییر می‌دهد و ممکن است نیاز به یک فشار اجباری داشته باشد.
panels-amend-commit = اصلاح کامیت
panels-filter-visible-files = پالایش پرونده‌های قابل دیدن
panels-retry-folder-load = تلاش مجدد بارگذاری پوشه
panels-submodule-at = زیرماژول در { $commit }
panels-this-path-contains-bytes-outside-utf = این مسیر حاوی بایت‌هایی خارج از UTF-8 است و نمی‌توان آن را باز کرد.
panels-loading-commit = در حال بارگذاری کامیت…
panels-commit-label = کامیت:
panels-copy-commit-sha = رونوشت commit sha
panels-close-esc = بستن) Esc (
panels-explain-this-commit-with-ai = این commit را با AI توضیح دهید
panels-verified-signature = امضای تأییدشده
panels-bad-signature = امضای نامناسب
panels-valid-signature-unknown-trust = امضای معتبر، اعتماد ناشناخته
panels-expired-signature = امضای منقضی شده
panels-signature-key-expired = کلید امضا به پایان رسید
panels-signature-key-revoked = کلید امضا لغو شد
panels-signature-could-not-be-checked = امضای قابل بررسی نیست
panels-authored-date = نویسنده { $date }
panels-based-on = بر اساس
panels-parent = والد
panels-more-parents = +{ $count } مورد دیگر
panels-compare-with-2 = مقایسه با
panels-parent-2 = والد { $number } · { $sha }
panels-delete-reviewed-stash = حذف ذخیره موقت بررسی شده
panels-delete-the-saved-copy-after-reviewing = حذف رونوشت ذخیره‌شده پس از بازبینی پرونده‌های آن
panels-resolve-the-conflicts-first = ابتدا تضادها را حل کنید
panels-modified-count = { $count } تغییر یافته
panels-added-count = + { $count } اضافه شده
panels-deleted-count = − { $count } حذف شده
panels-files = پرونده‌ها
panels-include-unchanged-files = نمایش فایل‌های بدون تغییر
panels-browse-every-file-in-this-commit = مرور همه فایل‌های این کامیت، از جمله فایل‌هایی که تغییر نداده است
panels-loading-files-2 = در حال بارگذاری فایل‌ها…
panels-no-file-changes-to-show = هیچ تغییر پرونده برای نمایش وجود ندارد.
panels-the-stash-or-conflict-state-changed = وضعیت stash یا تداخل تغییر کرده است. قبل از حذف دوباره بررسی کنید.
panels-delete-the-saved-stash-after-reviewing = پس از بررسی فایل‌های اعمال شده مجدد، stash ذخیره شده { $sha } ({ $message }) را حذف کنید؟
panels-delete-reviewed-stash-2 = ذخیره موقت بررسی شده را حذف کنید؟
panels-delete-stash = حذف Stash
panels-resolve-the-current-conflicts-before-deleting = تداخل‌های فعلی را قبل از حذف stash ذخیره شده حل کنید.
panels-compare-with-upstream = مقایسه با upstream
panels-viewing-diff-between-a-commit-and = نمایش تفاوت بین یک commit و WIP
panels-combined-changes = تغییرات ترکیبی
panels-viewing-diff-between-2-commits = مشاهده تفاوت بین 2 کامیت
panels-close-comparison-esc = مقایسهٔ بسته (Esc)
panels-from = از
panels-to = دو
panels-working-directory = فهرست راهنمای کاری
panels-copy = کپي { $sha }
panels-the-upstream-is-a-local-branch = upstream یک شاخه محلی است.
panels-comparison-uses-a-snapshot-of-fetch = مقایسه از یک اسنپ‌شات از { $remote } استفاده می‌کند. وضعیت واکشی هنگام درخواست: { $status }
panels-swap-endpoints = جابجایی نقاط پایانی

panels-files-changed =
    { $count ->
        [one] { $count } فایل تغییر کرده
       *[other] { $count } فایل تغییر کرده
    }

panels-clear-selection-esc = پاک کردن گزینش) Esc (
panels-selected-commit-actions = اقدامات کامیت انتخاب شده
panels-interactive-rebase = ریبیس تعاملی

panels-drop-commits =
    { $count ->
        [one] حذف { $count } کامیت
       *[other] حذف { $count } کامیت
    }

panels-commits-selected =
    { $count ->
        [one] { $count } کامیت انتخاب شده
       *[other] { $count } کامیت انتخاب شده
    }

panels-select-consecutive-commits-to-see-their = برای دیدن تغییرات ترکیبی، commitهای متوالی را انتخاب کنید.
panels-commit-summary = خلاصۀ commit
panels-description = توصیف
panels-no-spelling-suggestions = هیچ پیشنهاد هجایی
