core-git-the-branch-commit-or-push-destination = شاخه، commit یا مقصد push در حین بررسی دور تغییر کرد.
core-git-force-push-requires-a-local-branch = force push نیاز به یک شاخه محلی دارد.
core-git-the-current-branch-is-no-longer = شاخه فعلی دیگر در دسترس نیست.
core-git-set-a-single-push-destination-for = قبل از اجبار کردن یک پوشش مقصد واحد برای این شاخه تنظیم کنید.
core-git-this-push-mapping-requires-an-explicit = این نگاشت پوش برای فُرس پوش اجبار نیاز به مقصد مشخصی قبل از فُرس پوش دارد.
core-git-the-push-destination-could-not-be = مقصد پوشش قابل حل نبود.
core-git-force-push-requires-a-branch-destination = فُرس پوش اجبار به یک مقصد شاخه نیاز دارد.
core-git-force-push-requires-one-explicitly-reviewed = Push force نیازمند یک URL push است که به طور صریح بررسی شده باشد.

core-git-enter-a-name =
    { $kind ->
        [branch] نام شاخه را وارد کنید.
       *[tag] نام تگ را وارد کنید.
    }

core-git-unknown-git-reference-type = نوع مرجع Git ناشناخته.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] یک نام شاخه معتبر وارد کنید. Git خطوط شروع و برخی کاراکترها را رزرو می‌کند.
       *[tag] یک نام تگ معتبر وارد کنید. Git خط تیره ابتدایی و برخی کاراکترها را رزرو می‌کند.
    }

core-git-no-local-changes-to-save = هیچ تغییر محلی برای ذخیره وجود ندارد
core-git-there-are-no-changes-to-discard = هیچ تغییری برای دور انداختن وجود ندارد.
core-git-resolve-the-conflicts-in-working-changes = تداخلات را در تغییرات کاری حل کنید. ذخیرهٔ موقت حفظ شد.
core-git-pulled-successfully-but-reapplying-your-local = با موفقیت کشیده شد ، اما بازنشانی تغییرات محلی شما باعث بروز تناقض شد.
core-git-checkout-and-restore-stashed-changes = { $to } را چک‌اوت کرده و تغییرات ذخیره شده را بازیابی کنید.
core-git-undo-checkout = رفتن به { $to }
core-git-create-branch = شاخه { $name } ایجاد کنید
core-git-delete-branch = شاخه { $name } را حذف کنید
core-git-undo-rename-branch = تغییر نام { $from } به { $to }
core-git-create-tag = تگ { $name } ایجاد کنید
core-git-undo-reset = بازنشانی
core-git-delete-tag = تگ { $name } را حذف کنید
core-git-discard-changes = حذف تغییرات
core-git-undo-history-exceeds-the-storage-limit = بازگشت به تاریخچه از حد ذخیره‌سازی تجاوز می‌کند.
core-git-undo-history-is-not-a-regular-file = بازگشت به تاریخچه یک فایل معمولی نیست.
core-git-invalid-undo-storage-path = مسیر ذخیره‌سازی undo نامعتبر.
core-git-operation-branch = شاخه
core-git-operation-checkout = تغییر شاخه
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = کامیت
core-git-operation-configuration = پیکربندی
core-git-operation-fetch = واکشی
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = بازرسی
core-git-operation-merge = ادغام
core-git-operation-other = دیگر
core-git-operation-patch = پچ
core-git-operation-pull = دریافت و ادغام
core-git-operation-push = ارسال
core-git-operation-rebase = بازپایه‌گذاری
core-git-operation-remote = راه دور
core-git-operation-repository-setup = راه‌اندازی مخزن
core-git-operation-revert = ریورت
core-git-operation-stage = آماده‌سازی
core-git-operation-stash = ذخیرهٔ موقت
core-git-operation-submodule = زیرماژول
core-git-operation-tag = برچسب
core-git-operation-undo = واگرد
core-git-operation-working-changes = تغییرات کاری
core-git-operation-worktree = درخت کاری
core-git-save-undo-history = ذخیره تاریخچه undo
core-git-cancelled = لغو شد
core-git-finish-or-abort-the-current-merge = ادغام، ریبیس یا پخش فعلی را تمام یا لغو کنید قبل از ذخیرهٔ موقت. وضعیت تداخل آن حفظ شد.
core-git-choose-how-to-handle-your-uncommitted = نحوه مدیریت تغییرات ذخیره نشده خود را قبل از چک‌اوت انتخاب کنید.

core-git-could-not-save-local-changes-in =
    نتوانست تغییرات محلی را در ذخیرهٔ موقت ذخیره کند.

    { $message }

core-git-could-not-verify-the-stash-git = نتوانست ذخیرهٔ موقت گیت ایجاد شده را تأیید کند. قبل از تغییر شاخه، ذخیره‌ها را بررسی کنید.
core-git-your-local-changes-are-saved-in = تغییرات محلی شما در ذخیرهٔ موقت { $name } ذخیره شده‌اند.
core-git-is-no-longer-available-refresh-the = { $ref_name } دیگر در دسترس نیست. مخزن را به‌روزرسانی کرده و دوباره تلاش کنید.
core-git-squashed-review-and-commit-the-staged = { $ref_name } را اسکوش کنید؛ تغییرات آماده شده را بررسی و کامیت کنید.
core-git-merged = ادغام شده { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = هدف چک‌اوت در دسترس نیست. مخزن را به‌روزرسانی کرده و دوباره تلاش کنید.
core-git-already-checked-out = { $target } از قبل چک شده
core-git-changes-before-checking-out = تغييرات قبل از خروج { $target }
core-git-checked-out = چک‌اوت { $target }

core-git-local-changes-block-this-checkout =
    تغییرات محلی این چک‌اوت را مسدود می‌کند.

    { $message }

core-git-that-remote-branch-is-no-longer = آن شاخه راه دور دیگر در دسترس نیست. مخزن را به‌روزرسانی کرده و دوباره تلاش کنید.
core-git-local-branch-does-not-track-create = شاخه محلی '{ $local }' شاخه '{ $remote_branch }' را دنبال نمی‌کند. یک شاخه محلی با نام متفاوت از کامیت از راه دور انتخاب شده ایجاد کنید، یا قبل از چک‌اوت آن، upstream آن را به صراحت تغییر دهید.
core-git-changes-before-checking-out-2 = تغييرات قبل از خروج { $remote_branch }
core-git-the-local-branch-changed-during-checkout = شاخه محلی در حین چک‌اوت تغییر کرده است. به‌روزرسانی کرده و دوباره تلاش کنید.

core-git-the-local-branch-is-checked-out =
    { $error }

    شاخه محلی { $local } چک‌اوت شد.

core-git-the-local-branch-changed-during-the = شاخه محلی در حین fast-forward تغییر کرده است. به‌روزرسانی کرده و وضعیت فعلی آن را بررسی کنید.
core-git-checked-out-and-fast-forwarded-it = { $local } چک‌اوت شد و با fast-forward به { $remote_branch } منتقل شد
core-git-fast-forwarded-to = { $local } به { $remote_branch } فست فوروارد شد
core-git-undo-fast-forward = سرعت جلو { $branch }
core-git-checked-out-2 = چک‌اوت { $local }
core-git-is-already-up-to-date-with = { $local } با { $remote_branch } به‌روز است.
core-git-is-ahead-of = { $local } جلوتر از { $remote_branch }هست
core-git-has-diverged-from-merge-or-rebase = { $local } از { $remote_branch } جدا شده است. برای ترکیب آن‌ها، ادغام یا ریبیس کنید.
core-git-checked-out-3 = { $local } چک‌اوت شد. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } در حین checkout از { $remote_branch } تغییر کرد، بنابراین { $local } به آن لینک نشده است. دوباره checkout کنید تا لینک شود.
core-git-could-not-be-linked-to = { $message } { $local } نتوانست به { $remote_branch } وصل شود: { $detail }
core-git-linked-to = { $local } به { $remote_branch } لینک شد. { $message }
core-git-choose-a-parent-of-this-merge = یک والد از این کامیت (1–{ $count }) را انتخاب کنید.
core-git-cherry-picked-commit = کامیت Cherry-pick شده
core-git-reverted-commit = کامیت بازگشتی
core-git-the-selected-stash-no-longer-exists = ذخیرهٔ موقت انتخاب شده دیگر وجود ندارد. لیست ذخیره‌ها را به‌روزرسانی کرده و دوباره امتحان کنید.
core-git-staged = آماده
core-git-unstaged = آماده‌نشده
core-git-staged-all-changes = تمام تغییرات را آماده کنید
core-git-unstaged-all-changes = تمام تغییرات را آماده‌نشده کنید
core-git-the-file-has-no-containing-folder = فایل هیچ پوشه‌ای ندارد.
core-git-only-regular-files-inside-the-current = تنها پرونده های عادی درون دایرکتوری کاری جاری می توانند حذف شوند.
core-git-this-file-is-no-longer-in = این پرونده دیگر در تغییرات فعال نیست. قبل از حذف آن ، آن را بازیابی کنید.
core-git-could-not-delete = نتوانست { $file } را حذف کند: { $error }
core-git-deleted-from-the-working-directory = { $file } از دایرکتوری کاری حذف شد.
core-git-the-working-changes-no-longer-match = تغییرات کار دیگر با این پیش‌نمایش تطابق ندارند. قبل از دور انداختن ، دوباره بررسی کنید.
core-git-restored-discarded-changes = بازگرداندن تغییرات دور انداخته شده
core-git-resolve-and-stage-every-conflicted-file = قبل از کامیت کردن، هر فایل درگیر را حل کرده و آماده کنید. Commit All به‌طور خودکار تداخل‌ها را حل نمی‌کند.
core-git-type-a-commit-summary-first = ابتدا خلاصۀ commit را تایپ کنید
core-git-amend-commit = اصلاح کامیت
core-git-undo-commit = کامیت
core-git-amended-previous-commit = کامیت قبلی را اصلاح کردید
core-git-committed = کامیت شد
core-git-the-pull-request-has-an-invalid = درخواست pull یک commit منبع نامعتبر دارد.
core-git-the-pull-request-changed-during-checkout = درخواست ادغام در حین چک‌اوت تغییر کرده است. آن را به‌روزرسانی کرده و دوباره امتحان کنید.
core-git-checked-out-the-pull-requests-source = commit منبع درخواست کشش بررسی شد

core-git-created-branch-but-could-not-check =
    شاخه { $name } را ایجاد کردم، اما نتوانستم آن را چک کنم.

    { $message }

core-git-created-and-checked-out = ساخته و چک شده { $name }
core-git-created-branch = شاخه اي ساخته شده { $name }
core-git-the-local-branch-is-protected-or = شاخه محلی محافظت شده یا دیگر با commit ادغام شده تطابق ندارد.
core-git-deleted = حذف { $name }
core-git-the-remote-branch-is-no-longer = شاخه راه دور دیگر پیکربندی نشده است.
core-git-the-remote-branch-name-is-invalid = نام شاخۀ دور نامعتبر است.
core-git-deleted-2 = { $remote_branch } حذف شد
core-git-the-branchs-upstream-changed-refresh-and = upstream شاخه تغییر کرده است. به‌روزرسانی کرده و دوباره تلاش کنید.
core-git-the-branchs-upstream-configuration-has-several = پیکربندی بالادستی شاخه چندین مدخل دارد. قبل از حذف شاخه دور، آن را اصلاح کنید.
core-git-the-branchs-upstream-isnt-a-remote = شاخه یا upstream آن یک شاخه از راه دور نیست.
core-git-pushes-to-several-or-no-addresses = { $remote } به چندین آدرس یا هیچ آدرسی پوش می‌کند. { $remote_branch } را به صورت جداگانه حذف کنید.
core-git-could-not-check-s-default-branch = نتوانست شاخه پیش‌فرض { $remote } را چک کند، بنابراین هیچ چیز حذف نشد.: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } شاخه‌ای پیش‌فرض گزارش نمی‌کند، بنابراین هیچ چیز حذف نشد. { $remote_branch } را جداگانه حذف کنید.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } شاخهٔ پیش‌فرض مخزن راه دور است. فقط { $name } را حذف کنید یا ابتدا شاخهٔ پیش‌فرض را در سرویس میزبانی تغییر دهید.
core-git-deleted-locally-could-not-delete = { $name } محلی حذف شد. نتوانست { $remote_branch } حذف شود.: { $message }
core-git-deleted-and = حذف شده { $name } و { $remote_branch }
core-git-renamed-to = { $old } به { $new } تغییر نام داده شد
core-git-created-tag = تگ { $name } ایجاد شد
core-git-deleted-tag = تگ { $name } حذف شد
core-git-choose-a-valid-tag-name = لطفاً ، یک نام برچسب معتبر را انتخاب کنید.
core-git-the-selected-remote-no-longer-exists = ریموت انتخاب شده دیگر وجود ندارد.
core-git-local-tag-no-longer-exists = تگ محلی { $name } دیگر وجود ندارد.

core-git-pushed-tag =
    { $action ->
        [delete] تگ { $name } از { $remote } حذف شد
       *[push] تگ { $name } را به { $remote } پوش کردید
    }

core-git-fetched-all-remotes = تمام ریموت‌ها را واکشی کردید
core-git-check-out-a-local-branch-before = قبل از رفتن يه شعبه محلي رو چک کن
core-git-set-an-upstream-branch-before-pulling = تنظیم یک شاخه پیش از کشیدن.
core-git-pulled-fast-forward-only = کشیده شده) فقط پیش‌روی سریع (
core-git-pulled-rebase = دریافت شد (ری base)
core-git-pulled = کشیده شد
core-git-pull-local-branch = pull (شاخه محلی)
core-git-review-the-branch-and-destination-again = قبل از انجام push اجباری، شاخه و مقصد را دوباره بررسی کنید.
core-git-the-branch-commit-push-destination-or = شاخه، کامیت، مقصد push یا نوک راه دور پس از تأیید تغییر کرده است. push را دوباره بررسی کنید.
core-git-pushed-the-reviewed-commit = کامیت بازبینی شده را ارسال کرد
core-git-push-is-not-available-when-in = push در حالت detached HEAD در دسترس نیست
core-git-this-repository-has-no-remote-to = این مخزن هیچ راه دور برای push کردن ندارد. ابتدا یکی اضافه کنید.
core-git-pushed-2 = { $branch } را ارسال کرد
core-git-force-pushed = { $name } را اجباراً ارسال کرد
core-git-local-branch-no-longer-exists = شاخه محلی { $branch } دیگر وجود ندارد.
core-git-choose-a-server-remote-for-this = قبل از فشار دادن ، یک کارساز دور را برای این شاخه انتخاب کنید.
core-git-the-branch-upstream-must-point-to = upstream شاخه باید به یک شاخه راه دور اشاره کند.
core-git-the-branch-no-longer-exists = این شاخه دیگر وجود ندارد.
core-git-the-branchs-upstream-changed-during-the = شاخه upstream در حین fetch تغییر کرد. دوباره تلاش کنید.
core-git-the-branch-or-its-upstream-no = شاخه یا upstream آن دیگر وجود ندارد.
core-git-is-up-to-date-with = { $branch } با { $ref_name } به‌روز است
core-git-stashed-changes = تغییرات ذخیره‌شدهٔ موقت
core-git-finish-or-abort-the-current-git = عملیات Git فعلی را قبل از ذخیره موقت یک بخش (hunk) تکمیل یا لغو کنید.
core-git-stashed-the-selected-changes = تغییرات انتخاب شده را ذخیره کرد موقت
core-git-popped-stash = ذخیره موقت را بازیابی کرد
core-git-applied-stash = ذخیره موقت را اعمال کرد
core-git-created-from-stash = { $name } را از ذخیره موقت ایجاد کرد
core-git-resolve-the-unmerged-files-before-deleting = پیش از حذف stash، تعارض‌های فایل‌های ادغام‌نشده را برطرف کنید.
core-git-deleted-stash = ذخیره موقت را حذف کرد
core-git-choose-a-soft-mixed-or-hard = یک بازنشانی نرم، مخلوط یا سخت را انتخاب کنید.
core-git-reset-branch = شاخه را بازنشانی کرد
core-git-rebase-onto = روی { $ref_name } ری base کرد
core-git-rebased-onto = روی { $ref_name } ری base کرد
core-git-the-git-operation-changed-review-the = عملیات Git تغییر کرد. قبل از لغو وضعیت جاری را بررسی کنید.
core-git-merge-aborted = ادغام لغو شد
core-git-unsupported-recovery-command = دستور بازیابی پشتیبانی نمی‌شود.
core-git-git-operation-updated = عملیات Git به‌روزرسانی شد
core-git-rebase-aborted = ری base لغو شد
core-git-rebase-paused-amend-or-split-the = Rebase متوقف شد. کامیت را اصلاح یا تقسیم کنید، سپس Continue Rebase را انتخاب کنید.
core-git-undo-rebase = بازپایه‌گذاری
core-git-rebase-continued = ری base ادامه یافت
core-git-skipped-commit = کامیت را رد کرد
core-git-remote-refs-changed = مرجعهای دور تغییر کردند
core-git-reset-the-current-bisect-before-starting = قبل از شروع یک دوبخش دیگر ، دوبخش جاری را بازنشانی کنید.
core-git-no-bisect-is-in-progress = هیچ bisect در حال اجرا نیست.
core-git-finish-the-current-git-operation-and = پایان عملیات Git جاری و commit یا stash تغییرات ردیابی شده اول.
core-git-choose-a-commit-for-this-bisect = برای این مرحله از دوبخش یک commit انتخاب کنید.
core-git-git-could-not-resolve-the-selected = Git نتوانست commit انتخاب شده را حل کند.
core-git-choose-a-known-good-ancestor-of = یک اجداد خوب شناخته شده از commit بد را انتخاب کنید.
core-git-the-first-bad-commit-is-known = اولین commit نامناسب شناخته شده است. این دوبخش را برای پایان بازنشانی کنید.
core-git-unknown-bisect-action = عمل bisect ناشناخته.
core-git-bisect-reset = بیسکت بازنشانی شد
core-git-bisect-updated = bisect به‌روز شد
core-git-repository-maintenance-completed = نگهداری مخزن تکمیل شد
core-git-commit-graph-updated = نمودار commit به‌روزرسانی شد
core-git-choose-a-supported-maintenance-task = یک وظیفه نگهداری پشتیبانی شده را انتخاب کنید.
core-git-choose-an-existing-remote = انتخاب یک دوربین از راه دور موجود.
core-git-this-fetch-option-is-no-longer = این گزینه fetch برای ریموت انتخاب شده دیگر در دسترس نیست.
core-git-fetched-repository-history = تاریخچه مخزن بازیابی‌شده
core-git-fetched = { $remote }: { $changes } را واکشی کرد

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } شاخه به‌روز شد
               *[other] { $count } شاخه به‌روز شد
            }
        [added]
            { $count ->
                [one] { $count } شاخه اضافه شد
               *[other] { $count } شاخه اضافه شد
            }
       *[deleted]
            { $count ->
                [one] { $count } شاخه حذف شد
               *[other] { $count } شاخه حذف شد
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote } واکشی شد: شاخه‌های ریموت از قبل به‌روز هستند
core-git-fetched-2 = { $remote } را واکشی کرد
core-git-remote-updated = به‌روزرسانی از راه دور
core-git-removed-remote = حذف راه دور { $name }
core-git-worktree-created-at = درخت کاری در { $path } ایجاد شد
core-git-worktree-locked = درخت کاری قفل شده است
core-git-worktree-unlocked = درخت کاری باز شد
core-git-submodule-added = زیرماژول اضافه شد
core-git-submodules-updated = زیرماژول‌ها به‌روز شدند
core-git-updated-the-submodule-url = آدرس زیرماژول به‌روز شد
core-git-the-submodule-has-local-work-commit = زیرمجموعه دارای کار محلی است. قبل از حذف آن، کامیت کنید، ذخیره موقت کنید یا پشتیبان‌گیری کنید.
core-git-the-submodule-folder-contains-local-files = پوشه submodule شامل فایل‌های محلی است. قبل از حذف آن، آن‌ها را پشتیبان‌گیری کنید.
core-git-removed-submodule = زیرماژول { $path } حذف شد
core-git-its-upstream-changed = { $branch } (پیش‌نویس آن تغییر کرد)

core-git-deleted-branches =
    { $count ->
        [one] { $count } شاخه حذف شد
       *[other] { $count } شاخه حذف شد
    }

core-git-could-not-delete-2 = نتوانست حذف شود: { $failed }
core-git-opening-in-the-diff-tool = باز کردن { $file } در ابزار diff
core-git-opening-in-the-merge-tool = باز کردن { $file } در ابزار ادغام
core-git-the-branch-changed-while-recompose-was = شاخه در حین باز بودن Recompose تغییر کرد. تغییرات را دوباره بررسی کنید.
core-git-the-staged-files-changed-while-recompose = پرونده‌های آماده در حین باز بودن Recompose تغییر کرده‌اند. تغییرات را دوباره بررسی کنید.
core-git-the-proposed-commits-no-longer-cover = کامیت‌های پیشنهادی دیگر پوشش فایل‌های مورد نیاز برای بازسازی را ندارند.
core-git-partially-composed-commits = commitهای تا حدودی ساخته شده
core-git-commit-of-completed-commits-remain-and = commit { $number } از { $total }: { $message } commitهای تکمیل شده باقی می‌مانند و می‌توانند لغو شوند.
core-git-the-recomposed-tree-differs-from-the = درخت بازسازی شده با درخت اصلی متفاوت است

core-git-composed-commits =
    { $count ->
        [one] { $count } کامیت ترکیب شده
       *[other] { $count } کامیت ترکیب شده
    }

core-git-created-commits =
    { $count ->
        [one] { $count } کامیت ایجاد شد
       *[other] { $count } کامیت ایجاد شد
    }

core-git-stash-the-selected-rename-by-itself = تغییر نام انتخاب شده را به صورت خودکار ذخیره کن (stash)
core-git-discard-the-selected-rename-by-itself = حذف نام‌گذاری برگزیده به خودی خود.
core-git-stashed-rename-to = تغییر نام را به { $destination } ذخیره کن (stash)
core-git-stashed-1-file = 1 فایل ذخیره شد (stash)
core-git-cannot-stash-changes-one-of-the = نمی‌توان تغییرات را ذخیره موقت کرد - یکی از فایل‌ها هیچ تغییری برای ذخیره موقت ندارد.

core-git-stashed-files =
    { $count ->
        [one] { $count } فایل ذخیره شد (stash)
       *[other] { $count } فایل ذخیره شد (stash)
    }

core-git-commit-or-unstage-your-staged-changes = تغییرات آماده شده خود را کامیت یا آماده‌نشده کنید قبل از اعمال یک فایل ذخیره شده موقت.
core-git-stash-or-commit-the-current-changes = تغییرات فعلی را در { $path } ذخیره موقت یا کامیت کنید قبل از اعمال نسخه ذخیره شده موقت آن.
core-git-took-from-the-stash = { $path } را از ذخیره (stash) بردار
core-git-that-change-could-not-be-found = آن تغییر در کامیت یافت نشد.
core-git-could-not-revert-the-hunk-has = نتوانستیم بخش (hunk) را بازگردانیم: { $error } ({ $file } از آن کامیت تغییر کرده است)
core-git-revert-hunk-in = بخش (hunk) را در { $file } بازگردان (revert) کن
core-git-reverted-the-change-in-it-is = تغییر در { $file } بازگردانده شد؛ اکنون یک تغییر آماده‌نشده است
core-git-the-hunk-could-not-be-reverted = اين يه جور يه کاري بود که نمي تونستم انجام بدم چون { $file } از اون موقع تغيير کرده: { $error }
core-git-patch-applied = پچ اعمال شد
core-git-git-lfs-enabled-for-this-repository = Git LFS برای این مخزن فعال شده است
core-git-lfs-now-tracks = LFS اکنون { $pattern } را دنبال می‌کند
core-git-lfs-no-longer-tracks = LFS ديگه رديابي نميکنه { $pattern }
core-git-lfs-files-downloaded = پرونده‌های بارگیری‌شده LFS
core-git-download-lfs-object = بارگیری شیء LFS
core-git-lfs-object-downloaded-to-the-local = شیء LFS به نهانگاه محلی بارگیری شدName
core-git-restore-lfs-file = بازگرداندن پروندۀ LFS
core-git-restored-the-lfs-working-file = فایل کاری LFS بازیابی شد
core-git-cache-cleanup-requires-a-remote-that = پاکسازی کش نیازمند ریموتی است که از تأیید دسته‌ای Git LFS پشتیبانی کند.
core-git-the-lfs-cache-changed-preview-cleanup = نهانگاه LFS تغییر کرد. قبل از پاک‌کردن دوباره پیش‌نمایش پاک‌سازی.
core-git-git-lfs-cache-cleaned-up = کش Git LFS پاکسازی شد
core-git-locked = قفل شده { $path }
core-git-unlocked = { $path } باز شد
core-git-added-to-gitignore = اضافه کردن { $pattern } به .gitignore
core-git-sparse-checkout-updated = چک‌اوت پراکنده (Sparse checkout) به‌روز شد
core-git-sparse-checkout-turned-off = چک‌اوت پراکنده خاموش شد
core-git-gitflow-has-been-initialized = Gitflow مقداردهی اولیه شد

core-git-started =
    { $kind ->
        [feature] شروع ویژگی '{ $name }'
        [release] شروع انتشار '{ $name }'
       *[hotfix] شروع وصله فوری '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = پس از بازبینی، یک شاخه یا تگ تغییر کرد. دوباره پیش‌نمایش پایان Gitflow را باز کنید.

core-git-finished =
    { $kind ->
        [feature] پایان ویژگی '{ $name }'
        [release] پایان انتشار '{ $name }'
       *[hotfix] پایان وصله فوری '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = یک کامیت در شاخه چک‌اوت شده را برای اصلاح انتخاب کنید.
core-git-finish-the-current-git-operation-before = پایان عملیات Git جاری قبل از ایجاد یک commit fixup.
core-git-fixup-commit = کامیت اصلاحی (fixup commit)
core-git-created-fixup-commit-from-staged-changes = کامیت اصلاحی از تغییرات آماده شده ایجاد شد.
core-git-the-branch-tip-or-base-changed = شاخه، تیپ یا پایه پس از آماده‌سازی این برنامه تغییر کرده است. برنامه‌ریز را دوباره باز کرده و تاریخچه فعلی را بررسی کنید.
core-git-interactive-rebase = ریبیس تعاملی (interactive rebase)
core-git-rebase-complete = ریبیس کامل شد
core-git-the-rebase-paused-check-conflicts-or = Rebase متوقف شد. تداخلات یا لاگ فعالیت Git را بررسی کنید، سپس ادامه دهید، رد شوید یا Rebase را لغو کنید.
core-git-the-cherry-pick-target-changed-review = هدف cherry-pick تغییر کرده است. کامیت‌های انتخاب شده را دوباره بررسی کنید.
core-git-interactive-cherry-pick = چری پیک تعاملی (interactive cherry pick)
core-git-cherry-pick-complete = Cherry pick تکمیل شد
core-git-choose-the-files-to-restore = پرونده‌های مورد بازگردانی را انتخاب کنید.
core-git-none-of-these-files-exist-in = هیچ‌کدام از این پرونده‌ها در این commit وجود ندارند.
core-git-the-changes-were-kept-in-stashes = تغییرات در Stashes ذخیره شدند. نتوانستیم نسخه پشتیبان بازیابی را ذخیره کنیم.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] { $count } فایل از { $commit } بازیابی شد
       *[other] { $count } فایل از { $commit } بازیابی شد
    }

core-git-choose-current-or-incoming-conflict-contents = انتخاب محتوای تناقض جاری یا ورودی.
core-git-is-no-longer-an-unresolved-file = { $path } دیگر یک فایل حل نشده نیست. ابتدا تغییرات آن را به‌روزرسانی کنید.
core-git-could-not-back-up = نتوانست پشتیبان‌گیری از { $path } انجام شود: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    نتوانستیم { $path } را بازیابی کنیم: { $error }. محتویات اصلی در { $recovery } حفظ شده‌اند

core-git-took-current = گرفته شده فعلی
core-git-took-incoming = گرفته شده ورودی
core-git-marked-resolved = علامت‌گذاری شده حل شده
core-git-marked-conflicted = تداخل علامت‌گذاری شد
core-git-conflict-content-cannot-be-decoded = محتوای تداخل شامل بایت‌های غیرقابل رمزگشایی است. کدگذاری مخزن آن را انتخاب کنید یا خروجی بررسی شده را به صراحت به UTF-8 تبدیل کنید.
core-git-saved-and-resolved = ذخیره و حل شده { $file }
core-git-the-branch-or-target-no-longer = شاخه یا هدف دیگر وجود ندارد. مخزن را بازیابی کرده و دوباره سعی کنید.
core-git-fast-forwarded-to-2 = { $ref_name } به { $target } فست فوروارد شد
core-git-open-the-worktree-that-has-checked = درخت کاری را که { $ref_name } روی آن چک‌اوت شده است قبل از fast-forward کردن باز کنید.
core-git-cannot-be-fast-forwarded-to = { $ref_name } قابل fast-forward به { $target } نیست.
core-git-upstream-removed = بالا جریان حذف شد
core-git-now-tracks = { $branch } الان رد { $upstream } رو دنبال ميکنه
core-git-stash-message-updated = پیام stash به‌روز شد
core-git-remote-added = ریموت اضافه شد

core-git-undo-discard =
    { $what ->
        [lines] خطوط در { $file } را دور بریز
       *[hunk] بخش (hunk) در { $file } را دور بریز
    }

core-git-select-commits-to-cherry-pick = انتخاب commits به cherry-pick.
core-git-this-selection-includes-a-merge-commit = این انتخاب شامل یک commit ادغام است. آن را به صورت جداگانه cherry-pick کنید تا والد اصلی آن را انتخاب کنید.

core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } کامیت Cherry pick شد
       *[other] { $count } کامیت Cherry pick شد
    }

core-git-auto-fetch-timed-out-fetch-manually = واکشی خودکار زمان‌بندی شده است. برای تلاش مجدد، دستی واکشی کنید.
core-git-auto-fetch-failed-fetch-manually-for = واکشی خودکار ناموفق بود. برای اطلاعات بیشتر، دستی واکشی کنید.
core-git-removed-stale-worktree-registration = ثبت worktree منسوخ حذف شد.
core-git-this-worktree-is-no-longer-stale = این درخت کاری دیگر منسوخ یا لینک Git آن تغییر کرده است. مجدداً به‌روزرسانی کرده و حذف را بررسی کنید.
core-git-worktree-removed = Worktree حذف شد.
core-git-this-worktree-or-its-branch-changed = این درخت کاری یا شاخه آن تغییر کرده است. مجدداً به‌روزرسانی کرده و حذف را بررسی کنید.
core-git-the-branchs-upstream-changed-refresh-and-2 = upstream شاخه تغییر کرده است. به‌روزرسانی کرده و حذف را دوباره بررسی کنید.
core-git-could-not-delete-3 = { $message } نمی‌تواند { $branch } را حذف کند: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } شاخه { $branch } را به صورت محلی حذف کرد. نتوانستیم شاخه راه دور را حذف کنیم.: { $detail }
core-git-deleted-4 = { $message } شاخهٔ { $branch } حذف شد.
core-git-unresolved-changes-still-need-attention-in = { $operation }. تغییرات حل نشده همچنان نیاز به توجه در تغییرات کاری دارند.
core-git-working-tree-is-clean = { $operation }. درخت کاری تمیز است.
core-git-review-working-changes-staged-and-unstaged = { $operation }. تغییرات کاری را بررسی کنید. { $staged_count } مورد آماده و { $unstaged_count } مورد آماده‌نشده باقی مانده است.
core-git-refresh-working-changes-to-verify-what = { $operation }. تغییرات کاری را به‌روزرسانی کنید تا آنچه باقی مانده را تأیید کنید.
core-git-stash-git-saved-the-local-tracked = Stash · Git تغییرات ردیابی شده محلی را به طور موقت ذخیره کرد.
core-git-pull-integration-stopped-on-conflicts = Pull · به دلیل تداخل، ادغام متوقف شد.
core-git-pull-the-command-stopped-see-the = Pull · دستور متوقف شد. خروجی Git زیر را ببینید.
core-git-pull-the-branch-tip-stayed-the = Pull · نوک شاخه بدون تغییر باقی ماند.
core-git-pull-updated-the-checked-out-branch = Pull · شاخه چک‌اوت شده به‌روز شد.
core-git-reapply-git-hit-conflicts-and-kept = Reapply · Git به تضادها برخورد کرد و یک کپی را در Stashes نگه داشت.
core-git-reapply-git-hit-conflicts-look-in = اعمال مجدد · Git با تداخل مواجه شد. برای نسخه باقی‌مانده در Stashes جستجو کنید.
core-git-reapply-git-restored-the-local-changes = Reapply · Git تغییرات محلی را بازیابی کرد.
core-git-reapply-git-did-not-report-a = Reapply · گیت بازگردانی تکمیل‌شده‌ای گزارش نکرد.
core-git-pull = دریافت و ادغام· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = تغییرات آماده خود را قبل از بازیابی این تغییر نام‌گذاری شده Stashed commit یا unstage کنید.
core-git-resolve-the-existing-conflicts-before-restoring = قبل از بازیابی استاش دیگر، تداخل‌های موجود را حل کنید.
core-git-the-stash-list-changed-select-the = لیست استاش تغییر کرده است. قبل از بازیابی دوباره آن را انتخاب کنید.
core-git-git-could-not-restore-the-original = { $success }. گیت نتوانست وضعیت استیجینگ اصلی را بازیابی کند.
core-git-cannot-discard-changes-while-is-in = نمی‌توان تغییرات را حذف کرد در حالی که "{ $path }" در حال استفاده است. برنامه را با آن ببندید، سپس دوباره تلاش کنید.

core-git-git-saved-a-backup-in-stashes =
    Git یک پشتیبان را در Stashes قبل از شکست پاک‌سازی ذخیره کرد. ممکن است برخی از تغییرات قبلاً حذف شده باشند.
    { $message }

core-git-discarded-changes-a-backup-is-available = تغییرات حذف شدند. یک نسخه پشتیبان در Actions موجود است.
core-git-discarded-changes-the-backup-was-kept = تغییرات حذف شدند. نسخه پشتیبان در Stashes نگه داشته شد.
core-git-return-to-the-original-branch-and = قبل از لغو یا تکرار این عمل به شاخه اصلی برگردید و commit کنید؛ مخزن تغییر کرده‌است.
core-git-this-branch-or-its-settings-changed = این شاخه یا تنظیمات آن پس از Undo تغییر کرده است؛ از حذف آن امتناع می‌شود.
core-git-the-deleted-branch-or-its-settings = شاخه یا تنظیمات حذف شده به صورت خارجی بازسازی شده‌اند. از بازنویسی آن‌ها امتناع می‌شود.
core-git-the-renamed-branch-moved-or-no = شاخه با نام جدید منتقل شده یا دیگر وجود ندارد.
core-git-this-branch-has-changed-since-the = این شاخه از زمان ثبت عمل تغییر کرده است؛ از حذف commitهای جدید خود امتناع می‌کند.
core-git-return-to-the-created-branch-before = به شاخه اي که قبل از برگشت به حالت اول خلق شده برگرد
core-git-return-to-the-original-checkout-before = قبل از بازگرداندن ایجاد شاخه به چک‌آوت اصلی برگردید.
core-git-return-to-the-branch-and-commit = به شاخه و کامیت بازگردید که این ریست قبل از لغو یا انجام مجدد آن انجام شده بود.
core-git-stash-or-commit-your-changes-before = تغییرات خود را قبل از لغو یا انجام مجدد یک hard reset، استاش یا commit کنید.
core-git-the-working-tree-changed-after-undo = درخت کاری پس از Undo تغییر کرده است. به جای انجام مجدد این کار، فایل‌های مورد نظر را دوباره حذف کنید.
core-git-check-out-another-branch-before-undoing = قبل از لغو یا بازگرداندن این حرکت سریع به جلو، شاخه دیگری را چک کنید.
core-git-the-branch-moved-after-this-fast = شاخه پس از این fast-forward جابجا شد؛ از لغو یا انجام مجدد آن خودداری کنید.
core-git-the-checkout-stash-is-no-longer = ذخیرهٔ چک‌اوت استاش دیگر در Stashes نیست.
core-git-could-not-find-the-checkout-stash = stash چک‌اوت را پیدا نکرد: { $error }
core-git-the-working-tree-has-changes-or = درخت کاری تغییراتی دارد یا قابل بررسی نیست. استاش حفظ شد.
core-git-could-not-restore-the-checkout-stash = نتوانست استاش چک‌اوت را بازیابی کند. حفظ شد. { $message }
core-git-restored-the-stashed-changes = تغییرات stash بازیابی شد.
core-git-restored-the-stashed-changes-review-stashes = تغییرات ذخیره شده استاش را بازیابی کرد. برای نسخه ذخیره شده به Stashes مراجعه کنید.
core-git-nothing-to-undo = چیزی برای بازگشت نیست
core-git-undo-successful = بازگشت موفق: { $label }
core-git-undo-failed = بازگشت ناموفق: { $message }
core-git-nothing-to-redo = چیزی برای تکرار نیست
core-git-redo-successful = بازگشت مجدد موفق: { $label }
core-git-redo-failed = بازگشت مجدد ناموفق: { $message }
core-git-cannot-safely-verify-a-non-utf = نمی‌توان نام فایل غیر-UTF-8 را برای Redo به طور ایمن بررسی کرد.
core-git-saved-tag-target-invalid = هدف برچسب ذخیره‌شده نامعتبر است. برچسب تغییر نکرد.
core-git-persistent-undo-unavailable = نتوانست Undo پایدار را در { $path } بارگذاری کند: { $error }. فایل‌های موجود حفظ شده‌اند. قبل از ذخیره تاریخچه، ذخیره‌سازی را اصلاح کرده و GitCraft را راه‌اندازی مجدد کنید.
core-git-show-whitespace-changes-to-change-parts = تمام تغییرات فضای خالی را برای stage، discard، stash یا revert بخشی از این diff نمایش دهید.
core-git-select-paths-first = لطفاً حداقل یک پروندۀ انتخاب کنید.
core-git-resolution-saved-not-staged = { $file } را در درخت کاری ذخیره کرد، اما GitCraft نتوانست راه‌حل را stage کند. فایل کاری و ایندکس را بررسی کنید. { $message }
core-git-keep-one-commit = هنگام بازنویسی کل شاخه دست‌کم یک کامیت را نگه دارید.
core-git-empty-pick = برای این عملیات Cherry-pick تغییری برای ثبت باقی نمانده است. برای ادامه «پرش commit» را انتخاب کنید.
core-git-revert-side = برگرداندن { $subject }
core-git-pick-paused = عملیات Cherry-pick متوقف شده است. تعارض‌ها را رفع کنید و ادامه دهید یا از این کامیت بگذرید.
core-git-stash-path-collision = پیش از بازیابی این ذخیره، { $file } را جابه‌جا کنید یا تغییر نام دهید. فایل ردیابی‌نشدهٔ آن جایگزین مسیری موجود می‌شود.
core-git-discard-needs-history = برای کنار گذاشتن تغییرات، GitCraft به یک کامیت اولیه نیاز دارد تا از فایل‌هایتان نسخهٔ پشتیبان بگیرد. ابتدا یک کامیت ایجاد کنید.
core-git-push-reset-upstreams = این شاخه چند شاخهٔ بالادستی دارد. تنظیمات بالادستی فعلی را حذف کنید، یک شاخهٔ بالادستی تعیین کنید و دوباره ارسال کنید.
core-git-pull-upstream-gone = شاخهٔ بالادستی { $upstream } یافت نشد. برای به‌روزرسانی شاخه‌های دوردست واکشی کنید یا با «تنظیم Upstream» شاخهٔ دیگری را برگزینید.
