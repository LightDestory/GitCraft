workspaces-failed = Спроба зазнала невдачі
workspaces-succeeded = Успішно
workspaces-scan-for-repositories = Сканувати репозиторії

workspaces-checked-folders =
    { $count ->
        [one] Перевірено { $count } теку
        [few] Перевірено { $count } теки
        [many] Перевірено { $count } тек
       *[other] Перевірено { $count } тек
    }

workspaces-close = Закрити

workspaces-repositories-found =
    { $count ->
        [one] Знайдено { $count } сховище
        [few] Знайдено { $count } сховища
        [many] Знайдено { $count } сховищ
       *[other] Знайдено { $count } сховищ
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] Групується { $count } пов'язане робоче дерево
        [few] Групується { $count } пов'язані робочі дерева
        [many] Групується { $count } пов'язаних робочих дерев
       *[other] Групується { $count } пов'язаних робочих дерев
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] Не вдалося прочитати { $count } теку
        [few] Не вдалося прочитати { $count } теки
        [many] Не вдалося прочитати { $count } тек
       *[other] Не вдалося прочитати { $count } тек
    }

workspaces-filter-discovered-repositories = Фільтрувати виявлені сховища
workspaces-select-visible = Вибрати видиме
workspaces-clear-visible = Очистити видиме
workspaces-selected-count = { $count } вибраних
workspaces-no-git-working-directories-found = Не знайдено робочих каталогів Git.
workspaces-no-repositories-match-the-filter = Жодного сховища не відповідає цьому фільтру.
workspaces-already-in-favorites = Вже в улюблених
workspaces-review-discovered-repositories = Переглянути виявлені сховища
workspaces-add-to-favorites = Додати до улюблених

workspaces-added-to-favorites =
    { $count ->
        [one] Додано { $count } сховище до улюблених
        [few] Додано { $count } сховища до улюблених
        [many] Додано { $count } сховищ до улюблених
       *[other] Додано { $count } сховищ до улюблених
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Попередження: буде видалено { $count } віддалена гілка. Це не можна скасувати.
        [few] Попередження: буде видалено { $count } віддалені гілки. Це не можна скасувати.
        [many] Попередження: буде видалено { $count } віддалених гілок. Це не можна скасувати.
       *[other] Попередження: буде видалено { $count } віддалених гілок. Це не можна скасувати.
    }

workspaces-older-than-days = Старше (днів):
workspaces-merge-status = Стан об' єднання:
workspaces-any = Будь- яка
workspaces-merged = Об' єднано
workspaces-not-merged = Не об' єднано
workspaces-remote-status = Статус віддаленого репозиторію:
workspaces-has-upstream = Має upstream
workspaces-doesnt-have-upstream = Не має upstream
workspaces-upstream-gone = Upstream втрачено
workspaces-compare-patches-against-the-default-branch = Порівняння патчів із основною гілкою. Еквівалентні патчі можуть мати різні коміти.
workspaces-include-squash-and-rebase-merged-changes = Включити зміни, об’ єднані за допомогою squash і rebase
workspaces-enter-the-age-in-whole-days = Введіть вік у цілих днях.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } з { $total } відповідної гілки
        [few] { $shown } з { $total } відповідних гілок
        [many] { $shown } з { $total } доступних гілок
       *[other] { $shown } з { $total } доступних гілок
    }

workspaces-select-all-branches = Вибрати всі гілки

workspaces-show-excluded =
    { $action ->
        [hide] Сховати виключені ({ $count })
       *[show] Показати виключені ({ $count })
    }

workspaces-default-branch = Типова гілка
workspaces-checked-out-at = Переключено на { $worktree }
workspaces-loading = Завантаження…
workspaces-no-branches-match-the-current-filters = Гілки не відповідають поточним фільтрам
workspaces-equivalent-patch = еквівалентна латка
workspaces-not-merged-2 = не об' єднано
workspaces-upstream-branch-gone = { $upstream } (втрачено)
workspaces-none = Немає
workspaces-upstream = Витік
workspaces-delete-remote-option = Віддалені
workspaces-also-delete-remote-branch = Також видалити віддалену гілку { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Видалити { $count } гілку
        [few] Видалити { $count } гілки
        [many] Видалити { $count } гілок
       *[other] Видалити { $count } гілок
    }

workspaces-clean-up-local-branches = Очистити локальні гілки
workspaces-sparse-checkout = Розсіяний чекаут
workspaces-turn-on = Увімкнути
workspaces-update = Оновити
workspaces-turn-off = Вимкнути
workspaces-only-files-matching-these-patterns-stay = Тільки файли, що відповідають цим шаблонам, залишаються у робочій папці (один на рядок, стиль .gitignore). Усе інше все ще знаходиться в репозиторії.
workspaces-favorites = Обране
workspaces-open = Відкрити
workspaces-recent = Нещодавні
workspaces-search-repositories = Пошук репозиторіїв
workspaces-scan-folder = Сканувати теку
workspaces-choose-a-folder-to-scan-for = Виберіть теку для пошуку сховищ Git
workspaces-read-the-working-copy-and-branch = Перечитати робочу копію і стан гілки
workspaces-refresh-status = Оновити стан
workspaces-fetch-all = Завантажити все
workspaces-fetch-all-repositories = Завантажити всі репозиторії
workspaces-pull-all = Отримати все
workspaces-pull-all-repositories = Отримати всі репозиторії
workspaces-location = Розташування
workspaces-repository = Репозиторій
workspaces-resize-column = Змінити розмір стовпчика { $title }
workspaces-branch = Гілка
workspaces-remove-all = Вилучити всі
workspaces-fetch = Завантажити { $count }

workspaces-open-repositories =
    { $count ->
        [one] Відкрити { $count } сховище
        [few] Відкрити { $count } сховища
        [many] Відкрити { $count } сховищ
       *[other] Відкрити { $count } сховищ
    }

workspaces-no-results-found = Результатів не знайдено
workspaces-none-yet = Ще нічого
workspaces-git-operation-running = Запуск операції Git
workspaces-add-repository-to-favorites = Додати сховище до улюблених
workspaces-remove-repository-from-favorites = Вилучити сховище з улюблених
workspaces-worktree-of = Робоче дерево { $repository }
workspaces-fetch-repository = Завантажити репозиторій
workspaces-open-in-file-manager = Відкрити в менеджері файлів
workspaces-pull-repository = Отримати репозиторій
workspaces-remove-repository = Вилучити сховище
workspaces-checked = Перевірено { $age }
workspaces-checking = Перевірка…
workspaces-the-repository-is-unavailable = Сховище недоступне.
workspaces-conflicts = Конфлікти
workspaces-clean = Чисто

workspaces-change-count =
    { $count ->
        [one] { $count } зміна
        [few] { $count } зміни
        [many] { $count } змін
       *[other] { $count } змін
    }

workspaces-repository-management = Керування репозиторіями
workspaces-no-repositories-to-fetch = Немає сховищ для отримання
workspaces-no-repositories-to-pull = Репозиторії для отримання не знайдено
workspaces-wait-for-the-repositories-being-pulled = Зачекайте, поки репозиторії, які завантажуються або завантажуються, завершаться.
workspaces-wait-for-the-current-repository-operation = Зачекайте, поки завершиться поточна дія зі сховища, перед тим, як отримати або витягнути вибране

workspaces-bulk-progress =
    { $action ->
        [pull] Вивантаження сховищ ({ $done } з { $total } завершено)…
       *[fetch] Отримання сховищ ({ $done } з { $total } завершено)…
    }

workspaces-skipped-the-folder-no-longer-contains = Пропущено { $path }. Тека більше не містить сховища робочого простору.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Витягнуто { $done } з { $total } сховища
                        [few] Витягнуто { $done } з { $total } сховищ
                        [many] Витягнуто { $done } з { $total } сховищ
                       *[other] Витягнуто { $done } з { $total } сховищ
                    }
               *[fetch]
                    { $total ->
                        [one] Отримано { $done } з { $total } сховища
                        [few] Отримано { $done } з { $total } сховищ
                        [many] Отримано { $done } з { $total } сховищ
                       *[other] Отримано { $done } з { $total } сховищ
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Витягнуто { $done } з { $total } сховища; { $failed } зазнало невдачі
                        [few] Витягнуто { $done } з { $total } сховищ; { $failed } зазнали невдачі
                        [many] Витягнуто { $done } з { $total } сховищ; { $failed } зазнали невдачі
                       *[other] Витягнуто { $done } з { $total } сховищ; { $failed } зазнали невдачі
                    }
               *[fetch]
                    { $total ->
                        [one] Отримано { $done } з { $total } сховища; { $failed } зазнало невдачі
                        [few] Отримано { $done } з { $total } сховищ; { $failed } зазнали невдачі
                        [many] Отримано { $done } з { $total } сховищ; { $failed } зазнали невдачі
                       *[other] Отримано { $done } з { $total } сховищ; { $failed } зазнали невдачі
                    }
            }
    }

workspaces-all-repositories = Всі сховища
workspaces-all-operations = Усі операції
workspaces-any-result = Будь- який результат
workspaces-copy-summary = Копіювати резюме
workspaces-copy-the-time-operation-and-result = Скопіювати час, дію і результат для кожного відповідного запису. Команди, вивід і шляхи до сховища буде пропущено.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } з { $count } запису
        [few] { $shown } з { $count } записів
        [many] { $shown } з { $count } записів
       *[other] { $shown } з { $count } записів
    }

workspaces-no-activity-matches-these-filters = Жодна діяльність не відповідає цим фільтрам.
workspaces-no-git-activity-yet = Поки що немає активності Git.
workspaces-command-duration = Тривалість команди
workspaces-command-took-at-least-2-seconds = Команда тривала щонайменше 2 секунди
workspaces-open-conflict = Відкрити конфлікт
workspaces-review-stash = Перегляд сташа
workspaces-activity-log = Журнал активності
workspaces-plan-main-window = Головне вікно і щоденний Git
workspaces-stage-1 = Етап 1
workspaces-tabs-toolbar-panels-commit-graph-stage = вкладки, панель інструментів, панелі, графік комітів · Stage, commit, amend, discard · Гілки, теги, stashes · Fetch, pull, push · Undo / redo, пошук, журнал активності
workspaces-plan-deeper-graph-and-diffs = Детальніша графа та різниці
workspaces-hunk-inline-split-diffs-line-staging = Ханки / вбудовані / розділені diffs, стадінг рядків, редагування та збереження · Історія файлів та blame · Більше стовпців графа, окремі / приховати гілки · Порівняння комітів, завантажити більше історії, візуальні diffs
workspaces-stage-2 = Етап 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Інтерактивний rebase · Інструмент для вирішення конфліктів злиття · Переформулювати, скомбінувати, видалити
workspaces-rewriting-history-and-conflicts = Переписування історії та конфлікти
workspaces-stage-3 = Етап 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Віддалені репозиторії, робочі дерева, підмодулі · Gitflow, LFS · Менеджер облікових даних, SSH, GPG · Черга завдань з прогресом
workspaces-repository-management-and-accounts = Керування сховищами і облікові записи
workspaces-stage-4 = Етап 4
workspaces-command-palette-built-in-terminal-workspaces = Палітра команд · Вбудований термінал · Робочі простори, профілі, параметри · Теми
workspaces-productivity = Продуктивність
workspaces-stage-5 = Етап 5
workspaces-online-services-ai-and-shipping = Онлайн-сервіси, ШІ та доставка
workspaces-pull-requests-issues-launchpad-cloud-patches = Запити на злиття, проблеми, Launchpad · Патчі для хмари, команди · Допоміжні ШІ, Перегляд Агентів · Інсталятори та оновлення
workspaces-stage-6 = Етап 6
workspaces-gitcraft-feature-plan = План функцій GitCraft
workspaces-plan-done = Готово
workspaces-plan-in-progress = Триває
workspaces-plan-planned = Заплановано
workspaces-workspace-heading = РОБОЧИЙ ПРОСТІР
workspaces-repositories-shown = { $shown } з { $total } показано
workspaces-workspaces = Робочі простори
workspaces-workspace = Робочий простір
workspaces-deleted-the-workspace = Вилучено робочий простір
workspaces-workspaces-heading = Робочі простори
workspaces-new-workspace = Новий робочий простір
workspaces-import = Імпортувати
workspaces-editor-workspace-file = Файл робочого простору редактора…
workspaces-gitcraft-workspace-file = Файл робочого простору GitCraft…
workspaces-all-workspaces = ← Всі робочі простори
workspaces-choose-a-code-workspace-file = Виберіть файл .code-workspace
workspaces-editor-workspace = Робочий простір редактора
workspaces-created-the-workspace = Створив робочий простір { $name }
workspaces-search-workspaces = Пошук робочих просторів
workspaces-no-workspaces-yet-create-one-to = Поки що немає робочих просторів. Створіть один, щоб згрупувати сховища.
workspaces-no-workspaces-match-this-search = Немає робочих просторів, які б відповідали цьому пошуку.

workspaces-repository-count =
    { $count ->
        [one] { $count } сховище
        [few] { $count } сховища
        [many] { $count } сховищ
       *[other] { $count } сховищ
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } сховище · відсутні { $missing }
        [few] { $count } сховища · { $missing } відсутні
        [many] { $count } сховищ · { $missing } відсутні
       *[other] { $count } сховищ · { $missing } відсутні
    }

workspaces-delete-workspace = Вилучити робочий простір
workspaces-export-workspace = Експортувати робочий простір
workspaces-edit-workspace = Редагувати робочий простір
workspaces-edit-the-workspace-name-and = Змінити назву й колір робочого простору
workspaces-save-changes = Зберегти зміни
workspaces-concurrent-edit = В іншому вікні змінився профіль або список робочих просторів. Перевірте поточний робочий простір і повторіть спробу.
workspaces-updated-the-workspace = Оновлено робочий простір { $name }
workspaces-this-workspace = цей робочий простір
workspaces-delete-the-workspace = Вилучити робочий простір { $name }?
workspaces-its-repositories-stay-on-disk-only = Його сховища залишаться на диску. Буде вилучено лише робочий простір.
workspaces-cancel = Скасувати
workspaces-select-a-workspace-to-see-its = Виберіть робочий простір, щоб побачити його сховища і дії.
workspaces-workspace-name = Назва робочого простору
workspaces-open-or-clone-some-repositories-first = Спочатку відкрийте або клонуйте деякі з сховищ, або додайте їх з панелі керування робочим простором.
workspaces-repositories = Репозиторії
workspaces-clear = Очистити
workspaces-select-all = Вибрати все
workspaces-create-workspace = Створити робочий простір
