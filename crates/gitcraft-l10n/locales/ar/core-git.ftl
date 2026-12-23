core-git-the-branch-commit-or-push-destination = تغير وجهة الفرع أو الإيداع أو الدفع أثناء التحقق من المستودع البعيد.
core-git-force-push-requires-a-local-branch = يتطلب الدفع القسري فرعًا محليًا.
core-git-the-current-branch-is-no-longer = الفرع الحالي غير متاح.
core-git-set-a-single-push-destination-for = حدد وجهة دفع واحدة لهذا الفرع قبل الدفع القسري.
core-git-this-push-mapping-requires-an-explicit = يتطلب هذا الدفع تعيين وجهة صريح قبل الدفع القسري.
core-git-the-push-destination-could-not-be = تعذر تحديد وجهة الدفع.
core-git-force-push-requires-a-branch-destination = يتطلب الدفع القسري وجهة فرع.
core-git-force-push-requires-one-explicitly-reviewed = يتطلب الدفع القسري رابط دفع تمت مراجعته صراحةً.

core-git-enter-a-name =
    { $kind ->
        [branch] أدخل اسم الفرع.
       *[tag] أدخل اسم الوسم.
    }

core-git-unknown-git-reference-type = نوع مرجع Git غير معروف.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] أدخل اسم فرع صحيح. يحتفظ Git بالشرطات الافتتاحية وبعض الحروف.
       *[tag] أدخل اسم علامة صحيحة. Git يحتفظ الشرطات الافتتاحية وبعض الحروف.
    }

core-git-no-local-changes-to-save = لا توجد تغييرات محلية للحفظ
core-git-there-are-no-changes-to-discard = لا توجد تغييرات للتجاهل.
core-git-resolve-the-conflicts-in-working-changes = حل التعارضات في التغييرات قيد العمل. تم الاحتفاظ بحفظ مؤقت.
core-git-pulled-successfully-but-reapplying-your-local = تم سحب بنجاح، ولكن إعادة تطبيق التغييرات المحلية تسببت في تنازع.
core-git-checkout-and-restore-stashed-changes = استدعاء { $to } واستعادة التغييرات المحفوظة مؤقتًا.
core-git-undo-checkout = التبديل إلى { $to }
core-git-create-branch = إنشاء فرع { $name }
core-git-delete-branch = حذف فرع { $name }
core-git-undo-rename-branch = يعاد تسمية البنود من { $from } إلى { $to }
core-git-create-tag = إنشاء وسم { $name }
core-git-undo-reset = إعادة تعيين
core-git-delete-tag = حذف وسم { $name }
core-git-discard-changes = تجاهل التغييرات
core-git-undo-history-exceeds-the-storage-limit = تجاوز إلغاء التاريخ الحد الأقصى للتخزين.
core-git-undo-history-is-not-a-regular-file = تاريخ الإلغاء ليس ملفًا عاديًا.
core-git-invalid-undo-storage-path = مسار تخزين التراجع غير صالح.
core-git-operation-branch = فرع
core-git-operation-checkout = تبديل
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = إيداع
core-git-operation-configuration = التفضيلات
core-git-operation-fetch = جلب
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = فحص
core-git-operation-merge = دمج
core-git-operation-other = مصادر أخرى
core-git-operation-patch = تصحيح (Patch)
core-git-operation-pull = سحب
core-git-operation-push = دفع
core-git-operation-rebase = إعادة التأسيس
core-git-operation-remote = بعيد
core-git-operation-repository-setup = إعداد المستودع
core-git-operation-revert = التراجع
core-git-operation-stage = تجهيز
core-git-operation-stash = حفظ مؤقت
core-git-operation-submodule = الوحدة الفرعية
core-git-operation-tag = وسم
core-git-operation-undo = تراجع
core-git-operation-working-changes = التغييرات قيد العمل
core-git-operation-worktree = شجرة عمل
core-git-save-undo-history = حفظ سجل التراجع
core-git-cancelled = الملغاة
core-git-finish-or-abort-the-current-merge = إنهاء أو إلغاء عملية الدمج أو إعادة الأساس أو التشغيل الحالي قبل الحفظ المؤقت. تم الاحتفاظ بحالة التعارض.
core-git-choose-how-to-handle-your-uncommitted = اختر كيفية التعامل مع التغييرات غير الملتزم بها قبل الاستدعاء.

core-git-could-not-save-local-changes-in =
    تعذر حفظ التغييرات المحلية في حفظ مؤقت.

    { $message }

core-git-could-not-verify-the-stash-git = تعذر التحقق من حفظ Git الذي تم إنشاؤه. راجع الحفظات المؤقتة قبل التبديل.
core-git-your-local-changes-are-saved-in = تم حفظ التغييرات المحلية الخاصة بك في حفظ مؤقت { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } لم يعد متاحاً. تجديد المستودع وحاول مرة أخرى.
core-git-squashed-review-and-commit-the-staged = ضغط { $ref_name }؛ راجع وقم بإيداع الملفات المجهزة.
core-git-merged = دمج { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = هدف الاستدعاء غير متاح. قم بتحديث المستودع وحاول مرة أخرى.
core-git-already-checked-out = تم التحقق منها بالفعل { $target }
core-git-changes-before-checking-out = التغييرات قبل التبديل إلى { $target }
core-git-checked-out = تم التبديل إلى { $target }

core-git-local-changes-block-this-checkout =
    يمنع التغييرات المحلية هذا التبديل.

    { $message }

core-git-that-remote-branch-is-no-longer = هذا الفرع البعيد لم يعد متاحاً. تحديث المستودع وحاول مرة أخرى.
core-git-local-branch-does-not-track-create = الفرع المحلي '{ $local }' لا يتتبع '{ $remote_branch }'. أنشئ فرعًا محليًا باسم مختلف من الإيداع البعيد المحدد، أو قم بتغيير مصدره صراحةً قبل استنساخه.
core-git-changes-before-checking-out-2 = التغييرات قبل التبديل إلى { $remote_branch }
core-git-the-local-branch-changed-during-checkout = تغير الفرع المحلي أثناء التبديل. قم بالتحديث وحاول مرة أخرى.

core-git-the-local-branch-is-checked-out =
    { $error }

    تم التبديل إلى الفرع المحلي { $local }.

core-git-the-local-branch-changed-during-the = الفرع المحلي تغير خلال التقدم السريع. تحديث ومراجعة حالته الحالية.
core-git-checked-out-and-fast-forwarded-it = تم استنساخ { $local } وتم تحديثه بسرعة إلى { $remote_branch }
core-git-fast-forwarded-to = { $local } إلى { $remote_branch }
core-git-undo-fast-forward = تقديم سريع للفرع { $branch }
core-git-checked-out-2 = تم التبديل إلى { $local }
core-git-is-already-up-to-date-with = { $local } محدث بالفعل مع { $remote_branch }.
core-git-is-ahead-of = { $local } متقدم عن { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } قد انفصلت عن { $remote_branch }. دمج أو إعادة الأساس للجمع بينهما.
core-git-checked-out-3 = تم استنساخ { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = تغير { $message } { $remote_branch } أثناء التبديل، لذا لم يتم ربط { $local } به. قم بالتبديل مرة أخرى لربطه.
core-git-could-not-be-linked-to = { $message } { $local } لم يكن بالإمكان ربطها بـ { $remote_branch }: { $detail }
core-git-linked-to = ربط { $local } بـ { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = اختر أحد آباء هذا الالتزام الاندماجي (1–{ $count }).
core-git-cherry-picked-commit = تم اختيار إيداع
core-git-reverted-commit = تم التراجع عن إيداع
core-git-the-selected-stash-no-longer-exists = لم يعد حفظ مؤقت المحدد موجودًا. قم بتحديث قائمة الحفظ المؤقت وحاول مرة أخرى.
core-git-staged = مجهّزة
core-git-unstaged = غير مجهّزة
core-git-staged-all-changes = تم تجهيز جميع التغييرات
core-git-unstaged-all-changes = أُزيلت جميع التغييرات من منطقة التجهيز
core-git-the-file-has-no-containing-folder = الملف ليس به مجلد.
core-git-only-regular-files-inside-the-current = لا يمكن حذف سوى الملفات العادية داخل دليل العمل الحالي.
core-git-this-file-is-no-longer-in = هذا الملف لم يعد في التغييرات العاملة. تحديث قبل حذفه.
core-git-could-not-delete = تعذر حذف { $file }: { $error }
core-git-deleted-from-the-working-directory = تم حذف { $file } من دليل العمل
core-git-the-working-changes-no-longer-match = التغييرات في العمل لم تعد تطابق هذه المعاينة. راجعها مرة أخرى قبل التخلص منها.
core-git-restored-discarded-changes = استعادة التغييرات التي تم تجاهلها
core-git-resolve-and-stage-every-conflicted-file = حل وقم بتجهيز كل ملف متضارب قبل الالتزام. لا يمكن لـ Commit All حل التعارضات تلقائيًا.
core-git-type-a-commit-summary-first = أدخل ملخص إيداع أولاً
core-git-amend-commit = تعديل الإيداع
core-git-undo-commit = إيداع
core-git-amended-previous-commit = تم تعديل الإيداع السابق
core-git-committed = الملتزم بها
core-git-the-pull-request-has-an-invalid = طلب السحب يحتوي على إيداع مصدر غير صالح.
core-git-the-pull-request-changed-during-checkout = تغير طلب السحب أثناء التبديل. قم بتحديثه وحاول مرة أخرى.
core-git-checked-out-the-pull-requests-source = تم استنساخ التزام مصدر طلب السحب

core-git-created-branch-but-could-not-check =
    تم إنشاء الفرع { $name }، ولكن تعذر التبديل إليه.

    { $message }

core-git-created-and-checked-out = تم إنشاء والتبديل إلى { $name }
core-git-created-branch = الفرع المنشأ { $name }
core-git-the-local-branch-is-protected-or = الفرع المحلي محمي أو لم يعد يطابق إيداع الدمج.
core-git-deleted = حذف { $name }
core-git-the-remote-branch-is-no-longer = الفرع النائي لم يعد مكيفا.
core-git-the-remote-branch-name-is-invalid = اسم الفرع النائي غير صحيح.
core-git-deleted-2 = تم حذف { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = تغير مصدر الفرع. قم بالتحديث وحاول مرة أخرى.
core-git-the-branchs-upstream-configuration-has-several = إعداد مصدر الفرع يحتوي على عدة إدخالات. قم بإصلاحه قبل حذف الفرع البعيد.
core-git-the-branchs-upstream-isnt-a-remote = فرع هذا ليس فرعًا بعيدًا.
core-git-pushes-to-several-or-no-addresses = يقوم { $remote } بدفع إلى عدة عناوين أو لا شيء. احذف { $remote_branch } بشكل منفصل.
core-git-could-not-check-s-default-branch = لم يكن من الممكن التحقق من الفرع الافتراضي لـ { $remote }، لذلك لم يتم حذف أي شيء: { $message }
core-git-doesnt-report-a-default-branch-so = لا يبلغ { $remote } عن فرع افتراضي، لذا لم يتم حذف أي شيء. احذف { $remote_branch } بشكل منفصل.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } هو الفرع الافتراضي للمستودع البعيد. احذف { $name } فقط، أو قم بتغيير الفرع الافتراضي على خدمة الاستضافة أولاً.
core-git-deleted-locally-could-not-delete = تم حذف { $name } محلياً. تعذر حذف { $remote_branch }: { $message }
core-git-deleted-and = تم حذف { $name } و { $remote_branch }
core-git-renamed-to = أعيد تسميتها من { $old } إلى { $new }
core-git-created-tag = إنشاء وسم { $name }
core-git-deleted-tag = حذف وسم { $name }
core-git-choose-a-valid-tag-name = اختر اسم علامة صحيح.
core-git-the-selected-remote-no-longer-exists = لم يعد المستودع البعيد المحدد موجودًا.
core-git-local-tag-no-longer-exists = وسم { $name } المحلي لم يعد موجودًا.

core-git-pushed-tag =
    { $action ->
        [delete] تم حذف وسم { $name } من { $remote }
       *[push] تم دفع وسم { $name } إلى { $remote }
    }

core-git-fetched-all-remotes = تم جلب جميع المستودعات البعيدة
core-git-check-out-a-local-branch-before = تحقق من الفرع المحلي قبل السحب.
core-git-set-an-upstream-branch-before-pulling = حدد فرعاً في أعلى النهر قبل السحب
core-git-pulled-fast-forward-only = تم سحب (fast-forward فقط)
core-git-pulled-rebase = تم سحب (rebase)
core-git-pulled = تم سحب
core-git-pull-local-branch = سحب (فرع محلي)
core-git-review-the-branch-and-destination-again = راجع الفرع والوجهة مرة أخرى قبل الدفع القسري.
core-git-the-branch-commit-push-destination-or = تغير الفرع، أو الإيداع، أو وجهة الدفع أو طرف البعيد بعد التأكيد. راجع الدفع مرة أخرى.
core-git-pushed-the-reviewed-commit = تم دفع الإيداع المراجع
core-git-push-is-not-available-when-in = الدفع (push) غير متاح عند التواجد في حالة HEAD منفصلة (detached HEAD)
core-git-this-repository-has-no-remote-to = هذا المستودع ليس لديه بعيد للدفع إليه. أضف واحدًا أولاً.
core-git-pushed-2 = دفع { $branch }
core-git-force-pushed = دفع بالقوة { $name }
core-git-local-branch-no-longer-exists = فرع { $branch } المحلي لم يعد موجودًا.
core-git-choose-a-server-remote-for-this = اختر خادماً عن بعد لهذا الفرع قبل الدفع.
core-git-the-branch-upstream-must-point-to = ويجب أن يشير الفرع الموجود في أعلى المجرى إلى فرع بعيد.
core-git-the-branch-no-longer-exists = ولم يعد الفرع موجودا.
core-git-the-branchs-upstream-changed-during-the = تغيرت وجهة فرع البعيد أثناء الجلب. حاول مرة أخرى.
core-git-the-branch-or-its-upstream-no = الفرع أو رأسه لم يعد موجودا.
core-git-is-up-to-date-with = { $branch } محدث مع { $ref_name }
core-git-stashed-changes = التغييرات المحفوظة مؤقتًا
core-git-finish-or-abort-the-current-git = أكمل أو ألغِ عملية Git الحالية قبل حفظ (stash) جزء (hunk).
core-git-stashed-the-selected-changes = تم حفظ التغييرات المحددة مؤقتاً
core-git-popped-stash = استعادة حفظ مؤقت
core-git-applied-stash = تطبيق حفظ مؤقت
core-git-created-from-stash = إنشاء { $name } من حفظ مؤقت
core-git-resolve-the-unmerged-files-before-deleting = حل الملفات غير المدمجة قبل حذف الحفظ المؤقت (stash).
core-git-deleted-stash = حذف حفظ مؤقت
core-git-choose-a-soft-mixed-or-hard = اختر إعادة تعيين ناعمة، مختلطة، أو صلبة.
core-git-reset-branch = إعادة تعيين الفرع
core-git-rebase-onto = إعادة أساس على { $ref_name }
core-git-rebased-onto = إعادة أساس على { $ref_name }
core-git-the-git-operation-changed-review-the = تغيرت عملية Git. انظر إلى الحالة الحالية قبل الإلغاء.
core-git-merge-aborted = أُحبط الدمج بنجاح
core-git-unsupported-recovery-command = أمر استرداد غير مدعوم.
core-git-git-operation-updated = تم تحديث عملية Git
core-git-rebase-aborted = أُلغيت عملية إعادة التأسيس بنجاح
core-git-rebase-paused-amend-or-split-the = إعادة الأساس (rebase) متوقفة. عدّل (amend) أو قسّم (split) الإيداع (commit)، ثم اختر متابعة إعادة الأساس (Continue Rebase).
core-git-undo-rebase = إعادة التأسيس
core-git-rebase-continued = استمرار إعادة الأساس
core-git-skipped-commit = تخطي إيداع
core-git-remote-refs-changed = تغيرت المراجع البعيدة
core-git-reset-the-current-bisect-before-starting = أعد تعيين الترتيب الحالي قبل البدء بأي ترتيب آخر.
core-git-no-bisect-is-in-progress = لا يوجد مسار تتبع (bisect) قيد التنفيذ.
core-git-finish-the-current-git-operation-and = أكمل عملية Git الحالية وقم بالإيداع (commit) أو حفظ التغييرات المتبعة (stash) أولاً.
core-git-choose-a-commit-for-this-bisect = اختر إيداع لهذه الخطوة من Bisect.
core-git-git-could-not-resolve-the-selected = لم يستطع Git حل التسليم المختار.
core-git-choose-a-known-good-ancestor-of = اختر سلفًا معروفًا جيدًا للإيداع السيئ.
core-git-the-first-bad-commit-is-known = الإيداع السيئ الأول معروف. أعد تعيين هذا الترتيب لإنهاء العملية.
core-git-unknown-bisect-action = إجراء ثنائي غير معروف.
core-git-bisect-reset = إعادة تعيين Bisect
core-git-bisect-updated = تحديث التجزئة
core-git-repository-maintenance-completed = اكتمل صيانة المستودع.
core-git-commit-graph-updated = تم تحديث مخطط الإيداعات
core-git-choose-a-supported-maintenance-task = اختار مهمة صيانة مدعومة.
core-git-choose-an-existing-remote = اختر جهازاً عن بعد موجوداً
core-git-this-fetch-option-is-no-longer = هذا خيار الجلب لم يعد متاحًا للبعيد المحدد.
core-git-fetched-repository-history = جلب سجل المستودع
core-git-fetched = { $remote }: { $changes } تم الحصول عليها

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [zero] { $count } فروع تم تحديثها
                [two] { $count } فروع تم تحديثها
                [one] { $count } فرع تم تحديثه
                [few] { $count } فروع تم تحديثها
                [many] { $count } فرع تم تحديثها
               *[other] { $count } فرع تم تحديثها
            }
        [added]
            { $count ->
                [zero] { $count } فروع مضافة
                [two] تمت إضافة { $count } فرع
                [one] تمت إضافة { $count } فرع
                [few] تمت إضافة { $count } فروع
                [many] تمت إضافة { $count } فرعًا
               *[other] تمت إضافة { $count } فرعًا
            }
       *[deleted]
            { $count ->
                [zero] تم حذف { $count } فروع
                [two] تم حذف { $count } فرع
                [one] تم حذف { $count } فرع
                [few] تم حذف { $count } فروع
                [many] تم حذف { $count } فرعًا
               *[other] تم حذف { $count } فرعًا
            }
    }

core-git-fetched-remote-branches-already-up-to = تم جلب { $remote }: فروع البعيد محدثة بالفعل.
core-git-fetched-2 = تم جلب { $remote }
core-git-remote-updated = تم تحديث المستودع البعيد
core-git-removed-remote = تم إزالة المستودع البعيد { $name }
core-git-worktree-created-at = تم إنشاء شجرة عمل في { $path }
core-git-worktree-locked = تم قفل شجرة العمل
core-git-worktree-unlocked = تم إلغاء قفل شجرة العمل
core-git-submodule-added = تمت إضافة المستودع الفرعي
core-git-submodules-updated = تم تحديث المستودعات الفرعية
core-git-updated-the-submodule-url = تم تحديث رابط المستودع الفرعي
core-git-the-submodule-has-local-work-commit = يحتوي المستودع الفرعي (submodule) على أشجار عمل محلية. قم بالإيداع (commit) أو حفظ (stash) أو قم بعمل نسخة احتياطية منه قبل إزالته.
core-git-the-submodule-folder-contains-local-files = مجلد النموذج الفرعي يحتوي على ملفات محلية. قم بنسخها احتياطياً قبل إزالتها.
core-git-removed-submodule = تم إزالة المستودع الفرعي { $path }
core-git-its-upstream-changed = { $branch } (تغير في المصدر)

core-git-deleted-branches =
    { $count ->
        [zero] تم حذف { $count } فروع
        [two] تم حذف { $count } فرع
        [one] تم حذف { $count } فرع
        [few] تم حذف { $count } فروع
        [many] تم حذف { $count } فرعًا
       *[other] تم حذف { $count } فرعًا
    }

core-git-could-not-delete-2 = لم يتسن حذف: { $failed }
core-git-opening-in-the-diff-tool = فتح { $file } في أداة الاختلاف.
core-git-opening-in-the-merge-tool = فتح { $file } في أداة الدمج
core-git-the-branch-changed-while-recompose-was = الفرع تغير بينما كان Recompose مفتوحاً. انظر إلى التغييرات مرة أخرى.
core-git-the-staged-files-changed-while-recompose = تغيرت الملفات المجهزة (staged files) أثناء فتح Recompose. راجع التغييرات مرة أخرى.
core-git-the-proposed-commits-no-longer-cover = الإيداعات المقترحة لم تعد تغطي الملفات لإعادة التكوين.
core-git-partially-composed-commits = إيداعات جزئية
core-git-commit-of-completed-commits-remain-and = تم الالتزام بـ { $number } من أصل { $total }: { $message }. تبقى الالتزامات المكتملة ويمكن التراجع عنها.
core-git-the-recomposed-tree-differs-from-the = الشجرة المعاد تركيبها تختلف عن الأصلية

core-git-composed-commits =
    { $count ->
        [zero] { $count } إيداعات مدمجة
        [two] { $count } إيداع مدمج
        [one] { $count } إيداع مُركَّب
        [few] { $count } إيداع مدمج
        [many] { $count } إيداع مُركَّب
       *[other] { $count } إيداع مُركَّب
    }

core-git-created-commits =
    { $count ->
        [zero] تم إنشاء { $count } إيداعات
        [two] تم إنشاء { $count } إيداع
        [one] تم إنشاء { $count } إيداع
        [few] تم إنشاء { $count } إيداعات
        [many] تم إنشاء { $count } إيداع
       *[other] تم إنشاء { $count } إيداع
    }

core-git-stash-the-selected-rename-by-itself = حفظ مؤقت التسمية المحدد تلقائيًا.
core-git-discard-the-selected-rename-by-itself = تجاهل إعادة التسمية (rename) المحددة بمفردها.
core-git-stashed-rename-to = حفظ مؤقت التسمية إلى { $destination }
core-git-stashed-1-file = تم حفظ 1 ملف مؤقتًا
core-git-cannot-stash-changes-one-of-the = لا يمكن حفظ التغييرات (stash changes) - أحد الملفات لا يحتوي على أي تغييرات للحفظ المؤقت.

core-git-stashed-files =
    { $count ->
        [zero] حفظ مؤقت { $count } ملفات
        [two] تم حفظ { $count } ملف مؤقتًا
        [one] تم حفظ { $count } ملف مؤقتًا
        [few] حفظ مؤقت { $count } ملفات
        [many] حفظ مؤقت { $count } ملفًا
       *[other] حفظ مؤقت { $count } ملفًا
    }

core-git-commit-or-unstage-your-staged-changes = قم بالإيداع (commit) أو إلغاء تجهيز (unstage) التغييرات المجهزة (staged changes) قبل تطبيق ملف محفوظ مؤقتاً (stashed file).
core-git-stash-or-commit-the-current-changes = احفظ أو أَدّعِ التغييرات الحالية في { $path } قبل تطبيق نسختها المحفوظة مؤقتًا.
core-git-took-from-the-stash = أخذ { $path } من الحفظ المؤقت
core-git-that-change-could-not-be-found = لم يتم العثور على هذا التغيير في الإيداع.
core-git-could-not-revert-the-hunk-has = تعذر التراجع عن الكتلة: { $error } ({ $file } تغير منذ ذلك الالتزام)
core-git-revert-hunk-in = التراجع عن كتلة في { $file }
core-git-reverted-the-change-in-it-is = تم التراجع عن التغيير في { $file }؛ إنه الآن تغيير غير مُثبَّت.
core-git-the-hunk-could-not-be-reverted = لم يتم التراجع عن الكتلة لأن { $file } قد تغير منذ: { $error }
core-git-patch-applied = تم تطبيق التصحيح
core-git-git-lfs-enabled-for-this-repository = تم تمكين Git LFS لهذا المستودع
core-git-lfs-now-tracks = LFS يتتبع الآن { $pattern }
core-git-lfs-no-longer-tracks = LFS لم يعد يتتبع { $pattern }
core-git-lfs-files-downloaded = تم تنزيل ملفات LFS
core-git-download-lfs-object = تنزيل كائن LFS
core-git-lfs-object-downloaded-to-the-local = تم تنزيل كائن LFS إلى ذاكرة التخزين المؤقت المحلية
core-git-restore-lfs-file = استعادة ملف LFS
core-git-restored-the-lfs-working-file = استعادة ملف العمل LFS
core-git-cache-cleanup-requires-a-remote-that = تنظيف الخزن المؤقت يتطلب جهازا عن بعد يدعم التحقق من دفعات Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = تغيّرت ذاكرة التخزين المؤقت لـ LFS. عاين عملية التنظيف مجددًا قبل حذف الكائنات.
core-git-git-lfs-cache-cleaned-up = تم تنظيف ذاكرة التخزين المؤقت لـ Git LFS
core-git-locked = تم قفل { $path }
core-git-unlocked = إلغاء قفل { $path }
core-git-added-to-gitignore = أضيف { $pattern } إلى .gitignore
core-git-sparse-checkout-updated = تحديث استخراج متناثر
core-git-sparse-checkout-turned-off = تم إيقاف تشغيل استخراج متناثر
core-git-gitflow-has-been-initialized = تم تهيئة Gitflow

core-git-started =
    { $kind ->
        [feature] بدء الميزة '{ $name }'
        [release] بدء الإصدار '{ $name }'
       *[hotfix] بدء الإصلاح السريع '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = الفرع أو الوسم تغير بعد مراجعة. افتح مسبقاً إتمام Gitflow مرة أخرى.

core-git-finished =
    { $kind ->
        [feature] الانتهاء من الميزة '{ $name }'
        [release] الانتهاء من الإصدار '{ $name }'
       *[hotfix] الانتهاء من الإصلاح السريع '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = اختر إيداعًا على الفرع المُفهرس لتصحيحه.
core-git-finish-the-current-git-operation-before = إنهاء عملية Git الحالية قبل إنشاء تسليم إصلاح.
core-git-fixup-commit = إيداع تصحيحي
core-git-created-fixup-commit-from-staged-changes = تم إنشاء إيداع تصحيحي من الملفات المجهزة.
core-git-the-branch-tip-or-base-changed = الفرع، أو النهاية، أو القاعدة تغيرت بعد أن تم إعداد هذه الخطة. أعيد فتح المخطط واستعراض التاريخ الحالي.
core-git-interactive-rebase = إعادة أساس تفاعلية
core-git-rebase-complete = تم الانتهاء من إعادة الأساس
core-git-the-rebase-paused-check-conflicts-or = تم إيقاف إعادة الأساس (rebase). تحقق من التعارضات أو سجل نشاط Git، ثم استمر، تخطي، أو ألغِ إعادة الأساس.
core-git-the-cherry-pick-target-changed-review = تغير هدف السحب بالخيار (cherry-pick). راجع الإيداعات المحددة مرة أخرى.
core-git-interactive-cherry-pick = اختيار وتحديد (cherry pick) تفاعلي
core-git-cherry-pick-complete = تم الانتهاء من اختيار وتحديد (cherry pick)
core-git-choose-the-files-to-restore = اختر الملفات التي تريد استعادتها.
core-git-none-of-these-files-exist-in = لا يوجد أي من هذه الملفات في ذلك الإيداع.
core-git-the-changes-were-kept-in-stashes = تم الاحتفاظ بالتغييرات في الحفظ المؤقت (Stashes). تعذر حفظ نسخة الاستعادة الاحتياطية.: { $message }

core-git-restored-files-from =
    { $count ->
        [zero] استعادة { $count } ملف من { $commit }
        [two] استعادة { $count } ملف من { $commit }
        [one] استعادة { $count } ملف من { $commit }
        [few] استعادة { $count } ملفات من { $commit }
        [many] استعادة { $count } ملفًا من { $commit }
       *[other] استعادة { $count } ملف من { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = اختار محتوى النزاع الحالي أو الوارد.
core-git-is-no-longer-an-unresolved-file = { $path } لم يعد ملفاً غير مكتمل، فتحديث تغييراته أولاً.
core-git-could-not-back-up = تعذر النسخ الاحتياطي لـ { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    تعذر استعادة { $path }: { $error }. المحتويات الأصلية محفوظة في { $recovery }

core-git-took-current = أخذت التيار
core-git-took-incoming = تم استلام التحديث
core-git-marked-resolved = تم وضع علامة "تم الحل"
core-git-marked-conflicted = تم تمييز تعارض
core-git-conflict-content-cannot-be-decoded = محتوى التعارض يحتوي على بايتات غير قابلة لفك التشفير. اختر ترميز المستودع أو قم بتحويل المخرجات المراجعة إلى UTF-8 بشكل صريح.
core-git-saved-and-resolved = تم الحفظ وحل { $file }
core-git-the-branch-or-target-no-longer = الفرع أو الهدف لم يعد موجوداً. تحديث المستودع وحاول مرة أخرى.
core-git-fast-forwarded-to-2 = { $ref_name } إلى { $target }
core-git-open-the-worktree-that-has-checked = افتح شجرة العمل التي تم استخراج { $ref_name } منها قبل إجراء التقديم السريع (fast-forwarding).
core-git-cannot-be-fast-forwarded-to = { $ref_name } لا يمكن أن يتقدم بسرعة إلى { $target }.
core-git-upstream-removed = تمت إزالة المصدر العلوي
core-git-now-tracks = { $branch } الآن تتبع { $upstream }
core-git-stash-message-updated = تم تحديث رسالة حفظ مؤقت
core-git-remote-added = تمت إضافة مستودع بعيد

core-git-undo-discard =
    { $what ->
        [lines] تجاهل الأسطر في { $file }
       *[hunk] تجاهل الكتلة في { $file }
    }

core-git-select-commits-to-cherry-pick = حدد الإيداعات لاختيارها.
core-git-this-selection-includes-a-merge-commit = يتضمن هذا الاختيار إيداع دمج (merge commit). قم بسحبها بشكل فردي لاختيار الأب الرئيسي الخاص بها.

core-git-cherry-picked-commits =
    { $count ->
        [zero] تم اختيار وتحديد { $count } إيداع
        [two] تم اختيار وتحديد { $count } إيداع
        [one] تم اختيار وتحديد { $count } إيداع
        [few] تم اختيار وتحديد { $count } إيداعات
        [many] تم اختيار وتحديد { $count } إيداعًا
       *[other] تم اختيار وتحديد { $count } إيداعًا
    }

core-git-auto-fetch-timed-out-fetch-manually = انتهى وقت الجلب التلقائي. قم بالجلب يدويًا لإعادة المحاولة.
core-git-auto-fetch-failed-fetch-manually-for = فشل الجلب التلقائي. قم بالجلب يدويًا لمزيد من المعلومات.
core-git-removed-stale-worktree-registration = تم إزالة تسجيل أشجار العمل القديم.
core-git-this-worktree-is-no-longer-stale = لم تعد شجرة العمل هذه قديمة أو تغير رابط Git الخاص بها. قم بالتحديث وراجع الإزالة مرة أخرى.
core-git-worktree-removed = تم إزالة شجرة العمل.
core-git-this-worktree-or-its-branch-changed = تغيرت شجرة العمل هذه أو فرعها. قم بالتحديث وراجع الإزالة مرة أخرى.
core-git-the-branchs-upstream-changed-refresh-and-2 = تغير مصدر الفرع. قم بالتحديث وراجع الإزالة مرة أخرى.
core-git-could-not-delete-3 = لم يتمكن { $message } من حذف { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } حذف { $branch } محليا. لم يكن من الممكن حذف الفرع النائي: { $detail }
core-git-deleted-4 = تم حذف { $branch }. { $message }
core-git-unresolved-changes-still-need-attention-in = { $operation }- ولا تزال التغييرات التي لم تحل تحتاج إلى اهتمام في التغييرات العملية.
core-git-working-tree-is-clean = { $operation }- شجرة العمل نظيفة.
core-git-review-working-changes-staged-and-unstaged = { $operation }. راجع التغييرات قيد العمل. تبقى { $staged_count } إدخالاً مجهزاً و { $unstaged_count } إدخالاً غير مجهز.
core-git-refresh-working-changes-to-verify-what = { $operation }- تجديد التغييرات العاملة للتحقق مما تبقى.
core-git-stash-git-saved-the-local-tracked = حفظ مؤقت · حفظ Git للتغييرات المحلية المتبعة مؤقتاً.
core-git-pull-integration-stopped-on-conflicts = سحب · التكامل توقف بسبب التعارضات.
core-git-pull-the-command-stopped-see-the = سحب · توقف الأمر. انظر خرج Git أدناه.
core-git-pull-the-branch-tip-stayed-the = سحب · بقيت نقطة الفرع كما هي.
core-git-pull-updated-the-checked-out-branch = سحب · تم تحديث الفرع المحدد.
core-git-reapply-git-hit-conflicts-and-kept = إعادة التطبيق · واجه Git تنازعًا واحتفظ بنسخة في Stashes.
core-git-reapply-git-hit-conflicts-look-in = إعادة تطبيق · واجه Git تعارضات. ابحث في حفظ المؤقت للحصول على النسخة المحفوظة.
core-git-reapply-git-restored-the-local-changes = إعادة التطبيق · استعاد Git التغييرات المحلية.
core-git-reapply-git-did-not-report-a = إعادة تطبيق · لم يبلغ Git عن استعادة مكتملة.
core-git-pull = سحب· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = قم بتثبيت أو إلغاء تثبيت التغييرات المجهزة قبل استعادة هذا التسمية المحفوظة.
core-git-resolve-the-existing-conflicts-before-restoring = حل التعارضات الحالية قبل استعادة حفظ مؤقت آخر.
core-git-the-stash-list-changed-select-the = تغيرت قائمة الحفظ المؤقت. حدد الحفظ المؤقت مرة أخرى قبل استعادته.
core-git-git-could-not-restore-the-original = { $success }. لم يتمكن Git من استعادة حالة التجهيز الأصلية.
core-git-cannot-discard-changes-while-is-in = لا يمكن التخلص من التغييرات أثناء استخدام "{ $path }". أغلق البرنامج باستخدامها، ثم حاول مرة أخرى.

core-git-git-saved-a-backup-in-stashes =
    قام Git بحفظ نسخة احتياطية في Stashes قبل فشل التنظيف. قد تكون بعض التغييرات قد أزيلت بالفعل.
    { $message }

core-git-discarded-changes-a-backup-is-available = التغييرات الملغاة - يوجد نسخة احتياطية متاحة تحت الإجراءات.
core-git-discarded-changes-the-backup-was-kept = تم التخلص من التغييرات. تم الاحتفاظ بالنسخة الاحتياطية في حفظ المؤقت.
core-git-return-to-the-original-branch-and = ارجع إلى الفرع الأصلي و قم بالتسليم قبل إلغاء أو إعادة هذا الإجراء؛ فقد تغير المستودع.
core-git-this-branch-or-its-settings-changed = تغير هذا الفرع أو إعداداته بعد التراجع؛ رفض الحذف.
core-git-the-deleted-branch-or-its-settings = تم إنشاء الفرع المحذوف أو إعداداته خارجياً. رفض الكتابة فوقها.
core-git-the-renamed-branch-moved-or-no = تم نقل الفرع المُسمى أو لم يعد موجودًا.
core-git-this-branch-has-changed-since-the = هذا الفرع قد تغير منذ الإجراء المسجل؛ رفض حذف إيداعات (commits) جديدة.
core-git-return-to-the-created-branch-before = العودة إلى الفرع الذي تم إنشاؤه قبل إلغاء إنشائه.
core-git-return-to-the-original-checkout-before = عد إلى التبديل الأصلي قبل إعادة إنشاء الفرع.
core-git-return-to-the-branch-and-commit = العودة إلى الفرع والإيداع حيث تم إجراء هذا التعيين قبل إلغائه أو إعادة تنفيذه.
core-git-stash-or-commit-your-changes-before = احفظ (stash) أو أَدِّل (commit) تغييراتك قبل التراجع أو إعادة تنفيذ إعادة تعيين قاسية (hard reset).
core-git-the-working-tree-changed-after-undo = تغيرت شجرة العمل بعد التراجع. تخلص من الملفات المقصودة مرة أخرى بدلاً من إعادة القيام بهذا العمل.
core-git-check-out-another-branch-before-undoing = تحقق من فرع آخر قبل إلغاء أو إعادة إجراء هذا التقدم السريع.
core-git-the-branch-moved-after-this-fast = تم نقل الفرع بعد هذا التحديث السريع؛ رفض الإلغاء أو إعادة التنفيذ.
core-git-the-checkout-stash-is-no-longer = لم يعد حفظ التبديل (checkout stash) موجودًا في حفظ المؤقتات (Stashes).
core-git-could-not-find-the-checkout-stash = لم يتم العثور على حفظ مؤقت الاستخراج: { $error }
core-git-the-working-tree-has-changes-or = يحتوي شجرة العمل (working tree) على تغييرات أو لم يمكن التحقق منها. تم الاحتفاظ بالحفظ المؤقت.
core-git-could-not-restore-the-checkout-stash = تعذر استعادة حفظ التبديل المؤقت. تم الاحتفاظ به. { $message }
core-git-restored-the-stashed-changes = تم استعادة التغييرات المحفوظة مؤقتًا.
core-git-restored-the-stashed-changes-review-stashes = استعادة التغييرات المحفوظة مؤقتًا. راجع حفظ المؤقتات (Stashes) للحصول على النسخة المحفوظة.
core-git-nothing-to-undo = لا يوجد شيء للتراجع
core-git-undo-successful = التراجع ناجح: { $label }
core-git-undo-failed = التراجع فشل: { $message }
core-git-nothing-to-redo = لا يوجد شيء لإعادة
core-git-redo-successful = إعادة الإجراء بنجاح: { $label }
core-git-redo-failed = إعادة المحاولة فشل: { $message }
core-git-cannot-safely-verify-a-non-utf = لا يمكن التحقق بأمان من اسم ملف غير بتنسيق UTF-8 لإعادة التنفيذ.
core-git-saved-tag-target-invalid = الهدف من الوسم المخزن غير صحيح. لم يتم تغيير الوسم.
core-git-persistent-undo-unavailable = تعذر تحميل التراجع الدائم في { $path }: { $error }. يتم الاحتفاظ بالملفات الموجودة. قم بإصلاح التخزين وأعد تشغيل GitCraft قبل حفظ السجل.
core-git-show-whitespace-changes-to-change-parts = اعرض جميع تغييرات المسافات البيضاء (whitespace) لـ stage، أو discard، أو stash، أو revert جزء من هذا الاختلاف (diff).
core-git-select-paths-first = انتقِ ملفاً واحداً على الأقل.
core-git-resolution-saved-not-staged = تم حفظ { $file } في شجرة العمل، لكن GitCraft لم يتمكن من تجهيز الحل (stage). راجع الملف العامل والفهرس (index). { $message }
core-git-keep-one-commit = احتفظ بإيداع واحد على الأقل عند إعادة كتابة الفرع بأكمله.
core-git-empty-pick = لم تعد هناك تغييرات لتسجيلها في عملية Cherry-pick هذه. اختر «تخطي الإيداع» للمتابعة.
core-git-revert-side = التراجع عن { $subject }
core-git-pick-paused = توقفت عملية Cherry-pick مؤقتًا. حلّ التعارضات وتابع، أو تخطّ هذا الإيداع.
core-git-stash-path-collision = انقل { $file } أو غيّر اسمه قبل استعادة هذه التغييرات المخزنة. سيحلّ ملف غير متتبّع محل مسار موجود.
core-git-discard-needs-history = يحتاج GitCraft إلى إيداع أولي لنسخ ملفاتك احتياطيًا قبل تجاهل التغييرات. أنشئ إيداعًا أولاً.
core-git-push-reset-upstreams = لهذا الفرع عدة فروع منبع. أزل إعدادات المنبع الحالية ثم عيّن فرع منبع واحدًا وأعد الدفع.
core-git-pull-upstream-gone = فرع المنبع { $upstream } مفقود. اجلب التحديثات لتحديث الفروع البعيدة أو استخدم «تعيين المصدر» لاختيار فرع آخر.
