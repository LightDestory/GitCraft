graph-filter-branches-and-tags = تصفية الفروع والعلامات
graph-no-matching-branches-or-tags = لا توجد فروع أو علامات مطابقة.
graph-check-out = تبديل
graph-check-out-detached = استخراج منفصل
graph-check-out-2 = التبديل إلى { $name }
graph-preset-name = اسم الإعداد المسبق
graph-save-graph-preset = حفظ إعداد الرسم البياني
graph-save-preset = حفظ الإعداد
graph-a-graph-preset-already-uses-that = يستخدم رسم بياني مسبق التحديد هذا الاسم بالفعل.
graph-the-checked-out-commit-is-outside = الإيداع الذي تم التحقق منه خارج التاريخ المحمل.
graph-go-to-checked-out-commit = الانتقال إلى الإيداع المختار

graph-column-width =
    { $column ->
        [refs] عرض عمود عرض الفرع / العلامة
        [graph] عرض عمود الرسم البياني
        [message] عرض عمود وصف الإيداع
        [author] عرض عمود المؤلف
        [date] عرض عرض عمود تاريخ / وقت الإيداع
        [sha] عرض عمود SHA
       *[changes] عرض عمود التغييرات
    }

graph-drag-or-use-the-left-and = اسحب أو استخدم مفاتيح السهم اليسرى واليمينية لتغيير الحجم. انقر مرتين أو اضغط على المفتاح حذف لإعادة التحديد.
graph-column-branch-tag = فرع / وسم
graph-go-to-the-pinned-branch = الانتقال إلى الفرع المثبت
graph-column-commit-message = رسالة الإيداع
graph-column-settings = إعدادات العمود
graph-columns = الأعمدة
graph-author = المؤلف
graph-branch-tag = فرع / وسم
graph-changes = التغييرات
graph-commit-date-time = تاريخ / وقت الإيداع
graph-commit-description = وصف الإيداع
graph-graph = الرسم البياني
graph-sha = شا
graph-reset-column-widths = إعادة تعيين عرض الأعمدة
graph-reset-columns-to-default-layout = إعادة تعيين الأعمدة إلى التخطيط الافتراضي
graph-reset-columns-to-compact-layout = إعادة تعيين الأعمدة إلى التخطيط المضغوط
graph-customize-this-repository = تخصيص هذا المستودع
graph-smart-branch-visibility-2 = الرؤية الذكية للفرع
graph-save-current-layout = حفظ التخطيط الحالي…
graph-use-profile-defaults = استخدام إعدادات الملف الشخصي الافتراضية
graph-repository-graph-presets = إعدادات رسم بياني للمستودع
graph-lazy-load-commits = تحميل الإيداعات بشكل كسول في الرسم البياني
graph-show-commit-description-in-graph = عرض وصف الإيداع في الرسم البياني
graph-hidden-branches-tags = فروع / وسوم مخفية
graph-show = عرض { $name }
graph-show-all = عرض الكل
graph-column-author = المؤلف
graph-column-commit-date-time = تاريخ / وقت الإيداع للإيداع
graph-column-sha = شا
graph-column-changes = التغييرات
graph-clear-filters = مسح الفلاتر
graph-edit = تحرير
graph-committer-dates-through-utc = { $from } إلى { $through } بالتوقيت العالمي المنسَّق
graph-committer-date-from-utc = تاريخ الارتباط من الساعة { $from } بالتوقيت الكوني المنسَّق
graph-committer-date-through-utc = تاريخ الارتكاب حتى الساعة { $through } بالتوقيت الكوني المنسَّق
graph-filtered-history = سجل مُصفّى
graph-filtered-history-2 = سجل مُصفّى· { $detail }

graph-soloing-branches =
    { $count ->
        [zero] عزل { $count } فروع: { $names }
        [two] عزل { $count } فروع: { $names }
        [one] عزل { $count } فرع: { $names }
        [few] عزل { $count } فروع: { $names }
        [many] عزل { $count } فرعًا: { $names }
       *[other] عزل { $count } فرعًا: { $names }
    }

graph-stop-soloing = إيقاف العمل الفردي
graph-first-bad-commit = أول إيداع سيئ { $sha }
graph-bisect-in-progress-marked-testing = البحث عن الخطأ قيد التقدم · { $count } محدد · اختبار { $sha }
graph-reset-bisect = إنهاء البحث الثنائي
graph-no-commits-yet-make-the-first = لا توجد إيداعات بعد - قم بالإنشاء الأول على اليمين.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = تعذر تحميل التاريخ. أعد المحاولة
graph-load-more-commits = تحميل المزيد من الإيداعات
graph-loading-more-commits = تحميل المزيد من الإيداعات…
graph-browse-branches-and-tags-on-this = تصفح الفروع والعلامات على هذا الإيداع
graph-search-branches-and-tags-on-this = البحث عن الفروع والعلامات على هذا الإيداع
graph-remote-branch = الفرع النائي: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [zero] { $count } تغييرات غير مُلتزم بها في تجويف العمل في { $path }. انقر لفتحه.
        [two] { $count } تغييرات غير مُلتزم بها في تجويف العمل في { $path }. انقر لفتحه.
        [one] تغيير غير ملتزم بـ { $count } في شجرة العمل في { $path }. انقر لفتحه.
        [few] { $count } تغييرات غير مُلتزم بها في تجويف العمل في { $path }. انقر لفتحه.
        [many] { $count } تغييرًا غير مُلتزمًا به في تجويف العمل في { $path }. انقر لفتحه.
       *[other] { $count } تغييرًا غير مُلتزمًا به في تجويف العمل في { $path }. انقر لفتحه.
    }

graph-file-count =
    { $count ->
        [zero] { $count } ملف
        [one] ملف واحد
        [two] ملفان
        [few] { $count } ملفات
        [many] { $count } ملفًا
       *[other] { $count } ملف
    }

graph-search-commits-by-message-author-or = البحث عن الإيداعات حسب الرسالة أو المؤلف أو sha
graph-previous-shift-enter = السابق (Shift+Enter)
graph-next-enter = التالي (الضغط على Enter)
graph-close-esc = إغلاق (Esc)
graph-history-filters = فلاتر السجل

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [zero] { $count } تطابق تم تحميله
                [two] { $count } تطابق تم تحميلها
                [one] عدد النتائج المحمّلة: { $count }
                [few] { $count } تطابقات تم تحميلها
                [many] { $count } تطابقًا تم تحميلها
               *[other] { $count } تطابقًا تم تحميلها
            }
       *[all]
            { $count ->
                [zero] { $count } تطابق
                [two] { $count } تطابق
                [one] عدد النتائج: { $count }
                [few] { $count } تطابقات
                [many] { $count } تطابقًا
               *[other] { $count } تطابقًا
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } من { $count } تطابق
       *[all] { $position } من { $count } تطابق
    }

graph-searching-older-commits = البحث عن إيداعات أقدم…
graph-search-older-commits = البحث عن إيداعات أقدم
graph-could-not-load-older-commits = تعذر تحميل الإيداعات الأقدم

graph-pull-request =
    { "" }
    طلب سحب #{ $number }

graph-tag = وسم
graph-remote-branch-2 = الفرع النائي
graph-current-branch = الفرع الحالي
graph-local-branch = الفرع المحلي
graph-upstream-is-missing-locally-fetch-with = { $upstream } الأعلى مفقود محليًا. جلب مع التقليم أو تعيين مصدر أعلى جديد.
graph-no-upstream-branch-configured = لم يتم تكوين فرع مصدر.
graph-up-to-date-with-upstream = محدث مع المرجع المحلي لـ { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [zero] { $count } إيداعات أمام المرجع المحلي لـ { $upstream }.
        [two] { $count } إيداع أمام المرجع المحلي لـ { $upstream }.
        [one] عدد الإيداعات التي تسبق المرجع المحلي لـ { $upstream }: { $count }.
        [few] { $count } إيداعات أمام المرجع المحلي لـ { $upstream }.
        [many] { $count } إيداع أمام المرجع المحلي لـ { $upstream }.
       *[other] { $count } إيداع أمام المرجع المحلي لـ { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [zero] { $count } إيداع خلف المرجع المحلي لـ { $upstream }.
        [two] { $count } إيداع خلف المرجع المحلي لـ { $upstream }.
        [one] عدد الإيداعات التي تتأخر عن المرجع المحلي لـ { $upstream }: { $count }.
        [few] { $count } إيداعات خلف المرجع المحلي لـ { $upstream }.
        [many] { $count } إيداع خلف المرجع المحلي لـ { $upstream }.
       *[other] { $count } إيداع خلف المرجع المحلي لـ { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } أمام و { $behind } خلف المرجع المحلي لـ { $upstream }
graph-merging-into = دمج { $incoming } في { $current }
graph-rebasing-onto = إعادة ترقيم { $incoming } إلى { $current }
graph-merge-in-progress = دمج قيد التقدم
graph-rebase-in-progress = إعادة أساس قيد التقدم

graph-operation-in-progress =
    { $state ->
        [cherry-picking] اختيار تشيري في التقدم
        [reverting] التراجع قيد التقدم
        [applying-mailbox] استيراد تصحيح قيد التقدم
       *[other] عملية Git جارية
    }

graph-with-merge-conflicts = { $status } — تم اكتشاف تعارضات في الدمج
graph-abort-merge = إلغاء الدمج

graph-abort-operation =
    { $operation ->
        [cherry-pick] إلغاء اختيار تشيري
        [revert] إلغاء التراجع
        [am] إلغاء استيراد التصحيح
       *[other] إلغاء إعادة الأساس
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] متابعة اختيار تشيري
        [revert] متابعة التراجع
        [am] متابعة استيراد التصحيح
       *[other] متابعة إعادة الأساس
    }

graph-recovery = التعافي
graph-skip-commit = تخطي الإيداع
graph-git-could-not-verify-the-merge = لم يتمكن Git من التحقق من الدمج. تحديث المستودع وحاول مرة أخرى.
graph-git-could-not-verify-the-operation = لم يتمكن Git من التحقق من العملية. يرجى تحديث المستودع وحاول مرة أخرى.
graph-git-will-try-to-restore-the = سيحاول Git استعادة الفهرس وشجرة العمل من قبل الدمج. راجع التغييرات في العمل بعد ذلك، خاصة إذا بدأ الدمج بتعديلات محلية.
graph-git-will-return-the-branch-to = سيعيد Git الفرع إلى طرفه قبل إعادة الأساس (rebase). قد تُفقد التعديلات التي أُجريت أثناء إعادة الأساس. راجع التغييرات قيد العمل لاحقًا لأي حفظ تلقائي مُعاد تطبيقه (autostash).
graph-git-will-stop-this-operation-and = سيتوقف Git عن هذه العملية ويحاول استعادة حالته الأولية. قد تُفقد حلّات التضارب التي تمّت خلال العملية.
graph-the-git-operation-changed-review-the = تغيرت عملية Git. انظر إلى الحالة الحالية قبل الإلغاء.
