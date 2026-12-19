repo-base-version = نسخه پایه
repo-common-ancestor = جد مشترک
repo-copy-base-version = رونوشت نسخه پایه
repo-the-base-file-is-empty = پروندۀ پایه خالی است.
repo-review-this-encoding-before-saving = بررسی این کدگذاری قبل از ذخیره
repo-some-original-bytes-could-not-be = برخی از بایت‌های اصلی قابل رمزگشایی نبودند. برای حفظ آن‌ها، کدگذاری مخزن صحیح را انتخاب کنید. تبدیل این خروجی به UTF-8 متن نمایش داده شده را ذخیره کرده و می‌تواند بایت‌های غیرقابل رمزگشایی را جایگزین کند.
repo-convert-output-to-utf-8 = خروجی را به UTF-8 تبدیل کن
repo-saved-conflict-markers-remain-to-resolve = { $file } ذخیره شد؛ نشانگرهای تضاد برای حل باقی می‌مانند
repo-save-this-file-as-utf-8 = این فایل را به عنوان UTF-8 ذخیره کنید؟
repo-the-current-encoding-cannot-preserve-all = کدگذاری فعلی نمی‌تواند تمام کاراکترها را حفظ کند. فایل اصلی بدون تغییر است. آیا آن را با علامت ترتیب بایت تبدیل به UTF-8 کنید؟
repo-save-as-utf-8 = ذخیره به عنوان UTF-8
repo-loading-conflict = بارگذاری تناقض…
repo-keep-deletion = حذف را حفظ کن
repo-keep-modified-file = نگه داشتن پروندۀ تغییریافته
repo-take-current = استفاده از نسخهٔ فعلی ({ $branch })
repo-take-incoming = استفاده از نسخهٔ ورودی ({ $branch })
repo-keep-current = حفظ نسخهٔ فعلی
repo-keep-incoming = حفظ نسخهٔ ورودی
repo-previous-conflict = تناقض قبلی
repo-next-conflict = تناقض بعدی
repo-conflict-of = تضاد { $current } از { $total }
repo-next-unresolved-file = پروندۀ حل‌نشده بعدی
repo-hide-base = مخفی کردن پایه
repo-show-base = نمایش پایه
repo-inspect-the-common-ancestor-from-gits = بررسی جد مشترک از شاخص تضاد Git
repo-no-base-added-on-both-sides = هیچ پایه · در هر دو طرف اضافه شده است
repo-no-base-version = نسخه پایه وجود ندارد
repo-base-preview-unavailable-for-binary-conflicts = پیش‌نمایش پایه برای تداخل‌های باینری در دسترس نیست

repo-files-left =
    { $count ->
        [one] { $count } فایل باقی مانده
       *[other] { $count } فایل باقی مانده
    }

repo-deleted-in-modified-in = حذف شده در { $deleted }، تغییر یافته در { $modified }.
repo-this-is-a-binary-file-so = این یک پروندۀ دودویی است ، بنابراین خطوط آن را نمی‌توان در اینجا ادغام کرد. با انتخاب گرفتن جاری یا گرفتن ورودی ، نسخه‌ای را که باید نگه داشته شود ، انتخاب کنید.
repo-this-file-has-no-conflict-markers = این پرونده هیچ نشانگر تناقض ندارد. کدام نسخه را برای نگه داشتن انتخاب کنید ، یا از فهرست پرونده‌ها نشان دهید که حل شده است.
repo-take-all = همه رو بگير
repo-no-lines-on-this-side = (هیچ خطی در این طرف نیست)
repo-take-this-line = اين خط رو بگير
repo-conflict-markers-remain = نشانگرهای تضاد باقی می‌مانند

repo-conflicts-left =
    { $count ->
        [one] { $count } تضاد باقی مانده
       *[other] { $count } تضاد باقی مانده
    }

repo-edited-by-hand = با دست ویرایش شده
repo-all-conflicts-decided = همه ی درگیری ها حل شده
repo-output = خروجی
repo-create-conflict-chunks = ایجاد تکه‌های تضاد
repo-save-output = ذخیرۀ خروجی
repo-type-in-the-output-directly = مستقیماً در خروجی تایپ کنید
repo-auto-resolve-with-ai = خودکار با هوش مصنوعی حل شود
repo-resolving = در حال حل…
repo-ask-the-ai-preferences-ai-to = از هوش مصنوعی ({ core-ai-settings }) بخواهید هر دو طرف را ادغام کند؛ نتیجه را قبل از ذخیره بررسی کنید

repo-ai-confidence =
    { $confidence ->
        [high] اطمینان بالا
        [medium] اطمینان متوسط
       *[low] اطمینان پایین
    }

repo-the-conflict-or-your-output-changed = تضاد یا خروجی شما تغییر کرد. پیشنهاد AI منسوخ شده ، اعمال نشد.
repo-the-output-was-being-saved-so = خروجی در حال ذخیره بود، بنابراین پیشنهاد هوش مصنوعی اعمال نشد. پس از اتمام ذخیره دوباره درخواست کنید.
repo-the-update-is-installing-so-the-ai = GitCraft در حال نصب یک به‌روزرسانی است، بنابراین پیشنهاد هوش مصنوعی اعمال نشد.
repo-ai-suggestion-is-in-the-output = پیشنهاد هوش مصنوعی در خروجی است - بررسی آن ، سپس ذخیره خروجی
repo-file-history = تاریخچه پرونده
repo-close-esc = بستن) Esc (
repo-apply-gits-blame-ignore-lists-including = لیست‌های نادیده گرفتن blame گیت را اعمال کنید، از جمله .git-blame-ignore-revs در صورت وجود
repo-ignore-revisions = نادیده گرفتن بازنگریها
repo-blame = بلایم
repo-history = تاریخچه
repo-could-not-load-file-history = نمی‌توان تاریخچه پرونده‌ها را بار کرد: { $error }
repo-retry = تلاش مجدد
repo-loading-history = بارگذاری تاریخچه…
repo-no-commits-touch-this-file = هیچ commitی به این پرونده دست نمی‌زند.
repo-working-folder-current = پوشۀ کاری) جاری (
repo-copied-from = از [نام منبع] کپی شده
repo-renamed-from = از [نام منبع] تغییر نام داده شده
repo-path-then = مسیر سپس: { $path }
repo-double-click-to-view-on-the = دوبار کلیک کنید تا نمودار را ببینید

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    دوبار کلیک کنید تا نمودار را ببینید

repo-load-older-history = بار کردن تاریخچه قدیمی‌تر
repo-loading-older-history = بارگذاری تاریخچه قدیمی…
repo-retry-older-history = تلاش مجدد تاریخچه قدیمی
repo-view-on-graph = نمایش در نمودار
repo-loading-blame = بارگذاری بلایم…
repo-loading-file-history = بارگذاری تاریخچه پرونده…
repo-select-a-revision-from-this-files = یک بازبینی از تاریخچه بارگذاری شده این فایل را برای مشاهده blame آن انتخاب کنید.
repo-this-commit-is-outside-the-loaded = این commit خارج از گراف بارشده یا پالایه جاری آن است. تاریخچه پرونده هنوز باز است.
repo-loading = در حال بارگذاری…
repo-this-file-exceeds-the-preview-limit = این پرونده از حد پیش‌نمایش تجاوز می‌کند. برای بررسی آن ، آن را در یک ویرایشگر خارجی باز کنید.
repo-binary-file = پروندۀ دودویی

repo-blame-line-count =
    { $count ->
        [one] { $count } خط
       *[other] { $count } خط
    }

repo-copy-file-text = رونوشت متن پرونده
repo-you = تو
repo-blame-uncommitted = کامیت نشده

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    برای دیدن نمودار کلیک کنید

repo-not-committed-yet = هنوز کامیت نشده
repo-blame-revision-actions = اقدامات بازبینی ریشه بلایم
repo-view-previous-revision = نمایش بازنگری قبلی
repo-no-previous-revision = هیچ بازنگری قبلی وجود ندارد
repo-view-originating-commit = نمایش commitهای آغازین
repo-copy-commit-sha = رونوشت commit SHA
repo-detached = { $sha } جدا شده
repo-no-remote = راه دور وجود ندارد
repo-last-fetch-failed = آخرین واکشی ناموفق بود
repo-auto-fetch-off = خودکار واکشی غیرفعال
repo-fetch-pending = واکشی در انتظار
repo-fetch-overdue = واکشی عقب‌افتاده
repo-fetched-recently = اخیراً واکشی شد
repo-local-work = درخت کاری محلی
repo-reviews = بررسی‌ها
repo-open-a-repository-to-see-its = یک مخزن را باز کنید تا تغییرات کاری، درخت‌های کاری و وضعیت fetch آن را مشاهده کنید.
repo-open-a-repository = باز کردن مخزن
repo-filter-repositories-or-branches = فیلتر مخازن یا شاخه‌ها
repo-no-open-repositories-match-this-filter = هیچ مخزن باز با این فیلتر مطابقت ندارد.
repo-open-a-git-repository = باز کردن مخزن Git
repo-merge-in-progress = ادغام در حال انجام است
repo-rebase-in-progress = ریبیس در حال انجام است
repo-cherry-pick-in-progress = چری-پیک در حال انجام است
repo-revert-in-progress = ریورت در حال انجام است
repo-git-operation-in-progress = عملیات Git در حال اجراست
repo-repository-unavailable = مخزن در دسترس نیست
repo-repository-unavailable-showing-last-known-detail = مخزن در دسترس نیست. جزئیات آخرین اطلاعات را نمایش می‌دهد.
repo-working-tree-clean = تمیز کردن درخت کاری
repo-staged-and-unstaged = آماده { $staged } · آماده‌نشده { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } درخت کاری متصل
       *[other] { $count } درخت کاری متصل
    }

repo-last-successful-fetch = آخرین واکشی موفق { $time }
repo-repository-details-pending = جزئیات مخزن در انتظار
repo-open-working-changes = باز کردن تغییرات کاری
repo-open-working-changes-for = تغییرات کاری باز برای { $repository }
repo-there-are-no-commits-to-rebase = هیچ‌گونه commit برای rebase وجود ندارد.
repo-some-selected-commits-are-no-longer = برخی از commitهای برگزیده دیگر در نمودار نیستند. دوباره آنها را برگزینید.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick یک commit ادغام شده را به صورت جداگانه برای انتخاب parent برای مقایسه با آن انتخاب می‌کند.
repo-no-commits-to-review = هیچ commit برای بازنگری وجود ندارد
repo-and-more = و { $count } تا ديگه

repo-merge-commits-excluded =
    برای ادغام کامیت‌ها به یک cherry-pick جداگانه برای انتخاب یک والد نیاز است. سایر کامیت‌های انتخاب شده را بررسی کنید؟

    از برنامه حذف شده
    { $names }

repo-review-commits =
    { $count ->
        [one] بررسی { $count } کامیت
       *[other] بررسی { $count } کامیت
    }

repo-review-selected-commits = بررسی commitهای انتخاب‌شده

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] تغییر نام این کامیت شناسه آن را تغییر می‌دهد. قبل از ذخیره پیام را بررسی کنید. می‌توانید با { app-undo } آن را بازگردانید.
        [one] تغییر نام این کامیت شناسه آن و شناسه { $newer } کامیت جدیدتر را تغییر می‌دهد. قبل از ذخیره پیام را بررسی کنید. می‌توانید با { app-undo } آن را بازگردانید.
       *[other] تغییر نام این کامیت شناسه آن و شناسه { $newer } کامیت جدیدتر را تغییر می‌دهد. قبل از ذخیره پیام را بررسی کنید. می‌توانید با { app-undo } آن را بازگردانید.
    }

repo-commit-message-first-line-is-the = پیام commit) خط اول خلاصه است (
repo-rename-commit = تغییر نام commit

repo-drop-commits-confirm =
    { $count ->
        [one] مطمئنید که می‌خواهید { $count } کامیت را حذف کنید؟
       *[other] مطمئنید که می‌خواهید { $count } کامیت را حذف کنید؟
    }

repo-pick-commits-next-to-each-other = کامیت‌های مجاور روی شاخه چک‌اوت شده را انتخاب کنید تا آن‌ها را squash کنید.
repo-pick-commits-next-to-each-other-2 = کامیت‌های مجاور را انتخاب کنید تا آن‌ها را squash کنید.
repo-there-is-no-older-commit-to = هیچ commit قدیمی برای squash کردن وجود ندارد.
repo-pick = انتخاب
repo-reword = بازنویسی
repo-squash = فشرده‌سازی (Squash)
repo-fixup = اصلاح
repo-edit = ویرایش
repo-drop = حذف
repo-interactive-cherry-pick = انتخاب چری پیک تعاملی
repo-interactive-rebase = ریبیس تعاملی

repo-cherry-picking-commits-onto =
    { $count ->
        [one] چری پیک { $count } کامیت روی { $onto }
       *[other] چری پیک { $count } کامیت روی { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] ریبیس کردن { $count } کامیت روی { $onto }
       *[other] ریبیس کردن { $count } کامیت روی { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] ریبیس کردن { $count } کامیت بر روی ابتدای تاریخچه
       *[other] ریبیس کردن { $count } کامیت بر روی ابتدای تاریخچه
    }

repo-cancel-esc = لغو (Esc)
repo-newest-at-the-top-drag-rows = جدیدترین در بالا. برای تغییر ترتیب ، سطرها را بکشید یا از Ctrl+↑↓ استفاده کنید. Squash پیامها را ترکیب می‌کند ، Fixup پیام قبلی را نگه می‌دارد ، و Edit برای تغییرات توقف می‌کند.
repo-skip-checks-that-git-allows-rewording = پرش از چک کردن‌های اجازه‌دهنده به Git برای دور زدن بازنویسی
repo-move-down-ctrl = حرکت به پایین (Ctrl+↓)
repo-move-up-ctrl = حرکت به بالا (Ctrl+↑)
repo-finish-editing-the-message-first = پایان دادن ویرایش پیام
repo-run-after-this-commit = اجرا پس از این commit
repo-optional-shell-command = فرمان پوستۀ اختیاری
repo-run = اجرای { $command }
repo-update-message = پیام را به روز کنید
repo-cancel = لغو
repo-start-cherry-pick = شروع چری پیک
repo-start-rebase = شروع ریبیس
repo-cancel-cherry-pick = لغو چری پیک
repo-cancel-rebase = لغو ریبیس
repo-reset = بازنشانی
repo-autosquash = اتو اسکوئش

repo-commits-kept =
    { $total ->
        [one] { $kept } از { $total } commit نگه داشته شد
       *[other] { $kept } از { $total } commit نگه داشته شد
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } از { $total } کامیت حفظ شد · اولین کامیت انتخاب خواهد شد زیرا هیچ کامیت قبلی برای ترکیب شدن ندارد
       *[other] { $kept } از { $total } کامیت حفظ شد · اولین کامیت انتخاب خواهد شد زیرا هیچ کامیت قبلی برای ترکیب شدن ندارد
    }

repo-failed-at = { $name } در { $time } شکست خورد.
repo-last-succeeded-at = { $name } آخرین بار در { $time } موفق بود.
repo-fetch = واکشی { $remote }
repo-fetch-all = واکشی همه
repo-no-matching-fetch-recorded-in-this = هیچ واکشی مطابق در این جلسه GitCraft ثبت نشده است.
repo-create-branch = ایجاد شاخه
repo-rename-branch = تغییر نام شاخه
repo-delete-branch = حذف شاخه
repo-checkout = تغییر شاخه
repo-set-upstream = تنظیم upstream
repo-fetch-2 = واکشی
repo-pull = دریافت و ادغام
repo-push = ارسال
repo-merge = ادغام
repo-abort-merge = لغو ادغام
repo-rebase = بازپایه‌گذاری
repo-commit = کامیت
repo-pop-stash = Stash pop
repo-apply-stash = اعمال ذخیره موقت
repo-create-branch-from-stash = ایجاد شاخه از استاش
repo-discard-changes = حذف تغییرات
repo-delete-file = حذف پرونده
repo-download-lfs-object = بارگیری شیء LFS
repo-restore-lfs-working-file = بازگرداندن پروندۀ کاری LFS
repo-update-submodule-url = به‌روزرسانی آدرس submodule
repo-git-operation = عملیات Git
repo-staging = آماده‌سازی…
repo-staging-all-changes = آماده‌سازی همه تغییرات…
repo-unstaging = آماده‌سازی نکردن…
repo-unstaging-all-changes = آماده‌سازی نکردن همه تغییرات…
repo-updating = در حال به‌روزرسانی…
repo-fetching = واکشی (Fetching)…
repo-fetching-history = واکشی تاریخچه…
repo-pulling = دریافت و ادغام…
repo-pushing = ارسال…
repo-pushing-tag = ارسال تگ…
repo-deleting-remote-tag = حذف تگ از راه دور…
repo-committing = کامیت کردن…
repo-checking-out = در حال چک‌اوت…
repo-checking-out-remote-branch = چک‌اوت شاخه راه دور…
repo-merging = در حال ادغام…
repo-rebasing = ریبیسینگ…
repo-downloading-lfs-object = بارگیری شیء LFS…
repo-restoring-lfs-working-file = بازیابی فایل کاری LFS…
repo-stashing = ذخیره موقت…
repo-working = در حال کار…
repo-the-repository-read-stopped-unexpectedly = خواندن مخزن به‌طور غیرمنتظره‌ای متوقف شد.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft دریافت رویدادهای تغییر پرونده از سیستم را متوقف کرد، بنابراین ممکن است تغییراتی که خارج از آن انجام شده تا زمانی که دوباره بارگذاری کنید، نمایش داده نشود: { $error }
repo-changes-made-outside-gitcraft-wont-show = تغییراتی که خارج از GitCraft انجام می‌شود تا زمانی که دوباره بارگذاری نکنید نمایش داده نمی‌شوند: { $error }
repo-the-repository-is-no-longer-open = مخزن دیگر باز نیست.
repo-choose-what-to-do-with-your = قبل از چک‌اوت کردن { $target }، تصمیم بگیرید با تغییرات ذخیره نشده خود چه کار کنید.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    اعمال تغییرات: ویرایش‌های سازگار را منتقل کرده و پرونده‌های آماده را آماده نگه دارید.

repo-checkout-stash-and-commit =
    { "" }

    Stash: تغییرات آماده، آماده‌نشده و ردیابی‌نشده را در یک stash نام‌گذاری شده ذخیره می‌کند.

    ابتدا کامیت کنید: روی شاخه فعلی بمانید و پنل کامیت را باز کنید.

repo-checkout-discard-details =
    { "" }

    حذف: پاک کردن تغییرات غیرتسلیم شده پس از تأیید.

repo-local-changes-block-checkout = تغییرات محلی مانع چک‌اوت می‌شوند
repo-switch-with-uncommitted-changes = جابجایی با تغییرات تکمیل نشده؟
repo-bring-changes = آوردن تغییرات
repo-stash-and-continue = ذخیره موقت و ادامه
repo-stash-and-switch = ذخیره موقت و جابجایی
repo-commit-first = اول commit کنید
repo-discard-and-switch = دور انداختن و تغییر شاخه
repo-discard-changes-and-switch = تغییرها را دور انداخته و تغییر دهید؟
repo-staged-unstaged-and-untracked-changes-will = تغییرات آماده، آماده‌نشده و ردیابی‌نشده قبل از چک‌اوت { $target } دور ریخته می‌شوند. GitCraft یک نسخه پشتیبان بازیابی نگه می‌دارد.
repo-pull-integrates-changes-from-your-configured = { " " }Pull تغییرات از upstream پیکربندی شده شما را ادغام می‌کند و ممکن است از شما بخواهد ابتدا ویرایش‌های محلی را stash کنید.

repo-the-remote-branch-has-commits-you =
    شاخه راه دور کامیت‌هایی دارد که شما ندارید. { $remote } را واکشی کنید تا آخرین مراجع را بررسی کنید.{ $pull }

    Force Push شاخه { $branch } را به { $remote }/{ $destination } ارسال می‌کند و نوک از پیش بررسی شده در راه دور را جایگزین می‌کند. Git اگر راه دور دوباره تغییر کند، به‌روزرسانی را رد می‌کند.

repo-push-rejected = ارسال رد شد
repo-fetch-remote = واکشی راه دور
repo-force-push = ارسال اجباری
repo-no-remote-to-push-to = هیچ راه دور برای ارسال وجود ندارد
repo-this-repository-has-no-remote-to = این مخزن هیچ راه دور برای پوش کردن ندارد. آیا می‌خواهید یکی اضافه کنید؟ یک آدرس URL موجود را متصل کنید یا یک مخزن در یک حساب میزبانی متصل ایجاد کنید.
repo-add-remote = افزودن مخزن راه دور
repo-update-push-destination = به‌روزرسانی مقصد ارسال
repo-the-remote-or-push-destination-needs = مقصد راه دور یا push نیاز به بازبینی جدید دارد. remotes را fetch کنید، مقصد و آخرین کامیت‌های آن را بررسی کنید، سپس Push را برای بازبینی وضعیت جدید تکرار کنید. Pull می‌تواند شما را در صورت مسدود شدن ادغام، راهنمایی کند تا ویرایش‌های محلی را به طور موقت stash کنید.
repo-fetch-remotes = واکشی راه دورها
repo-remote-rejected-the-push = راه دور ارسال را رد کرد

repo-review-the-servers-reason-and-use =
    دلیل سرور را بررسی کنید و از مقصد مجازی استفاده کنید یا نیازمندی‌های ذکر شده را قبل از تلاش مجدد حل کنید.

    { $details }

repo-open-terminal = باز کردن پایانه
repo-local-changes-block-the-pull = تغییرات محلی مانع دریافت و ادغام می‌شوند
repo-stash-and-pull = ذخیره موقت و دریافت و ادغام
repo-ssh-found-a-different-key-than = SSH یک کلید متفاوت از آنچه برای این میزبان ذخیره شده پیدا کرد. از مدیر کارساز بخواهید اثر انگشت جدید را تأیید کند. هنگامی که تأیید شد، مدخل میزبان را در پرونده‌ی known_hosts SSH خود به روز کنید و فرمان Git را دوباره امتحان کنید.
repo-ssh-could-not-verify-the-servers = SSH نتوانست هویت سرور را تأیید کند. اثر انگشت مورد انتظار را با میزبان یا مدیر سرور خود بررسی کنید. دستور Git را در ترمینال تکرار کنید و فقط در صورتی کلید را بپذیرید که اثر انگشت نمایش داده شده با آن مطابقت داشته باشد.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    اثر انگشت گزارش شده توسط SSH: { $fingerprint }

repo-ssh-host-key-changed = کلید میزبان SSH تغییر کرد
repo-ssh-host-key-needs-verification = کلید میزبان SSH نیاز به تأیید دارد

repo-working-in-repositories =
    { $count ->
        [one] کار در { $count } مخزن…
       *[other] کار در { $count } مخزن…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] حذف { $count } فایل پشتیبان .orig
       *[other] { $count } فایل پشتیبان .orig حذف شد
    }

repo-squash-merge-into = { $branch } رو با { $into } ادغام کن
repo-all = همه
repo-changes = تغییرات
repo-behind = پشت سر
repo-missing = مفقود
repo-workspace = فضای کاری
repo-add-from-hosting-services = افزودن از خدمات میزبان
repo-close = بستن
repo-search-repositories = جستجوی مخزن‌ها
repo-clone-with = کلون کردن با
repo-for-newly-added-repositories = برای مخزنهای جدیداً اضافه‌شده
repo-no-hosting-account-is-connected-connect = هیچ حساب میزبانی متصل نشده است. GitHub، GitLab، Bitbucket یا Azure DevOps را در ترجیحات برای فهرست کردن مخزن‌های آن متصل کنید.
repo-loading-repositories = بارگذاری مخازن…
repo-no-repositories = هیچ مخزنی وجود ندارد.
repo-private = خصوصی

repo-add-count-repositories =
    { $count ->
        [one] افزودن { $count } مخزن
       *[other] افزودن { $count } مخزن
    }

repo-clone-after-adding = کلون کردن پس از افزودن
repo-open-integrations = یکپارچه‌سازی باز
repo-select-at-least-one-repository = حداقل یک مخزن را انتخاب کنید

repo-added-repositories-to-workspace =
    { $count ->
        [one] { $count } مخزن به فضای کاری اضافه شد
       *[other] { $count } مخزن به فضای کاری اضافه شد
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] این مخزن از قبل در فضای کاری است
       *[other] این مخازن از قبل در فضای کاری هستند
    }

repo-choose-where-to-clone-the-new = انتخاب کنید مخازن جدید را کجا کلون کنید
repo-this-workspace-no-longer-exists = این فضای کاری دیگر وجود ندارد.
repo-change-workspace-colour = تغییر رنگ فضای کار
repo-workspace-colour = رنگ فضای کاری
repo-colour = رنگ { $number }
repo-export = صادرات
repo-save-this-workspace-as-a-file = این فضای کاری را به عنوان یک فایل برای اشتراک‌گذاری یا پشتیبان‌گیری ذخیره کنید
repo-add-a-folder-a-remote-url = یک پوشه، یک URL راه دور یا یک مخزن میزبانی شده اضافه کنید
repo-add-repositories = افزودن مخازن

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } تضاد
               *[other] { $count } تضاد
            }
        [changes] { $count } با تغییرات
        [behind] { $count } عقب‌تر
       *[missing] { $count } مفقود
    }

repo-read-branch-and-working-copy-status = وضعیت شاخه و کپی کاری را دوباره بخوانید
repo-refresh = تازه‌سازی
repo-fetch-every-cloned-repository = واکشی هر مخزن کپی شده
repo-pull-all = دریافت و ادغام همه
repo-pull-every-cloned-repository = دریافت و ادغام هر مخزن کپی شده
repo-open-all = باز کردن همه
repo-open-every-cloned-repository-in-tabs = تمام مخازن کپی شده را در تب‌ها باز کنید
repo-clone-missing = کلون کردن مفقود
repo-clone-the-missing-repositories-that-have = مخازن گمشده با یک ریموت ذخیره شده را کلون کنید
repo-this-workspace-has-no-repositories-yet = این فضای کاری هنوز مخزنی ندارد. یک پوشه یا یک آدرس ریموت اضافه کنید.
repo-no-repositories-to-show = هیچ مخزن برای نمایش وجود ندارد.
repo-no-repositories-match-this-search-or = هیچ مخزنی با این جستجو یا فیلتر مطابقت ندارد.
repo-choose-where-to-clone-the-missing = انتخاب کنید مخازن گمشده را کجا کلون کنید
repo-removed-the-repository-from-the-workspace = مخزن را از فضای کاری حذف کردید
repo-choose-where-to-clone-the-repository = انتخاب کنید مخزن را کجا کلون کنید
repo-choose-the-repository-folder = انتخاب پوشۀ مخزن
repo-export-workspace = صادرات فضای کار
repo-gitcraft-workspace = فضای کاری GitCraft
repo-could-not-write-the-workspace = نتوانستیم فضای کاری را بنویسیم: { $error }
repo-exported-the-workspace-to = فضای کاری به { $file } صادر شد
repo-choose-a-gitcraft-workspace-file = انتخاب یک پروندۀ فضای کاری GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] { $count } مخزن را در { $name } وارد کرد.
       *[other] { $count } مخزن را در { $name } وارد کرد.
    }

repo-remote-url = آدرس ریموت (Remote URL)
repo-local-folder = پوشۀ محلی
repo-add-a-local-folder-a-remote = یک پوشه محلی، یک آدرس ریموت برای کلون کردن بعداً، یا مخازن باز شده در GitCraft را اضافه کنید.
repo-browse-hosted-repositories = مرور مخزنهای میزبان…
repo-add = افزودن
repo-enter-a-repository-url-or-path = یک آدرس یا مسیر مخزن را وارد کنید، بدون گزینه‌های دستور
repo-is-not-a-git-repository = { $folder } یک مخزن Git نیست
repo-choose-a-folder-enter-a-remote = یک پوشه را انتخاب کنید، یک ریموت را وارد کنید، یا یک مخزن را انتخاب کنید
repo-choose-a-repository-to-add = انتخاب مخزنی برای افزودن
repo-no-missing-repository-has-a-saved = هیچ مخزن گمشده‌ای با یک ریموت ذخیره شده ندارد. از Locate… برای لینک کردن یک پوشه موجود استفاده کنید.
repo-every-repository-in-this-workspace-is = هر مخزنی در این فضای کاری روی این دستگاه است

repo-cloning-repositories =
    { $count ->
        [one] کلون کردن { $count } مخزن…
       *[other] کلون کردن { $count } مخزن…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] { $count } از { $total } مخزن را کلون کرد، اما فضای کاری در این مدت تغییر کرد. کلون‌ها: { $locations }
       *[other] { $count } از { $total } مخزن را کلون کرد، اما فضای کاری در این مدت تغییر کرد. کلون‌ها: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] { $count } از { $total } مخزن را کلون کرد
       *[other] { $count } از { $total } مخزن کپی شد
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] { $count } از { $total } مخزن کپی شد. { $errors }
       *[other] { $count } از { $total } مخزن کپی شد. { $errors }
    }

repo-has-a-different-origin = { $folder } دارای منشأ متفاوتی است ({ $remote })
repo-linked = مرتبط { $name }
repo-not-cloned = کلون نشده
repo-folder-not-found = پوشه پیدا نشد
repo-checking = بررسی…

repo-double-click-to-open =
    { $remote }
    { $path }
    برای باز کردن دوبار کلیک کنید

repo-double-click-to-open-2 =
    { $subtitle }
    برای باز کردن دوبار کلیک کنید

repo-open-repository = باز کردن مخزن
repo-fetch-repository = واکشی مخزن
repo-pull-repository = دریافت و ادغام مخزن
repo-open-in-file-manager = باز کردن در مدیر پرونده
repo-remove-from-workspace = حذف از فضای کار
repo-clone-this-repository = کلون کردن این مخزن
repo-clone = شبیه‌سازی
repo-use-a-folder-that-already-has = استفاده از پوشه‌ای که این مخزن را از قبل دارد
repo-locate = مکان‌یابی…
repo-unavailable = در دسترس نیست
repo-conflicts = تضادها
repo-clean = بدون تغییر
repo-undo-pick = لغو راه‌حل
repo-redo-pick = تکرار راه‌حل
repo-next-unpicked = بلوک حل نشده بعدی
repo-search-output = پیدا کردن در خروجی
repo-confirm-output-link = باز کردن این پیوند از خروجی تناقض در مرورگرتان؟
