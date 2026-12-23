core-git-the-branch-commit-or-push-destination = Зміни в гілці, коміті або місці призначення push під час перевірки віддаленого репозиторію.
core-git-force-push-requires-a-local-branch = Force push вимагає локальної гілки.
core-git-the-current-branch-is-no-longer = Поточна гілка більше недоступна.
core-git-set-a-single-push-destination-for = Встановіть єдине місце призначення push для цієї гілки перед примусовим push.
core-git-this-push-mapping-requires-an-explicit = Це мапування push вимагає явного призначення перед force push.
core-git-the-push-destination-could-not-be = Місце призначення push не вдалося визначити.
core-git-force-push-requires-a-branch-destination = Force push вимагає призначення гілки.
core-git-force-push-requires-one-explicitly-reviewed = Force push вимагає одного явно переглянутого URL-у push.

core-git-enter-a-name =
    { $kind ->
        [branch] Введіть назву гілки.
       *[tag] Введіть назву тегу.
    }

core-git-unknown-git-reference-type = Невідомий тип посилання Git.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Введіть дійсне ім'я гілки. Git резервує провідні дефіси та деякі символи.
       *[tag] Введіть дійсне ім'я тегу. Git резервує провідні дефіси та деякі символи.
    }

core-git-no-local-changes-to-save = Немає локальних змін для збереження
core-git-there-are-no-changes-to-discard = Немає змін, які слід відкинути.
core-git-resolve-the-conflicts-in-working-changes = Вирішіть конфлікти у Working Changes. Stash збережено.
core-git-pulled-successfully-but-reapplying-your-local = Успішно витягнуто, але повторное застосування ваших локальних змін спричинило конфлікти.
core-git-checkout-and-restore-stashed-changes = checkout { $to } та відновити відкладені зміни
core-git-undo-checkout = Перемкнутися на { $to }
core-git-create-branch = створити гілку { $name }
core-git-delete-branch = видалити гілку { $name }
core-git-undo-rename-branch = перейменувати з { $from } на { $to }
core-git-create-tag = створити мітку { $name }
core-git-undo-reset = скинути
core-git-delete-tag = вилучити мітку { $name }
core-git-discard-changes = відкинути зміни
core-git-undo-history-exceeds-the-storage-limit = Історія Undo перевищує ліміт сховища.
core-git-undo-history-is-not-a-regular-file = Журнал скасування не є звичайним файлом.
core-git-invalid-undo-storage-path = Недійсний шлях для збереження відкату.
core-git-operation-branch = Гілка
core-git-operation-checkout = Перемкнутися
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Коміт
core-git-operation-configuration = Налаштування
core-git-operation-fetch = Завантажити
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Переглянути
core-git-operation-merge = Злиття
core-git-operation-other = Інший
core-git-operation-patch = Патч
core-git-operation-pull = Отримати
core-git-operation-push = Надіслати
core-git-operation-rebase = Перебазування
core-git-operation-remote = Віддалені
core-git-operation-repository-setup = Налаштування репозиторію
core-git-operation-revert = Відкотити
core-git-operation-stage = Додати до індексу
core-git-operation-stash = Відкласти
core-git-operation-submodule = Підмодул
core-git-operation-tag = Тег
core-git-operation-undo = Скасувати дію
core-git-operation-working-changes = Зміни в роботі
core-git-operation-worktree = Робоче дерево
core-git-save-undo-history = Зберегти історію скасування
core-git-cancelled = Скасовано
core-git-finish-or-abort-the-current-merge = Завершіть або скасуйте поточне злиття, rebase або replay перед відкладенням. Стан конфлікту збережено.
core-git-choose-how-to-handle-your-uncommitted = Виберіть, як обробляти ваші незафіксовані зміни перед checkout.

core-git-could-not-save-local-changes-in =
    Не вдалося зберегти локальні зміни у stash.

    { $message }

core-git-could-not-verify-the-stash-git = Не вдалося перевірити stash, створений Git. Перегляньте Stashes перед перемиканням.
core-git-your-local-changes-are-saved-in = Ваші локальні зміни збережені у stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } більше не доступний. Оновте сховище і спробуйте знову.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; перегляньте та зафіксуйте файли в індексі.
core-git-merged = Об' єднано { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Ціль checkout недоступна. Оновіть репозиторій та спробуйте ще раз.
core-git-already-checked-out = Вже виписано { $target }
core-git-changes-before-checking-out = Зміни перед отримання { $target }
core-git-checked-out = Переключено на { $target }

core-git-local-changes-block-this-checkout =
    Локальні зміни блокують цей checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Ця віддалена гілка більше не доступна. Оновте сховище і спробуйте знову.
core-git-local-branch-does-not-track-create = Локальна гілка '{ $local }' не відстежує '{ $remote_branch }'. Створіть локальну гілку з іншою назвою з обраного віддаленого коміту або явно змініть її upstream перед переключенням.
core-git-changes-before-checking-out-2 = Зміни перед отримання { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Локальна гілка змінилася під час checkout. Оновіть та спробуйте ще раз.

core-git-the-local-branch-is-checked-out =
    { $error }

    Локальна гілка { $local } переключена.

core-git-the-local-branch-changed-during-the = Локальна гілка змінилася під час fast-forward. Оновіть та перегляньте її поточний стан.
core-git-checked-out-and-fast-forwarded-it = Проверено { $local } и перенаправлено на { $remote_branch }.
core-git-fast-forwarded-to = Швидкий прохід уперед { $local } до { $remote_branch }
core-git-undo-fast-forward = швидкий прохід уперед { $branch }
core-git-checked-out-2 = Переключено на { $local }
core-git-is-already-up-to-date-with = { $local } вже є актуальним з { $remote_branch }.
core-git-is-ahead-of = { $local } йде вперед { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } розійшовся від { $remote_branch }. Злийте або rebase, щоб об'єднати їх.
core-git-checked-out-3 = Переключено на { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } змінилися під час checkout, тому { $local } не був прив'язаний до нього. Спробуйте checkout знову, щоб прив'язати.
core-git-could-not-be-linked-to = { $message } { $local } не вдалося зв' язати з { $remote_branch }: { $detail }
core-git-linked-to = Посилання з { $local } на { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Виберіть батька цього коміту злиття (1–{ $count }).
core-git-cherry-picked-commit = Cherry-picked коміт
core-git-reverted-commit = Відкочений коміт
core-git-the-selected-stash-no-longer-exists = Вибраний stash більше не існує. Оновіть список stash та спробуйте ще раз.
core-git-staged = В індексі
core-git-unstaged = Поза індексом
core-git-staged-all-changes = Станговано всі зміни
core-git-unstaged-all-changes = Нестаговано всі зміни
core-git-the-file-has-no-containing-folder = Файл не має містить папки.
core-git-only-regular-files-inside-the-current = Можна вилучити лише звичайні файли, що знаходяться у поточній робочій теці.
core-git-this-file-is-no-longer-in = Цей файл більше не знаходиться у списку змін. Перед вилученням його оновіть.
core-git-could-not-delete = Не вдалося вилучити { $file }: { $error }
core-git-deleted-from-the-working-directory = Вилучено { $file } з робочого каталогу
core-git-the-working-changes-no-longer-match = Робочі зміни більше не відповідають цьому перегляду. Перегляньте їх ще раз перед відкиданням.
core-git-restored-discarded-changes = Відновлено відкинуті зміни
core-git-resolve-and-stage-every-conflicted-file = Вирішіть та поставте в індекс кожен конфліктний файл перед комітом. Commit All не може автоматично вирішувати конфлікти.
core-git-type-a-commit-summary-first = Спочатку введіть опис коміту
core-git-amend-commit = Виправити коміт
core-git-undo-commit = коміт
core-git-amended-previous-commit = Змінив попередній коміт
core-git-committed = Закомічено
core-git-the-pull-request-has-an-invalid = Запит на злиття має недійсний вихідний коміт.
core-git-the-pull-request-changed-during-checkout = Запит на злиття змінився під час checkout. Оновіть його та спробуйте ще раз.
core-git-checked-out-the-pull-requests-source = Переключено на вихідний коміт запиту на злиття

core-git-created-branch-but-could-not-check =
    Створено гілку { $name }, але не вдалося її отримати.

    { $message }

core-git-created-and-checked-out = Створено і отримано { $name }
core-git-created-branch = Створено гілку { $name }
core-git-the-local-branch-is-protected-or = Локальна гілка захищена або більше не відповідає злитому коміту.
core-git-deleted = Видалено { $name }
core-git-the-remote-branch-is-no-longer = Віддалена гілка більше не налаштована.
core-git-the-remote-branch-name-is-invalid = Назва віддаленої гілки недійсна.
core-git-deleted-2 = Видалено { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Вихідна гілка змінилася. Оновіть і спробуйте ще раз.
core-git-the-branchs-upstream-configuration-has-several = У налаштуваннях гілки, що виходить з верхнього рівня, є декілька записів. Виправте їх перед вилученням віддаленої гілки.
core-git-the-branchs-upstream-isnt-a-remote = Вихідна гілка не є віддаленою гілкою.
core-git-pushes-to-several-or-no-addresses = { $remote } пушить на кілька адрес або на жодну. Видаліть { $remote_branch } окремо.
core-git-could-not-check-s-default-branch = Не вдалося перевірити типову гілку { $remote }, тому нічого не було вилучено: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } не повідомляє про типову гілку, отже нічого не було вилучено. Вилучити { $remote_branch } окремо.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } — типова гілка віддаленого комп’ ютера. Вилучити тільки гілки { $name } або спочатку змінити типову гілку на службі вузла.
core-git-deleted-locally-could-not-delete = Видалили { $name } локально. Не вдалося видалити { $remote_branch }: { $message }
core-git-deleted-and = Вилучені { $name } і { $remote_branch }
core-git-renamed-to = Перейменовано з { $old } на { $new }
core-git-created-tag = Створено мітку { $name }
core-git-deleted-tag = Вилучена мітка { $name }
core-git-choose-a-valid-tag-name = Будь ласка, виберіть коректну назву мітки.
core-git-the-selected-remote-no-longer-exists = Вибраного віддаленого пристрою більше не існує.
core-git-local-tag-no-longer-exists = Локального мітка { $name } більше не існує.

core-git-pushed-tag =
    { $action ->
        [delete] Вилучено мітку { $name } з { $remote }
       *[push] Пересунуто мітку { $name } до { $remote }
    }

core-git-fetched-all-remotes = Отримано всі віддалені
core-git-check-out-a-local-branch-before = Переключіть локальну гілку перед pull.
core-git-set-an-upstream-branch-before-pulling = Встановіть upstream гілку перед отриманням (pull).
core-git-pulled-fast-forward-only = Витягнуто (тільки швидке пересування вперед)
core-git-pulled-rebase = Отримана (rebase)
core-git-pulled = Отримана
core-git-pull-local-branch = pull (локальна гілка)
core-git-review-the-branch-and-destination-again = Перегляньте гілку та призначення ще раз перед примусовим push.
core-git-the-branch-commit-push-destination-or = Змінився коміт, призначення push або віддалений tip гілки після підтвердження. Перегляньте push ще раз.
core-git-pushed-the-reviewed-commit = Надіслано переглянутий коміт
core-git-push-is-not-available-when-in = Надіслати недоступно, коли ви в стані detached HEAD
core-git-this-repository-has-no-remote-to = У цьому репозиторії немає віддаленої гілки для push. Додайте одну спочатку.
core-git-pushed-2 = Надіслано { $branch }
core-git-force-pushed = Примусово надіслано { $name }
core-git-local-branch-no-longer-exists = Локальна гілка { $branch } більше не існує.
core-git-choose-a-server-remote-for-this = Виберіть віддалений сервер для цієї гілки перед надсиланням.
core-git-the-branch-upstream-must-point-to = Гілка, що виходить з початкового джерела, має вказувати на віддалену гілку.
core-git-the-branch-no-longer-exists = Гілка більше не існує.
core-git-the-branchs-upstream-changed-during-the = Вихідна гілка змінилася під час fetch. Спробуйте ще раз.
core-git-the-branch-or-its-upstream-no = Гілка або її попередник більше не існує.
core-git-is-up-to-date-with = { $branch } оновлена до { $ref_name }
core-git-stashed-changes = Відкладені зміни
core-git-finish-or-abort-the-current-git = Завершіть або скасуйте поточну операцію Git перед відкладанням hunk.
core-git-stashed-the-selected-changes = Відкладено вибрані зміни
core-git-popped-stash = Витягнуто stash
core-git-applied-stash = Застосувати stash
core-git-created-from-stash = Створити { $name } з stash
core-git-resolve-the-unmerged-files-before-deleting = Вирішіть незлиті файли перед видаленням stash.
core-git-deleted-stash = Видалити stash
core-git-choose-a-soft-mixed-or-hard = Виберіть soft, mixed або hard reset.
core-git-reset-branch = Скидання гілки
core-git-rebase-onto = rebase на { $ref_name }
core-git-rebased-onto = Rebase на { $ref_name }
core-git-the-git-operation-changed-review-the = Дія Git змінилася. Перегляньте поточний стан перед тим, як скасувати.
core-git-merge-aborted = Злиття скасовано
core-git-unsupported-recovery-command = Непідтримувана команда відновлення.
core-git-git-operation-updated = Операція Git оновлена
core-git-rebase-aborted = Rebase скасовано
core-git-rebase-paused-amend-or-split-the = Rebase зупинено. Змініть або розділіть коміт, а потім виберіть Continue Rebase.
core-git-undo-rebase = Перебазування
core-git-rebase-continued = Rebase продовжено
core-git-skipped-commit = Пропущено коміт
core-git-remote-refs-changed = Віддалені посилання змінено
core-git-reset-the-current-bisect-before-starting = Скинути поточний бісектриса перед початком нового.
core-git-no-bisect-is-in-progress = Бісект не активний.
core-git-finish-the-current-git-operation-and = Завершіть поточну операцію Git та зробіть коміт або відкладіть відстежені зміни спочатку.
core-git-choose-a-commit-for-this-bisect = Виберіть коміт для цього кроку bisect.
core-git-git-could-not-resolve-the-selected = Git не зміг розв'язати вибраний коміт.
core-git-choose-a-known-good-ancestor-of = Виберіть відомий хороший попередник поганого коміту.
core-git-the-first-bad-commit-is-known = Перший поганий коміт відомий. Скиньте цей bisect для завершення.
core-git-unknown-bisect-action = Невідома дія бісекту.
core-git-bisect-reset = Скидання bisect
core-git-bisect-updated = Бісект оновлено
core-git-repository-maintenance-completed = Супроводження сховища завершеноName
core-git-commit-graph-updated = Граф комітів оновлено
core-git-choose-a-supported-maintenance-task = Виберіть завдання обслуговування, яке підтримується.
core-git-choose-an-existing-remote = Виберіть існуючий віддалений пристрій.
core-git-this-fetch-option-is-no-longer = Цей варіант fetch більше недоступний для обраного віддаленого репозиторію.
core-git-fetched-repository-history = Отримана історія сховища
core-git-fetched = Отримано { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] Оновлено { $count } гілка
                [few] Оновлено { $count } гілки
                [many] Оновлено { $count } гілок
               *[other] Оновлено { $count } гілок
            }
        [added]
            { $count ->
                [one] Додано { $count } гілку
                [few] Додано { $count } гілки
                [many] Додано { $count } гілок
               *[other] Додано { $count } гілок
            }
       *[deleted]
            { $count ->
                [one] Видалено { $count } гілку
                [few] Видалено { $count } гілки
                [many] Видалено { $count } гілок
               *[other] Видалено { $count } гілок
            }
    }

core-git-fetched-remote-branches-already-up-to = Завантажено { $remote }: віддалені гілки вже оновлені
core-git-fetched-2 = Завантажено { $remote }
core-git-remote-updated = Віддалений оновлено
core-git-removed-remote = Вилучено віддалене { $name }
core-git-worktree-created-at = Створено робоче дерево у { $path }
core-git-worktree-locked = Робоче дерево заблоковано
core-git-worktree-unlocked = Робоче дерево розблоковано
core-git-submodule-added = Додано підмодул
core-git-submodules-updated = Оновлено підмодулі
core-git-updated-the-submodule-url = Оновлено адресу URL підмодуля
core-git-the-submodule-has-local-work-commit = Підмодуль має локальні робочі дані. Закомітьте, відкладіть або збережіть його перед видаленням.
core-git-the-submodule-folder-contains-local-files = Папка submodule містить локальні файли. Зробіть резервну копію перед видаленням.
core-git-removed-submodule = Вилучено підмодул { $path }
core-git-its-upstream-changed = { $branch } (його upstream змінився)

core-git-deleted-branches =
    { $count ->
        [one] Видалено { $count } гілку
        [few] Видалено { $count } гілки
        [many] Видалено { $count } гілок
       *[other] Видалено { $count } гілок
    }

core-git-could-not-delete-2 = Не вдалося вилучити: { $failed }
core-git-opening-in-the-diff-tool = Відкривається { $file } у інструменті порівняння
core-git-opening-in-the-merge-tool = Відкривається { $file } у інструменті об’ єднання
core-git-the-branch-changed-while-recompose-was = Гілка змінилася під час роботи програми Перекомпонування. Перегляньте зміни ще раз.
core-git-the-staged-files-changed-while-recompose = Файли в індексі змінилися, поки був відкритий Recompose. Перегляньте зміни ще раз.
core-git-the-proposed-commits-no-longer-cover = Запропоновані коміти більше не охоплюють файли для перекомпонування.
core-git-partially-composed-commits = Частково складені коміти
core-git-commit-of-completed-commits-remain-and = Коміт { $number } з { $total }: { $message }. Залишилися завершені коміти та їх можна скасувати.
core-git-the-recomposed-tree-differs-from-the = Перекомпоноване дерево відрізняється від оригінального

core-git-composed-commits =
    { $count ->
        [one] { $count } складений коміт
        [few] { $count } складних коміти
        [many] { $count } складних комітів
       *[other] { $count } складних комітів
    }

core-git-created-commits =
    { $count ->
        [one] Створено { $count } коміт
        [few] Створено { $count } коміти
        [many] Створено { $count } комітів
       *[other] Створено { $count } комітів
    }

core-git-stash-the-selected-rename-by-itself = Відкласти вибране перейменування самостійно.
core-git-discard-the-selected-rename-by-itself = Відкинути вибране перейменування само по собі.
core-git-stashed-rename-to = Відкласти перейменування у { $destination }
core-git-stashed-1-file = Відкладено 1 файл
core-git-cannot-stash-changes-one-of-the = неможливо відкласти зміни - один із файлів не має змін для відкладання.

core-git-stashed-files =
    { $count ->
        [one] Відкладено { $count } файл
        [few] Відкладено { $count } файли
        [many] Відкладено { $count } файлів
       *[other] Відкладено { $count } файлів
    }

core-git-commit-or-unstage-your-staged-changes = Закомітьте або розіндексуйте свої файли в індексі перед застосуванням відкладеного файлу.
core-git-stash-or-commit-the-current-changes = Відкладіть або закомітьте поточні зміни до { $path } перед застосуванням його відкладеної версії.
core-git-took-from-the-stash = Отримати { $path } з відкладеного
core-git-that-change-could-not-be-found = Ця зміна не була знайдена в коміті.
core-git-could-not-revert-the-hunk-has = Не вдалося відкотити хук: { $error } ({ $file } змінився з цього коміту)
core-git-revert-hunk-in = відкотити hunk у { $file }
core-git-reverted-the-change-in-it-is = Відкориговано зміну у { $file }; це тепер незафіксована зміна
core-git-the-hunk-could-not-be-reverted = Не вдалося повернути частину, оскільки { $file } змінилася з того часу: { $error }
core-git-patch-applied = Застосовано латку
core-git-git-lfs-enabled-for-this-repository = Git LFS увімкнено для цього сховища
core-git-lfs-now-tracks = LFS тепер слідує за { $pattern }
core-git-lfs-no-longer-tracks = LFS більше не стежить за { $pattern }
core-git-lfs-files-downloaded = Звантажене LFS- файли
core-git-download-lfs-object = Звантажити об’ єкт LFS
core-git-lfs-object-downloaded-to-the-local = Об' єкт LFS звантажено до локального кешуName
core-git-restore-lfs-file = Відновити файл LFS
core-git-restored-the-lfs-working-file = Відновлено робочий файл LFS
core-git-cache-cleanup-requires-a-remote-that = Для очищення кешу потрібен віддалений пристрій, який підтримує пакетну перевірку Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Кеш LFS змінено. Перед очищенням знову перегляньте результати очищення.
core-git-git-lfs-cache-cleaned-up = Очищено кеш Git LFS
core-git-locked = Заблоковано { $path }
core-git-unlocked = Розблоковано { $path }
core-git-added-to-gitignore = Додано { $pattern } до .gitignore
core-git-sparse-checkout-updated = Оновлено sparse checkout
core-git-sparse-checkout-turned-off = Вимкнено sparse checkout
core-git-gitflow-has-been-initialized = Gitflow ініціалізовано

core-git-started =
    { $kind ->
        [feature] Почато функцію '{ $name }'
        [release] Почато реліз '{ $name }'
       *[hotfix] Почато хотфікс '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Гілка або тег змінилися після перегляду. Знову відкрийте попередній перегляд Gitflow.

core-git-finished =
    { $kind ->
        [feature] Завершено функцію '{ $name }'
        [release] Завершено реліз '{ $name }'
       *[hotfix] Завершено хотфікс '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Виберіть коміт на поточній гілці для виправлення.
core-git-finish-the-current-git-operation-before = Завершити поточну дію Git перед створенням перенесення виправлення.
core-git-fixup-commit = фікс-коміт
core-git-created-fixup-commit-from-staged-changes = Створено фікс-коміт з файлів в індексі.
core-git-the-branch-tip-or-base-changed = Гілка, верхівка або основа змінилися після підготовки цього плану. Знову відкрийте планувальник і перегляньте поточну історію.
core-git-interactive-rebase = інтерактивний rebase
core-git-rebase-complete = Rebase завершено
core-git-the-rebase-paused-check-conflicts-or = Rebase зупинено. Перевірте конфлікти або журнал активності Git, а потім продовжте, пропустіть або скасуйте rebase.
core-git-the-cherry-pick-target-changed-review = Зміни в цільовому коміті cherry-pick змінені. Перегляньте обрані коміти ще раз.
core-git-interactive-cherry-pick = інтерактивний cherry pick
core-git-cherry-pick-complete = Cherry pick завершено
core-git-choose-the-files-to-restore = Виберіть файли для відновлення.
core-git-none-of-these-files-exist-in = Жоден з цих файлів не існує в цьому коміті.
core-git-the-changes-were-kept-in-stashes = Зміни збережені у Stashes. Не вдалося зберегти резервну копію відновлення.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Відновлено { $count } файл з { $commit }
        [few] Відновлено { $count } файли з { $commit }
        [many] Відновлено { $count } файлів з { $commit }
       *[other] Відновлено { $count } файлів з { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Виберіть поточний або вхідний вміст конфлікту.
core-git-is-no-longer-an-unresolved-file = { $path } більше не є нерозв’ язаним файлом. Спочатку оновіть його зміни.
core-git-could-not-back-up = Не вдалося створити резервну копію { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Не вдалося відновити { $path }: { $error }. Початковий вміст збережено у { $recovery }

core-git-took-current = Взято поточний
core-git-took-incoming = Взято вхідний
core-git-marked-resolved = Позначено як вирішено
core-git-marked-conflicted = Позначено конфлікт
core-git-conflict-content-cannot-be-decoded = Вміст конфлікту містить нерозшифровувані байти. Виберіть кодування репозиторію або явно перетворіть переглянутий вивід на UTF-8.
core-git-saved-and-resolved = Збережено і розв' язано { $file }
core-git-the-branch-or-target-no-longer = Гілка або ціль більше не існує. Оновте сховище і спробуйте знову.
core-git-fast-forwarded-to-2 = Швидкий прохід уперед { $ref_name } до { $target }
core-git-open-the-worktree-that-has-checked = Відкрийте робоче дерево, в якому виставлено { $ref_name }, перед fast-forwarding.
core-git-cannot-be-fast-forwarded-to = { $ref_name } не може бути fast-forwarded до { $target }.
core-git-upstream-removed = Upstream видалено
core-git-now-tracks = { $branch } тепер слідує за { $upstream }.
core-git-stash-message-updated = Оновлено повідомлення про відкладення
core-git-remote-added = Віддалене додано

core-git-undo-discard =
    { $what ->
        [lines] відкинути рядки в { $file }
       *[hunk] відкинути шматок на { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Рядки додано до індексу
               *[hunk] Шматок додано до індексу
            }
        [unstage]
            { $what ->
                [lines] Рядки прибрано з індексу
               *[hunk] Шматок прибрано з індексу
            }
       *[discard]
            { $what ->
                [lines] Рядки відкинуто
               *[hunk] Шматок відкинуто
            }
    }
core-git-select-commits-to-cherry-pick = Вибрати коміти для cherry-pick.
core-git-this-selection-includes-a-merge-commit = Цей вибір включає коміт злиття. Виконайте cherry-pick окремо, щоб вибрати його основний батьківський коміт.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry-pickнуто { $count } коміт
        [few] Cherry-pickнуто { $count } коміти
        [many] Cherry-pickнуто { $count } комітів
       *[other] Cherry-pickнуто { $count } комітів
    }

core-git-auto-fetch-timed-out-fetch-manually = Автоматичне завантаження вичерпало час. Завантажте вручну, щоб повторити.
core-git-auto-fetch-failed-fetch-manually-for = Автоматичне завантаження не вдалося. Завантажте вручну для отримання додаткової інформації.
core-git-removed-stale-worktree-registration = Видалено застаріле реєстрацію робочого дерева.
core-git-this-worktree-is-no-longer-stale = Це робоче дерево більше не застаріле, або його Git-посилання змінилося. Оновіть та перегляньте видалення знову.
core-git-worktree-removed = Робоче дерево видалено.
core-git-this-worktree-or-its-branch-changed = Змінилася ця робоча гілка або її гілка. Оновіть та перегляньте видалення знову.
core-git-the-branchs-upstream-changed-refresh-and-2 = Upstream гілки змінився. Оновіть та перегляньте видалення знову.
core-git-could-not-delete-3 = { $message } Не вдалося вилучити { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Локально видалено { $branch }. Не вдалося видалити віддалений branch: { $detail }
core-git-deleted-4 = { $message } вилучено { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Нерозв’ язані зміни все ще потребують уваги у робочих змінах.
core-git-working-tree-is-clean = { $operation }. Робоче дерево чисте.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Перегляньте робочі зміни. Залишилося { $staged_count } файлів в індексі та { $unstaged_count } файлів поза індексом.
core-git-refresh-working-changes-to-verify-what = { $operation }. Оновіть Робочі зміни, щоб перевірити, що залишилося.
core-git-stash-git-saved-the-local-tracked = Stash · Git тимчасово зберег локальні відстежені зміни.
core-git-pull-integration-stopped-on-conflicts = Pull · Інтеграція зупинена через конфлікти.
core-git-pull-the-command-stopped-see-the = Pull · Команда зупинена. Див. вивід Git нижче.
core-git-pull-the-branch-tip-stayed-the = Затягнути · Наступна гілка залишилася такою ж.
core-git-pull-updated-the-checked-out-branch = Pull · Оновлено переглянуту гілку.
core-git-reapply-git-hit-conflicts-and-kept = Застосувати знову · Git виявив конфлікти та зберег копію у Stashes.
core-git-reapply-git-hit-conflicts-look-in = Застосувати знову · Git виявив конфлікти. Перегляньте Stashes наявну копію.
core-git-reapply-git-restored-the-local-changes = Повторне застосування · Git відновив локальні зміни.
core-git-reapply-git-did-not-report-a = Повторне застосування · Git не повідомив про завершення відновлення.
core-git-pull = Отримати· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Зафіксуйте або винесіть зі стану індексу ваші файли перед відновленням цієї перейменованої stash.
core-git-resolve-the-existing-conflicts-before-restoring = Вирішіть існуючі конфлікти перед відновленням іншої stash.
core-git-the-stash-list-changed-select-the = Список stash змінився. Оберіть stash знову перед відновленням.
core-git-git-could-not-restore-the-original = { $success }. Git не зміг відновити оригінальний стан індексу.
core-git-cannot-discard-changes-while-is-in = Неможливо відкинути зміни, якщо використовується « { $path } ». Закрийте програму, використовуючи цей параметр, і спробуйте знову.

core-git-git-saved-a-backup-in-stashes =
    Git зберег резервну копію у Stashes до невдалого очищення. Деякі зміни можуть бути вже видалені.
    { $message }

core-git-discarded-changes-a-backup-is-available = Відкинуті зміни. Резервну копію можна знайти у розділі Дії.
core-git-discarded-changes-the-backup-was-kept = Зміни відкинуті. Резервна копія збережена у Stashes.
core-git-return-to-the-original-branch-and = Репозиторій змінився. Перш ніж скасувати або повторити цю дію, поверніться до початкової гілки й коміту.
core-git-this-branch-or-its-settings-changed = Ця гілка або її налаштування змінилися після Undo; відмовляємося видаляти її.
core-git-the-deleted-branch-or-its-settings = Видалена гілка або її налаштування були відтворені зовнішньо. Відмовляємося перезаписувати їх.
core-git-the-renamed-branch-moved-or-no = Перейменована гілка була переміщена або більше не існує.
core-git-this-branch-has-changed-since-the = Ця гілка змінилася з моменту записаної дії; відмовляємося видаляти її нові коміти.
core-git-return-to-the-created-branch-before = Поверніться на створену гілку перед скасуванням її створення.
core-git-return-to-the-original-checkout-before = Поверніться до початкового чекаут перед повторним створенням гілки.
core-git-return-to-the-branch-and-commit = Перш ніж скасувати або повторити скидання, поверніться до гілки й коміту, де його виконано.
core-git-stash-or-commit-your-changes-before = Відкладіть або зафіксуйте свої зміни перед скасуванням або повторенням hard reset.
core-git-the-working-tree-changed-after-undo = Робоче дерево змінилося після Undo. Знову відкиньте цільові файли замість повторення цієї дії.
core-git-check-out-another-branch-before-undoing = Переключіться на іншу гілку перед скасуванням або повторенням цього fast-forward.
core-git-the-branch-moved-after-this-fast = Гілка пересунулася після цього швидкого переходу вперед; відмовляється скасувати або повторити.
core-git-the-checkout-stash-is-no-longer = Чекаут stash більше не знаходиться у Stashes.
core-git-could-not-find-the-checkout-stash = Не вдалося знайти застарений stash.: { $error }
core-git-the-working-tree-has-changes-or = У робочому дереві є зміни або не вдалося перевірити. Stash був збережений.
core-git-could-not-restore-the-checkout-stash = Не вдалося відновити stash чекауту. Він збережено. { $message }
core-git-restored-the-stashed-changes = Відновлено застарені зміни.
core-git-restored-the-stashed-changes-review-stashes = Відновлено відкладені зміни. Перегляньте Stashes для збереженої копії.
core-git-nothing-to-undo = Немає чого скасувати
core-git-undo-successful = Відкат Успішний: { $label }
core-git-undo-failed = Відкат Неуспішний: { $message }
core-git-nothing-to-redo = Немає чого повторювати
core-git-redo-successful = Повтор Успішний: { $label }
core-git-redo-failed = Повтор Неуспішний: { $message }
core-git-cannot-safely-verify-a-non-utf = Неможливо безпечно перевірити ім'я файлу, яке не є UTF-8 для Redo.
core-git-saved-tag-target-invalid = Збережена ціль мітки є некоректною. Мітку не було змінено.
core-git-persistent-undo-unavailable = Не вдалося завантажити постійне скасування на { $path }: { $error }. Існуючі файли збережено. Виправте сховище і перезапустіть GitCraft перед збереженням історії.
core-git-show-whitespace-changes-to-change-parts = Показати всі зміни пробілів для stage, discard, stash або revert частини цього diff.
core-git-select-paths-first = Будь ласка, виберіть принаймні один файл.
core-git-resolution-saved-not-staged = Збережено { $file } у робочому дереві, але GitCraft не зміг проіндексувати розв'язання. Перегляньте робочий файл та індекс. { $message }
core-git-keep-one-commit = Переписуючи всю гілку, залиште принаймні один коміт.
core-git-empty-pick = Для цього перенесення не залишилося змін, які можна зафіксувати. Виберіть «Пропустити Коміт», щоб перейти далі.
core-git-revert-side = Скасування { $subject }
core-git-pick-paused = Перенесення коміту призупинено. Розв’яжіть конфлікти й продовжте або пропустіть цей коміт.
core-git-stash-path-collision = Перед відновленням відкладених змін перемістіть або перейменуйте { $file }. Невідстежуваний файл із цього набору перезапише наявний шлях.
core-git-discard-needs-history = Щоб створити резервну копію файлів перед відкиданням змін, GitCraft потрібен початковий коміт. Спочатку створіть коміт.
core-git-push-reset-upstreams = Ця гілка відстежує кілька гілок. Вилучіть поточні налаштування відстеження, укажіть одну відстежувану гілку й повторіть надсилання.
core-git-pull-upstream-gone = Відстежуваної гілки { $upstream } немає. Отримайте дані, щоб оновити віддалені гілки, або виберіть іншу за допомогою команди «Встановити Upstream».
