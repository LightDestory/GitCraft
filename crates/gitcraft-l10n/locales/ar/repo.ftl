repo-base-version = الإصدار الأساسي
repo-common-ancestor = السلف المشترك
repo-copy-base-version = نسخ الإصدار الأساسي
repo-the-base-file-is-empty = الملف الأساسي فارغ.
repo-review-this-encoding-before-saving = استعراض هذا الترميز قبل الحفظ
repo-some-original-bytes-could-not-be = لم يتمكن بعض البايتات الأصلية من فك تشفيرها. اختر ترميز المستودع الصحيح للحفاظ عليها. تحويل هذا الإخراج إلى UTF-8 يحفظ النص المعروض ويمكن أن يحل محل البايتات غير القابلة لفك التشفير.
repo-convert-output-to-utf-8 = تحويل المخرج إلى UTF-8
repo-saved-conflict-markers-remain-to-resolve = تم حفظ { $file }؛ تظل علامات التعارض قائمة لحلها
repo-save-this-file-as-utf-8 = هل تريد حفظ هذا الملف كـ UTF-8؟
repo-the-current-encoding-cannot-preserve-all = لا يمكن للترميز الحالي الحفاظ على جميع الأحرف. الملف الأصلي لم يتغير. هل تحوله إلى UTF-8 مع علامة ترتيب البايت؟
repo-save-as-utf-8 = حفظ كـ UTF-8
repo-loading-conflict = تحميل تعارض…
repo-keep-deletion = الاحتفاظ بالحذف
repo-keep-modified-file = الاحتفاظ بالملف المُعدّل
repo-take-current = استخدام النسخة الحالية ({ $branch })
repo-take-incoming = استخدام النسخة الواردة ({ $branch })
repo-keep-current = الاحتفاظ بالحالية
repo-keep-incoming = الاحتفاظ بالواردة
repo-previous-conflict = النزاع السابق
repo-next-conflict = النزاع التالي
repo-conflict-of = تعارض { $current } من { $total }
repo-next-unresolved-file = الملف التالي غير المحدد
repo-hide-base = إخفاء الأساس
repo-show-base = إظهار الأساس
repo-inspect-the-common-ancestor-from-gits = تفحص الأسلاف المشتركة من Git's conflict index
repo-no-base-added-on-both-sides = لا قاعدة · أضيفت على الجانبين
repo-no-base-version = لا توجد نسخة أساسية
repo-base-preview-unavailable-for-binary-conflicts = المعاينة الأساسية غير متاحة للتعارضات الثنائية

repo-files-left =
    { $count ->
        [zero] لم يتبق سوى { $count } ملفات
        [two] تبقى { $count } ملف
        [one] { $count } ملف متبقي
        [few] تبقى { $count } ملفات
        [many] تبقى { $count } ملفًا
       *[other] تبقى { $count } ملفًا
    }

repo-deleted-in-modified-in = محذوف في { $deleted }، ومعدل في { $modified }.
repo-this-is-a-binary-file-so = هذا ملف ثنائي، لذلك لا يمكن دمج خطوطه هنا. اختر أي نسخة ستحتفظ بها مع أخذ الحالي أو أخذ الوارد.
repo-this-file-has-no-conflict-markers = هذا الملف لا يحتوي على علامات تعارض. اختر الإصدار المراد الاحتفاظ به، أو ضع علامة على أنه تم حله من قائمة الملفات.
repo-take-all = اختر الكل
repo-no-lines-on-this-side = (لا خطوط على هذا الجانب)
repo-take-this-line = خذ هذا الخط
repo-conflict-markers-remain = لا تزال مؤشرات النزاع قائمة

repo-conflicts-left =
    { $count ->
        [zero] { $count } تعارضات متبقية
        [two] متبقي { $count } تعارض
        [one] متبقي { $count } تعارض
        [few] متبقي { $count } تعارض
        [many] متبقي { $count } تعارض
       *[other] متبقي { $count } تعارض
    }

repo-edited-by-hand = محرر يدويا
repo-all-conflicts-decided = تم البت في جميع التعارضات
repo-output = الناتج
repo-create-conflict-chunks = إنشاء كتل التعارض
repo-save-output = حفظ المخرجات
repo-type-in-the-output-directly = اكتب الناتج مباشرة
repo-auto-resolve-with-ai = حل تلقائي بالذكاء الاصطناعي
repo-resolving = جارٍ الحل…
repo-ask-the-ai-preferences-ai-to = يرجى من الآلية ({ core-ai-settings }) دمج الجانبين؛ وتحقق من النتيجة قبل حفظها

repo-ai-confidence =
    { $confidence ->
        [high] درجة عالية من الثقة
        [medium] الثقة المتوسطة
       *[low] الثقة المنخفضة
    }

repo-the-conflict-or-your-output-changed = التعارض أو مخرجاتك تغيرت. لم يتم تطبيق اقتراح الذكاء الاصطناعي القديم.
repo-the-output-was-being-saved-so = كان يتم حفظ المخرج، لذا لم يتم تطبيق اقتراح الذكاء الاصطناعي. اطلب مرة أخرى بعد اكتمال الحفظ.
repo-the-update-is-installing-so-the-ai = GitCraft يقوم بتركيب تحديث، لذلك لم يتم تطبيق اقتراح الذكاء الاصطناعي.
repo-ai-suggestion-is-in-the-output = اقتراح الذكاء الاصطناعي في الناتج - استعراضه، ثم حفظ الناتج
repo-file-history = سجل الملفات
repo-close-esc = إغلاق (Esc)
repo-apply-gits-blame-ignore-lists-including = تطبيق قوائم تجاهل اللوم في Git، بما في ذلك .git-blame-ignore-revs عندما تكون موجودة
repo-ignore-revisions = تجاهل التنقيحات
repo-blame = تتبع (blame)
repo-history = السجل
repo-could-not-load-file-history = لم يكن من الممكن تحميل تاريخ الملف: { $error }
repo-retry = إعادة المحاولة
repo-loading-history = تحميل السجل…
repo-no-commits-touch-this-file = لا توجد إيداعات تؤثر على هذا الملف.
repo-working-folder-current = مجلد العمل (الحالي)
repo-copied-from = منسوخ من
repo-renamed-from = أعيد تسميتها من
repo-path-then = المسار عندئذ: { $path }
repo-double-click-to-view-on-the = انقر مرتين للاطلاع على الرسم البياني

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    انقر مرتين للاطلاع على الرسم البياني

repo-load-older-history = تحميل سجل أقدم
repo-loading-older-history = تحميل التاريخ القديم…
repo-retry-older-history = إعادة محاولة السجل الأقدم
repo-view-on-graph = عرض على الرسم البياني
repo-loading-blame = تحميل تتبع (blame)…
repo-loading-file-history = تحميل تاريخ الملف…
repo-select-a-revision-from-this-files = اختر مراجعة من سجل هذا الملف المحمّل لعرض blame الخاص بها.
repo-this-commit-is-outside-the-loaded = هذا الإيداع خارج الرسم البياني المحمل أو فلاتره الحالية. سجل التاريخ لا يزال مفتوحًا.
repo-loading = التحميل…
repo-this-file-exceeds-the-preview-limit = هذا الملف يتجاوز حد المُشاهدّة المسبقة. افتح الملف في محرّر خارجي للتفتيش عليه.
repo-binary-file = ملف ثنائي

repo-blame-line-count =
    { $count ->
        [zero] { $count } أسطر
        [two] { $count } سطر
        [one] { $count } سطر
        [few] { $count } أسطر
        [many] { $count } سطرًا
       *[other] { $count } سطرًا
    }

repo-copy-file-text = نسخ نص الملف
repo-you = أنت
repo-blame-uncommitted = غير الملتزم بها

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    انقر للاطلاع على الرسم البياني

repo-not-committed-yet = لم يلتزم بها بعد
repo-blame-revision-actions = إجراءات مراجعة (blame)
repo-view-previous-revision = انظر التنقيح السابق
repo-no-previous-revision = لا تنقيح سابق
repo-view-originating-commit = عرض الإيداع الأصلي
repo-copy-commit-sha = نسخ SHA الإيداع
repo-detached = { $sha } منفصل
repo-no-remote = لا توجد أجهزة تحكم عن بعد
repo-last-fetch-failed = فشل آخر جلب
repo-auto-fetch-off = الجلب التلقائي متوقف
repo-fetch-pending = جلب معلّق
repo-fetch-overdue = جلب متأخر
repo-fetched-recently = تم جلبها مؤخراً
repo-local-work = العمل المحلي
repo-reviews = الاستعراضات
repo-open-a-repository-to-see-its = افتح مستودعًا لرؤية التغييرات قيد العمل، وأشجار العمل، وحالة الجلب.
repo-open-a-repository = فتح مستودع
repo-filter-repositories-or-branches = تصفية المستودعات أو الفروع
repo-no-open-repositories-match-this-filter = لا توجد مستودعات مفتوحة تتطابق مع هذا المرشح.
repo-open-a-git-repository = افتح مستودع Git
repo-merge-in-progress = دمج قيد التقدم
repo-rebase-in-progress = إعادة أساس قيد التقدم
repo-cherry-pick-in-progress = اختيار تشيري في التقدم
repo-revert-in-progress = التراجع قيد التقدم
repo-git-operation-in-progress = عملية Git جارية
repo-repository-unavailable = المستودع غير متاح
repo-repository-unavailable-showing-last-known-detail = المستودع غير متاح. عرض التفاصيل المعروفة الأخيرة.
repo-working-tree-clean = تنظيف الشجرة العاملة
repo-staged-and-unstaged = مجهّزة { $staged } · غير مجهّزة { $unstaged }

repo-linked-worktrees =
    { $count ->
        [zero] { $count } أشجار عمل مرتبطة
        [two] { $count } أشجار عمل مرتبطة
        [one] { $count } شجرة عمل مرتبطة
        [few] { $count } أشجار عمل مرتبطة
        [many] { $count } شجرة عمل مرتبطة
       *[other] { $count } شجرة عمل مرتبطة
    }

repo-last-successful-fetch = آخر جلب ناجح { $time }
repo-repository-details-pending = تفاصيل المستودع معلقة
repo-open-working-changes = تغييرات العمل المفتوحة
repo-open-working-changes-for = تغييرات العمل المفتوحة لـ { $repository }
repo-there-are-no-commits-to-rebase = لا توجد إيداعات لإعادة الأساس (rebase).
repo-some-selected-commits-are-no-longer = بعض الإيداعات المحددة لم تعد موجودة في الرسم البياني. اخترها مرة أخرى.
repo-cherry-pick-a-merge-commit-individually = اختر cherry-pick لإيداع دمج بشكل فردي لاختيار الوالد للمقارنة به.
repo-no-commits-to-review = لا توجد إيداعات للمراجعة
repo-and-more = و { $count } المزيد.

repo-merge-commits-excluded =
    تتطلب إيداعات الدمج cherry-pick فردي لاختيار والد. هل تراجع الإيداعات الأخرى المحددة؟

    مستبعد من الخطة
    { $names }

repo-review-commits =
    { $count ->
        [zero] مراجعة { $count } إيداعات
        [two] مراجعة { $count } إيداع
        [one] مراجعة { $count } إيداع
        [few] مراجعة { $count } إيداعات
        [many] مراجعة { $count } إيداع
       *[other] مراجعة { $count } إيداع
    }

repo-review-selected-commits = مراجعة إيداعات محددة

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
        [zero] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
        [two] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
        [one] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
        [few] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
        [many] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
       *[other] تؤدي إعادة التسمية إلى تغيير معرّف هذا الالتزام ومعرّفات الالتزامات الأحدث منه وعددها { $newer }. راجع الرسالة قبل الحفظ. يمكنك استخدام «{ app-undo }».
    }

repo-commit-message-first-line-is-the = رسالة الإيداع (السطر الأول هو الملخص)
repo-rename-commit = إعادة تسمية إيداع

repo-drop-commits-confirm =
    { $count ->
        [zero] هل أنت متأكد من رغبتك في حذف { $count } إيداعات؟
        [two] هل أنت متأكد من رغبتك في حذف { $count } إيداع؟
        [one] هل أنت متأكد من حذف { $count } إيداع؟
        [few] هل أنت متأكد من حذف { $count } إيداعات؟
        [many] هل أنت متأكد من حذف { $count } إيداعًا؟
       *[other] هل أنت متأكد من رغبتك في حذف { $count } إيداع؟
    }

repo-pick-commits-next-to-each-other = اختر الإيداعات المتجاورة على الفرع المُفعل لدمجها.
repo-pick-commits-next-to-each-other-2 = اختر الإيداعات المتجاورة لدمجها.
repo-there-is-no-older-commit-to = لا يوجد إيداع أقدم لدمجه.
repo-pick = اختر
repo-reword = إعادة صياغة
repo-squash = التلخيص (Squash)
repo-fixup = إصلاح
repo-edit = تحرير
repo-drop = حذف
repo-interactive-cherry-pick = لعبة Cherry Pick التفاعلية
repo-interactive-rebase = إعادة الأساس التفاعلية

repo-cherry-picking-commits-onto =
    { $count ->
        [zero] اختيار (Cherry picking) { $count } إيداع على { $onto }
        [two] اختيار (Cherry picking) { $count } إيداع على { $onto }
        [one] اختيار (Cherry picking) { $count } إيداع إلى { $onto }
        [few] اختيار (Cherry picking) { $count } إيداعات على { $onto }
        [many] اختيار (Cherry picking) { $count } إيداع على { $onto }
       *[other] cherry-pick { $count } إيداعًا إلى { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [zero] إعادة الأساس (Rebasing) { $count } إيداع على { $onto }
        [two] إعادة ترتيب { $count } إيداع على { $onto }
        [one] إعادة التأسيس (Rebasing) { $count } إيداع إلى { $onto }
        [few] إعادة ترتيب { $count } إيداعات على { $onto }
        [many] إعادة ترتيب { $count } إيداعاً على { $onto }
       *[other] إعادة ترتيب { $count } إيداعاً على { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [zero] إعادة التأسيس (Rebasing) لـ { $count } إيداعات على بداية السجل
        [two] إعادة التأسيس (Rebasing) لـ { $count } إيداع على بداية السجل
        [one] إعادة التأسيس لـ { $count } إيداع على بداية السجل
        [few] إعادة ترتيب { $count } إيداعات على بداية السجل
        [many] إعادة ترتيب { $count } إيداعًا على بداية السجل
       *[other] إعادة التأسيس لـ { $count } إيداعًا على بداية السجل
    }

repo-cancel-esc = إلغاء (Esc)
repo-newest-at-the-top-drag-rows = أحدث في الأعلى. اسحب الصفوف أو استخدم Ctrl+↑ ↓ لإعادة الترتيب. Squash يجمع الرسائل، Fixup يحتفظ بالرسالة السابقة، Edit يتوقف للتغييرات.
repo-skip-checks-that-git-allows-rewording = تخطي عمليات التحقق التي يسمح Git بإعادة صياغتها لتجاوزها
repo-move-down-ctrl = تحرك للأسفل (Ctrl+↓)
repo-move-up-ctrl = تحرك للأعلى (Ctrl+↑)
repo-finish-editing-the-message-first = إكمل تحرير الرسالة أولاً
repo-run-after-this-commit = تشغيل بعد هذا الإيداع
repo-optional-shell-command = أمر طرفية اختياري
repo-run = تشغيل { $command }
repo-update-message = تحديث الرسالة
repo-cancel = إلغاء
repo-start-cherry-pick = بدء Cherry Pick
repo-start-rebase = بدء إعادة الترتيب
repo-cancel-cherry-pick = إلغاء Cherry Pick
repo-cancel-rebase = إلغاء إعادة الترتيب
repo-reset = إعادة تعيين
repo-autosquash = دمج تلقائي

repo-commits-kept =
    { $total ->
        [zero] تم الاحتفاظ ب { $kept } من { $total } إيداع
        [two] تم الاحتفاظ ب { $kept } من { $total } إيداع
        [one] تم الاحتفاظ ب { $kept } من { $total } إيداع
        [few] تم الاحتفاظ ب { $kept } من { $total } إيداعات
        [many] تم الاحتفاظ ب { $kept } من { $total } إيداعاً
       *[other] تم الاحتفاظ ب { $kept } من { $total } إيداعاً
    }

repo-commits-kept-first-picked =
    { $total ->
        [zero] تم الاحتفاظ بـ { $kept } من { $total } إيداع · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق لدمجه معه
        [two] تم الاحتفاظ بـ { $kept } من { $total } إيداع · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق لدمجه معه
        [one] تم الاحتفاظ بـ { $kept } من { $total } إيداع · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق يمكن دمجه معه
        [few] تم الاحتفاظ بـ { $kept } من { $total } إيداعات · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق يمكن دمجه معه
        [many] تم الاحتفاظ بـ { $kept } من { $total } إيداعًا · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق يمكن دمجه معه
       *[other] تم الاحتفاظ بـ { $kept } من { $total } إيداع · سيتم اختيار الإيداع الأول لأنه لا يوجد إيداع سابق لدمجه معه
    }

repo-failed-at = { $name } فشل في { $time }.
repo-last-succeeded-at = { $name } آخر نجاح في { $time }.
repo-fetch = جلب { $remote }
repo-fetch-all = جلب الكل
repo-no-matching-fetch-recorded-in-this = لم يتم تسجيل جلب مطابق في جلسة GitCraft هذه.
repo-create-branch = إنشاء فرع
repo-rename-branch = إعادة تسمية الفرع
repo-delete-branch = حذف الفرع
repo-checkout = تبديل
repo-set-upstream = تعيين المصدر الأعلى
repo-fetch-2 = جلب
repo-pull = سحب
repo-push = دفع
repo-merge = دمج
repo-abort-merge = إلغاء الدمج
repo-rebase = إعادة التأسيس
repo-commit = إيداع
repo-pop-stash = Stash pop
repo-apply-stash = تطبيق حفظ مؤقت
repo-create-branch-from-stash = إنشاء فرع من حفظ مؤقت
repo-discard-changes = تجاهل التغييرات
repo-delete-file = حذف الملف
repo-download-lfs-object = تنزيل كائن LFS
repo-restore-lfs-working-file = استعادة ملف العمل LFS
repo-update-submodule-url = تحديث الوحدة الفرعية URL
repo-git-operation = عملية Git
repo-staging = التجهيز…
repo-staging-all-changes = تجهيز جميع التغييرات…
repo-unstaging = إلغاء التجهيز…
repo-unstaging-all-changes = إلغاء تجهيز جميع التغييرات…
repo-updating = تحديث…
repo-fetching = الجلب (Fetching)…
repo-fetching-history = جلب السجل…
repo-pulling = سحب…
repo-pushing = دفع…
repo-pushing-tag = دفع وسم…
repo-deleting-remote-tag = حذف وسم بعيد…
repo-committing = إيداع…
repo-checking-out = استنساخ…
repo-checking-out-remote-branch = التبديل إلى فرع بعيد…
repo-merging = دمج…
repo-rebasing = إعادة التأسيس…
repo-downloading-lfs-object = تنزيل كائن LFS…
repo-restoring-lfs-working-file = استعادة ملف العمل LFS…
repo-stashing = حفظ مؤقت…
repo-working = قيد العمل…
repo-the-repository-read-stopped-unexpectedly = توقف قراءة المستودع بشكل غير متوقع.
repo-gitcraft-stopped-receiving-file-change-events = توقف GitCraft عن تلقي أحداث تغيير الملف من النظام، لذلك قد لا تظهر التغييرات التي تمت خارجه حتى تقوم بتحديثه: { $error }
repo-changes-made-outside-gitcraft-wont-show = التغييرات التي تتم خارج GitCraft لن تظهر حتى تقوم بتحديثها: { $error }
repo-the-repository-is-no-longer-open = المستودع لم يعد مفتوحًا.
repo-choose-what-to-do-with-your = اختار ماذا تفعل بالتغييرات غير الملتزم بها قبل التحقق من { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    جلب التغييرات: نقل التعديلات المتوافقة والاحتفاظ بالملفات المجهزة مجهزة.

repo-checkout-stash-and-commit =
    { "" }

    حفظ: حفظ العمل المجهز وغير المجهز وغير المتتبع في حفظ مؤقت مُسمى.

    قم بالإيداع أولاً: ابق على الفرع الحالي وافتح لوحة الإيداع.

repo-checkout-discard-details =
    { "" }

    التخلي: إزالة التغييرات غير الملتزم بها بعد التأكيد.

repo-local-changes-block-checkout = تغييرات محلية تمنع التبديل؟
repo-switch-with-uncommitted-changes = هل تريد التبديل مع وجود تغييرات لم تُسجّل في التزام؟
repo-bring-changes = جلب التغييرات
repo-stash-and-continue = حفظ مؤقت وتبديل
repo-stash-and-switch = حفظ مؤقت وتبديل
repo-commit-first = إيداع أولاً
repo-discard-and-switch = تجاهل والتبديل
repo-discard-changes-and-switch = تجاهل التغييرات والتبديل؟
repo-staged-unstaged-and-untracked-changes-will = سيتم التخلص من التغييرات المجهزة وغير المجهزة وغير المتتبعة قبل استخراج { $target }. يحتفظ GitCraft بنسخة احتياطية للاسترداد.
repo-pull-integrates-changes-from-your-configured = { " " }يقوم السحب بدمج التغييرات من المصدر الأعلى المُعدّ لديك وقد يطلب منك حفظ التعديلات المحلية مؤقتًا أولاً.

repo-the-remote-branch-has-commits-you =
    يحتوي الفرع البعيد على إيداعات لا تملكها. جلب { $remote } لمراجعة أحدث المراجع.{ $pull }

    الدفع القسري يرسل { $branch } إلى { $remote }/{ $destination }، ليحل محل قمة المستودع البعيد الذي تمت مراجعته. يرفض Git التحديث إذا تغير المستودع البعيد مرة أخرى.

repo-push-rejected = تم رفض الدفع
repo-fetch-remote = جلب بعيد
repo-force-push = دفع قسري
repo-no-remote-to-push-to = لا يوجد جهاز بعيدا للدفع إليه
repo-this-repository-has-no-remote-to = هذا المستودع ليس لديه مستودع بعيد للدفع إليه. هل تودت إضافة واحد؟ اتصل بعنوان URL موجود أو أنشئ مستودعًا على حساب استضافة متصل.
repo-add-remote = إضافة مستودع بعيد
repo-update-push-destination = تحديث وجهة الدفع
repo-the-remote-or-push-destination-needs = يتطلب الوجهة البعيدة أو وجهة الدفع مراجعة جديدة. قم بجلب المستودعات البعيدة، وتحقق من الوجهة وتحديثاتها الأخيرة، ثم أعد محاولة الدفع لمراجعة الحالة الجديدة. يمكن للسحب إرشادك عبر حفظ التعديلات المحلية مؤقتًا إذا كانت تعيق الدمج.
repo-fetch-remotes = جلب المستودعات البعيدة
repo-remote-rejected-the-push = رفض المستودع الدفع

repo-review-the-servers-reason-and-use =
    استعراض سبب الخادم واستخدام وجهة مسموح بها أو حل المتطلبات المذكورة قبل المحاولة من جديد.

    { $details }

repo-open-terminal = فتح الطرفية
repo-local-changes-block-the-pull = التغييرات المحلية تمنع السحب
repo-stash-and-pull = حفظ مؤقت وسحب
repo-ssh-found-a-different-key-than = وجدت SSH مفتاحًا مختلفًا عن المفتاح الذي تم حفظه لهذا المضيف. اسأل مدير الخادم للتأكد من البصمة الجديدة. بمجرد التحقق، قم بتحديث مدخل المضيف في ملف SSH known_hosts الخاص بك وحاول أمر Git مرة أخرى.
repo-ssh-could-not-verify-the-servers = لم يتمكن SSH من التحقق من هوية الخادم. تحقق من البصمة المتوقعة مع المضيف أو مدير الخادم. حاول مرة أخرى أمر Git في محطة طرفية وقبول المفتاح فقط إذا كان البصمة المعروضة مطابقة.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    البصمة المحددة بواسطة SSH: { $fingerprint }

repo-ssh-host-key-changed = تغير مفتاح المضيف SSH
repo-ssh-host-key-needs-verification = مفتاح المضيف SSH بحاجة إلى التحقق

repo-working-in-repositories =
    { $count ->
        [zero] العمل في { $count } مستودعات…
        [two] العمل في { $count } مستودع…
        [one] العمل في { $count } مستودع…
        [few] العمل في { $count } مستودعات…
        [many] العمل في { $count } مستودعًا…
       *[other] العمل في { $count } مستودعًا…
    }

repo-removed-orig-backup-files =
    { $count ->
        [zero] تم حذف { $count } ملفات احتياطية .orig
        [two] تم حذف { $count } ملفات احتياطية .orig
        [one] تم حذف { $count } ملف احتياطي .orig
        [few] تم حذف { $count } ملفات احتياطية .orig
        [many] تم حذف { $count } ملفًا احتياطيًا .orig
       *[other] تم حذف { $count } ملف احتياطي .orig
    }

repo-squash-merge-into = دمج مضغوط { $branch } في { $into }
repo-all = جميع الوظائف
repo-changes = التغييرات
repo-behind = خلف
repo-missing = المفقودون
repo-workspace = مساحة العمل
repo-add-from-hosting-services = إضافة من خدمات الاستضافة
repo-close = إغلاق
repo-search-repositories = البحث في المستودعات
repo-clone-with = استنساخ مع
repo-for-newly-added-repositories = للمستودعات المضافة حديثًا
repo-no-hosting-account-is-connected-connect = لا يوجد حساب استضافة متصل. يرجى توصيل GitHub أو GitLab أو Bitbucket أو Azure DevOps في الأفضليات لقائمة مستودعاتها.
repo-loading-repositories = تحميل المستودعات…
repo-no-repositories = لا توجد مستودعات.
repo-private = القطاع الخاص

repo-add-count-repositories =
    { $count ->
        [zero] إضافة { $count } مستودعات
        [two] إضافة { $count } مستودعات
        [one] إضافة { $count } مستودع
        [few] إضافة { $count } مستودعات
        [many] إضافة { $count } مستودعًا
       *[other] إضافة { $count } مستودعًا
    }

repo-clone-after-adding = استنساخ بعد الإضافة
repo-open-integrations = التكاملات المفتوحة
repo-select-at-least-one-repository = حدد مستودعًا واحدًا على الأقل

repo-added-repositories-to-workspace =
    { $count ->
        [zero] تمت إضافة { $count } مستودع إلى مساحة العمل
        [two] تمت إضافة { $count } مستودع إلى مساحة العمل
        [one] أُضيف { $count } مستودع إلى مساحة العمل
        [few] تمت إضافة { $count } مستودعات إلى مساحة العمل
        [many] تمت إضافة { $count } مستودعًا إلى مساحة العمل
       *[other] تمت إضافة { $count } مستودع إلى مساحة العمل
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [zero] هذه المستودعات موجودة بالفعل في مساحة العمل
        [two] هذان المستودعان موجودان بالفعل في مساحة العمل
        [one] هذا المستودع موجود بالفعل في مساحة العمل
        [few] هذه المستودعات موجودة بالفعل في مساحة العمل
        [many] هذه المستودعات موجودة بالفعل في مساحة العمل
       *[other] هذه المستودعات موجودة بالفعل في مساحة العمل
    }

repo-choose-where-to-clone-the-new = اختر مكان استنساخ المستودعات الجديدة
repo-this-workspace-no-longer-exists = لم يعد هذا الحيز موجودا.
repo-change-workspace-colour = تغيير لون حيز العمل
repo-workspace-colour = لون مساحة العمل
repo-colour = اللون { $number }
repo-export = الصادرات
repo-save-this-workspace-as-a-file = احفظ مساحة العمل هذه كملف للمشاركة أو النسخ الاحتياطي
repo-add-a-folder-a-remote-url = أضف مجلدًا أو عنوان URL بعيدًا أو مستودعًا مستضافًا
repo-add-repositories = إضافة مستودعات

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [zero] { $count } تعارض
                [two] { $count } تعارض
                [one] { $count } تعارض
                [few] { $count } تعارض
                [many] { $count } تعارض
               *[other] { $count } تعارض
            }
        [changes] { $count } مع تغييرات
        [behind] { $count } خلف
       *[missing] { $count } مفقود
    }

repo-read-branch-and-working-copy-status = قراءة حالة الفرع ونسخة العمل مرة أخرى
repo-refresh = تحديث
repo-fetch-every-cloned-repository = جلب كل مستودع منسوخ
repo-pull-all = سحب الكل
repo-pull-every-cloned-repository = سحب كل مستودع منسوخ
repo-open-all = افتح جميع
repo-open-every-cloned-repository-in-tabs = افتح كل مستودع تم استنساخه في علامات تبويب
repo-clone-missing = استنساخ مفقود
repo-clone-the-missing-repositories-that-have = استنسخ المستودعات المفقودة التي لديها مستودع بعيد محفوظ
repo-this-workspace-has-no-repositories-yet = مساحة العمل هذه ليس لديها مستودعات بعد. أضف مجلدًا أو عنوان URL بعيدًا.
repo-no-repositories-to-show = لا توجد مستودعات لعرضها.
repo-no-repositories-match-this-search-or = لا توجد مستودعات تتطابق مع هذا البحث أو المرشح.
repo-choose-where-to-clone-the-missing = اختر مكان استنساخ المستودعات المفقودة
repo-removed-the-repository-from-the-workspace = أزيل المستودع من مساحة العمل
repo-choose-where-to-clone-the-repository = اختر مكان استنساخ المستودع
repo-choose-the-repository-folder = اختار مجلد المستودع
repo-export-workspace = تصدير مساحة العمل
repo-gitcraft-workspace = مساحة عمل GitCraft
repo-could-not-write-the-workspace = لم يكن بالإمكان كتابة مساحة العمل: { $error }
repo-exported-the-workspace-to = تم تصدير حيز العمل إلى { $file }
repo-choose-a-gitcraft-workspace-file = اختر ملف مساحة عمل GitCraft

repo-imported-repositories-into =
    { $count ->
        [zero] تم استيراد { $count } مستودع إلى { $name }
        [two] تم استيراد { $count } مستودع إلى { $name }
        [one] استيراد { $count } مستودع إلى { $name }
        [few] تم استيراد { $count } مستودعات إلى { $name }
        [many] تم استيراد { $count } مستودعًا إلى { $name }
       *[other] تم استيراد { $count } مستودعًا إلى { $name }
    }

repo-remote-url = عنوان URL عن بُعد
repo-local-folder = المجلد المحلي
repo-add-a-local-folder-a-remote = أضف مجلدًا محليًا، أو عنوان URL بعيدًا للاستنساخ لاحقًا، أو مستودعات مفتوحة بالفعل في GitCraft.
repo-browse-hosted-repositories = تصفح المستودعات المستضافة…
repo-add = إضافة
repo-enter-a-repository-url-or-path = أدخل عنوان URL للمستودع أو المسار، بدون خيارات الأوامر
repo-is-not-a-git-repository = { $folder } ليس مستودع Git
repo-choose-a-folder-enter-a-remote = اختار مجلدا، أو أدخل مستودعا بعيدا، أو اختار مستودعا
repo-choose-a-repository-to-add = اختار مستودعاً لإضافة
repo-no-missing-repository-has-a-saved = لا يوجد مستودع مفقود لديه عنوان بعيد محفوظ. استخدم Locate… لربط مجلد موجود.
repo-every-repository-in-this-workspace-is = كل مستودع في مساحة العمل موجود بالفعل على هذه الآلة

repo-cloning-repositories =
    { $count ->
        [zero] استنساخ { $count } مستودعات…
        [two] استنساخ { $count } مستودعات…
        [one] استنساخ { $count } مستودع…
        [few] استنساخ { $count } مستودعات…
        [many] استنساخ { $count } مستودعًا…
       *[other] استنساخ { $count } مستودعًا…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [zero] تم استنساخ { $count } من { $total } مستودعًا، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
        [two] تم استنساخ { $count } من { $total } مستودعًا، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
        [one] تم استنساخ { $count } من مستودع واحد من أصل { $total } مستودعات، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
        [few] تم استنساخ { $count } من { $total } مستودعات، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
        [many] تم استنساخ { $count } من { $total } مستودعًا، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
       *[other] تم استنساخ { $count } من { $total } مستودعًا، لكن مساحة العمل تغيرت في هذه الأثناء. الاستنساخات: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [zero] تم استنساخ { $count } من { $total } مستودعًا
        [two] تم استنساخ { $count } من { $total } مستودعًا
        [one] تم استنساخ { $count } من مستودع واحد من أصل { $total } مستودعات
        [few] تم استنساخ { $count } من { $total } مستودعات
        [many] تم استنساخ { $count } من { $total } مستودع
       *[other] تم استنساخ { $count } من { $total } مستودع
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [zero] تم استنساخ { $count } من { $total } مستودع. { $errors }
        [two] تم استنساخ { $count } من { $total } مستودع. { $errors }
        [one] تم استنساخ { $count } من أصل { $total } من المستودعات. { $errors }
        [few] تم استنساخ { $count } من { $total } مستودع. { $errors }
        [many] تم استنساخ { $count } من { $total } مستودع. { $errors }
       *[other] تم استنساخ { $count } من { $total } مستودع. { $errors }
    }

repo-has-a-different-origin = { $folder } له منشأ مختلف ({ $remote })
repo-linked = مرتبط بـ { $name }
repo-not-cloned = لم يتم استنساخه
repo-folder-not-found = لم يُعثر على المجلد
repo-checking = التحقق…

repo-double-click-to-open =
    { $remote }
    { $path }
    انقر مرتين للفتح

repo-double-click-to-open-2 =
    { $subtitle }
    انقر مرتين للفتح

repo-open-repository = فتح مستودع
repo-fetch-repository = جلب مستودع
repo-pull-repository = سحب مستودع
repo-open-in-file-manager = افتح في مدير الملفات
repo-remove-from-workspace = إزالة من مساحة العمل
repo-clone-this-repository = استنساخ هذا المستودع
repo-clone = استنساخ
repo-use-a-folder-that-already-has = استخدم مجلداً يحتوي بالفعل على هذا المستودع
repo-locate = تحديد الموقع…
repo-unavailable = غير متاح
repo-conflicts = النزاعات
repo-clean = نظيفة
repo-undo-pick = التراجع عن الحل
repo-redo-pick = إعادة الحل
repo-next-unpicked = الكتلة التالية غير المحسومة
repo-search-output = البحث في المخرجات
repo-confirm-output-link = هل تريد فتح هذا الرابط من خروجية التضارب في متصفحك؟
