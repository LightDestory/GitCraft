workspaces-failed = شکست خورد
workspaces-succeeded = موفق
workspaces-scan-for-repositories = اسکن مخازن

workspaces-checked-folders =
    { $count ->
        [one] { $count } پوشه بررسی شد
       *[other] { $count } پوشه بررسی شد
    }

workspaces-close = بستن

workspaces-repositories-found =
    { $count ->
        [one] { $count } مخزن یافت شد
       *[other] { $count } مخزن یافت شد
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } درخت کاری مرتبط گروه‌بندی شده
       *[other] { $count } درخت کاری گروه‌بندی شده
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] خواندن { $count } پوشه ممکن نبود
       *[other] { $count } پوشه قابل خواندن نبودند
    }

workspaces-filter-discovered-repositories = فیلتر مخازن کشف شده
workspaces-select-visible = برگزیدن مرئی
workspaces-clear-visible = پاک کردن قابل مشاهده
workspaces-selected-count = { $count } انتخاب شده
workspaces-no-git-working-directories-found = هیچ فهرست راهنمای کار Git یافت نشد.
workspaces-no-repositories-match-the-filter = هیچ مخزنی با فیلتر مطابقت ندارد.
workspaces-already-in-favorites = از قبل در مورد علاقه‌مندی‌ها
workspaces-review-discovered-repositories = بررسی مخازن کشف شده
workspaces-add-to-favorites = افزودن به مورد علاقه

workspaces-added-to-favorites =
    { $count ->
        [one] { $count } مخزن به علاقه‌مندی‌ها اضافه شد
       *[other] { $count } مخزن به علاقه‌مندی‌ها اضافه شد
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] هشدار: { $count } شاخه از راه دور حذف خواهد شد. این عملی قابل بازگشت نیست.
       *[other] هشدار: { $count } شاخه از راه دور حذف خواهد شد. این عملی قابل بازگشت نیست.
    }

workspaces-older-than-days = قدیمی تر از (روز):
workspaces-merge-status = وضعیت ادغام:
workspaces-any = هر کدام
workspaces-merged = ادغام شده
workspaces-not-merged = ادغام نشده
workspaces-remote-status = وضعیت دور:
workspaces-has-upstream = دارای upstream است
workspaces-doesnt-have-upstream = دارای upstream نیست
workspaces-upstream-gone = upstream از بین رفته
workspaces-compare-patches-against-the-default-branch = مقایسهٔ پلاک‌ها با شاخه‌ی پیش‌فرض. پلاک‌های معادل ممکن است commitهای متفاوتی داشته باشند.
workspaces-include-squash-and-rebase-merged-changes = شامل تغییرات ادغام‌شده squash و rebase
workspaces-enter-the-age-in-whole-days = سن را به صورت روز کامل وارد کنید.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } از { $total } شاخه واجد شرایط
       *[other] { $shown } از { $total } شاخه واجد شرایط
    }

workspaces-select-all-branches = انتخاب همه شاخه‌ها

workspaces-show-excluded =
    { $action ->
        [hide] مخفی کردن موارد حذف شده ({ $count })
       *[show] نمایش موارد حذف شده ({ $count })
    }

workspaces-default-branch = شاخه پیش‌فرض
workspaces-checked-out-at = در { $worktree } چک‌اوت شده است
workspaces-loading = در حال بارگذاری…
workspaces-no-branches-match-the-current-filters = هیچ شاخه‌ای با پالایه جاری تطابق ندارد
workspaces-equivalent-patch = پچ معادل
workspaces-not-merged-2 = ادغام نشده
workspaces-upstream-branch-gone = { $upstream } (از بین رفته)
workspaces-none = هیچ‌کدام
workspaces-upstream = بالا جریان
workspaces-delete-remote-option = راه دور
workspaces-also-delete-remote-branch = همچنین شاخه راه دور { $upstream } را حذف کنید

workspaces-delete-branches =
    { $count ->
        [one] حذف { $count } شاخه
       *[other] حذف { $count } شاخه
    }

workspaces-clean-up-local-branches = مرتب‌سازی شاخه‌های محلی
workspaces-sparse-checkout = چک‌اوت پراکنده
workspaces-turn-on = روشن کردن
workspaces-update = به روزرسانی
workspaces-turn-off = خاموش کردن
workspaces-only-files-matching-these-patterns-stay = فقط فایل‌هایی که با این الگوها مطابقت دارند در پوشه کاری باقی می‌مانند (یک فایل در هر خط، سبک .gitignore). بقیه در مخزن باقی می‌مانند.
workspaces-favorites = علاقه‌مندی‌ها
workspaces-open = باز کردن
workspaces-recent = اخیر
workspaces-search-repositories = جستجوی مخزن‌ها
workspaces-scan-folder = اسکن پوشه
workspaces-choose-a-folder-to-scan-for = انتخاب پوشه‌ای برای پویش مخزن‌های Git
workspaces-read-the-working-copy-and-branch = کپی کاری و وضعیت شاخه را دوباره بخوانید
workspaces-refresh-status = به‌روزرسانی وضعیت
workspaces-fetch-all = واکشی همه
workspaces-fetch-all-repositories = واکشی همه مخازن
workspaces-pull-all = دریافت و ادغام همه
workspaces-pull-all-repositories = دریافت و ادغام همه مخازن
workspaces-location = محل
workspaces-repository = مخزن
workspaces-resize-column = تغییر اندازه ستون { $title }
workspaces-branch = شاخه
workspaces-remove-all = حذف همه
workspaces-fetch = واکشی { $count }

workspaces-open-repositories =
    { $count ->
        [one] باز کردن { $count } مخزن
       *[other] باز کردن { $count } مخزن
    }

workspaces-no-results-found = نتایجی پیدا نشد
workspaces-none-yet = هنوز چیزی نیست
workspaces-git-operation-running = عملیات Git در حال اجراست
workspaces-add-repository-to-favorites = افزودن مخزن به مورد علاقه‌ها
workspaces-remove-repository-from-favorites = حذف مخزن از مورد علاقه‌ها
workspaces-worktree-of = درخت کاری از { $repository }
workspaces-fetch-repository = واکشی مخزن
workspaces-open-in-file-manager = باز کردن در مدیر پرونده
workspaces-pull-repository = دریافت و ادغام مخزن
workspaces-remove-repository = حذف مخزن
workspaces-checked = { $age } چک شد
workspaces-checking = بررسی…
workspaces-the-repository-is-unavailable = مخزن در دسترس نیست.
workspaces-conflicts = تضادها
workspaces-clean = بدون تغییر

workspaces-change-count =
    { $count ->
        [one] { $count } تغییر
       *[other] { $count } تغییر
    }

workspaces-repository-management = مدیریت مخزن‌ها
workspaces-no-repositories-to-fetch = هیچ مخزنی برای واکشی وجود ندارد
workspaces-no-repositories-to-pull = هیچ مخزنی برای دریافت و ادغام وجود ندارد
workspaces-wait-for-the-repositories-being-pulled = منتظر بمانید تا عملیات pull یا fetch مخازن تکمیل شود
workspaces-wait-for-the-current-repository-operation = منتظر بمانید تا عملیات فعلی مخزن قبل از fetch یا pull این انتخاب تکمیل شود

workspaces-bulk-progress =
    { $action ->
        [pull] در حال دریافت مخازن ({ $done } از { $total } تکمیل شده)…
       *[fetch] واکشی مخازن ({ $done } از { $total } تکمیل شد)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path } رد شد. پوشه دیگر حاوی مخزن کاری نیست.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } از { $total } مخزن دریافت و ادغام شد
                       *[other] { $done } از { $total } مخزن دریافت و ادغام شد
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } از { $total } مخزن واکشی شد
                       *[other] { $done } از { $total } مخزن واکشی شد
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] { $done } از { $total } مخزن دریافت شد؛ { $failed } شکست خورد
                       *[other] { $done } از { $total } مخزن دریافت شد؛ { $failed } شکست خورد
                    }
               *[fetch]
                    { $total ->
                        [one] { $done } از { $total } مخزن واکشی شد؛ { $failed } شکست خورد
                       *[other] { $done } از { $total } مخزن واکشی شد؛ { $failed } شکست خورد
                    }
            }
    }

workspaces-all-repositories = همه مخازن
workspaces-all-operations = همۀ عملیات
workspaces-any-result = هر نتیجه ای
workspaces-copy-summary = رونوشت خلاصه
workspaces-copy-the-time-operation-and-result = رونوشت زمان ، عملیات و نتیجه برای هر مدخل تطابق. دستورها ، خروجی و مسیرهای مخزن حذف می‌شوند.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } از { $count } مورد
       *[other] { $shown } از { $count } مورد
    }

workspaces-no-activity-matches-these-filters = هیچ فعالیتی با این فیلترها تطابق ندارد.
workspaces-no-git-activity-yet = هنوز هیچ فعالیت Git وجود ندارد.
workspaces-command-duration = مدت زمان دستور
workspaces-command-took-at-least-2-seconds = دستور حداقل 2 ثانیه طول کشید
workspaces-open-conflict = باز کردن تضاد
workspaces-review-stash = بررسی استاش
workspaces-activity-log = ثبت فعالیت
workspaces-plan-main-window = پنجرۀ اصلی و Git روزانه
workspaces-stage-1 = مرحلهٔ 1
workspaces-tabs-toolbar-panels-commit-graph-stage = تب‌ها، نوار ابزار، پنل‌ها، نمودار کامیت · استیج، کامیت، اصلاح، دور ریختن · شاخه‌ها، تگ‌ها، استاش‌ها · واکشی، دریافت و ادغام، ارسال · بازگشت / تکرار، جستجو، لاگ فعالیت
workspaces-plan-deeper-graph-and-diffs = گراف و تفاوت عمیق‌تر
workspaces-hunk-inline-split-diffs-line-staging = تفاوت‌های بخش / درون خطی / تقسیم‌شده، استیج خط، ویرایش و ذخیره · تاریخچه فایل و بلیم · ستون‌های بیشتر نمودار، شاخه‌های تکی / پنهان کردن · مقایسه کامیت‌ها، بارگذاری تاریخچه بیشتر، تفاوت‌های تصویری
workspaces-stage-2 = مرحلهٔ 2
workspaces-interactive-rebase-merge-conflict-tool-reword = ریبیس تعاملی · ابزار تداخل ادغام · بازنویسی، اسکوچ، حذف
workspaces-rewriting-history-and-conflicts = بازنویسی تاریخ و منازعات
workspaces-stage-3 = مرحلهٔ 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = ریموت‌ها، درخت‌های کاری، زیرماژول‌ها · Gitflow، LFS · مدیر اعتبارنامه، SSH، GPG · صف وظیفه با پیشرفت
workspaces-repository-management-and-accounts = مدیریت مخزن و حساب‌ها
workspaces-stage-4 = مرحلهٔ 4
workspaces-command-palette-built-in-terminal-workspaces = پالت فرمان · پایانه درونی · فضاهای کاری، پروفایل‌ها، ترجیحات · تم‌ها
workspaces-productivity = بهره وری
workspaces-stage-5 = مرحلهٔ 5
workspaces-online-services-ai-and-shipping = سرویس‌های آنلاین، هوش مصنوعی و ارسال
workspaces-pull-requests-issues-launchpad-cloud-patches = درخواست‌های ادغام، مسائل، Launchpad · وصله‌های ابری، تیم‌ها · دستیارهای هوش مصنوعی، نمای Agent · نصب‌کننده‌ها و به‌روزرسانی‌ها
workspaces-stage-6 = مرحلهٔ 6
workspaces-gitcraft-feature-plan = نقشه ویژگی‌های GitCraft
workspaces-plan-done = انجام شد
workspaces-plan-in-progress = در حال انجام
workspaces-plan-planned = برنامه‌ریزی‌شده
workspaces-workspace-heading = فضای کاری
workspaces-repositories-shown = { $shown } از { $total } نمايش داده شده
workspaces-workspaces = فضاهای کاری
workspaces-workspace = فضای کاری
workspaces-deleted-the-workspace = فضای کاری حذف شد
workspaces-workspaces-heading = فضاهای کاری
workspaces-new-workspace = فضای کاری جدید
workspaces-import = واردات
workspaces-editor-workspace-file = پروندۀ فضای کاری ویرایشگر…
workspaces-gitcraft-workspace-file = پروندۀ فضای کاری GitCraft…
workspaces-all-workspaces = همۀ فضاهای کاری
workspaces-choose-a-code-workspace-file = انتخاب یک پروندۀ .code-workspace
workspaces-editor-workspace = فضای کار ویرایشگر
workspaces-created-the-workspace = فضاي کار { $name } رو خلق کردم
workspaces-search-workspaces = جستجوی درخت‌های کاری
workspaces-no-workspaces-yet-create-one-to = هنوز کاربری وجود ندارد. برای گروه‌بندی مخازن یکی ایجاد کنید.
workspaces-no-workspaces-match-this-search = هیچ فضای کاری با این جستجوی موجود مطابقت ندارد.

workspaces-repository-count =
    { $count ->
        [one] { $count } مخزن
       *[other] { $count } مخزن
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } مخزن · { $missing } گم شده
       *[other] { $count } مخزن · { $missing } گم شده
    }

workspaces-delete-workspace = حذف فضای کار
workspaces-export-workspace = صادرات فضای کار
workspaces-edit-workspace = ویرایش فضای کاری
workspaces-edit-the-workspace-name-and = تغییر نام و رنگ فضای کاری
workspaces-save-changes = ذخیرۀ تغییرات
workspaces-concurrent-edit = نمایه یا فهرست فضاهای کاری در پنجره‌ای دیگر تغییر کرده است. فضای کاری فعلی را بررسی کنید و دوباره تلاش کنید.
workspaces-updated-the-workspace = فضای کاری { $name } به‌روز شد
workspaces-this-workspace = این فضای کاری
workspaces-delete-the-workspace = فضای کاری { $name } را حذف کنید؟
workspaces-its-repositories-stay-on-disk-only = مخازن در دیسک باقی می‌مانند. فقط فضای کاری حذف می‌شود.
workspaces-cancel = لغو
workspaces-select-a-workspace-to-see-its = یک فضای کاری را انتخاب کنید تا مخازن و اقدامات آن را مشاهده کنید.
workspaces-workspace-name = نام فضای کار
workspaces-open-or-clone-some-repositories-first = ابتدا برخی مخازن را باز کنید یا کلون کنید، یا آن‌ها را از داشبورد فضای کاری اضافه کنید.
workspaces-repositories = مخزن‌ها
workspaces-clear = پاک کردن
workspaces-select-all = برگزیدن همه
workspaces-create-workspace = ایجاد فضای کار
