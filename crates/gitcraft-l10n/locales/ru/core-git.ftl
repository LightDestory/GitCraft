core-git-the-branch-commit-or-push-destination = Изменился целевой коммит, ветка или удаленный репозиторий при проверке.
core-git-force-push-requires-a-local-branch = Force push требует локальной ветки.
core-git-the-current-branch-is-no-longer = Текущая ветка больше не доступна.
core-git-set-a-single-push-destination-for = Установите единую цель отправки для этой ветки перед принудительной отправкой.
core-git-this-push-mapping-requires-an-explicit = Эта карта push требует явного назначения перед force push.
core-git-the-push-destination-could-not-be = Цель отправки не может быть определена.
core-git-force-push-requires-a-branch-destination = Force push требует назначения ветки.
core-git-force-push-requires-one-explicitly-reviewed = Force push требует одного явно просмотренного URL push.

core-git-enter-a-name =
    { $kind ->
        [branch] Введите имя филиала.
       *[tag] Введите имя метки.
    }

core-git-unknown-git-reference-type = Неизвестный тип ссылки Git.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Введите правильное имя ответвления. Git резервирует начала тире и некоторые символы.
       *[tag] Введите правильное имя метки. Git резервирует начала тире и некоторые символы.
    }

core-git-no-local-changes-to-save = Нет локальных изменений для сохранения
core-git-there-are-no-changes-to-discard = Нет изменений для отбрасывания.
core-git-resolve-the-conflicts-in-working-changes = Разрешите конфликты в Рабочих изменениях. Stash сохранен.
core-git-pulled-successfully-but-reapplying-your-local = Загрузка была успешной, но повторное применение ваших локальных изменений вызвало конфликты.
core-git-checkout-and-restore-stashed-changes = checkout { $to } и восстановите отложенные изменения
core-git-undo-checkout = Переключиться на { $to }
core-git-create-branch = создать ветку { $name }
core-git-delete-branch = удалить ветку { $name }
core-git-undo-rename-branch = переименовать пункты { $from }-{ $to }
core-git-create-tag = создать тег { $name }
core-git-undo-reset = сбросить
core-git-delete-tag = удалить тег { $name }
core-git-discard-changes = отбросить изменения
core-git-undo-history-exceeds-the-storage-limit = История отмены превышает предел хранения.
core-git-undo-history-is-not-a-regular-file = История отмены не является обычным файлом.
core-git-invalid-undo-storage-path = Неверный путь к хранилищу отмены.
core-git-operation-branch = Ветка
core-git-operation-checkout = Переключиться
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Коммит
core-git-operation-configuration = Конфигурация
core-git-operation-fetch = Загрузить
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Просмотреть
core-git-operation-merge = Слияние
core-git-operation-other = Прочие
core-git-operation-patch = Патч
core-git-operation-pull = Получить
core-git-operation-push = Отправить
core-git-operation-rebase = Перебазирование
core-git-operation-remote = Удалённые
core-git-operation-repository-setup = Настройка репозитория
core-git-operation-revert = Отменить
core-git-operation-stage = Добавить в индекс
core-git-operation-stash = Отложить
core-git-operation-submodule = Подмодул
core-git-operation-tag = Тег
core-git-operation-undo = Отменить
core-git-operation-working-changes = Рабочие изменения
core-git-operation-worktree = Рабочее дерево
core-git-save-undo-history = Сохранить историю отмены
core-git-cancelled = Отменено
core-git-finish-or-abort-the-current-merge = Завершите или отмените текущее слияние, rebase или воспроизведение перед отложением. Состояние конфликта сохранено.
core-git-choose-how-to-handle-your-uncommitted = Выберите, как обрабатывать ваши незакоммиченные изменения перед checkout.

core-git-could-not-save-local-changes-in =
    Не удалось сохранить локальные изменения в stash.

    { $message }

core-git-could-not-verify-the-stash-git = Не удалось проверить созданный stash Git. Перед переключением проверьте stash.
core-git-your-local-changes-are-saved-in = Ваши локальные изменения сохранены в отложенном { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } больше не доступен. Обновите хранилище и попробуйте снова.
core-git-squashed-review-and-commit-the-staged = Сжать { $ref_name }; просмотреть и закоммитить файлы в индексе
core-git-merged = Слияние { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Конечный объект извлечения недоступен. Обновите хранилище и попробуйте еще раз.
core-git-already-checked-out = Уже отобрано { $target }
core-git-changes-before-checking-out = Изменения до выезда { $target }
core-git-checked-out = Проверенная { $target }

core-git-local-changes-block-this-checkout =
    Локальные изменения блокируют этот checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Этот удаленный ответвление больше недоступен. Обновите хранилище и попробуйте снова.
core-git-local-branch-does-not-track-create = Локальная ветка '{ $local }' не отслеживает '{ $remote_branch }'. Создайте локальную ветку с другим именем из выбранного удаленного коммита или явно измените ее upstream перед проверкой.
core-git-changes-before-checking-out-2 = Изменения до выезда { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Локальная ветка изменилась во время переключения. Обновите и повторите попытку.

core-git-the-local-branch-is-checked-out =
    { $error }

    Выполнено переключение на локальную ветку { $local }.

core-git-the-local-branch-changed-during-the = Локальная ветка изменилась во время быстрого прохождения вперед. Обновить и просмотреть ее текущее состояние.
core-git-checked-out-and-fast-forwarded-it = Проверенная { $local } была переведена в { $remote_branch } с помощью fast-forward.
core-git-fast-forwarded-to = { $local } - { $remote_branch } (перенесено)
core-git-undo-fast-forward = быстрое продвижение { $branch }
core-git-checked-out-2 = Проверенная { $local }
core-git-is-already-up-to-date-with = { $local } уже синхронизирована с { $remote_branch }.
core-git-is-ahead-of = { $local } опережает { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } отклонился от { $remote_branch }. Объедините или перебазируйте их.
core-git-checked-out-3 = Выехали { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } изменился во время чекаута, поэтому { $local } не был связан с ним. Снова выполните чекаут, чтобы связать.
core-git-could-not-be-linked-to = { $message } { $local } не удалось связать с { $remote_branch }.: { $detail }
core-git-linked-to = Связано { $local } с { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Выберите родительскую фиксацию для этого слияния (1-{ $count }).
core-git-cherry-picked-commit = Cherry-picked коммит
core-git-reverted-commit = Отмененный коммит
core-git-the-selected-stash-no-longer-exists = Выбранный отложенный коммит больше не существует. Обновите список отложенных и повторите попытку.
core-git-staged = В индексе
core-git-unstaged = Вне индекса
core-git-staged-all-changes = Пометить все изменения
core-git-unstaged-all-changes = Пометить все изменения
core-git-the-file-has-no-containing-folder = Файл не имеет родительской папки.
core-git-only-regular-files-inside-the-current = Могут быть удалены только обычные файлы внутри текущей рабочей директории.
core-git-this-file-is-no-longer-in = Этот файл больше не находится в рабочих изменениях. Обновить перед удалением.
core-git-could-not-delete = Не удалось удалить { $file }: { $error }
core-git-deleted-from-the-working-directory = Удалено { $file } из рабочей папки
core-git-the-working-changes-no-longer-match = Рабочие изменения больше не соответствуют этому предварительному просмотру. Перед отбрасыванием снова их просмотрите.
core-git-restored-discarded-changes = Восстановление отброшенных изменений
core-git-resolve-and-stage-every-conflicted-file = Разрешите и добавьте в индекс каждый конфликтующий файл перед коммитом. Commit All не может автоматически разрешить конфликты.
core-git-type-a-commit-summary-first = Сначала введите резюме фиксации
core-git-amend-commit = Исправить коммит
core-git-undo-commit = коммит
core-git-amended-previous-commit = Изменить предыдущий коммит
core-git-committed = Закоммичен
core-git-the-pull-request-has-an-invalid = Запрос на слияние содержит недействительный исходный коммит.
core-git-the-pull-request-changed-during-checkout = Запрос на слияние изменился во время переключения. Обновите его и повторите попытку.
core-git-checked-out-the-pull-requests-source = Просмотрен исходный коммит запроса на слияние

core-git-created-branch-but-could-not-check =
    Создан ответвление { $name }, но не удалось его извлечь.

    { $message }

core-git-created-and-checked-out = Создан и выдан { $name }
core-git-created-branch = Созданный филиал { $name }
core-git-the-local-branch-is-protected-or = Локальная ветка защищена или больше не соответствует слиянной фиксации.
core-git-deleted = Исключено { $name }
core-git-the-remote-branch-is-no-longer = Удаленная ветка больше не настроена.
core-git-the-remote-branch-name-is-invalid = Имя удаленного филиала неверно.
core-git-deleted-2 = Исключено { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Изменился источник ответвления. Обновить и попробовать еще раз.
core-git-the-branchs-upstream-configuration-has-several = У конфигурации upstream ветки есть несколько записей. Исправьте это перед удалением удаленной ветки.
core-git-the-branchs-upstream-isnt-a-remote = Upstream ветки не является удаленной веткой.
core-git-pushes-to-several-or-no-addresses = { $remote } отправляет в несколько адресов или никуда. Удалите { $remote_branch } отдельно.
core-git-could-not-check-s-default-branch = Не удалось проверить ветку по умолчанию { $remote }, поэтому ничего не было удалено: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } не сообщает ответвления по умолчанию, так что ничего не было удалено. Удалите { $remote_branch } отдельно.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } - это ветка по умолчанию удаленного компьютера. Удалите только { $name }, или измените ветку по умолчанию на сервере хостинга.
core-git-deleted-locally-could-not-delete = Удален { $name } локально. Не удалось удалить { $remote_branch }: { $message }
core-git-deleted-and = Удалено { $name } и { $remote_branch }
core-git-renamed-to = Переименовано из { $old } в { $new }
core-git-created-tag = Создан тег { $name }
core-git-deleted-tag = Удалён тег { $name }
core-git-choose-a-valid-tag-name = Выберите допустимое имя метки.
core-git-the-selected-remote-no-longer-exists = Выбранный удаленный сервер больше не существует.
core-git-local-tag-no-longer-exists = Локальный тег { $name } больше не существует.

core-git-pushed-tag =
    { $action ->
        [delete] Удален тег { $name } из { $remote }
       *[push] Отправлены метки { $name }-{ $remote }
    }

core-git-fetched-all-remotes = Получено все удаленные устройства
core-git-check-out-a-local-branch-before = Проверьте местный филиал перед тем, как вытащить.
core-git-set-an-upstream-branch-before-pulling = Установить ветку вверх по течению перед вытягиванием.
core-git-pulled-fast-forward-only = Вытянуто (только быстрое продвижение)
core-git-pulled-rebase = Получено (rebase)
core-git-pulled = Получено
core-git-pull-local-branch = pull (локальный ответвление)
core-git-review-the-branch-and-destination-again = Проверьте ветку и целевой репозиторий еще раз перед принудительным пушем.
core-git-the-branch-commit-push-destination-or = Изменился коммит, целевой репозиторий или удаленный указатель ветки после подтверждения. Проверьте пуш еще раз.
core-git-pushed-the-reviewed-commit = Отправлен просмотренный коммит
core-git-push-is-not-available-when-in = Push недоступен, когда в отделенном состоянии HEAD
core-git-this-repository-has-no-remote-to = В этом репозитории нет удаленного репозитория для отправки. Добавьте один сначала.
core-git-pushed-2 = Толкнули { $branch }
core-git-force-pushed = Толкнул силой { $name }
core-git-local-branch-no-longer-exists = Местный филиал { $branch } больше не существует.
core-git-choose-a-server-remote-for-this = Выберите удаленный сервер для этого ответвления перед тем, как нажать кнопку "Пуск".
core-git-the-branch-upstream-must-point-to = Ветка upstream должна указывать на удаленную ветку.
core-git-the-branch-no-longer-exists = Ветка больше не существует.
core-git-the-branchs-upstream-changed-during-the = Upstream ветки изменился во время fetch. Попробуйте снова.
core-git-the-branch-or-its-upstream-no = Ветка или ее upstream больше не существует.
core-git-is-up-to-date-with = { $branch } синхронизирована с { $ref_name }.
core-git-stashed-changes = Отложенные изменения
core-git-finish-or-abort-the-current-git = Завершите или отмените текущую операцию Git перед отложением куска.
core-git-stashed-the-selected-changes = Отложено выбранные изменения
core-git-popped-stash = Извлечь отложенное
core-git-applied-stash = Применить отложенное
core-git-created-from-stash = Создать { $name } из отложенного
core-git-resolve-the-unmerged-files-before-deleting = Разрешите неслитые файлы перед удалением stash.
core-git-deleted-stash = Удалить отложенное
core-git-choose-a-soft-mixed-or-hard = Выберите мягкий, смешанный или жесткий сброс.
core-git-reset-branch = Сбросить ветку
core-git-rebase-onto = Перебазировать на { $ref_name }
core-git-rebased-onto = Перебазировано на { $ref_name }
core-git-the-git-operation-changed-review-the = Операция Git изменилась. Перед прерыванием проверьте текущее состояние.
core-git-merge-aborted = Слияние прервано
core-git-unsupported-recovery-command = Неподдерживаемая команда восстановления.
core-git-git-operation-updated = Операция Git обновлена
core-git-rebase-aborted = Перебазирование отменено
core-git-rebase-paused-amend-or-split-the = Rebase приостановлен. Измените или разделите коммит, затем выберите Continue Rebase.
core-git-undo-rebase = Перебазирование
core-git-rebase-continued = Перебазирование продолжено
core-git-skipped-commit = Пропущен коммит
core-git-remote-refs-changed = Изменились удаленные ссылки
core-git-reset-the-current-bisect-before-starting = Сбросить текущий бисект перед началом нового.
core-git-no-bisect-is-in-progress = Бисэкт не выполняется.
core-git-finish-the-current-git-operation-and = Завершите текущую операцию Git и сначала зафиксируйте или отложите отслеживаемые изменения.
core-git-choose-a-commit-for-this-bisect = Выберите коммит для этого шага бисекции.
core-git-git-could-not-resolve-the-selected = Git не смог разрешить выбранную фиксацию.
core-git-choose-a-known-good-ancestor-of = Выберите известного рабочего предка для плохого коммита.
core-git-the-first-bad-commit-is-known = Первый плохой коммит известен. Сбросьте этот бисект, чтобы завершить.
core-git-unknown-bisect-action = Неизвестное действие бисекции.
core-git-bisect-reset = Сброс бисекции
core-git-bisect-updated = Обновленный бисект
core-git-repository-maintenance-completed = Обслуживание хранилища завершено
core-git-commit-graph-updated = Обновлена история коммитов
core-git-choose-a-supported-maintenance-task = Выберите поддерживаемую задачу обслуживания.
core-git-choose-an-existing-remote = Выберите существующий пульт.
core-git-this-fetch-option-is-no-longer = Этот опция fetch больше недоступна для выбранного удаленного репозитория.
core-git-fetched-repository-history = История получения хранилища
core-git-fetched = Получено { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] Обновлена { $count } ветка
                [few] Обновлено { $count } ветки
                [many] Обновлено { $count } веток
               *[other] Обновлено { $count } веток
            }
        [added]
            { $count ->
                [one] Добавлена { $count } ветка
                [few] Добавлено { $count } ветки
                [many] Добавлено { $count } веток
               *[other] Добавлено { $count } веток
            }
       *[deleted]
            { $count ->
                [one] Удалена { $count } ветка
                [few] Удалено { $count } ветки
                [many] Удалено { $count } веток
               *[other] Удалено { $count } веток
            }
    }

core-git-fetched-remote-branches-already-up-to = Загружено { $remote }: удаленные ветки уже актуальны
core-git-fetched-2 = Загружено { $remote }
core-git-remote-updated = Обновлен удаленный репозиторий
core-git-removed-remote = Удалено дистанционное управление { $name }
core-git-worktree-created-at = Создано рабочее дерево по пути { $path }
core-git-worktree-locked = Рабочее дерево заблокировано
core-git-worktree-unlocked = Рабочее дерево разблокировано
core-git-submodule-added = Добавлен подмодул
core-git-submodules-updated = Обновлены подмодули
core-git-updated-the-submodule-url = Обновлен URL подмодуля
core-git-the-submodule-has-local-work-commit = Подмодуль имеет локальную работу. Зафиксируйте, отложите или сделайте резервную копию перед удалением.
core-git-the-submodule-folder-contains-local-files = Папка submodule содержит локальные файлы. Сделайте резервную копию перед удалением.
core-git-removed-submodule = Удалён подмодуль { $path }
core-git-its-upstream-changed = { $branch } (изменен вверх по течению)

core-git-deleted-branches =
    { $count ->
        [one] Удалена { $count } ветка
        [few] Удалено { $count } ветки
        [many] Удалено { $count } веток
       *[other] Удалено { $count } веток
    }

core-git-could-not-delete-2 = Не удалось удалить: { $failed }
core-git-opening-in-the-diff-tool = Открытие { $file } в инструменте diff
core-git-opening-in-the-merge-tool = Открытие { $file } в инструменте слияния
core-git-the-branch-changed-while-recompose-was = Ветвь изменилась, когда была открыта команда Recompose. Просмотрите изменения снова.
core-git-the-staged-files-changed-while-recompose = Изменены файлы в индексе, пока был открыт Recompose. Проверьте изменения еще раз.
core-git-the-proposed-commits-no-longer-cover = Предлагаемые фиксации больше не охватывают файлы, которые нужно перекомпоновать.
core-git-partially-composed-commits = Частично скомпонованные коммиты
core-git-commit-of-completed-commits-remain-and = Коммит { $number } из { $total }: { $message }. Сохраненные коммиты остаются и могут быть отменены.
core-git-the-recomposed-tree-differs-from-the = Восстановленное дерево отличается от исходного

core-git-composed-commits =
    { $count ->
        [one] { $count } скомпонованный коммит
        [few] { $count } скомпонованных коммита
        [many] { $count } составленных коммитов
       *[other] { $count } составленных коммитов
    }

core-git-created-commits =
    { $count ->
        [one] Создан { $count } коммит
        [few] Создано { $count } коммита
        [many] Создано { $count } коммитов
       *[other] Создано { $count } коммитов
    }

core-git-stash-the-selected-rename-by-itself = Отложить выбранное переименование
core-git-discard-the-selected-rename-by-itself = Отбросить выбранное переименование само по себе.
core-git-stashed-rename-to = Отложено переименование в { $destination }
core-git-stashed-1-file = Отложено 1 файл
core-git-cannot-stash-changes-one-of-the = Невозможно отложить изменения - один из файлов не имеет изменений для отложения.

core-git-stashed-files =
    { $count ->
        [one] Отложено { $count } файл
        [few] Отложено { $count } файла
        [many] Отложено { $count } файлов
       *[other] Отложено { $count } файлов
    }

core-git-commit-or-unstage-your-staged-changes = Зафиксируйте или снимите с индекса ваших измененные файлы перед применением отложенного файла.
core-git-stash-or-commit-the-current-changes = Отложите или зафиксируйте текущие изменения в { $path } перед применением его отложенной версии.
core-git-took-from-the-stash = Взято { $path } из отложенного
core-git-that-change-could-not-be-found = Это изменение не найдено в коммите.
core-git-could-not-revert-the-hunk-has = Не удалось вернуть кусок: { $error } ({ $file } изменился после этой фиксации)
core-git-revert-hunk-in = Отменить hunk в { $file }
core-git-reverted-the-change-in-it-is = Отменено изменение в { $file }; это теперь незафиксированное изменение
core-git-the-hunk-could-not-be-reverted = Не удалось вернуть фрагмент, поскольку { $file } изменился с момента: { $error }
core-git-patch-applied = Применен патч
core-git-git-lfs-enabled-for-this-repository = Git LFS включена для этого хранилища
core-git-lfs-now-tracks = LFS теперь отслеживает { $pattern }
core-git-lfs-no-longer-tracks = LFS более не отслеживает { $pattern }
core-git-lfs-files-downloaded = Загруженные файлы LFS
core-git-download-lfs-object = Загрузить объект LFS
core-git-lfs-object-downloaded-to-the-local = Объект LFS загружен в локальный кэш
core-git-restore-lfs-file = Восстановление файла LFS
core-git-restored-the-lfs-working-file = Восстановление рабочего файла LFS
core-git-cache-cleanup-requires-a-remote-that = Очистка кэша требует удаленного устройства, которое поддерживает пакетную проверку Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Изменен кэш LFS. Перед удалением снова просмотрите очистку.
core-git-git-lfs-cache-cleaned-up = Очищена кэш Git LFS
core-git-locked = Заблокирован { $path }
core-git-unlocked = Разблокировано { $path }
core-git-added-to-gitignore = Добавлено { $pattern } в .gitignore
core-git-sparse-checkout-updated = Обновлено sparse checkout
core-git-sparse-checkout-turned-off = Sparse checkout выключен
core-git-gitflow-has-been-initialized = Gitflow инициализован

core-git-started =
    { $kind ->
        [feature] Начато создание фичи '{ $name }'
        [release] Начато создание релиза '{ $name }'
       *[hotfix] Начато создание хотфикса '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Ветка или тег изменились после проверки. Снова откройте предварительный просмотр Gitflow.

core-git-finished =
    { $kind ->
        [feature] Завершено создание фичи '{ $name }'
        [release] Завершено создание релиза '{ $name }'
       *[hotfix] Завершено создание хотфикса '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Выберите коммит на текущей ветке для исправления.
core-git-finish-the-current-git-operation-before = Завершите текущую операцию Git перед созданием фиксации исправления.
core-git-fixup-commit = коммит fixup
core-git-created-fixup-commit-from-staged-changes = Создан фикс-коммит из файлов в индексе.
core-git-the-branch-tip-or-base-changed = Ветка, вершина или база изменились после подготовки этого плана. Снова откройте планировщик и просмотрите текущую историю.
core-git-interactive-rebase = интерактивный rebase
core-git-rebase-complete = Rebase завершен
core-git-the-rebase-paused-check-conflicts-or = Rebase приостановлен. Проверьте конфликты или журнал активности Git, затем продолжите, пропустите или отмените rebase.
core-git-the-cherry-pick-target-changed-review = Изменилась цель cherry-pick. Проверьте выбранные коммиты еще раз.
core-git-interactive-cherry-pick = интерактивный cherry pick
core-git-cherry-pick-complete = Cherry pick завершен
core-git-choose-the-files-to-restore = Выберите файлы для восстановления.
core-git-none-of-these-files-exist-in = Ни один из этих файлов не существует в этой фиксации.
core-git-the-changes-were-kept-in-stashes = Изменения сохранены в Stashes. Не удалось сохранить резервную копию восстановления.: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Восстановлено { $count } файл из { $commit }
        [few] Восстановлено { $count } файла из { $commit }
        [many] Восстановлено { $count } файлов из { $commit }
       *[other] Восстановлено { $count } файлов из { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Выберите текущее или входящее содержимое конфликта.
core-git-is-no-longer-an-unresolved-file = { $path } больше не является неразрешённым файлом. Сначала обновите его изменения.
core-git-could-not-back-up = Не удалось сделать бэкап { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Не удалось восстановить { $path }: { $error }. Первоначальное содержимое сохранено на { $recovery }

core-git-took-current = Взято текущее
core-git-took-incoming = Взял входящий
core-git-marked-resolved = Отмечено как решено
core-git-marked-conflicted = Отмечено как конфликтующий
core-git-conflict-content-cannot-be-decoded = Содержимое конфликта содержит нерасшифровываемые байты. Выберите кодировку репозитория или явно преобразуйте просмотренный вывод в UTF-8.
core-git-saved-and-resolved = Сохранено и разрешено { $file }
core-git-the-branch-or-target-no-longer = Ветка или цель больше не существует. Обновите хранилище и попробуйте снова.
core-git-fast-forwarded-to-2 = { $ref_name } - { $target } (перенесено)
core-git-open-the-worktree-that-has-checked = Откройте рабочее дерево с { $ref_name }, которое было переключено до fast-forward.
core-git-cannot-be-fast-forwarded-to = { $ref_name } не может быть быстро перенаправлен на { $target }.
core-git-upstream-removed = Удалено из upstream
core-git-now-tracks = { $branch } теперь следует за { $upstream }
core-git-stash-message-updated = Обновлено сообщение отложенного
core-git-remote-added = Добавлен удаленный

core-git-undo-discard =
    { $what ->
        [lines] отбросить строки в { $file }
       *[hunk] сбросить кусок в { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Строки добавлены в индекс
               *[hunk] Кусок добавлен в индекс
            }
        [unstage]
            { $what ->
                [lines] Строки убраны из индекса
               *[hunk] Кусок убран из индекса
            }
       *[discard]
            { $what ->
                [lines] Строки отброшены
               *[hunk] Кусок отброшен
            }
    }
core-git-select-commits-to-cherry-pick = Выберите коммиты для cherry-pick.
core-git-this-selection-includes-a-merge-commit = Эта выборка включает коммит слияния. Выберите его по отдельности для выбора родительского ветки.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry-picked { $count } коммит
        [few] Cherry-picked { $count } коммита
        [many] Cherry-picked { $count } коммитов
       *[other] Cherry-picked { $count } коммитов
    }

core-git-auto-fetch-timed-out-fetch-manually = Автоматическая загрузка истекла по времени. Загрузите вручную, чтобы повторить.
core-git-auto-fetch-failed-fetch-manually-for = Автоматическая загрузка не удалась. Загрузите вручную для получения дополнительной информации.
core-git-removed-stale-worktree-registration = Удалена устаревшая регистрация worktree.
core-git-this-worktree-is-no-longer-stale = Это рабочее дерево больше не устарело, или изменилась его ссылка Git. Обновите и повторно просмотрите удаление.
core-git-worktree-removed = Worktree удален.
core-git-this-worktree-or-its-branch-changed = Изменилось это рабочее дерево или его ветка. Обновите и повторно просмотрите удаление.
core-git-the-branchs-upstream-changed-refresh-and-2 = Изменился источник ответвления. Обновить и снова просмотреть удаление.
core-git-could-not-delete-3 = { $message } Не удалось удалить { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Локально удален { $branch }. Не удалось удалить удаленную ветку.: { $detail }
core-git-deleted-4 = { $message } Исключена позиция { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Неразрешенные изменения все еще требуют внимания в Рабочих изменениях.
core-git-working-tree-is-clean = { $operation }. Рабочее дерево чистое.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Просмотрите Измененные рабочие файлы. Осталось { $staged_count } в индексе и { $unstaged_count } вне индекса.
core-git-refresh-working-changes-to-verify-what = { $operation }. Обновите Рабочие изменения, чтобы проверить, что осталось.
core-git-stash-git-saved-the-local-tracked = Stash · Git временно сохранил локальные отслеживаемые изменения.
core-git-pull-integration-stopped-on-conflicts = Pull · Интеграция остановлена из-за конфликтов.
core-git-pull-the-command-stopped-see-the = Pull · Команда остановлена. См. вывод Git ниже.
core-git-pull-the-branch-tip-stayed-the = Pull · Вершина ветки осталась прежней.
core-git-pull-updated-the-checked-out-branch = Pull · Обновлена текущая ветка.
core-git-reapply-git-hit-conflicts-and-kept = · Git обнаружил конфликты и сохранил копию в Stashes.
core-git-reapply-git-hit-conflicts-look-in = Переприменить · Git находит конфликты. Посмотрите в Stashes на сохраненную копию.
core-git-reapply-git-restored-the-local-changes = Переприменить · Git восстановил локальные изменения.
core-git-reapply-git-did-not-report-a = · Git не сообщил о завершении восстановления.
core-git-pull = Получить· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Зафиксируйте или снимите с индекса ваши изменения в индексе перед восстановлением этого переименования из Stash.
core-git-resolve-the-existing-conflicts-before-restoring = Разрешите существующие конфликты перед восстановлением другого Stash.
core-git-the-stash-list-changed-select-the = Изменился список отложенных изменений. Выберите отложенный коммит еще раз перед восстановлением.
core-git-git-could-not-restore-the-original = { $success }. Git не смог восстановить исходное состояние индексации.
core-git-cannot-discard-changes-while-is-in = Нельзя отбросить изменения, пока "{ $path }" используется. Закройте программу, используя его, и попробуйте снова.

core-git-git-saved-a-backup-in-stashes =
    Git сохранил резервную копию в Stashes до того, как очистка не удалась. Некоторые изменения, возможно, уже удалены.
    { $message }

core-git-discarded-changes-a-backup-is-available = Отмененные изменения. Резервная копия доступна в разделе Действия.
core-git-discarded-changes-the-backup-was-kept = Изменения отброшены. Резервная копия сохранена в Отложенных.
core-git-return-to-the-original-branch-and = Вернитесь в исходную ветку и фиксируйте, прежде чем отменять или повторять это действие; хранилище изменилось.
core-git-this-branch-or-its-settings-changed = Эта ветка или ее настройки изменились после Отмены; отказ от удаления.
core-git-the-deleted-branch-or-its-settings = Удаленная ветка или ее настройки были воссозданы внешне. Отказ от перезаписи.
core-git-the-renamed-branch-moved-or-no = Переименованная ветка перемещена или больше не существует.
core-git-this-branch-has-changed-since-the = Эта ветка изменилась после записанного действия; отказывается удалять свои новые фиксации.
core-git-return-to-the-created-branch-before = Вернуться к созданной ветке, прежде чем отменять её создание.
core-git-return-to-the-original-checkout-before = Вернитесь к исходному состоянию извлечения перед повторным созданием ответвления.
core-git-return-to-the-branch-and-commit = Вернуться к ветке и коммиту, где было выполнено это сброс, прежде чем отменять или повторять его.
core-git-stash-or-commit-your-changes-before = Отложите или зафиксируйте ваши изменения перед отменой или повторением hard reset.
core-git-the-working-tree-changed-after-undo = Рабочее дерево изменилось после Отмены. Отбросьте целевые файлы снова вместо повторения этого действия.
core-git-check-out-another-branch-before-undoing = Проверьте другую ветку, прежде чем отменять или повторять это быстрое продвижение.
core-git-the-branch-moved-after-this-fast = После этого ответвление переместилось вперед, отказываясь отменять или переделывать.
core-git-the-checkout-stash-is-no-longer = Отложенный коммит больше не находится в Отложенных.
core-git-could-not-find-the-checkout-stash = Не удалось найти stash checkout.: { $error }
core-git-the-working-tree-has-changes-or = В рабочем дереве есть изменения или их невозможно проверить. Отложенный коммит был сохранен.
core-git-could-not-restore-the-checkout-stash = Не удалось восстановить отложенный коммит. Он был сохранен. { $message }
core-git-restored-the-stashed-changes = Восстановлены отложенные изменения.
core-git-restored-the-stashed-changes-review-stashes = Восстановлены отложенные изменения. Просмотрите Stashes для сохраненной копии.
core-git-nothing-to-undo = Нет действий для отмены
core-git-undo-successful = Отмена Успешна: { $label }
core-git-undo-failed = Отмена Неудачна: { $message }
core-git-nothing-to-redo = Ничего не надо переделывать
core-git-redo-successful = Успешные повторы: { $label }
core-git-redo-failed = Повтор Неудачен: { $message }
core-git-cannot-safely-verify-a-non-utf = Невозможно безопасно проверить имя файла, не содержащее UTF-8, для перезапуска.
core-git-saved-tag-target-invalid = Сохраненный объект метки неверен. Метка не была изменена.
core-git-persistent-undo-unavailable = Не удалось загрузить постоянную операцию Отмена на { $path }: { $error }. Существующие файлы сохранены. Исправить хранилище и перезапустить GitCraft перед сохранением истории.
core-git-show-whitespace-changes-to-change-parts = Показать все изменения пробелов для stage, discard, stash или отмены части этого diff.
core-git-select-paths-first = Выберите хотя бы один файл.
core-git-resolution-saved-not-staged = Сохранено { $file } в рабочем дереве, но GitCraft не смог застейжить решение. Просмотрите рабочий файл и индекс. { $message }
core-git-keep-one-commit = При перезаписи всей ветки оставьте хотя бы один коммит.
core-git-empty-pick = Для этого переноса не осталось изменений, которые можно зафиксировать. Выберите «Пропустить фиксацию», чтобы перейти дальше.
core-git-revert-side = Отмена { $subject }
core-git-pick-paused = Перенос коммита приостановлен. Разрешите конфликты и продолжите или пропустите этот коммит.
core-git-stash-path-collision = Перед восстановлением отложенных изменений переместите или переименуйте { $file }. Неотслеживаемый файл из набора перезапишет существующий путь.
core-git-discard-needs-history = Чтобы создать резервную копию файлов перед отбрасыванием изменений, GitCraft нужен начальный коммит. Сначала создайте коммит.
core-git-push-reset-upstreams = Эта ветка отслеживает несколько веток. Удалите текущие настройки отслеживания, задайте одну отслеживаемую ветку и повторите отправку.
core-git-pull-upstream-gone = Отслеживаемая ветка { $upstream } отсутствует. Обновите список удалённых веток командой «Загрузить» или выберите другую ветку командой «Установить вверх по течению».
