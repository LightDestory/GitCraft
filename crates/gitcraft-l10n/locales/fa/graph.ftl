graph-filter-branches-and-tags = شاخه‌ها و برچسب‌های پالایش
graph-no-matching-branches-or-tags = هیچ شاخه یا برچسب تطابقی وجود ندارد.
graph-check-out = تغییر شاخه
graph-check-out-detached = چک اوت جداشده
graph-check-out-2 = رفتن به { $name }
graph-preset-name = نام پیش‌تنظیم
graph-save-graph-preset = ذخیرۀ پیش‌فرض گراف
graph-save-preset = ذخیرۀ پیش‌تنظیم
graph-a-graph-preset-already-uses-that = یک پیش‌تنظیم گراف از این نام استفاده می‌کند.
graph-the-checked-out-commit-is-outside = کامیت چک‌شده خارج از تاریخچه بارگذاری شده است.
graph-go-to-checked-out-commit = رفتن به commit بازیابی‌شده

graph-column-width =
    { $column ->
        [refs] عرض ستون شاخه/ برچسب
        [graph] عرض ستون نمودار
        [message] عرض ستون شرح commit
        [author] عرض ستون نویسنده
        [date] عرض ستون تاریخ/ زمان commit
        [sha] عرض ستون Sha
       *[changes] تغییر عرض ستون
    }

graph-drag-or-use-the-left-and = برای تغییر اندازه ، بکشید یا از کلیدهای فلش چپ و راست استفاده کنید. برای بازنشانی ، دوبار کلیک کنید یا کلید حذف را فشار دهید.
graph-column-branch-tag = شاخه / برچسب
graph-go-to-the-pinned-branch = رفتن به شاخۀ چسبیده
graph-column-commit-message = پیام کامیت
graph-column-settings = تنظیمات ستون
graph-columns = ستون
graph-author = نویسنده
graph-branch-tag = شاخه / برچسب
graph-changes = تغییرات
graph-commit-date-time = تاریخ/زمان کامیت
graph-commit-description = توصیف commit
graph-graph = نمودار
graph-sha = Sha
graph-reset-column-widths = بازنشانی عرض ستون‌ها
graph-reset-columns-to-default-layout = بازنشانی ستون‌ها به طرح‌بندی پیش‌فرض
graph-reset-columns-to-compact-layout = بازنشانی ستون‌ها به طرح‌بندی فشرده
graph-customize-this-repository = سفارشی‌سازی این مخزن
graph-smart-branch-visibility-2 = نمایان‌شدن شاخۀ هوشمند
graph-save-current-layout = ذخیره‌ی طرحوارۀ جاری…
graph-use-profile-defaults = استفاده از پیش‌فرضهای پروفایل
graph-repository-graph-presets = تنظیمات گراف مخزن
graph-lazy-load-commits = بارگذاری تنبل commitها در گراف
graph-show-commit-description-in-graph = نمایش توصیف commit در نمودار
graph-hidden-branches-tags = شاخه‌ها / برچسبهای مخفی
graph-show = { $name } رو نشون بده
graph-show-all = نمایش همۀ
graph-column-author = نویسنده
graph-column-commit-date-time = تاریخ/ زمان commit
graph-column-sha = SHA
graph-column-changes = تغییرات
graph-clear-filters = پاک کردن پالایه
graph-edit = ویرایش
graph-committer-dates-through-utc = تاریخ کامیت‌کننده از { $from } تا { $through } UTC
graph-committer-date-from-utc = تاریخ کامیت از { $from } UTC
graph-committer-date-through-utc = تاریخ کامیت از { $through } UTC
graph-filtered-history = تاریخچه پالایش شده
graph-filtered-history-2 = تاریخچه پالایش شده· { $detail }

graph-soloing-branches =
    { $count ->
        [one] جدا کردن { $count } شاخه: { $names }
       *[other] جدا کردن { $count } شاخه: { $names }
    }

graph-stop-soloing = توقف تک‌نفره
graph-first-bad-commit = اولین commit اشتباه { $sha }
graph-bisect-in-progress-marked-testing = { $count } علامت زده شده · تست { $sha }
graph-reset-bisect = پایان جستجوی دودویی
graph-no-commits-yet-make-the-first = هنوز کامیتی وجود ندارد — اولین کامیت را در سمت راست ایجاد کنید.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = نتوانست تاریخچه را بار کند. دوباره سعی کنید
graph-load-more-commits = بار کردن commitهای بیشتری
graph-loading-more-commits = بارگذاری commitهای بیشتری…
graph-browse-branches-and-tags-on-this = مرور شاخه‌ها و برچسب‌ها در این commit
graph-search-branches-and-tags-on-this = شاخه‌های جستجو و برچسب‌ها در این commit
graph-remote-branch = شاخه راه دور: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] در درخت کاری در { $path }، ‏{ $count } تغییر کامیت‌نشده وجود دارد. برای باز کردن کلیک کنید.
       *[other] در درخت کاری در { $path }، ‏{ $count } تغییر کامیت‌نشده وجود دارد. برای باز کردن کلیک کنید.
    }

graph-file-count = { $count } پرونده
graph-search-commits-by-message-author-or = جستجو commitها بر اساس پیام، نویسنده یا sha
graph-previous-shift-enter = قبلی (Shift+Enter)
graph-next-enter = بعدی) Enter (
graph-close-esc = بستن) Esc (
graph-history-filters = پالایه تاریخچه

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } تطابق بارگذاری شده
               *[other] { $count } تيربار بار شده
            }
       *[all]
            { $count ->
                [one] { $count } تطابق
               *[other] { $count } تطابق
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } از { $count } تطابق بارگذاری شده
       *[all] { $position } از { $count } تطابق
    }

graph-searching-older-commits = جستجو در کامیت‌های قدیمی‌تر…
graph-search-older-commits = جستجو در commitهای قدیمی‌تر
graph-could-not-load-older-commits = نتوانست commitهای قدیمی را بار کند

graph-pull-request =
    { "" }
    درخواست ادغام #{ $number }

graph-tag = برچسب
graph-remote-branch-2 = شاخه راه دور
graph-current-branch = شاخه فعلی
graph-local-branch = شاخه محلی
graph-upstream-is-missing-locally-fetch-with = { $upstream } بالادست به صورت محلی وجود ندارد. با پر کردن (pruning) واکشی کنید یا یک upstream جدید تنظیم کنید.
graph-no-upstream-branch-configured = شاخه راه دور تنظیم نشده است.
graph-up-to-date-with-upstream = با مرجع محلی برای { $upstream } به‌روز است.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } کامیت جلوتر از مرجع محلی برای { $upstream }.
       *[other] { $count } کامیت جلوتر از مرجع محلی برای { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } کامیت عقب‌تر از مرجع محلی برای { $upstream }.
       *[other] { $count } کامیت عقب‌تر از مرجع محلی برای { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } جلوتر و { $behind } عقب‌تر از مرجع محلی برای { $upstream }.
graph-merging-into = { $incoming } را به { $current } ادغام کرديم
graph-rebasing-onto = ریبیس کردن { $incoming } روی { $current }
graph-merge-in-progress = ادغام در حال انجام است
graph-rebase-in-progress = ریبیس در حال انجام است

graph-operation-in-progress =
    { $state ->
        [cherry-picking] چری-پیک در حال انجام است
        [reverting] ریورت در حال انجام است
        [applying-mailbox] وارد کردن پچ در حال انجام است
       *[other] عملیات گیت در حال انجام است
    }

graph-with-merge-conflicts = { $status } — تضادهای ادغام شناسایی شد
graph-abort-merge = لغو ادغام

graph-abort-operation =
    { $operation ->
        [cherry-pick] لغو چری-پیک
        [revert] لغو ریورت
        [am] لغو وارد کردن پچ
       *[other] لغو ریبیس
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] ادامه چری-پیک
        [revert] ادامه ریورت
        [am] ادامه وارد کردن پچ
       *[other] ادامه ریبیس
    }

graph-recovery = بازیابی
graph-skip-commit = پرش commit
graph-git-could-not-verify-the-merge = Git نتوانست ادغام را تأیید کند. مخزن را بازیابی کرده و دوباره سعی کنید.
graph-git-could-not-verify-the-operation = Git نتوانست عملیات را تأیید کند. مخزن را بازیابی کرده و دوباره سعی کنید.
graph-git-will-try-to-restore-the = گیت سعی می‌کند ایندکس و درخت کاری را از قبل از ادغام بازیابی کند. تغییرات کاری را بعد از آن بررسی کنید، به خصوص اگر ادغام با ویرایش‌های محلی شروع شده باشد.
graph-git-will-return-the-branch-to = Git شاخه را به نوک پیش از rebase خود برمی‌گرداند. ویرایش‌های انجام شده در حین rebase ممکن است از بین بروند. پس از آن برای هرگونه autostash اعمال شده مجدد، تغییرات کاری را بررسی کنید.
graph-git-will-stop-this-operation-and = Git این عملیات را متوقف می‌کند و سعی می‌کند وضعیت اولیه را بازگرداند. حل تعارض‌هایی که در طول عملیات انجام شده ممکن است از دست برود.
graph-the-git-operation-changed-review-the = عملیات Git تغییر کرد. قبل از لغو وضعیت جاری را بررسی کنید.
