workspaces-failed = فشلت
workspaces-succeeded = نجح
workspaces-scan-for-repositories = مسح المستودعات

workspaces-checked-folders =
    { $count ->
        [zero] تم فحص { $count } مجلد
        [two] تم فحص { $count } مجلد
        [one] تم فحص { $count } مجلد
        [few] تم فحص { $count } مجلدات
        [many] تم فحص { $count } مجلدًا
       *[other] تم فحص { $count } مجلدًا
    }

workspaces-close = إغلاق

workspaces-repositories-found =
    { $count ->
        [zero] { $count } مستودعات تم العثور عليها
        [two] تم العثور على { $count } مستودع
        [one] تم العثور على { $count } مستودع
        [few] تم العثور على { $count } مستودعات
        [many] تم العثور على { $count } مستودعًا
       *[other] تم العثور على { $count } مستودعًا
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [zero] { $count } أشجار عمل مرتبطة
        [two] { $count } أشجار عمل مرتبطة
        [one] { $count } شجرة عمل مرتبطة
        [few] { $count } أشجار عمل مرتبطة
        [many] { $count } شجرة عمل مرتبطة
       *[other] { $count } شجرة عمل مرتبطة
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [zero] لم يمكن قراءة { $count } مجلد
        [two] لم يمكن قراءة { $count } مجلد
        [one] لم يتمكن من قراءة مجلد { $count }
        [few] لم يمكن قراءة { $count } مجلدات
        [many] تعذر قراءة { $count } مجلدًا
       *[other] تعذر قراءة { $count } مجلدًا
    }

workspaces-filter-discovered-repositories = تصفية المستودعات المكتشفة
workspaces-select-visible = تحديد المرئي
workspaces-clear-visible = مسح المرئي
workspaces-selected-count = { $count } مختارة
workspaces-no-git-working-directories-found = لم يتم العثور على أدلة عمل Git.
workspaces-no-repositories-match-the-filter = لا توجد مستودعات تطابق التصفية.
workspaces-already-in-favorites = في المفضلة
workspaces-review-discovered-repositories = مراجعة المستودعات المكتشفة
workspaces-add-to-favorites = أضف إلى المفضلات

workspaces-added-to-favorites =
    { $count ->
        [zero] تمت إضافة { $count } مستودعات إلى المفضلة
        [two] تمت إضافة { $count } مستودع إلى المفضلة
        [one] أُضيف { $count } مستودع إلى المفضلة
        [few] أُضيف { $count } مستودعات إلى المفضلة
        [many] أُضيف { $count } مستودعًا إلى المفضلة
       *[other] تمت إضافة { $count } مستودع إلى المفضلة
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] تحذير: { $count } الفرع عن بعد سوف يتم حذف. هذا لا يمكن التراجع.
        [few] تحذير: { $count } فروع بعيدة سوف يتم حذفها. هذا لا يمكن إلغاؤه.
        [many] تحذير: { $count } فرعاً بعيدا سوف يتم حذفهم. لا يمكن إلغاء هذا.
       *[other] تحذير: { $count } فرعاً بعيدا سوف يتم حذفهم. لا يمكن إلغاء هذا.
    }

workspaces-older-than-days = أقدم من (الأيام):
workspaces-merge-status = حالة الدمج:
workspaces-any = أي
workspaces-merged = دُمج
workspaces-not-merged = لم يتم الدمج
workspaces-remote-status = حالة المستودع البعيد:
workspaces-has-upstream = لديه مصدر علوي
workspaces-doesnt-have-upstream = لا يوجد مصدر علوي
workspaces-upstream-gone = مصدر علوي مفقود
workspaces-compare-patches-against-the-default-branch = قارن التعديلات مع الفرع الافتراضي. قد يكون للتعديلات المكافئة إيداعات مختلفة.
workspaces-include-squash-and-rebase-merged-changes = تضمين التغييرات المدمجة من squash- و rebase-merged
workspaces-enter-the-age-in-whole-days = أدخل العمر بالأيام الكاملة.

workspaces-eligible-branches-shown =
    { $total ->
        [zero] { $shown } من { $total } فروع مؤهلة
        [two] { $shown } من { $total } فروع مؤهلة
        [one] { $shown } من { $total } فرع مؤهل
        [few] { $shown } من { $total } فروع مؤهلة
        [many] { $shown } من { $total } فرع مؤهل
       *[other] { $shown } من { $total } فرع مؤهل
    }

workspaces-select-all-branches = انتقِ جميع الفروع

workspaces-show-excluded =
    { $action ->
        [hide] إخفاء المستبعد ({ $count })
       *[show] إظهار المستبعد ({ $count })
    }

workspaces-default-branch = الفرع الافتراضي
workspaces-checked-out-at = تم التبديل إلى { $worktree }
workspaces-loading = التحميل…
workspaces-no-branches-match-the-current-filters = لا توجد فروع تتطابق مع المرشحات الحالية
workspaces-equivalent-patch = التعديل المكافئ
workspaces-not-merged-2 = لم يتم الدمج
workspaces-upstream-branch-gone = { $upstream } (مفقود)
workspaces-none = لا شيء
workspaces-upstream = مصدر علوي
workspaces-delete-remote-option = بعيد
workspaces-also-delete-remote-branch = احذف أيضًا الفرع البعيد { $upstream }

workspaces-delete-branches =
    { $count ->
        [zero] احذف { $count } فروع
        [two] احذف { $count } فروع
        [one] حذف فرع { $count }
        [few] حذف { $count } فروع
        [many] حذف { $count } فرعًا
       *[other] حذف { $count } فرعًا
    }

workspaces-clean-up-local-branches = تنظيف الفروع المحلية
workspaces-sparse-checkout = الفحص المتناثر
workspaces-turn-on = تشغيل
workspaces-update = آخر المستجدات
workspaces-turn-off = إيقاف
workspaces-only-files-matching-these-patterns-stay = الملفات التي تتطابق مع هذه الأنماط فقط تبقى في مجلد العمل (واحد لكل سطر، أسلوب .gitignore). كل شيء آخر لا يزال في المستودع.
workspaces-favorites = المفضلة
workspaces-open = فتح
workspaces-recent = الأخيرة
workspaces-search-repositories = البحث في المستودعات
workspaces-scan-folder = مسح المجلد
workspaces-choose-a-folder-to-scan-for = اختار مجلدا للمسح بحثا عن مستودعات Git
workspaces-read-the-working-copy-and-branch = قراءة نسخة العمل وحالة الفرع مرة أخرى
workspaces-refresh-status = تحديث الحالة
workspaces-fetch-all = جلب الكل
workspaces-fetch-all-repositories = جلب جميع المستودعات
workspaces-pull-all = سحب الكل
workspaces-pull-all-repositories = سحب جميع المستودعات
workspaces-location = الموقع
workspaces-repository = مستودع
workspaces-resize-column = إعادة تحديد حجم العمود { $title }
workspaces-branch = فرع
workspaces-remove-all = حذف الكل
workspaces-fetch = جلب { $count }

workspaces-open-repositories =
    { $count ->
        [zero] فتح { $count } مستودعات
        [two] فتح { $count } مستودعات
        [one] فتح { $count } مستودع
        [few] فتح { $count } مستودعات
        [many] فتح { $count } مستودعًا
       *[other] فتح { $count } مستودعًا
    }

workspaces-no-results-found = لم توجد نتائج
workspaces-none-yet = لا يوجد بعد
workspaces-git-operation-running = عملية Git قيد التشغيل
workspaces-add-repository-to-favorites = إضافة المستودع إلى المفضلة
workspaces-remove-repository-from-favorites = أزل المستودع من المفضلات
workspaces-worktree-of = شجرة عمل لـ { $repository }
workspaces-fetch-repository = جلب مستودع
workspaces-open-in-file-manager = افتح في مدير الملفات
workspaces-pull-repository = سحب مستودع
workspaces-remove-repository = إزالة المستودع
workspaces-checked = تم التحقق من { $age }
workspaces-checking = التحقق…
workspaces-the-repository-is-unavailable = المستودع غير متاح.
workspaces-conflicts = النزاعات
workspaces-clean = نظيفة

workspaces-change-count =
    { $count ->
        [zero] { $count } تغييرات
        [two] { $count } تغيير
        [one] { $count } تغيير
        [few] { $count } تغييرات
        [many] { $count } تغيير
       *[other] { $count } تغيير
    }

workspaces-repository-management = إدارة المستودعات
workspaces-no-repositories-to-fetch = لا توجد مستودعات لجلب
workspaces-no-repositories-to-pull = لا توجد مستودعات لسحب
workspaces-wait-for-the-repositories-being-pulled = انتظر حتى تنتهي عمليات سحب أو جلب المستودعات
workspaces-wait-for-the-current-repository-operation = انتظر حتى تنتهي عملية المستودع الحالية قبل استعادة أو سحب هذا الاختيار

workspaces-bulk-progress =
    { $action ->
        [pull] سحب المستودعات ({ $done } من { $total } مكتمل)…
       *[fetch] جلب المستودعات ({ $done } من { $total } مكتمل)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path } - لم يعد المجلد يحتوي على مستودع حيز العمل.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [zero] تم سحب { $done } من { $total } مستودعات
                        [two] تم سحب { $done } من { $total } مستودعات
                        [one] تم سحب { $done } من { $total } مستودع
                        [few] تم سحب { $done } من { $total } مستودعات
                        [many] تم سحب { $done } من { $total } مستودعًا
                       *[other] تم سحب { $done } من { $total } مستودعًا
                    }
               *[fetch]
                    { $total ->
                        [zero] تم جلب { $done } من { $total } مستودعات
                        [two] تم جلب { $done } من { $total } مستودعًا
                        [one] تم جلب { $done } من { $total } مستودع
                        [few] تم جلب { $done } من { $total } مستودعات
                        [many] تم جلب { $done } من { $total } مستودعًا
                       *[other] تم جلب { $done } من { $total } مستودعًا
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [zero] تم سحب { $done } من { $total } مستودعات؛ فشل { $failed }
                        [two] تم سحب { $done } من { $total } مستودعات؛ فشل { $failed }
                        [one] تم سحب { $done } من { $total } مستودع؛ فشل { $failed }
                        [few] تم سحب { $done } من { $total } مستودعات؛ فشل { $failed }
                        [many] تم سحب { $done } من { $total } مستودعًا؛ فشل { $failed }
                       *[other] تم سحب { $done } من { $total } مستودعًا؛ فشل { $failed }
                    }
               *[fetch]
                    { $total ->
                        [zero] تم جلب { $done } من { $total } مستودع؛ فشل { $failed }
                        [two] تم جلب { $done } من { $total } مستودع؛ فشل { $failed }
                        [one] تم جلب { $done } من { $total } مستودع؛ فشل { $failed }
                        [few] تم جلب { $done } من { $total } مستودعات؛ فشل { $failed }
                        [many] تم جلب { $done } من { $total } مستودعًا؛ فشل { $failed }
                       *[other] تم جلب { $done } من { $total } مستودعًا؛ فشل { $failed }
                    }
            }
    }

workspaces-all-repositories = جميع المستودعات
workspaces-all-operations = جميع العمليات
workspaces-any-result = أي نتيجة
workspaces-copy-summary = نسخ الملخص
workspaces-copy-the-time-operation-and-result = نسخ الوقت، العملية والنتيجة لكل مدخل مطابق. الأوامر، المخرجات ومسار المستودع يتم حذفها.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } من { $count } قيد
        [few] { $shown } من { $count } قيود
        [many] { $shown } من { $count } مدخلا
       *[other] { $shown } من { $count } مدخلا
    }

workspaces-no-activity-matches-these-filters = لا يوجد نشاط يطابق هذه الفلاتر.
workspaces-no-git-activity-yet = لا يوجد نشاط Git بعد.
workspaces-command-duration = مدة الأمر
workspaces-command-took-at-least-2-seconds = استغرق الأمر 2 ثانية على الأقل
workspaces-open-conflict = النزاع المفتوح
workspaces-review-stash = مراجعة حفظ مؤقت
workspaces-activity-log = سجل النشاط
workspaces-plan-main-window = النافذة الرئيسية و Git اليومي
workspaces-stage-1 = المرحلة 1
workspaces-tabs-toolbar-panels-commit-graph-stage = علامات تبويب، شريط أدوات، لوحات، رسم بياني للإيداعات · تجهيز، إيداع، تعديل، التخلص · فروع، علامات، حفظ مؤقت · جلب، سحب، دفع · التراجع / إعادة، بحث، سجل النشاط
workspaces-plan-deeper-graph-and-diffs = رسم بياني ومقارنات أعمق
workspaces-hunk-inline-split-diffs-line-staging = اختلافات مقاطع / داخلية / مقسمة، تجهيز الأسطر، التعديل والحفظ · سجل الملفات و blame · المزيد من أعمدة الرسم البياني، فروع منفردة / إخفاء · مقارنة الإيداعات، تحميل المزيد من السجل، اختلافات الصور
workspaces-stage-2 = المرحلة 2
workspaces-interactive-rebase-merge-conflict-tool-reword = إعادة أساس تفاعلية · أداة تعارض الدمج · إعادة صياغة، دمج، حذف
workspaces-rewriting-history-and-conflicts = إعادة كتابة التاريخ والصراعات
workspaces-stage-3 = المرحلة 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = المستودعات البعيدة، أشجار العمل، الوحدات الفرعية · Gitflow، LFS · مدير بيانات الاعتماد، SSH، GPG · قائمة انتظار المهام مع التقدم
workspaces-repository-management-and-accounts = إدارة المستودعات والحسابات
workspaces-stage-4 = المرحلة 4
workspaces-command-palette-built-in-terminal-workspaces = قائمة الأوامر · محطة طرفية مدمجة · مساحات عمل، ملف تعريفي، تفضيلات · مواضيع
workspaces-productivity = الإنتاجية
workspaces-stage-5 = المرحلة 5
workspaces-online-services-ai-and-shipping = الخدمات عبر الإنترنت، الذكاء الاصطناعي والشحن
workspaces-pull-requests-issues-launchpad-cloud-patches = طلبات السحب، المشكلات، Launchpad · تصحيحات السحابة، الفرق · مساعدو الذكاء الاصطناعي، وكلاء العرض · المثبتات والتحديثات
workspaces-stage-6 = المرحلة 6
workspaces-gitcraft-feature-plan = خطة مميزات GitCraft
workspaces-plan-done = تم
workspaces-plan-in-progress = قيد التنفيذ
workspaces-plan-planned = مخطط له
workspaces-workspace-heading = مساحة العمل
workspaces-repositories-shown = { $shown } من { $total } مبيَّنة
workspaces-workspaces = مساحات العمل
workspaces-workspace = مساحة العمل
workspaces-deleted-the-workspace = حذف مساحة العمل
workspaces-workspaces-heading = مساحات العمل
workspaces-new-workspace = حيز العمل الجديد
workspaces-import = الواردات
workspaces-editor-workspace-file = ملف حيز العمل للمحرر…
workspaces-gitcraft-workspace-file = ملف مساحة عمل GitCraft…
workspaces-all-workspaces = ← جميع مساحات العمل
workspaces-choose-a-code-workspace-file = اختار ملف .code-workspace
workspaces-editor-workspace = حيز عمل المحرر
workspaces-created-the-workspace = أنشئ حيز العمل { $name }
workspaces-search-workspaces = البحث عن مساحات العمل
workspaces-no-workspaces-yet-create-one-to = لا توجد مساحات عمل بعد. أنشئ واحدة لتجميع المستودعات.
workspaces-no-workspaces-match-this-search = لا توجد مساحات عمل تتطابق مع هذا البحث.

workspaces-repository-count =
    { $count ->
        [zero] { $count } مستودعات
        [two] { $count } مستودعات
        [one] { $count } مستودع
        [few] { $count } مستودعات
        [many] { $count } مستودعًا
       *[other] { $count } مستودعًا
    }

workspaces-repository-count-missing =
    { $count ->
        [zero] { $count } مستودعات · { $missing } مفقود
        [two] { $count } مستودعات · { $missing } مفقود
        [one] { $count } مستودع · { $missing } مفقود
        [few] { $count } مستودعات · { $missing } مفقود
        [many] { $count } مستودعًا · { $missing } مفقود
       *[other] { $count } مستودعًا · { $missing } مفقود
    }

workspaces-delete-workspace = حذف مساحة العمل
workspaces-export-workspace = تصدير مساحة العمل
workspaces-edit-workspace = تحرير مساحة العمل
workspaces-edit-the-workspace-name-and = تغيير اسم مساحة العمل ولونها
workspaces-save-changes = حفظ التغييرات
workspaces-concurrent-edit = تغيّر الملف الشخصي أو قائمة مساحات العمل في نافذة أخرى. تحقّق من مساحة العمل الحالية وحاول مجددًا.
workspaces-updated-the-workspace = تم تحديث مساحة العمل { $name }
workspaces-this-workspace = هذا الحيز العمل
workspaces-delete-the-workspace = هل تحذف مساحة العمل { $name }؟
workspaces-its-repositories-stay-on-disk-only = تبقى مستودعاتها على القرص، ويتم إزالة مساحة العمل فقط.
workspaces-cancel = إلغاء
workspaces-select-a-workspace-to-see-its = انقر على مساحة عمل لرؤية مستودعاتها وإجراءاتها.
workspaces-workspace-name = اسم حيز العمل
workspaces-open-or-clone-some-repositories-first = افتح أو استنسخ بعض المستودعات أولاً، أو أضفها من لوحة معلومات مساحة العمل.
workspaces-repositories = المستودعات
workspaces-clear = مسح
workspaces-select-all = تحديد الكل
workspaces-create-workspace = إنشاء مساحة عمل
