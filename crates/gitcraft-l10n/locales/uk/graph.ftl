graph-filter-branches-and-tags = Фільтрувати гілки та теги
graph-no-matching-branches-or-tags = Не знайдено відповідних гілок або тегів.
graph-check-out = Перемкнутися
graph-check-out-detached = Перейти в режим відокремленого HEAD
graph-check-out-2 = Перейти до { $name }
graph-preset-name = Ім'я пресету
graph-save-graph-preset = Зберегти пресет графа
graph-save-preset = Зберегти пресет
graph-a-graph-preset-already-uses-that = Налаштування графіка вже використовує цю назву.
graph-the-checked-out-commit-is-outside = Переглянутий коміт знаходиться поза завантаженою історією.
graph-go-to-checked-out-commit = Перейти до виділеного коміту

graph-column-width =
    { $column ->
        [refs] Ширина стовпця Гілка / Тег
        [graph] Ширина стовпця графа
        [message] Ширина стовпця Опис коміту
        [author] Ширина стовпця автора
        [date] Ширина стовпця Дата / Час коміту
        [sha] Ширина стовпця Sha
       *[changes] Ширина стовпця змін
    }

graph-drag-or-use-the-left-and = Перетягніть або використовуйте стрілки Вліво та Вправо, щоб змінити розмір. Двічі клацніть або натисніть Delete, щоб скинути.
graph-column-branch-tag = Гілка / мітка
graph-go-to-the-pinned-branch = Перейти до закріпленої гілки
graph-column-commit-message = Повідомлення коміту
graph-column-settings = Параметри стовпчика
graph-columns = Стовпчики
graph-author = Автор
graph-branch-tag = Гілка / Мітка
graph-changes = Зміни
graph-commit-date-time = Дата / Час коміту
graph-commit-description = Опис коміту
graph-graph = Графік
graph-sha = Ша
graph-reset-column-widths = Скинути ширину стовпчиків
graph-reset-columns-to-default-layout = Скинути стовпчики до типового розкладу
graph-reset-columns-to-compact-layout = Скидання стовпців у компактний макет
graph-customize-this-repository = Налаштувати цей репозиторій
graph-smart-branch-visibility-2 = Видимий розумний гілку
graph-save-current-layout = Зберегти поточну компоновку…
graph-use-profile-defaults = Використовувати типові профілі
graph-repository-graph-presets = Пресети графа репозиторію
graph-lazy-load-commits = Повільне завантаження комітів у графіку
graph-show-commit-description-in-graph = Показати опис коміту в графіку
graph-hidden-branches-tags = Приховані гілки / Теги
graph-show = Показати { $name }
graph-show-all = Показати всі
graph-column-author = Автор
graph-column-commit-date-time = ДАТА / ЧАС КОМІТУ
graph-column-sha = Ша
graph-column-changes = Зміни
graph-clear-filters = Спорожнити фільтри
graph-edit = Редагування
graph-committer-dates-through-utc = Дата заповнення: { $from }— { $through } UTC
graph-committer-date-from-utc = Дата перенесення з { $from } UTC
graph-committer-date-through-utc = Дата перенесення до { $through } UTC
graph-filtered-history = Фільтрована історія
graph-filtered-history-2 = Фільтрована історія· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Ізоляція { $count } гілки: { $names }
        [few] Ізоляція { $count } гілок: { $names }
        [many] Ізоляція { $count } гілок: { $names }
       *[other] Ізоляція { $count } гілок: { $names }
    }

graph-stop-soloing = Зупинити солоінг
graph-first-bad-commit = Перший поганий коміт { $sha }
graph-bisect-in-progress-marked-testing = Триває бісекція · { $count } позначено · тестування { $sha }
graph-reset-bisect = Завершити двійковий пошук
graph-no-commits-yet-make-the-first = Комітів ще немає — зробіть перший праворуч.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Не вдалося завантажити історію. Спробуйте знову
graph-load-more-commits = Завантажити більше комітів
graph-loading-more-commits = Завантаження більше комітів…
graph-browse-branches-and-tags-on-this = Переглянути гілки та теги на цьому коміті
graph-search-branches-and-tags-on-this = Пошук гілок та тегів на цьому коміті
graph-remote-branch = Віддалена гілка: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } незафіксована зміна в робочому дереві за шляхом { $path }. Клацніть, щоб відкрити.
        [few] { $count } незафіксовані зміни в робочому дереві за шляхом { $path }. Клацніть, щоб відкрити.
        [many] { $count } незафіксованих змін у робочому дереві за шляхом { $path }. Клацніть, щоб відкрити.
       *[other] { $count } незафіксованих змін у робочому дереві за шляхом { $path }. Клацніть, щоб відкрити.
    }

graph-file-count =
    { $count ->
        [one] { $count } файл
        [few] { $count } файли
        [many] { $count } файлів
       *[other] { $count } файла
    }

graph-search-commits-by-message-author-or = Пошук комітів за повідомленням, автором або sha
graph-previous-shift-enter = Попередній (Shift+Enter)
graph-next-enter = Наступний (Enter)
graph-close-esc = Закрити (Esc)
graph-history-filters = Фільтри історії

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } завантажена збіг
                [few] { $count } завантажені збіги
                [many] { $count } завантажених збігів
               *[other] { $count } завантажених збігів
            }
       *[all]
            { $count ->
                [one] { $count } збіг
                [few] { $count } збіги
                [many] { $count } збігів
               *[other] { $count } збігів
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } з { $count } завантажених збігів
       *[all] { $position } з { $count } збігів
    }

graph-searching-older-commits = Пошук старих комітів…
graph-search-older-commits = Пошук старих комітів
graph-could-not-load-older-commits = Не вдалося завантажити старі коміти

graph-pull-request =
    { "" }
    Запит на злиття #{ $number }

graph-tag = Тег
graph-remote-branch-2 = Віддалена гілка
graph-current-branch = Поточна гілка
graph-local-branch = Локальна гілка
graph-upstream-is-missing-locally-fetch-with = Upstream { $upstream } відсутній локально. Завантажте з обрізанням або встановіть новий upstream.
graph-no-upstream-branch-configured = Не налаштовано гілки вихідного коду.
graph-up-to-date-with-upstream = Оновлено до локальної посилання для { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } коміт попереду локального посилання для { $upstream }.
        [few] { $count } коміти попереду локального посилання для { $upstream }.
        [many] { $count } комітів попереду локального посилання для { $upstream }.
       *[other] { $count } комітів попереду локального посилання для { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } коміт позаду локального посилання для { $upstream }.
        [few] { $count } коміти позаду локального посилання для { $upstream }.
        [many] { $count } комітів позаду локального посилання для { $upstream }.
       *[other] { $count } комітів позаду локального посилання для { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } впереді і { $behind } позаду місцевого референса для { $upstream }.
graph-merging-into = Об' єднання { $incoming } в { $current }
graph-rebasing-onto = Перенесення { $incoming } на { $current }
graph-merge-in-progress = Злиття в процесі
graph-rebase-in-progress = Ребейз у процесі

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick у процесі
        [reverting] Revert у процесі
        [applying-mailbox] Імпорт патча у процесі
       *[other] Git операція в процесі
    }

graph-with-merge-conflicts = { $status } — виявлено конфлікти об’ єднання
graph-abort-merge = Скасувати Злиття

graph-abort-operation =
    { $operation ->
        [cherry-pick] Скасувати Cherry-pick
        [revert] Скасувати Revert
        [am] Скасувати Імпорт патча
       *[other] Скасувати Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Продовжити Cherry-pick
        [revert] Продовжити Revert
        [am] Продовжити Імпорт патча
       *[other] Продовжити Rebase
    }

graph-recovery = Відновлення
graph-skip-commit = Пропустити Коміт
graph-git-could-not-verify-the-merge = Git не вдалося перевірити об’ єднання. Перезавантажте сховище і спробуйте знову.
graph-git-could-not-verify-the-operation = Git не вдалося перевірити дію. Будь ласка, оновіть сховище і спробуйте знову.
graph-git-will-try-to-restore-the = Git спробує відновити індекс та робоче дерево до злиття. Перегляньте Зміни в робочому просторі після цього, особливо якщо злиття розпочалося з локальних редагувань.
graph-git-will-return-the-branch-to = Git поверне гілку до свого стану перед rebase. Зміни, внесені під час rebase, можуть бути втрачені. Перегляньте Робочі зміни після цього для будь-якого застосованого autostash.
graph-git-will-stop-this-operation-and = Git зупинить цю дію і спробує відновити її початковий стан. Розв’ язання конфліктів, виконане під час дії, може бути втрачено.
graph-the-git-operation-changed-review-the = Дія Git змінилася. Перегляньте поточний стан перед тим, як скасувати.
