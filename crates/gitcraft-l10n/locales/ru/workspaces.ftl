workspaces-failed = Неудача
workspaces-succeeded = Успех
workspaces-scan-for-repositories = Сканировать репозитории

workspaces-checked-folders =
    { $count ->
        [one] Проверено { $count } папка
        [few] Проверено { $count } папки
        [many] Проверено { $count } папок
       *[other] Проверено { $count } папок
    }

workspaces-close = Закрыть

workspaces-repositories-found =
    { $count ->
        [one] { $count } хранилище найдено
        [few] Найдено { $count } хранилища
        [many] Найдено { $count } хранилищ
       *[other] Найдено { $count } хранилищ
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] Группировано { $count } связанное рабочее дерево
        [few] Группировано { $count } связанных рабочих дерева
        [many] Группировано { $count } связанных рабочих дерева
       *[other] Группировано { $count } связанных рабочих дерева
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] Не удалось прочитать { $count } папку
        [few] Не удалось прочитать { $count } папки
        [many] Не удалось прочитать { $count } папок
       *[other] Не удалось прочитать { $count } папок
    }

workspaces-filter-discovered-repositories = Фильтр найденных репозиториев
workspaces-select-visible = Выбрать видимое
workspaces-clear-visible = Снять выделение с видимых элементов
workspaces-selected-count = { $count } отобраны
workspaces-no-git-working-directories-found = Не найдено рабочих каталогов Git.
workspaces-no-repositories-match-the-filter = Репозитории, соответствующие фильтру, не найдены.
workspaces-already-in-favorites = Уже в избранном
workspaces-review-discovered-repositories = Обзор обнаруженных хранилищ
workspaces-add-to-favorites = Добавить в избранное

workspaces-added-to-favorites =
    { $count ->
        [one] Добавлено { $count } хранилище в Избранное
        [few] Добавлено { $count } хранилища в Избранное
        [many] Добавлено { $count } хранилищ в Избранное
       *[other] Добавлено { $count } хранилищ в Избранное
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Предупреждение: будет удалена { $count } удаленная ветка. Это необратимо.
        [few] Предупреждение: будет удалено { $count } удаленные ветки. Это необратимо.
        [many] Предупреждение: будет удалено { $count } удаленных веток. Это необратимо.
       *[other] Предупреждение: будет удалено { $count } удаленных веток. Это необратимо.
    }

workspaces-older-than-days = Старше (дней):
workspaces-merge-status = Статус слияния:
workspaces-any = Любой
workspaces-merged = Слияно
workspaces-not-merged = Не слито
workspaces-remote-status = Удаленный статус:
workspaces-has-upstream = Есть upstream
workspaces-doesnt-have-upstream = Upstream отсутствует
workspaces-upstream-gone = Upstream потерян
workspaces-compare-patches-against-the-default-branch = Сравнение патчей с ответвлением по умолчанию. Эквивалентные патчи могут иметь разные фиксации.
workspaces-include-squash-and-rebase-merged-changes = Включить изменения, слитые с помощью squash и rebase
workspaces-enter-the-age-in-whole-days = Введите возраст в целых днях.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } из { $total } соответствующего филиала
        [few] { $shown } из { $total } соответствующих филиалов
        [many] { $shown } из { $total } соответствующих филиалов
       *[other] { $shown } из { $total } соответствующих филиалов
    }

workspaces-select-all-branches = Выбрать все филиалы

workspaces-show-excluded =
    { $action ->
        [hide] Скрыть исключено ({ $count })
       *[show] Показать исключенные ({ $count })
    }

workspaces-default-branch = Ветка по умолчанию
workspaces-checked-out-at = Переключено в { $worktree }
workspaces-loading = Загрузка…
workspaces-no-branches-match-the-current-filters = Никакие ветки не соответствуют текущим фильтрам
workspaces-equivalent-patch = эквивалентный патч
workspaces-not-merged-2 = не слито
workspaces-upstream-branch-gone = { $upstream } (потерян)
workspaces-none = Нет
workspaces-upstream = Вверх по течению
workspaces-delete-remote-option = Удалённые
workspaces-also-delete-remote-branch = Исключить также удаленный филиал { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Удалить { $count } ветку
        [few] Удалить { $count } ветки
        [many] Удалить { $count } веток
       *[other] Удалить { $count } веток
    }

workspaces-clean-up-local-branches = Очистить локальные ветки
workspaces-sparse-checkout = Разреженная проверка (Sparse Checkout)
workspaces-turn-on = Включить
workspaces-update = Обновление
workspaces-turn-off = Выключить
workspaces-only-files-matching-these-patterns-stay = Только файлы, соответствующие этим шаблонам, остаются в рабочей папке (по одному на строку, в стиле .gitignore). Все остальное остается в хранилище.
workspaces-favorites = Избранное
workspaces-open = Открыть
workspaces-recent = Недавние
workspaces-search-repositories = Поиск репозиториев
workspaces-scan-folder = Сканировать папку
workspaces-choose-a-folder-to-scan-for = Выберите папку для поиска хранилищ Git
workspaces-read-the-working-copy-and-branch = Прочитайте рабочую копию и состояние ответвления снова
workspaces-refresh-status = Обновить статус
workspaces-fetch-all = Загрузить всё
workspaces-fetch-all-repositories = Загрузить все репозитории
workspaces-pull-all = Вытянуть все
workspaces-pull-all-repositories = Получить все репозитории
workspaces-location = Местоположение
workspaces-repository = Репозиторий
workspaces-resize-column = Изменить размер колонки { $title }
workspaces-branch = Ветка
workspaces-remove-all = Удалить все
workspaces-fetch = Загрузить { $count }

workspaces-open-repositories =
    { $count ->
        [one] Открыть { $count } хранилище
        [few] Открыть { $count } хранилища
        [many] Открытие { $count } хранилищ
       *[other] Открытие { $count } хранилищ
    }

workspaces-no-results-found = Нет результатов
workspaces-none-yet = Пока нет
workspaces-git-operation-running = Запуск операции Git
workspaces-add-repository-to-favorites = Добавить хранилище в избранное
workspaces-remove-repository-from-favorites = Удалить хранилище из избранных
workspaces-worktree-of = Рабочее дерево { $repository }
workspaces-fetch-repository = Загрузить репозиторий
workspaces-open-in-file-manager = Открыть в файловом менеджере
workspaces-pull-repository = Получить репозиторий
workspaces-remove-repository = Удаление хранилища
workspaces-checked = Проверено { $age }
workspaces-checking = Проверка…
workspaces-the-repository-is-unavailable = Хранилище недоступно.
workspaces-conflicts = Конфликты
workspaces-clean = Чисто

workspaces-change-count =
    { $count ->
        [one] { $count } изменение
        [few] { $count } изменения
        [many] { $count } изменений
       *[other] { $count } изменений
    }

workspaces-repository-management = Управление репозиториями
workspaces-no-repositories-to-fetch = Репозитории для загрузки не найдены
workspaces-no-repositories-to-pull = Репозитории для получения не найдены
workspaces-wait-for-the-repositories-being-pulled = Дождитесь завершения загрузки или получения репозиториев
workspaces-wait-for-the-current-repository-operation = Дождитесь завершения текущей операции с репозиторием перед загрузкой или получением этого выбора

workspaces-bulk-progress =
    { $action ->
        [pull] Получение и объединение изменений (pull): обработано { $done } из { $total } репозиториев…
       *[fetch] Загрузка изменений (fetch): обработано { $done } из { $total } репозиториев…
    }

workspaces-skipped-the-folder-no-longer-contains = Пропущено { $path }. Папка больше не содержит рабочий репозиторий.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Извлечено { $done } из { $total } хранилища
                        [few] Извлечено { $done } из { $total } хранилищ
                        [many] Извлечено { $done } из { $total } хранилищ
                       *[other] Извлечено { $done } из { $total } хранилищ
                    }
               *[fetch]
                    { $total ->
                        [one] Получено { $done } из { $total } хранилища
                        [few] Получено { $done } из { $total } хранилищ
                        [many] Получено { $done } из { $total } хранилищ
                       *[other] Получено { $done } из { $total } хранилищ
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Извлечено { $done } из { $total } хранилища; { $failed } не удалось
                        [few] Извлечено { $done } из { $total } хранилищ; { $failed } не удалось
                        [many] Извлечено { $done } из { $total } хранилищ; { $failed } не удалось
                       *[other] Извлечено { $done } из { $total } хранилищ; { $failed } не удалось
                    }
               *[fetch]
                    { $total ->
                        [one] Получено { $done } из { $total } хранилища; { $failed } не удалось
                        [few] Получено { $done } из { $total } хранилищ; { $failed } не удалось
                        [many] Получено { $done } из { $total } хранилищ; { $failed } не удалось
                       *[other] Получено { $done } из { $total } хранилищ; { $failed } не удалось
                    }
            }
    }

workspaces-all-repositories = Все хранилища
workspaces-all-operations = Все операции
workspaces-any-result = Любой результат
workspaces-copy-summary = Копировать сводку
workspaces-copy-the-time-operation-and-result = Копирует время, операцию и результат для каждой соответствующей записи. Команды, выходные данные и пути к хранилищу опущены.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } из { $count } записи
        [few] { $shown } из { $count } записей
        [many] { $shown } из { $count } записей
       *[other] { $shown } из { $count } записей
    }

workspaces-no-activity-matches-these-filters = Никакая деятельность не соответствует этим фильтрам.
workspaces-no-git-activity-yet = Пока нет активности Git.
workspaces-command-duration = Продолжительность командования
workspaces-command-took-at-least-2-seconds = Команда заняла не менее 2 секунд
workspaces-open-conflict = Открытый конфликт
workspaces-review-stash = Просмотреть отложенные изменения
workspaces-activity-log = Журнал деятельности
workspaces-plan-main-window = Главное окно и повседневный Git
workspaces-stage-1 = Этап 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Вкладки, панель инструментов, панели, граф коммитов · Stage, commit, amend, discard · Ветки, теги, stash · Fetch, pull, push · Отмена / повтор, поиск, журнал активности
workspaces-plan-deeper-graph-and-diffs = Более глубокий граф и различия
workspaces-hunk-inline-split-diffs-line-staging = Ханки / инлайн / раздельные diff'ы, индексация строк, редактирование и сохранение · История файлов и blame · Больше столбцов графа, одиночные / скрывать ветки · Сравнение коммитов, загрузить историю, графические diff'ы
workspaces-stage-2 = Этап 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Интерактивный перебазировщик · Инструмент слияния конфликтов · Перессылка, сжатие, удаление
workspaces-rewriting-history-and-conflicts = Переписывание истории и конфликтов
workspaces-stage-3 = Этап 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Удаленные репозитории, рабочие деревья, подмодули · Gitflow, LFS · Менеджер учетных данных, SSH, GPG · Очередь задач с прогрессом
workspaces-repository-management-and-accounts = Управление хранилищем и учетные записи
workspaces-stage-4 = Этап 4
workspaces-command-palette-built-in-terminal-workspaces = Палитра команд · Встроенный терминал · Рабочие пространства, профили, настройки · Темы
workspaces-productivity = Производительность
workspaces-stage-5 = Этап 5
workspaces-online-services-ai-and-shipping = Онлайн-услуги, ИИ и доставка
workspaces-pull-requests-issues-launchpad-cloud-patches = Запросы на слияние, задачи, Launchpad · Облачные исправления, команды · Помощники ИИ, Представление Агентов · Установщики и обновления
workspaces-stage-6 = Этап 6
workspaces-gitcraft-feature-plan = План функций GitCraft
workspaces-plan-done = Готово
workspaces-plan-in-progress = В работе
workspaces-plan-planned = Запланировано
workspaces-workspace-heading = РАБОЧЕЕ ПРОСТРАНСТВО
workspaces-repositories-shown = { $shown } из { $total } показано
workspaces-workspaces = Рабочие пространства
workspaces-workspace = Рабочее пространство
workspaces-deleted-the-workspace = Удалено рабочее пространство
workspaces-workspaces-heading = Рабочие пространства
workspaces-new-workspace = Новое рабочее пространство
workspaces-import = Импорт
workspaces-editor-workspace-file = Файл рабочей области редактора…
workspaces-gitcraft-workspace-file = Файл рабочей области GitCraft…
workspaces-all-workspaces = ← Все рабочие пространства
workspaces-choose-a-code-workspace-file = Выберите файл .code-workspace
workspaces-editor-workspace = Рабочая область редактора
workspaces-created-the-workspace = Создание рабочего пространства { $name }
workspaces-search-workspaces = Поиск рабочих пространств
workspaces-no-workspaces-yet-create-one-to = Еще нет рабочих пространств. Создайте одно для группирования хранилищ.
workspaces-no-workspaces-match-this-search = Поиск не дал совпадений с рабочими пространствами.

workspaces-repository-count =
    { $count ->
        [one] { $count } хранилище
        [few] { $count } хранилища
        [many] { $count } хранилищ
       *[other] { $count } хранилищ
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } хранилище · { $missing } отсутствуют
        [few] { $count } хранилища · { $missing } отсутствуют
        [many] { $count } хранилищ · { $missing } отсутствуют
       *[other] { $count } хранилищ · { $missing } отсутствуют
    }

workspaces-delete-workspace = Удалить рабочее пространство
workspaces-export-workspace = Экспорт рабочего пространства
workspaces-edit-workspace = Изменить рабочее пространство
workspaces-edit-the-workspace-name-and = Изменить название и цвет рабочего пространства
workspaces-save-changes = Сохранить изменения
workspaces-concurrent-edit = В другом окне изменился профиль или список рабочих пространств. Проверьте текущее рабочее пространство и повторите попытку.
workspaces-updated-the-workspace = Рабочее пространство { $name } обновлено
workspaces-this-workspace = это рабочее пространство
workspaces-delete-the-workspace = Удалить рабочее пространство { $name }?
workspaces-its-repositories-stay-on-disk-only = Ее хранилища остаются на диске. Только рабочая область удаляется.
workspaces-cancel = Отмена
workspaces-select-a-workspace-to-see-its = Выберите рабочую область, чтобы увидеть ее хранилища и действия.
workspaces-workspace-name = Имя рабочей области
workspaces-open-or-clone-some-repositories-first = Сначала откройте или клонируйте некоторые хранилища, либо добавьте их с панели управления рабочей области.
workspaces-repositories = Репозитории
workspaces-clear = Очистить
workspaces-select-all = Выбрать все
workspaces-create-workspace = Создать рабочее пространство
