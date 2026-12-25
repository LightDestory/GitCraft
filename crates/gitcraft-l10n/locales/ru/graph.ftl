graph-filter-branches-and-tags = Фильтр ответвлений и тегов
graph-no-matching-branches-or-tags = Нет соответствующих ответвлений или тегов.
graph-check-out = Переключиться
graph-check-out-detached = Выбрать отсоединенный
graph-check-out-2 = Переключиться на { $name }
graph-preset-name = Имя предварительной настройки
graph-save-graph-preset = Сохранить пресет графа
graph-save-preset = Сохранить пресет
graph-a-graph-preset-already-uses-that = Предварительная настройка графика уже использует это имя.
graph-the-checked-out-commit-is-outside = Вынятая фиксация находится вне загруженной истории.
graph-go-to-checked-out-commit = Перейти к выбранному коммиту

graph-column-width =
    { $column ->
        [refs] Ширина столбца Branch / Tag
        [graph] Ширина столбца графа
        [message] Ширина столбца Описание коммита
        [author] Ширина столбца автора
        [date] Ширина столбца Дата / Время коммита
        [sha] Ширина столбца Sha
       *[changes] Ширина столбца изменений
    }

graph-drag-or-use-the-left-and = Перетащите или используйте клавиши со стрелками влево и вправо, чтобы изменить размер. Дважды щелкните или нажмите Delete, чтобы сбросить.
graph-column-branch-tag = ВЕТКА / ТЕГ
graph-go-to-the-pinned-branch = Перейти к прикрепленному ответвлению
graph-column-commit-message = Сообщение коммита
graph-column-settings = Настройки столбца
graph-columns = Колонки
graph-author = Автор
graph-branch-tag = Ветка / Тег
graph-changes = Изменения
graph-commit-date-time = Дата / Время коммита
graph-commit-description = Описание коммита
graph-graph = Граф
graph-sha = Ша
graph-reset-column-widths = Сброс ширины столбцов
graph-reset-columns-to-default-layout = Сброс столбцов в расположение по умолчанию
graph-reset-columns-to-compact-layout = Сбросить столбцы в компактный макет
graph-customize-this-repository = Настроить этот репозиторий
graph-smart-branch-visibility-2 = Умная видимость филиала
graph-save-current-layout = Сохранить текущую схему…
graph-use-profile-defaults = Использовать параметры профиля по умолчанию
graph-repository-graph-presets = Пресеты графа репозитория
graph-lazy-load-commits = Ленивая загрузка коммитов в графе
graph-show-commit-description-in-graph = Показать описание коммита в графе
graph-hidden-branches-tags = Скрытые ветки / Метки
graph-show = Показать { $name }
graph-show-all = Показать все
graph-column-author = Автор
graph-column-commit-date-time = ДАТА / ВРЕМЯ КОММИТА
graph-column-sha = Ша
graph-column-changes = Изменения
graph-clear-filters = Очистить фильтры
graph-edit = Правка
graph-committer-dates-through-utc = Дата запуска { $from }-{ $through } UTC
graph-committer-date-from-utc = Дата фиксации с { $from } UTC
graph-committer-date-through-utc = Дата коммитера до { $through } UTC включительно
graph-filtered-history = Фильтрованная история
graph-filtered-history-2 = Фильтрованная история · { $detail }

graph-soloing-branches =
    { $count ->
        [one] Изоляция { $count } ветки: { $names }
        [few] Изоляция { $count } веток: { $names }
        [many] Изоляция { $count } веток: { $names }
       *[other] Изоляция { $count } веток: { $names }
    }

graph-stop-soloing = Остановить одиночное
graph-first-bad-commit = Первый плохой коммит { $sha }
graph-bisect-in-progress-marked-testing = В процессе · { $count } отмечено · тестирование { $sha }
graph-reset-bisect = Завершить двоичный поиск
graph-no-commits-yet-make-the-first = Коммитов еще нет — сделайте первый справа.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Не удалось загрузить историю. Повторите попытку
graph-load-more-commits = Загрузить больше фиксаций
graph-loading-more-commits = Загрузить больше фиксаций…
graph-browse-branches-and-tags-on-this = Просмотр ответвлений и тегов в этой фиксации
graph-search-branches-and-tags-on-this = Поиск ответвлений и тегов в этой фиксации
graph-remote-branch = Удаленный филиал: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } незакоммиченное изменение в рабочем дереве по пути { $path }. Нажмите, чтобы открыть.
        [few] { $count } незакоммиченных изменения в рабочем дереве по пути { $path }. Нажмите, чтобы открыть.
        [many] { $count } незакоммиченных изменений в рабочем дереве по пути { $path }. Нажмите, чтобы открыть.
       *[other] { $count } незакоммиченных изменений в рабочем дереве по пути { $path }. Нажмите, чтобы открыть.
    }

graph-file-count =
    { $count ->
        [one] { $count } файл
        [few] { $count } файла
        [many] { $count } файлов
       *[other] { $count } файла
    }

graph-search-commits-by-message-author-or = Поиск фиксаций по сообщению, автору или sha
graph-previous-shift-enter = Предыдущий (Shift+Enter)
graph-next-enter = Далее (Enter)
graph-close-esc = Закрыть (Esc)
graph-history-filters = Фильтры истории

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] Загружено { $count } совпадение
                [few] { $count } загруженных совпадения
                [many] { $count } загруженных совпадений
               *[other] { $count } загруженных совпадений
            }
       *[all]
            { $count ->
                [one] { $count } совпадение
                [few] { $count } совпадения
                [many] { $count } совпадений
               *[other] { $count } совпадений
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } из { $count } загруженных матчей
       *[all] { $position } из { $count } матчей
    }

graph-searching-older-commits = Поиск старых фиксаций…
graph-search-older-commits = Поиск старых коммитов
graph-could-not-load-older-commits = Не удалось загрузить старые фиксации

graph-pull-request =
    { "" }
    Запрос на слияние #{ $number }

graph-tag = Тег
graph-remote-branch-2 = Удаленный филиал
graph-current-branch = Нынешний филиал
graph-local-branch = Местный филиал
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } отсутствует локально. Загрузите с обрезкой или установите новый upstream.
graph-no-upstream-branch-configured = Указанная ветка не настроена.
graph-up-to-date-with-upstream = Актуально по локальной ссылке для { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } коммит впереди локальной ссылки для { $upstream }.
        [few] { $count } коммита впереди локальной ссылки для { $upstream }.
        [many] { $count } коммитов впереди локальной ссылки для { $upstream }.
       *[other] { $count } коммитов впереди локальной ссылки для { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } коммит позади локальной ссылки для { $upstream }.
        [few] { $count } коммита позади локальной ссылки для { $upstream }.
        [many] { $count } коммитов позади локальной ссылки для { $upstream }.
       *[other] { $count } коммитов позади локальной ссылки для { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } впереди и { $behind } позади местного рефери для { $upstream }.
graph-merging-into = Объединение { $incoming } в { $current }
graph-rebasing-onto = Перенос { $incoming } на базу { $current } (rebase)
graph-merge-in-progress = Слияние в процессе
graph-rebase-in-progress = Перебазирование в процессе

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick в процессе
        [reverting] Отмена отката в процессе
        [applying-mailbox] Импорт патча в процессе
       *[other] Git операция в процессе
    }

graph-with-merge-conflicts = { $status } — обнаружены конфликты слияний
graph-abort-merge = Прервать слияние

graph-abort-operation =
    { $operation ->
        [cherry-pick] Отмена Cherry-pick
        [revert] Отмена отката
        [am] Отмена импорта патча
       *[other] Отмена перебазирования
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Продолжить Cherry-pick
        [revert] Продолжить откат
        [am] Продолжить импорт патча
       *[other] Продолжить перебазирование
    }

graph-recovery = Восстановление
graph-skip-commit = Пропустить фиксацию
graph-git-could-not-verify-the-merge = Git не смог проверить слияние. Обновите хранилище и попробуйте снова.
graph-git-could-not-verify-the-operation = Git не смог проверить операцию. Обновите хранилище и попробуйте еще раз.
graph-git-will-try-to-restore-the = Git попытается восстановить индекс и рабочее дерево до слияния. После этого просмотрите рабочие изменения, особенно если слияние началось с локальных изменений.
graph-git-will-return-the-branch-to = Git вернет ветку к своему состоянию до ребейза. Изменения, внесенные во время ребейза, могут быть потеряны. Просмотрите Рабочие изменения после этого для любого повторно примененного autostash.
graph-git-will-stop-this-operation-and = Git остановит эту операцию и попытается восстановить её исходное состояние. Разрешение конфликтов, сделанное во время операции, может быть потеряно.
graph-the-git-operation-changed-review-the = Операция Git изменилась. Перед прерыванием проверьте текущее состояние.
