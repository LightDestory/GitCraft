repo-base-version = Базовая версия
repo-common-ancestor = Общий предок
repo-copy-base-version = Копировать базовую версию
repo-the-base-file-is-empty = Базовый файл пуст.
repo-review-this-encoding-before-saving = Пересмотреть кодировку перед сохранением
repo-some-original-bytes-could-not-be = Некоторые исходные байт не смогли быть расшифрованы. Выберите правильную кодировку хранилища, чтобы сохранить их. Преобразование этого вывода в UTF-8 сохраняет отображаемый текст и может заменить неразшифрованные байт.
repo-convert-output-to-utf-8 = Преобразовать вывод в UTF-8
repo-saved-conflict-markers-remain-to-resolve = Сохранен { $file }; маркеры конфликтов остаются для разрешения
repo-save-this-file-as-utf-8 = Сохранить этот файл в UTF-8?
repo-the-current-encoding-cannot-preserve-all = Текущее кодирование не может сохранить все символы. Оригинальный файл не изменен. Конвертировать в UTF-8 с маркером порядка байтов?
repo-save-as-utf-8 = Сохранить как UTF-8
repo-loading-conflict = Загрузка конфликта…
repo-keep-deletion = Сохранить удаление
repo-keep-modified-file = Сохранить измененный файл
repo-take-current = Принять текущую версию ({ $branch })
repo-take-incoming = Принять входящую версию ({ $branch })
repo-keep-current = Оставить текущую
repo-keep-incoming = Оставить входящую
repo-previous-conflict = Предыдущий конфликт
repo-next-conflict = Следующий конфликт
repo-conflict-of = Конфликт { $current } из { $total }
repo-next-unresolved-file = Следующий неразрешенный файл
repo-hide-base = Скрыть базовую
repo-show-base = Показать базу
repo-inspect-the-common-ancestor-from-gits = Проверка общего предка из индекса конфликтов Git
repo-no-base-added-on-both-sides = Отсутствие основания · Добавлено с обеих сторон
repo-no-base-version = Нет базовой версии
repo-base-preview-unavailable-for-binary-conflicts = Предварительный просмотр не доступен для бинарных конфликтов

repo-files-left =
    { $count ->
        [one] { $count } файл остался
        [few] { $count } файла осталось
        [many] { $count } файлов осталось
       *[other] { $count } файлов осталось
    }

repo-deleted-in-modified-in = Удалено в { $deleted }, изменено в { $modified }.
repo-this-is-a-binary-file-so = Это двоичный файл, поэтому его строки не могут быть слиты здесь. Выберите, какую версию сохранить с помощью Принять текущую или Принять входящую.
repo-this-file-has-no-conflict-markers = Этот файл не имеет маркеров конфликтов. Выберите, какую версию сохранить, или пометьте ее как разрешенную из списка файлов.
repo-take-all = Возьмите все
repo-no-lines-on-this-side = (без строк на этой стороне)
repo-take-this-line = Возьмите эту линию
repo-conflict-markers-remain = Маркеры конфликта остаются

repo-conflicts-left =
    { $count ->
        [one] Остался { $count } конфликт
        [few] Осталось { $count } конфликта
        [many] Осталось { $count } конфликтов
       *[other] Осталось { $count } конфликтов
    }

repo-edited-by-hand = отредактировано вручную
repo-all-conflicts-decided = все конфликты урегулированы
repo-output = Вывод
repo-create-conflict-chunks = Создать фрагменты конфликта
repo-save-output = Сохранить вывод
repo-type-in-the-output-directly = Введите в выход непосредственно
repo-auto-resolve-with-ai = Автоматическое разрешение с помощью ИИ
repo-resolving = Разрешение…
repo-ask-the-ai-preferences-ai-to = Попросить ИИ ({ core-ai-settings }) объединить обе стороны; проверить результат перед сохранением

repo-ai-confidence =
    { $confidence ->
        [high] Высокая уверенность
        [medium] Средняя уверенность
       *[low] Низкая уверенность
    }

repo-the-conflict-or-your-output-changed = Конфликт или ваш выход изменились. Устаревшее предложение AI не было применено.
repo-the-output-was-being-saved-so = Вывод сохранялся, поэтому предложение ИИ не применялось. Спросите снова, когда сохранение завершится.
repo-the-update-is-installing-so-the-ai = GitCraft устанавливает обновление, поэтому предложение ИИ не было применено.
repo-ai-suggestion-is-in-the-output = Предложение AI в Выводе - просмотрите его, затем Сохранить Вывод
repo-file-history = История файлов
repo-close-esc = Закрыть (Esc)
repo-apply-gits-blame-ignore-lists-including = Применять списки игнорирования вины Git, включая .git-blame-ignore-revs, когда они присутствуют
repo-ignore-revisions = Игнорировать ревизии
repo-blame = Blame
repo-history = История
repo-could-not-load-file-history = Не удалось загрузить историю файлов: { $error }
repo-retry = Повторить
repo-loading-history = Загрузка истории…
repo-no-commits-touch-this-file = Никакие фиксации не касаются этого файла.
repo-working-folder-current = Рабочая папка (current)
repo-copied-from = Скопировано из
repo-renamed-from = Переименовано из
repo-path-then = Путь затем: { $path }
repo-double-click-to-view-on-the = Двойной щелчок для просмотра на графике

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Двойной щелчок для просмотра на графике

repo-load-older-history = Загрузить более старую историю
repo-loading-older-history = Загрузить более старую историю…
repo-retry-older-history = Повторить более старую историю
repo-view-on-graph = Просмотр на графе
repo-loading-blame = Загрузка blame…
repo-loading-file-history = Загрузить историю файлов…
repo-select-a-revision-from-this-files = Выберите ревизию из загруженной истории этого файла для просмотра его blame.
repo-this-commit-is-outside-the-loaded = Эта фиксация находится вне загруженного графика или его текущих фильтров. История файлов все еще открыта.
repo-loading = Загрузка…
repo-this-file-exceeds-the-preview-limit = Этот файл превышает предел предварительного просмотра. Откройте его во внешнем редакторе для проверки.
repo-binary-file = Двоичный файл

repo-blame-line-count =
    { $count ->
        [one] { $count } линия
        [few] { $count } линии
        [many] { $count } линий
       *[other] { $count } линий
    }

repo-copy-file-text = Копировать текст файла
repo-you = Ты
repo-blame-uncommitted = Незакоммичено

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Нажмите, чтобы посмотреть на графике

repo-not-committed-yet = Еще не приняты
repo-blame-revision-actions = Действия blame ревизии
repo-view-previous-revision = Просмотр предыдущей ревизии
repo-no-previous-revision = Предыдущих пересмотров не было
repo-view-originating-commit = Просмотр исходного коммита
repo-copy-commit-sha = Копирование SHA фиксации
repo-detached = Отсоединенный { $sha }
repo-no-remote = Нет удаленного
repo-last-fetch-failed = Последняя загрузка не удалась
repo-auto-fetch-off = Автоматическая загрузка выключена
repo-fetch-pending = Ожидает загрузки
repo-fetch-overdue = Загрузка просрочена
repo-fetched-recently = Загружено недавно
repo-local-work = Местная работа
repo-reviews = Обзоры
repo-open-a-repository-to-see-its = Откройте репозиторий, чтобы увидеть его рабочие изменения, рабочие деревья и статус fetch.
repo-open-a-repository = Открыть хранилище
repo-filter-repositories-or-branches = Фильтрация хранилищ или ответвлений
repo-no-open-repositories-match-this-filter = Ни одно открытое хранилище не соответствует этому фильтру.
repo-open-a-git-repository = Открыть хранилище Git
repo-merge-in-progress = Слияние в процессе
repo-rebase-in-progress = Перебазирование в процессе
repo-cherry-pick-in-progress = Cherry-pick в процессе
repo-revert-in-progress = Выполняется отмена коммита (revert)
repo-git-operation-in-progress = Операция Git в процессе
repo-repository-unavailable = Хранилище недоступно
repo-repository-unavailable-showing-last-known-detail = Хранилище недоступно. Показаны последние известные детали.
repo-working-tree-clean = Рабочее дерево чисто
repo-staged-and-unstaged = В индексе { $staged } · Вне индекса { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } связанное рабочее дерево
        [few] { $count } связанных рабочих дерева
        [many] { $count } связанных рабочих дерева
       *[other] { $count } связанных рабочих дерева
    }

repo-last-successful-fetch = Последняя успешная загрузка { $time }
repo-repository-details-pending = Подробности хранилища ожидают
repo-open-working-changes = Открыть рабочие изменения
repo-open-working-changes-for = Открытые рабочие изменения для { $repository }
repo-there-are-no-commits-to-rebase = Нет коммитов для ребейза
repo-some-selected-commits-are-no-longer = Некоторые выбранные коммиты больше не в графе. Выберите их снова.
repo-cherry-pick-a-merge-commit-individually = Выбрать коммит слияния с помощью cherry-pick для выбора родителя для сравнения.
repo-no-commits-to-review = Нет коммитов для просмотра
repo-and-more = И { $count } еще.

repo-merge-commits-excluded =
    Для коммитов слияния требуется отдельный cherry-pick для выбора родителя. Проверить другие выбранные коммиты?

    Исключено из плана
    { $names }

repo-review-commits =
    { $count ->
        [one] Просмотреть { $count } Коммит
        [few] Просмотреть { $count } Коммита
        [many] Просмотреть { $count } Коммитов
       *[other] Просмотреть { $count } Коммитов
    }

repo-review-selected-commits = Просмотр выбранных фиксаций

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Переименование изменяет ID этой фиксации. Перед сохранением просмотрите сообщение. Вы можете отменить это действие с помощью команды Отменить.
        [one] Переименование изменяет ID этой фиксации и ID { $newer } более новой фиксации. Просмотрите сообщение перед сохранением. Вы можете отменить это с помощью Отменить.
        [few] Переименование изменяет ID этой фиксации и ID { $newer } более новых фиксаций. Просмотрите сообщение перед сохранением. Вы можете отменить это с помощью команды Отменить.
        [many] Переименование изменяет ID этой фиксации и ID { $newer } более новых фиксаций. Просмотрите сообщение перед сохранением. Вы можете отменить это с помощью Отменить.
       *[other] Переименование изменяет ID этой фиксации и ID { $newer } более новых фиксаций. Просмотрите сообщение перед сохранением. Вы можете отменить это с помощью Отменить.
    }

repo-commit-message-first-line-is-the = Сообщение коммита (первая строка — сводка)
repo-rename-commit = Переименование фиксации

repo-drop-commits-confirm =
    { $count ->
        [one] Вы уверены, что хотите удалить { $count } коммит?
        [few] Вы уверены, что хотите удалить { $count } коммита?
        [many] Вы уверены, что хотите удалить { $count } коммитов?
       *[other] Вы уверены, что хотите удалить { $count } коммитов?
    }

repo-pick-commits-next-to-each-other = Выбрать соседние коммиты на просматриваемой ветке для слияния (squash).
repo-pick-commits-next-to-each-other-2 = Выбрать соседние коммиты для слияния (squash).
repo-there-is-no-older-commit-to = Нет более старого коммита для слияния.
repo-pick = Выбрать
repo-reword = Перефразировать
repo-squash = Сквош
repo-fixup = Исправить
repo-edit = Правка
repo-drop = Исключить коммит
repo-interactive-cherry-pick = Интерактивный Cherry Pick
repo-interactive-rebase = Интерактивный Rebase

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry Pick { $count } коммита на { $onto }
        [few] Cherry Pick { $count } коммитов на { $onto }
        [many] Cherry Pick { $count } коммитов на { $onto }
       *[other] Cherry Pick { $count } коммитов на { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Ребейз { $count } коммита на { $onto }
        [few] Ребейз { $count } коммитов на { $onto }
        [many] Ребейз { $count } коммитов на { $onto }
       *[other] Перебазировать { $count } коммитов на { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Перебазирование { $count } коммита на начало истории
        [few] Перебазирование { $count } коммитов на начало истории
        [many] Перебазирование { $count } коммитов на начало истории
       *[other] Перебазирование { $count } коммитов на начало истории
    }

repo-cancel-esc = Отмена (Esc)
repo-newest-at-the-top-drag-rows = Новые вверху. Перетащите строки или используйте Ctrl+↑ ↓ для изменения порядка. Squash объединяет сообщения, Fixup сохраняет предыдущее сообщение, а Edit останавливает изменения.
repo-skip-checks-that-git-allows-rewording = Пропустить проверки, которые Git разрешает обходить при изменении сообщения коммита
repo-move-down-ctrl = Сдвиг вниз (Ctrl+↓)
repo-move-up-ctrl = Сдвиг вверх (Ctrl+↑)
repo-finish-editing-the-message-first = Сначала закончить редактирование сообщения
repo-run-after-this-commit = Выполнить после этой фиксации
repo-optional-shell-command = Необязательная команда оболочки
repo-run = Бег { $command }
repo-update-message = Сообщение об обновлении
repo-cancel = Отмена
repo-start-cherry-pick = Начать Cherry Pick
repo-start-rebase = Начать перебазирование
repo-cancel-cherry-pick = Отменить Cherry Pick
repo-cancel-rebase = Отменить перебазирование
repo-reset = Сброс
repo-autosquash = Автоскваш

repo-commits-kept =
    { $total ->
        [one] Сохранено { $kept } из { $total } коммита
        [few] Сохранено { $kept } из { $total } коммитов
        [many] Сохранено { $kept } из { $total } коммитов
       *[other] Сохранено { $kept } из { $total } коммитов
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } из { $total } коммита сохранено · первый коммит будет выбран, так как у него нет более раннего коммита для объединения
        [few] { $kept } из { $total } коммитов сохранено · первый коммит будет выбран, так как у него нет более раннего коммита для объединения
        [many] { $kept } из { $total } коммитов сохранено · первый коммит будет выбран, так как у него нет более раннего коммита для объединения
       *[other] { $kept } из { $total } коммитов сохранено · первый коммит будет выбран, так как у него нет более раннего коммита для объединения
    }

repo-failed-at = { $name } не удалось на { $time }.
repo-last-succeeded-at = { $name } последний раз преуспел в { $time }.
repo-fetch = Загрузить { $remote }
repo-fetch-all = Загрузить всё
repo-no-matching-fetch-recorded-in-this = В этой сессии GitCraft не было зарегистрировано совпадений fetch.
repo-create-branch = Создать ветку
repo-rename-branch = Переименовать ветку
repo-delete-branch = Исключить ветвь
repo-checkout = Переключиться
repo-set-upstream = Установить upstream
repo-fetch-2 = Загрузить
repo-pull = Получить
repo-push = Отправить
repo-merge = Слияние
repo-abort-merge = Прервать слияние
repo-rebase = Перебазирование
repo-commit = Коммит
repo-pop-stash = Stash pop
repo-apply-stash = Применить отложенный
repo-create-branch-from-stash = Создать ветку из stash
repo-discard-changes = Отбросить изменения
repo-delete-file = Удалить файл
repo-download-lfs-object = Загрузить объект LFS
repo-restore-lfs-working-file = Восстановление рабочего файла LFS
repo-update-submodule-url = Обновить URL подмодуля
repo-git-operation = Операция Git
repo-staging = Индексирование…
repo-staging-all-changes = Индексировать все изменения…
repo-unstaging = Отменить индексирование…
repo-unstaging-all-changes = Отменить индексирование всех изменений…
repo-updating = Обновление…
repo-fetching = Загрузка…
repo-fetching-history = Загрузка истории…
repo-pulling = Пулинг…
repo-pushing = Толкает…
repo-pushing-tag = Отправить тег…
repo-deleting-remote-tag = Удалить удаленный тег…
repo-committing = Коммитить…
repo-checking-out = Проверка…
repo-checking-out-remote-branch = Вывод из удаленного филиала…
repo-merging = Слияние…
repo-rebasing = Ребазинг…
repo-downloading-lfs-object = Загрузить объект LFS…
repo-restoring-lfs-working-file = Восстановление рабочего файла LFS…
repo-stashing = Отложить…
repo-working = Работа…
repo-the-repository-read-stopped-unexpectedly = Чтение хранилища неожиданно остановлено.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft перестал получать события изменения файлов от системы, поэтому изменения, сделанные вне системы, могут не появляться до обновления: { $error }
repo-changes-made-outside-gitcraft-wont-show = Изменения, сделанные вне GitCraft, не будут отображаться до обновления: { $error }
repo-the-repository-is-no-longer-open = Репозиторий больше не открыт.
repo-choose-what-to-do-with-your = Выберите, что делать с вашими нефиксированными изменениями перед извлечение { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Применить изменения: перенести совместимые правки и оставить файлы в индексе в индексе.

repo-checkout-stash-and-commit =
    { "" }

    Stash: сохранить изменения в индексе, вне индекса и неотслеживаемые изменения в именованном stash.

    Сначала коммит: оставайтесь на текущей ветке и откройте панель коммитов.

repo-checkout-discard-details =
    { "" }

    Отбросить: удалить незакоммиченные изменения после подтверждения.

repo-local-changes-block-checkout = Локальные изменения блока извлечения
repo-switch-with-uncommitted-changes = Переключаться с нефиксированными изменениями?
repo-bring-changes = Принести изменения
repo-stash-and-continue = Отложить и продолжить
repo-stash-and-switch = Отложить и переключиться
repo-commit-first = Коммитить первым
repo-discard-and-switch = Отбросить и переключить
repo-discard-changes-and-switch = Отбросить изменения и переключиться?
repo-staged-unstaged-and-untracked-changes-will = Изменения в индексе, вне индекса и неотслеживаемые изменения будут отброшены перед переключением на { $target }. GitCraft сохраняет резервную копию для восстановления.
repo-pull-integrates-changes-from-your-configured = { " " }Pull интегрирует изменения из настроенного upstream и может попросить вас сначала отложить локальные правки.

repo-the-remote-branch-has-commits-you =
    Удаленная ветка содержит коммиты, которых у вас нет. Загрузить { $remote } для просмотра последних ссылок.{ $pull }

    Force Push отправляет { $branch } в { $remote }/{ $destination }, заменяя просмотренный удаленный пик. Git отклоняет обновление, если удаленные изменения произошли снова.

repo-push-rejected = Отправка отклонена
repo-fetch-remote = Загрузить удаленный
repo-force-push = Принудительная отправка
repo-no-remote-to-push-to = Нет удаленного для пуша
repo-this-repository-has-no-remote-to = В этом репозитории нет удаленного репозитория для отправки. Хотите добавить его? Подключите существующий URL или создайте репозиторий на связанном аккаунте хостинга.
repo-add-remote = Добавить удалённый репозиторий
repo-update-push-destination = Обновление назначения push
repo-the-remote-or-push-destination-needs = Удаленный репозиторий или целевой репозиторий требует повторной проверки. Загрузите удаленные репозитории, проверьте целевой репозиторий и его последние коммиты, затем повторите Push для проверки нового состояния. Pull может помочь вам временно отложить локальные изменения, если они блокируют интеграцию.
repo-fetch-remotes = Загрузить удаленные
repo-remote-rejected-the-push = Удаленный отклонил пуш

repo-review-the-servers-reason-and-use =
    Просмотрите причину сервера и используйте разрешенное место назначения или решите указанное требование, прежде чем повторить попытку.

    { $details }

repo-open-terminal = Открыть терминал
repo-local-changes-block-the-pull = Локальные изменения блокируют pull
repo-stash-and-pull = Отложить и получить
repo-ssh-found-a-different-key-than = SSH нашел другой ключ, чем тот, который сохранен для этого хоста. Попросите администратора сервера подтвердить новый отпечаток. После проверки обновите запись хоста в вашем файле known_hosts SSH и повторите команду Git.
repo-ssh-could-not-verify-the-servers = SSH не смог проверить личность сервера. Проверьте ожидаемый отпечаток у администратора вашего хоста или сервера. Повторите команду Git в терминале и примите ключ только в том случае, если отображенный отпечаток соответствует ключу.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Отпечаток, сообщенный SSH: { $fingerprint }

repo-ssh-host-key-changed = Изменение ключа SSH-узла
repo-ssh-host-key-needs-verification = SSH ключ хоста нуждается в проверке

repo-working-in-repositories =
    { $count ->
        [one] Работа в { $count } хранилище…
        [few] Работа в { $count } хранилищах…
        [many] Работа в { $count } хранилищах…
       *[other] Работа в { $count } хранилищах…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Удалено { $count } .orig файл резервной копии
        [few] Удалены { $count } .orig резервные файлы
        [many] Удалено { $count } .orig файлов резервных копий
       *[other] Удалено { $count } .orig файлов резервных копий
    }

repo-squash-merge-into = Скуош объединить { $branch } в { $into }
repo-all = Все
repo-changes = Изменения
repo-behind = Отставание
repo-missing = Пропавшие без вести
repo-workspace = Рабочее пространство
repo-add-from-hosting-services = Добавить из хостинг-сервисов
repo-close = Закрыть
repo-search-repositories = Поиск репозиториев
repo-clone-with = Клонировать с
repo-for-newly-added-repositories = для вновь добавленных хранилищ
repo-no-hosting-account-is-connected-connect = Подключение к учетной записи хостинга отсутствует. Подключите GitHub, GitLab, Bitbucket или Azure DevOps в настройках, чтобы увидеть список его хранилищ.
repo-loading-repositories = Загрузка репозиториев…
repo-no-repositories = Отсутствие хранилищ.
repo-private = Частные

repo-add-count-repositories =
    { $count ->
        [one] Добавить { $count } хранилище
        [few] Добавить { $count } хранилища
        [many] Добавить { $count } хранилищ
       *[other] Добавить { $count } хранилищ
    }

repo-clone-after-adding = Клонировать после добавления
repo-open-integrations = Открытые интеграции
repo-select-at-least-one-repository = Выберите хотя бы одно хранилище

repo-added-repositories-to-workspace =
    { $count ->
        [one] Добавлено { $count } хранилище в рабочее пространство
        [few] Добавлено { $count } хранилища в рабочее пространство
        [many] Добавлено { $count } хранилищ в рабочее пространство
       *[other] Добавлено { $count } хранилищ в рабочее пространство
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] { $count } репозиторий уже в рабочем пространстве
        [few] { $count } репозитория уже в рабочем пространстве
        [many] { $count } репозиториев уже в рабочем пространстве
       *[other] { $count } репозиториев уже в рабочем пространстве
    }

repo-choose-where-to-clone-the-new = Выберите, куда клонировать новые репозитории
repo-this-workspace-no-longer-exists = Это рабочее пространство больше не существует.
repo-change-workspace-colour = Изменить цвет рабочей области
repo-workspace-colour = Цвет рабочего пространства
repo-colour = Цвет { $number }
repo-export = Экспорт
repo-save-this-workspace-as-a-file = Сохраните это рабочее пространство в файл для обмена или резервного копирования
repo-add-a-folder-a-remote-url = Добавьте папку, удаленный URL или размещенный репозиторий
repo-add-repositories = Добавить репозитории

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } конфликт
                [few] { $count } конфликта
                [many] { $count } конфликтов
               *[other] { $count } конфликтов
            }
        [changes] { $count } с изменениями
        [behind] { $count } отстают
       *[missing] { $count } отсутствуют
    }

repo-read-branch-and-working-copy-status = Снова прочитать статус ответвления и рабочей копии
repo-refresh = Обновить
repo-fetch-every-cloned-repository = Загрузить каждый клонированный репозиторий
repo-pull-all = Вытянуть все
repo-pull-every-cloned-repository = Получить каждый клонированный репозиторий
repo-open-all = Открыть все
repo-open-every-cloned-repository-in-tabs = Открывать каждое клонированное хранилище во вкладках
repo-clone-missing = Клонировать отсутствующие
repo-clone-the-missing-repositories-that-have = Клонируйте недостающие репозитории, у которых сохранен удаленный репозиторий
repo-this-workspace-has-no-repositories-yet = В этой рабочей области еще нет хранилищ. Добавьте папку или удаленный URL.
repo-no-repositories-to-show = Нет хранилищ для отображения.
repo-no-repositories-match-this-search-or = Поиск или фильтр не нашел репозиториев.
repo-choose-where-to-clone-the-missing = Выберите, куда клонировать недостающие репозитории
repo-removed-the-repository-from-the-workspace = Удален репозиторий из рабочего пространства
repo-choose-where-to-clone-the-repository = Выберите, куда клонировать репозиторий
repo-choose-the-repository-folder = Выберите папку хранилища
repo-export-workspace = Экспорт рабочего пространства
repo-gitcraft-workspace = Рабочее пространство GitCraft
repo-could-not-write-the-workspace = Не удалось записать рабочую область: { $error }
repo-exported-the-workspace-to = Экспорт рабочего пространства в { $file }
repo-choose-a-gitcraft-workspace-file = Выберите файл рабочей области GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Импортировано { $count } хранилище в { $name }
        [few] Импорт { $count } хранилищ в { $name }
        [many] Импорт { $count } хранилищ в { $name }
       *[other] Импорт { $count } хранилищ в { $name }
    }

repo-remote-url = Удаленный URL
repo-local-folder = Локальная папка
repo-add-a-local-folder-a-remote = Добавьте локальную папку, удаленный URL для клонирования позже или хранилища, уже открытые в GitCraft.
repo-browse-hosted-repositories = Просмотр хостованных хранилищ…
repo-add = Добавить
repo-enter-a-repository-url-or-path = Введите URL хранилища или путь, без параметров команды
repo-is-not-a-git-repository = { $folder } не является хранилищем Git
repo-choose-a-folder-enter-a-remote = Выберите папку, введите удаленное или выберите хранилище
repo-choose-a-repository-to-add = Выберите хранилище для добавления
repo-no-missing-repository-has-a-saved = У репозитория, у которого нет сохраненного удаленного репозитория, отсутствует связь. Используйте Locate… для привязки существующей папки.
repo-every-repository-in-this-workspace-is = Каждый репозиторий в этой рабочей области уже находится на этом компьютере

repo-cloning-repositories =
    { $count ->
        [one] Клонирование хранилища { $count }…
        [few] Клонирование { $count } хранилищ…
        [many] Клонирование { $count } хранилищ…
       *[other] Клонирование { $count } хранилищ…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Клонировано { $count } из { $total } хранилищ, но рабочее пространство изменилось. Клоны: { $locations }
        [few] Клонировано { $count } из { $total } хранилищ, но рабочее пространство изменилось. Клоны: { $locations }
        [many] Клонировано { $count } из { $total } хранилищ, но рабочее пространство изменилось. Клоны: { $locations }
       *[other] Клонировано { $count } из { $total } хранилищ, но рабочее пространство изменилось. Клоны: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Клонировано { $count } из { $total } хранилища
        [few] Клонировано { $count } из { $total } хранилищ
        [many] Клонировано { $count } из { $total } хранилищ
       *[other] Клонировано { $count } из { $total } хранилищ
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Клонировано { $count } из { $total } хранилища. { $errors }
        [few] Клонировано { $count } из { $total } хранилищ. { $errors }
        [many] Клонировано { $count } из { $total } хранилищ. { $errors }
       *[other] Клонировано { $count } из { $total } хранилищ. { $errors }
    }

repo-has-a-different-origin = { $folder } имеет иное происхождение ({ $remote })
repo-linked = Связанный { $name }
repo-not-cloned = Не клонировано
repo-folder-not-found = Папка не найдена
repo-checking = Проверка…

repo-double-click-to-open =
    { $remote }
    { $path }
    Двойной щелчок для открытия

repo-double-click-to-open-2 =
    { $subtitle }
    Двойной щелчок для открытия

repo-open-repository = Открыть репозиторий
repo-fetch-repository = Загрузить репозиторий
repo-pull-repository = Получить репозиторий
repo-open-in-file-manager = Открыть в файловом менеджере
repo-remove-from-workspace = Удалить из рабочего пространства
repo-clone-this-repository = Клонировать этот репозиторий
repo-clone = Клонировать
repo-use-a-folder-that-already-has = Использовать папку, в которой уже есть это хранилище
repo-locate = Локате…
repo-unavailable = Недоступно
repo-conflicts = Конфликты
repo-clean = Чисто
repo-undo-pick = Отменить разрешение
repo-redo-pick = Повторить разрешение
repo-next-unpicked = Следующий неразрешенный блок
repo-search-output = Найти в выводе
repo-confirm-output-link = Открыть эту ссылку из вывода конфликта в браузере?
