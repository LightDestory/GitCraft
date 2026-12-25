# Spanish. A message missing here shows in English. See docs/TRANSLATING.md.

graph-filter-branches-and-tags = Filtrar ramas y etiquetas
graph-no-matching-branches-or-tags = No hay ramas ni etiquetas que coincidan.
graph-check-out = Cambiar a
graph-check-out-detached = Checkout separado
graph-check-out-2 = Cambiar a { $name }
graph-preset-name = Nombre del ajuste predefinido
graph-save-graph-preset = Guardar ajuste predefinido del gráfico
graph-save-preset = Guardar ajuste predefinido
graph-a-graph-preset-already-uses-that = Ya hay un ajuste predefinido del gráfico con ese nombre.
graph-the-checked-out-commit-is-outside = El commit actual está fuera del historial cargado.
graph-go-to-checked-out-commit = Ir al commit actual
graph-column-width =
    { $column ->
        [refs] Ancho de la columna Rama / Etiqueta
        [graph] Ancho de la columna Gráfico
        [message] Ancho de la columna Descripción del commit
        [author] Ancho de la columna Autor
        [date] Ancho de la columna Fecha / Hora del commit
        [sha] Ancho de la columna SHA
       *[changes] Ancho de la columna Cambios
    }
graph-drag-or-use-the-left-and = Arrastra, o usa las flechas izquierda y derecha, para cambiar el tamaño. Haz doble clic o pulsa Supr para restablecerlo.
graph-column-branch-tag = RAMA / ETIQUETA
graph-go-to-the-pinned-branch = Ir a la rama fijada
graph-column-commit-message = MENSAJE DEL COMMIT
graph-column-settings = Opciones de columnas
graph-columns = Columnas
graph-author = Autor
graph-branch-tag = Rama / Etiqueta
graph-changes = Cambios
graph-commit-date-time = Fecha / Hora del commit
graph-commit-description = Descripción del commit
graph-graph = Gráfico
graph-sha = SHA
graph-reset-column-widths = Restablecer el ancho de las columnas
graph-reset-columns-to-default-layout = Restablecer las columnas a la disposición predeterminada
graph-reset-columns-to-compact-layout = Restablecer las columnas a la disposición compacta
graph-customize-this-repository = Personalizar este repositorio
graph-smart-branch-visibility-2 = Visibilidad inteligente de ramas
graph-save-current-layout = Guardar la disposición actual…
graph-use-profile-defaults = Usar los valores del perfil
graph-repository-graph-presets = Ajustes predefinidos del gráfico del repositorio
graph-lazy-load-commits = Cargar commits del gráfico bajo demanda
graph-show-commit-description-in-graph = Mostrar la descripción del commit en el gráfico
graph-hidden-branches-tags = Ramas y etiquetas ocultas
graph-show = Mostrar { $name }
graph-show-all = Mostrar todo
graph-column-author = AUTOR
graph-column-commit-date-time = FECHA / HORA DEL COMMIT
graph-column-sha = SHA
graph-column-changes = CAMBIOS
graph-clear-filters = Quitar filtros
graph-edit = Editar
graph-committer-dates-through-utc = Fechas del committer del { $from } al { $through } UTC
graph-committer-date-from-utc = Fecha del committer desde el { $from } UTC
graph-committer-date-through-utc = Fecha del committer hasta el { $through } UTC
graph-filtered-history = Historial filtrado
graph-filtered-history-2 = Historial filtrado · { $detail }
graph-soloing-branches =
    { $count ->
        [one] Aislando { $count } rama: { $names }
       *[other] Aislando { $count } ramas: { $names }
    }
graph-stop-soloing = Dejar de aislar
graph-first-bad-commit = Primer commit malo { $sha }
graph-bisect-in-progress-marked-testing =
    { $count ->
        [one] Bisect en curso · { $count } marcado · probando { $sha }
       *[other] Bisect en curso · { $count } marcados · probando { $sha }
    }
graph-reset-bisect = Restablecer bisect
graph-no-commits-yet-make-the-first = Todavía no hay commits: haz el primero a la derecha.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = No se pudo cargar el historial. Reintentar
graph-load-more-commits = Cargar más commits
graph-loading-more-commits = Cargando más commits…
graph-browse-branches-and-tags-on-this = Ver las ramas y etiquetas de este commit
graph-search-branches-and-tags-on-this = Buscar ramas y etiquetas de este commit
graph-remote-branch = Rama remota: { $name }
graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } cambio sin confirmar en el worktree de { $path }. Haz clic para abrirlo.
       *[other] { $count } cambios sin confirmar en el worktree de { $path }. Haz clic para abrirlo.
    }
graph-file-count =
    { $count ->
        [one] { $count } archivo
       *[other] { $count } archivos
    }
graph-search-commits-by-message-author-or = Buscar commits por mensaje, autor o SHA
graph-previous-shift-enter = Anterior (Shift+Enter)
graph-next-enter = Siguiente (Enter)
graph-close-esc = Cerrar (Esc)
graph-history-filters = Filtros del historial
graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } coincidencia cargada
               *[other] { $count } coincidencias cargadas
            }
       *[all]
            { $count ->
                [one] { $count } coincidencia
               *[other] { $count } coincidencias
            }
    }
graph-search-match-position =
    { $scope ->
        [loaded] { $position } de { $count } coincidencias cargadas
       *[all] { $position } de { $count } coincidencias
    }
graph-searching-older-commits = Buscando commits más antiguos…
graph-search-older-commits = Buscar commits más antiguos
graph-could-not-load-older-commits = No se pudieron cargar los commits más antiguos
graph-pull-request =
    { "" }
    Pull request #{ $number }
graph-tag = Etiqueta
graph-remote-branch-2 = Rama remota
graph-current-branch = Rama actual
graph-local-branch = Rama local
graph-upstream-is-missing-locally-fetch-with = El upstream { $upstream } no existe localmente. Obtén con poda o establece un upstream nuevo.
graph-no-upstream-branch-configured = No hay ninguna rama upstream configurada.
graph-up-to-date-with-upstream = Al día con la referencia local de { $upstream }.
graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit por delante de la referencia local de { $upstream }.
       *[other] { $count } commits por delante de la referencia local de { $upstream }.
    }
graph-behind-upstream =
    { $count ->
        [one] { $count } commit por detrás de la referencia local de { $upstream }.
       *[other] { $count } commits por detrás de la referencia local de { $upstream }.
    }
graph-ahead-and-behind-upstream = { $ahead } por delante y { $behind } por detrás de la referencia local de { $upstream }.
graph-merging-into = Fusionando { $incoming } en { $current }
graph-rebasing-onto = Haciendo rebase de { $incoming } sobre { $current }
graph-merge-in-progress = Fusión en curso
graph-rebase-in-progress = Rebase en curso
graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick en curso
        [reverting] Reversión en curso
        [applying-mailbox] Importación de parches en curso
       *[other] Operación de Git en curso
    }
graph-with-merge-conflicts = { $status }: se detectaron conflictos de fusión
graph-abort-merge = Cancelar fusión
graph-abort-operation =
    { $operation ->
        [cherry-pick] Cancelar cherry-pick
        [revert] Cancelar reversión
        [am] Cancelar importación de parches
       *[other] Cancelar rebase
    }
graph-continue-operation =
    { $operation ->
        [cherry-pick] Continuar cherry-pick
        [revert] Continuar reversión
        [am] Continuar importación de parches
       *[other] Continuar rebase
    }
graph-recovery = Recuperación
graph-skip-commit = Omitir commit
graph-git-could-not-verify-the-merge = Git no pudo verificar la fusión. Actualiza el repositorio y vuelve a intentarlo.
graph-git-could-not-verify-the-operation = Git no pudo verificar la operación. Actualiza el repositorio y vuelve a intentarlo.
graph-git-will-try-to-restore-the = Git intentará restaurar el índice y el árbol de trabajo de antes de la fusión. Revisa después Cambios de trabajo, sobre todo si la fusión empezó con ediciones locales.
graph-git-will-return-the-branch-to = Git devolverá la rama a su punta anterior al rebase. Las ediciones hechas durante el rebase se pueden perder. Revisa después Cambios de trabajo por si hay un autostash vuelto a aplicar.
graph-git-will-stop-this-operation-and = Git detendrá esta operación e intentará restaurar su estado inicial. Las resoluciones de conflictos hechas durante la operación se pueden perder.
graph-the-git-operation-changed-review-the = La operación de Git cambió. Revisa el estado actual antes de cancelarla.
