repo-base-version = Базова версія
repo-common-ancestor = Спільний предок
repo-copy-base-version = Скопіювати базову версію
repo-the-base-file-is-empty = Базовий файл порожній.
repo-review-this-encoding-before-saving = Переглянути кодування перед збереженням
repo-some-original-bytes-could-not-be = Деякі оригінальні байти не вдалося розшифрувати. Виберіть правильне кодування репозиторію для їх збереження. Перетворення цього виводу в UTF-8 зберігає відображений текст і може замінити нерозшифровувані байти.
repo-convert-output-to-utf-8 = Конвертувати вивід у UTF-8
repo-saved-conflict-markers-remain-to-resolve = Збережено { $file }; залишилося розв’ язати маркери конфлікту
repo-save-this-file-as-utf-8 = Зберегти цей файл як UTF-8?
repo-the-current-encoding-cannot-preserve-all = Поточне кодування не може зберегти всі символи. Оригінальний файл не змінюється. Перетворити його на UTF-8 з маркером порядку байтів?
repo-save-as-utf-8 = Зберегти як UTF-8
repo-loading-conflict = Конфлікт завантаження…
repo-keep-deletion = Зберегти видалення
repo-keep-modified-file = Зберегти змінений файл
repo-take-current = Прийняти поточну версію ({ $branch })
repo-take-incoming = Прийняти вхідну версію ({ $branch })
repo-keep-current = Зберегти поточну
repo-keep-incoming = Зберегти вхідну
repo-previous-conflict = Попередній конфлікт
repo-next-conflict = Наступний конфлікт
repo-conflict-of = Конфлікт { $current } з { $total }
repo-next-unresolved-file = Наступний нерозв’ язаний файл
repo-hide-base = Приховати Базову
repo-show-base = Показати Базову
repo-inspect-the-common-ancestor-from-gits = Перевірити спільного предка з індексу конфліктів Git
repo-no-base-added-on-both-sides = Без основи · Додано з обох сторін
repo-no-base-version = Без базової версії
repo-base-preview-unavailable-for-binary-conflicts = Базовий перегляд недоступний для бінарних конфліктів

repo-files-left =
    { $count ->
        [one] Залишився { $count } файл
        [few] Залишилося { $count } файли
        [many] Залишилося { $count } файлів
       *[other] Залишилося { $count } файлів
    }

repo-deleted-in-modified-in = Видалено в { $deleted }, змінено в { $modified }.
repo-this-is-a-binary-file-so = Це двійковий файл, отже його рядки не можна об’ єднати. Виберіть версію, яку слід зберегти за допомогою пунктів Зберегти поточний або Зберегti вхідний.
repo-this-file-has-no-conflict-markers = У цьому файлі немає позначень конфліктів. Виберіть версію, яку слід зберегти, або позначте її як розв’ язану зі списку файлів.
repo-take-all = Взяти все
repo-no-lines-on-this-side = (без рядків з цього боку)
repo-take-this-line = Візьміть цю лінію
repo-conflict-markers-remain = залишаються маркери конфлікту

repo-conflicts-left =
    { $count ->
        [one] Залишився { $count } конфлікт
        [few] Залишилося { $count } конфлікти
        [many] Залишилося { $count } конфліктів
       *[other] Залилося { $count } конфліктів
    }

repo-edited-by-hand = Відредаговано вручну
repo-all-conflicts-decided = всі конфлікти вирішено
repo-output = Вивід
repo-create-conflict-chunks = Створити частини конфлікту
repo-save-output = Зберегти вивід
repo-type-in-the-output-directly = Введіть вивід безпосередньо
repo-auto-resolve-with-ai = Автоматичне вирішення з AI
repo-resolving = Вирішення…
repo-ask-the-ai-preferences-ai-to = Запитати у ЧІ ({ core-ai-settings }) об’ єднати обидві сторони; перевірити результат перед збереженням

repo-ai-confidence =
    { $confidence ->
        [high] Висока впевненість
        [medium] Середня впевненість
       *[low] Низька впевненість
    }

repo-the-conflict-or-your-output-changed = Конфлікт або ваш вивід змінилися. Застарілу пропозицію штучного інтелекту не було застосовано.
repo-the-output-was-being-saved-so = Зберігання виводу відбувалося, тому пропозиція ШІ не була застосована. Запитайте ще раз після завершення збереження.
repo-the-update-is-installing-so-the-ai = GitCraft встановлює оновлення, тому пропозиція ШІ не була застосована.
repo-ai-suggestion-is-in-the-output = Пропозиція ШІ у Виводі - перегляньте її, а потім Збережіть Вивід.
repo-file-history = Історія файлів
repo-close-esc = Закрити (Esc)
repo-apply-gits-blame-ignore-lists-including = Застосувати списки ігнорування звинувачень Git, включаючи .git-blame-ignore-revs, якщо вони присутні
repo-ignore-revisions = Ігнорувати ревізії
repo-blame = Blame
repo-history = Історія
repo-could-not-load-file-history = Не вдалося завантажити історію файлів: { $error }
repo-retry = Повторити спробу
repo-loading-history = Завантаження історії…
repo-no-commits-touch-this-file = Цей файл не зачеплений жодним комітом.
repo-working-folder-current = Робоча папка (поточна)
repo-copied-from = Скопійовано з
repo-renamed-from = Перейменовано з
repo-path-then = Шлях тоді: { $path }
repo-double-click-to-view-on-the = Двічі клацніть, щоб переглянути графік

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Двічі клацніть, щоб переглянути графік

repo-load-older-history = Завантажити старіший журнал
repo-loading-older-history = Завантаження старої історії…
repo-retry-older-history = Спробувати старішу історію
repo-view-on-graph = Перегляд на графіку
repo-loading-blame = Завантаження blame…
repo-loading-file-history = Завантаження історії файлів…
repo-select-a-revision-from-this-files = Виберіть ревізію з історії завантаженого файлу для перегляду його blame.
repo-this-commit-is-outside-the-loaded = Цей коміт знаходиться поза завантаженим графом або його поточними фільтрами. Історія файлів все ще відкрита.
repo-loading = Завантаження…
repo-this-file-exceeds-the-preview-limit = Цей файл перевищує обмеження попереднього перегляду. Будь ласка, відкрийте його у зовнішньому редакторі, щоб перевірити його.
repo-binary-file = Двійковий файл

repo-blame-line-count =
    { $count ->
        [one] { $count } рядок
        [few] { $count } лінії
        [many] { $count } рядків
       *[other] { $count } рядків
    }

repo-copy-file-text = Копіювати текст файла
repo-you = Ти
repo-blame-uncommitted = Незафіксований

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Клацніть, щоб переглянути графік

repo-not-committed-yet = Ще не передано
repo-blame-revision-actions = Дії blame-ревізії
repo-view-previous-revision = Переглянути попередню редагування
repo-no-previous-revision = Без попередньої ревізії
repo-view-originating-commit = Перегляд початкового коміту
repo-copy-commit-sha = Скопіювати SHA Коміту
repo-detached = Від'єднаний { $sha }
repo-no-remote = Без віддаленого
repo-last-fetch-failed = Останнє завантаження не вдалося
repo-auto-fetch-off = Автоматичне завантаження вимкнено
repo-fetch-pending = Очікується завантаження
repo-fetch-overdue = Завантаження прострочене
repo-fetched-recently = Завантажено нещодавно
repo-local-work = Локальне робоче дерево
repo-reviews = Огляди
repo-open-a-repository-to-see-its = Відкрити репозиторій, щоб побачити його робочі зміни, робочі дерева та статус fetch.
repo-open-a-repository = Відкрити сховище
repo-filter-repositories-or-branches = Фільтрувати сховища або гілки
repo-no-open-repositories-match-this-filter = Жодного відкритого сховища не відповідає цьому фільтрові.
repo-open-a-git-repository = Відкрити сховище Git
repo-merge-in-progress = Злиття в процесі
repo-rebase-in-progress = Ребейз у процесі
repo-cherry-pick-in-progress = Cherry-pick у процесі
repo-revert-in-progress = Revert у процесі
repo-git-operation-in-progress = Почалася операція Git
repo-repository-unavailable = Репозиторій недоступний
repo-repository-unavailable-showing-last-known-detail = Сховище недоступне. Показуються останні відомі подробиці.
repo-working-tree-clean = Робоче дерево чисто
repo-staged-and-unstaged = В індексі { $staged } · Поза індексом { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } пов'язане робоче дерево
        [few] { $count } пов'язані робочі дерева
        [many] { $count } пов'язаних робочих дерев
       *[other] { $count } пов'язаних робочих дерев
    }

repo-last-successful-fetch = Останній успішний fetch { $time }
repo-repository-details-pending = Очікується на подробиці щодо сховища
repo-open-working-changes = Відкрити зміни роботи
repo-open-working-changes-for = Відкрити зміни для { $repository }
repo-there-are-no-commits-to-rebase = Комітів для rebase немає.
repo-some-selected-commits-are-no-longer = Деякі вибрані коміти більше не входять до графа. Виберіть їх знову.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick зробити коміт злиття індивідуально, щоб вибрати батька для порівняння.
repo-no-commits-to-review = Комітів для перегляду немає
repo-and-more = І ще { $count }.

repo-merge-commits-excluded =
    Для комітів злиття потрібен окремий cherry-pick для вибору батька. Переглянути інші обрані коміти?

    Виключено з плану
    { $names }

repo-review-commits =
    { $count ->
        [one] Переглянути { $count } Коміт
        [few] Переглянути { $count } Коміти
        [many] Переглянути { $count } Комітів
       *[other] Переглянути { $count } Комітів
    }

repo-review-selected-commits = Переглянути вибрані коміти

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Перейменування змінить ID цього коміту. Перевірте повідомлення перед збереженням. Для скасування виберіть «{ app-undo }».
        [one] Перейменування змінить ID цього коміту й ще { $newer } новішого коміту. Перевірте повідомлення перед збереженням. Для скасування виберіть «{ app-undo }».
        [few] Перейменування змінить ID цього коміту й ще { $newer } новіших комітів. Перевірте повідомлення перед збереженням. Для скасування виберіть «{ app-undo }».
        [many] Перейменування змінить ID цього коміту й ще { $newer } новіших комітів. Перевірте повідомлення перед збереженням. Для скасування виберіть «{ app-undo }».
       *[other] Перейменування змінює ID цього коміту та ID { $newer } новіших комітів. Перегляньте повідомлення перед збереженням. Ви можете скасувати це за допомогою { app-undo }.
    }

repo-commit-message-first-line-is-the = Повідомлення коміту (перший рядок — це резюме)
repo-rename-commit = Перейменувати коміт

repo-drop-commits-confirm =
    { $count ->
        [one] Ви впевнені, що хочете видалити { $count } коміт?
        [few] Ви впевнені, що хочете видалити { $count } коміти?
        [many] Ви впевнені, що хочете видалити { $count } комітів?
       *[other] Ви впевнені, що хочете видалити { $count } комітів?
    }

repo-pick-commits-next-to-each-other = Щоб об’єднати коміти, виберіть сусідні коміти в поточній гілці.
repo-pick-commits-next-to-each-other-2 = Щоб об’єднати коміти, виберіть сусідні коміти.
repo-there-is-no-older-commit-to = Немає старішого коміту для об’єднання.
repo-pick = Вибрати
repo-reword = Переформулювати
repo-squash = Сквош
repo-fixup = Фікс-ап
repo-edit = Редагування
repo-drop = Відкинути
repo-interactive-cherry-pick = Інтерактивний Cherry Pick
repo-interactive-rebase = Інтерактивний Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry Pick { $count } коміту на { $onto }
        [few] Cherry Pick { $count } комітів на { $onto }
        [many] Cherry Pick { $count } комітів на { $onto }
       *[other] Cherry Pick { $count } комітів на { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Rebase { $count } коміту на { $onto }
        [few] Rebase { $count } комітів на { $onto }
        [many] Rebase { $count } комітів на { $onto }
       *[other] Rebase { $count } комітів на { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Ребазинг { $count } коміту на початок історії
        [few] Ребазинг { $count } комітів на початок історії
        [many] Ребазинг { $count } комітів на початок історії
       *[other] Ребазинг { $count } комітів на початок історії
    }

repo-cancel-esc = Скасувати (Esc)
repo-newest-at-the-top-drag-rows = Найновіші коміти вгорі. Перетягуйте рядки або натискайте Ctrl+↑ ↓, щоб змінити порядок. Squash об’єднує повідомлення, Fixup зберігає попереднє повідомлення, а Edit призупиняє процес для редагування.
repo-skip-checks-that-git-allows-rewording = Пропустити перевірки, що Git дозволяє обійти переписування
repo-move-down-ctrl = Пересунути вниз (Ctrl+↓)
repo-move-up-ctrl = Пересунути вгору (Ctrl+↑)
repo-finish-editing-the-message-first = Спочатку закінчити редагування повідомлення
repo-run-after-this-commit = Запустити після цього коміту
repo-optional-shell-command = Необов' язкова команда оболонки
repo-run = Виконати { $command }
repo-update-message = Оновити повідомлення
repo-cancel = Скасувати
repo-start-cherry-pick = Почати Cherry Pick
repo-start-rebase = Почати Rebase
repo-cancel-cherry-pick = Скасувати Cherry Pick
repo-cancel-rebase = Скасувати Rebase
repo-reset = Скинути
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } з { $total } коміту збережено
        [few] { $kept } з { $total } комітів збережено
        [many] { $kept } з { $total } комітів збережено
       *[other] { $kept } з { $total } комітів збережено
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } з { $total } коміту збережено · перший коміт буде обрано, оскільки він не має попереднього коміту для об'єднання
        [few] { $kept } з { $total } комітів збережено · перший коміт буде обрано, оскільки він не має попереднього коміту для об'єднання
        [many] { $kept } з { $total } комітів збережено · перший коміт буде обрано, оскільки у нього немає попереднього коміту для об'єднання
       *[other] { $kept } з { $total } комітів збережено · перший коміт буде обрано, оскільки у нього немає попереднього коміту для об'єднання
    }

repo-failed-at = { $name } не вдалося на { $time }.
repo-last-succeeded-at = { $name } останній успішно { $time }.
repo-fetch = Завантажити { $remote }
repo-fetch-all = Завантажити все
repo-no-matching-fetch-recorded-in-this = Не знайдено відповідного fetch у цьому сеансі GitCraft.
repo-create-branch = Створити гілку
repo-rename-branch = Перейменувати гілку
repo-delete-branch = Видалити гілку
repo-checkout = Перемкнутися
repo-set-upstream = Встановити upstream
repo-fetch-2 = Завантажити
repo-pull = Отримати
repo-push = Надіслати
repo-merge = Злиття
repo-abort-merge = Скасувати злиття
repo-rebase = Перебазування
repo-commit = Коміт
repo-pop-stash = Stash pop
repo-apply-stash = Застосувати відкладене
repo-create-branch-from-stash = Створити гілку з stash
repo-discard-changes = Відкинути зміни
repo-delete-file = Видалити файл
repo-download-lfs-object = Звантажити об’ єкт LFS
repo-restore-lfs-working-file = Відновити робочий файл LFS
repo-update-submodule-url = Оновити адресу URL підмодуля
repo-git-operation = Операція Git
repo-staging = Індексація…
repo-staging-all-changes = Індексувати всі зміни…
repo-unstaging = Видалити з індексу…
repo-unstaging-all-changes = Видалити з індексу всі зміни…
repo-updating = Оновлення…
repo-fetching = Завантаження…
repo-fetching-history = Завантаження історії…
repo-pulling = Отримати…
repo-pushing = Надіслати…
repo-pushing-tag = Надіслати тег…
repo-deleting-remote-tag = Видалити віддалений тег…
repo-committing = Комітити…
repo-checking-out = Переключення…
repo-checking-out-remote-branch = Переключитися на віддалену гілку…
repo-merging = Злиття…
repo-rebasing = Ребейзинг…
repo-downloading-lfs-object = Звантаження об’ єкта LFS…
repo-restoring-lfs-working-file = Відновлення робочого файла LFS…
repo-stashing = Відкласти…
repo-working = Робочий…
repo-the-repository-read-stopped-unexpectedly = Читання зі сховища несподівано припинилося.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft перестав отримувати події зміни файлів з системи, тому зміни, внесені поза системою, можуть не з’ являтися до оновлення: { $error }
repo-changes-made-outside-gitcraft-wont-show = Зміни, внесені поза GitCraft, не будуть показані доки ви не оновите: { $error }
repo-the-repository-is-no-longer-open = Репозиторій більше не відкритий.
repo-choose-what-to-do-with-your = Виберіть, що робити з вашими незбереженими змінами перед отриманням { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Додати зміни: перенесіть сумісні правки та залишіть файли в індексі в індексі.

repo-checkout-stash-and-commit =
    { "" }

    Stash: збережіть файли в індексі, файли поза індексом та невідстежені зміни у названому stash.

    Спочатку коміт: залишайтеся на поточній гілці та відкрийте панель комітів.

repo-checkout-discard-details =
    { "" }

    Відкинути: очистити незафіксовані зміни після підтвердження.

repo-local-changes-block-checkout = Локальні зміни блокують переключення
repo-switch-with-uncommitted-changes = Переключитися з незафіксованими змінами?
repo-bring-changes = Перенести зміни
repo-stash-and-continue = Відкласти та продовжити
repo-stash-and-switch = Відкласти та переключитися
repo-commit-first = Спочатку коміт
repo-discard-and-switch = Відкинути і перемикати
repo-discard-changes-and-switch = Відкинути зміни і перейти?
repo-staged-unstaged-and-untracked-changes-will = Файли в індексі, файли поза індексом та невідстежені зміни будуть відкинуті перед переключенням на { $target }. GitCraft зберігає резервну копію для відновлення.
repo-pull-integrates-changes-from-your-configured = { " " }Pull інтегрує зміни з вашого налаштованого upstream і може попросити вас спочатку відкласти локальні правки.

repo-the-remote-branch-has-commits-you =
    Віддалена гілка має коміти, яких у вас немає. Завантажте { $remote } для перегляду останніх посилань.{ $pull }

    Force Push надсилає { $branch } до { $remote }/{ $destination }, замінюючи переглянутий віддалений кінець. Git відмовляється оновити, якщо віддалений знову змінився.

repo-push-rejected = Надіслано відхилено
repo-fetch-remote = Завантажити віддалений
repo-force-push = Примусове надсилання
repo-no-remote-to-push-to = Немає віддаленого репозиторію для пушу
repo-this-repository-has-no-remote-to = У цьому репозиторії немає віддаленого для push. Чи бажаєте додати його? Підключіть існуючу URL або створіть репозиторій на підключеному обліковому записі хостингу.
repo-add-remote = Додати віддалений репозиторій
repo-update-push-destination = Оновити призначення пушу
repo-the-remote-or-push-destination-needs = Віддалений репозиторій або призначення push потребує нового перегляду. Завантажте віддалені репозиторії, перевірте призначення та його останні коміти, а потім спробуйте Push для перегляду нового стану. Pull може допомогти вам тимчасово відкласти локальні правки, якщо вони блокують інтеграцію.
repo-fetch-remotes = Завантажити віддалені репозиторії
repo-remote-rejected-the-push = Віддалений відхилив пуш

repo-review-the-servers-reason-and-use =
    Перегляньте причину сервера та використовуйте дозволене призначення або вирішіть зазначену вимогу перед повторною спробою.

    { $details }

repo-open-terminal = Відкрити термінал
repo-local-changes-block-the-pull = Локальні зміни блокують pull
repo-stash-and-pull = Відкласти та Отримати
repo-ssh-found-a-different-key-than = SSH знайшов інший ключ, ніж збережений для цього хоста. Попросіть адміністратора сервера підтвердити новий відбиток. Після перевірки оновіть запис хоста у вашому файлі known_hosts SSH та повторіть Git команду.
repo-ssh-could-not-verify-the-servers = SSH не вдалося перевірити ідентичність сервера. Перевірте очікуваний відбиток у вашого вузла або адміністратора сервера. Спробуйте ще раз виконати команду Git у терміналі і приймайте ключ тільки якщо його показане відбиток збігається.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Відбиток, повідомлений SSH: { $fingerprint }

repo-ssh-host-key-changed = Ключ SSH вузла змінено
repo-ssh-host-key-needs-verification = Ключ вузла SSH потребує перевірки

repo-working-in-repositories =
    { $count ->
        [one] Роботу в { $count } сховищі…
        [few] Роботи у { $count } сховищах…
        [many] Роботи у { $count } сховищах…
       *[other] Роботи у { $count } сховищах…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Вилучено { $count } резервний файл . orig
        [few] Вилучено { $count } резервні файли . orig
        [many] Вилучено { $count } резервних файлів .orig
       *[other] Вилучено { $count } резервних файлів .orig
    }

repo-squash-merge-into = Об' єднати { $branch } в { $into }
repo-all = Всі
repo-changes = Зміни
repo-behind = Відстають
repo-missing = Відсутній
repo-workspace = Робочий простір
repo-add-from-hosting-services = Додати зі служб хостингу
repo-close = Закрити
repo-search-repositories = Пошук репозиторіїв
repo-clone-with = Клонувати за допомогою
repo-for-newly-added-repositories = для новододаних сховищ
repo-no-hosting-account-is-connected-connect = Не підключено обліковий запис хостингу. Підключіть GitHub, GitLab, Bitbucket або Azure DevOps у Налаштуваннях, щоб переглянути його репозиторії.
repo-loading-repositories = Завантаження сховищ…
repo-no-repositories = Репозиторії відсутні.
repo-private = Приватний

repo-add-count-repositories =
    { $count ->
        [one] Додати { $count } сховище
        [few] Додати { $count } сховища
        [many] Додати { $count } сховищ
       *[other] Додати { $count } сховищ
    }

repo-clone-after-adding = Клонувати після додавання
repo-open-integrations = Відкрити інтеграцію
repo-select-at-least-one-repository = Виберіть принаймні одне сховище

repo-added-repositories-to-workspace =
    { $count ->
        [one] Додано { $count } сховище до робочого простору
        [few] Додано { $count } сховища до робочого простору
        [many] Додано { $count } сховищ до робочого простору
       *[other] Додано { $count } сховищ до робочого простору
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] { $count } репозиторій уже в робочому просторі
        [few] { $count } репозиторії вже в робочому просторі
        [many] { $count } репозиторіїв уже в робочому просторі
       *[other] { $count } репозиторіїв уже в робочому просторі
    }

repo-choose-where-to-clone-the-new = Виберіть місце для клонування нових сховищ
repo-this-workspace-no-longer-exists = Ця робоча область більше не існує.
repo-change-workspace-colour = Змінити колір робочого простору
repo-workspace-colour = Колір робочого простору
repo-colour = Колір { $number }
repo-export = Експортувати
repo-save-this-workspace-as-a-file = Збережіть цей робочий простір у файл для поширення або резервного копіювання
repo-add-a-folder-a-remote-url = Додати теку, віддалену адресу URL або сховище на сервері
repo-add-repositories = Додати сховища

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } конфлікт
                [few] { $count } конфлікти
                [many] { $count } конфліктів
               *[other] { $count } конфліктів
            }
        [changes] { $count } з змінами
        [behind] { $count } відстає
       *[missing] { $count } відсутні
    }

repo-read-branch-and-working-copy-status = Знову прочитати стан гілки і робочої копії
repo-refresh = Оновити
repo-fetch-every-cloned-repository = Завантажити кожен клонований репозиторій
repo-pull-all = Отримати все
repo-pull-every-cloned-repository = Отримати кожен клонований репозиторій
repo-open-all = Відкрити всі
repo-open-every-cloned-repository-in-tabs = Відкривати кожне клоноване сховище у вкладках
repo-clone-missing = Відсутній клон
repo-clone-the-missing-repositories-that-have = Клонувати відсутні сховища, які мають збережений віддалений файл
repo-this-workspace-has-no-repositories-yet = У цьому робочому просторі ще немає сховищ. Додати теку або віддалену адресу URL.
repo-no-repositories-to-show = Немає сховищ для показу.
repo-no-repositories-match-this-search-or = Немає сховищ, які б відповідали цьому пошуку або фільтру.
repo-choose-where-to-clone-the-missing = Виберіть місце для клонування відсутніх сховищ
repo-removed-the-repository-from-the-workspace = Вилучено сховище з робочого простору
repo-choose-where-to-clone-the-repository = Виберіть місце для клонування сховища
repo-choose-the-repository-folder = Виберіть теку сховища
repo-export-workspace = Експортувати робочий простір
repo-gitcraft-workspace = Робочий простір GitCraft
repo-could-not-write-the-workspace = Не вдалося записати робочий простір: { $error }
repo-exported-the-workspace-to = Експортовано робочий простір до { $file }
repo-choose-a-gitcraft-workspace-file = Виберіть файл робочого простору GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Імпортовано { $count } сховище до { $name }
        [few] Імпортовано { $count } сховища до { $name }
        [many] Імпортовано { $count } сховищ до { $name }
       *[other] Імпортовано { $count } сховищ до { $name }
    }

repo-remote-url = Віддалена адреса URL
repo-local-folder = Локальна тека
repo-add-a-local-folder-a-remote = Додайте локальну папку, віддалений URL для клонування пізніше або репозиторії, які вже відкриті в GitCraft.
repo-browse-hosted-repositories = Переглянути розміщені репозиторії…
repo-add = Додати
repo-enter-a-repository-url-or-path = Введіть адресу URL сховища або шлях до нього, без параметрів команди
repo-is-not-a-git-repository = { $folder } не є сховищем Git
repo-choose-a-folder-enter-a-remote = Виберіть теку, введіть віддалене місце або виберіть сховище
repo-choose-a-repository-to-add = Виберіть сховище для додавання
repo-no-missing-repository-has-a-saved = Жодне відсутнє сховище не має збереженого віддаленого. Скористайтеся пунктом меню Знайти…, щоб зв’ язати існуючу теку.
repo-every-repository-in-this-workspace-is = Кожен репозиторій у цьому робочому просторі вже знаходиться на цьому комп'ютері

repo-cloning-repositories =
    { $count ->
        [one] Клонування сховища { $count }…
        [few] Клонування { $count } сховищ…
        [many] Клонування { $count } сховищ…
       *[other] Клонування { $count } сховищ…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Клоновано { $count } зі { $total } сховищ, але робочий простір змінився. Клонів: { $locations }
        [few] Клоновано { $count } зі { $total } сховищ, але робочий простір змінився. Клонів: { $locations }
        [many] Клоновано { $count } зі { $total } сховищ, але робочий простір змінився. Клонів: { $locations }
       *[other] Клоновано { $count } зі { $total } сховищ, але робочий простір змінився. Клонів: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Клоновано { $count } зі { $total } сховищ
        [few] Клоновано { $count } з { $total } сховищ
        [many] Клоновано { $count } з { $total } сховищ
       *[other] Клоновано { $count } з { $total } сховищ
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Клоновано { $count } зі { $total } сховищ. { $errors }
        [few] Клоновано { $count } з { $total } сховищ. { $errors }
        [many] Клоновано { $count } з { $total } сховищ. { $errors }
       *[other] Клоновано { $count } з { $total } сховищ. { $errors }
    }

repo-has-a-different-origin = { $folder } має інше походження ({ $remote })
repo-linked = Зв'язаний { $name }
repo-not-cloned = Не клоновано
repo-folder-not-found = Теку не знайдено
repo-checking = Перевірка…

repo-double-click-to-open =
    { $remote }
    { $path }
    Двічі клацніть, щоб відкрити

repo-double-click-to-open-2 =
    { $subtitle }
    Двічі клацніть, щоб відкрити

repo-open-repository = Відкрити репозиторій
repo-fetch-repository = Завантажити репозиторій
repo-pull-repository = Отримати репозиторій
repo-open-in-file-manager = Відкрити в менеджері файлів
repo-remove-from-workspace = Вилучити з робочого простору
repo-clone-this-repository = Клонувати це сховище
repo-clone = Клонувати
repo-use-a-folder-that-already-has = Використовувати теку, яка вже містить це сховище
repo-locate = Знайти…
repo-unavailable = Недоступно
repo-conflicts = Конфлікти
repo-clean = Чисто
repo-undo-pick = Скасувати розв'язання
repo-redo-pick = Повторити розв'язання
repo-next-unpicked = Наступний нерозв’ язаний блок
repo-search-output = Знайти у виводі
repo-confirm-output-link = Відкрити це посилання з виводу конфлікту у вашому переглядачі?
