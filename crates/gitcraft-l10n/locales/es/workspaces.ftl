# Spanish. A message missing here shows in English. See docs/TRANSLATING.md.

workspaces-failed = Con errores
workspaces-succeeded = Correctas
workspaces-scan-for-repositories = Buscar repositorios
workspaces-checked-folders =
    { $count ->
        [one] { $count } carpeta revisada
       *[other] { $count } carpetas revisadas
    }
workspaces-close = Cerrar
workspaces-repositories-found =
    { $count ->
        [one] { $count } repositorio encontrado
       *[other] { $count } repositorios encontrados
    }
workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } worktree vinculado agrupado
       *[other] { $count } worktrees vinculados agrupados
    }
workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } carpeta no se pudo leer
       *[other] { $count } carpetas no se pudieron leer
    }
workspaces-filter-discovered-repositories = Filtrar los repositorios encontrados
workspaces-select-visible = Seleccionar los visibles
workspaces-clear-visible = Quitar los visibles
workspaces-selected-count =
    { $count ->
        [one] { $count } seleccionado
       *[other] { $count } seleccionados
    }
workspaces-no-git-working-directories-found = No se encontró ningún directorio de trabajo de Git.
workspaces-no-repositories-match-the-filter = Ningún repositorio coincide con el filtro.
workspaces-already-in-favorites = Ya está en Favoritos
workspaces-review-discovered-repositories = Revisar los repositorios encontrados
workspaces-add-to-favorites = Añadir a Favoritos
workspaces-added-to-favorites =
    { $count ->
        [one] Se añadió { $count } repositorio a Favoritos
       *[other] Se añadieron { $count } repositorios a Favoritos
    }
workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Atención: se eliminará { $count } rama remota. No se puede deshacer.
       *[other] Atención: se eliminarán { $count } ramas remotas. No se puede deshacer.
    }
workspaces-older-than-days = Más antiguas que (días):
workspaces-merge-status = Estado de fusión:
workspaces-any = Cualquiera
workspaces-merged = Fusionada
workspaces-not-merged = Sin fusionar
workspaces-remote-status = Estado remoto:
workspaces-has-upstream = Tiene upstream
workspaces-doesnt-have-upstream = No tiene upstream
workspaces-upstream-gone = Upstream eliminado
workspaces-compare-patches-against-the-default-branch = Compara los parches con la rama predeterminada. Los parches equivalentes pueden tener commits distintos.
workspaces-include-squash-and-rebase-merged-changes = Incluir los cambios fusionados con squash o rebase
workspaces-enter-the-age-in-whole-days = Escribe la antigüedad en días completos.
workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } de { $total } rama elegible
       *[other] { $shown } de { $total } ramas elegibles
    }
workspaces-select-all-branches = Seleccionar todas las ramas
workspaces-show-excluded =
    { $action ->
        [hide] Ocultar excluidas ({ $count })
       *[show] Mostrar excluidas ({ $count })
    }
workspaces-default-branch = Rama predeterminada
workspaces-checked-out-at = En checkout en { $worktree }
workspaces-loading = Cargando…
workspaces-no-branches-match-the-current-filters = Ninguna rama coincide con los filtros actuales
workspaces-equivalent-patch = parche equivalente
workspaces-not-merged-2 = sin fusionar
workspaces-upstream-branch-gone = { $upstream } (eliminado)
workspaces-none = Ninguno
workspaces-upstream = Upstream
workspaces-delete-remote-option = remota
workspaces-also-delete-remote-branch = Eliminar también la rama remota { $upstream }
workspaces-delete-branches =
    { $count ->
        [one] Eliminar { $count } rama
       *[other] Eliminar { $count } ramas
    }
workspaces-clean-up-local-branches = Limpiar ramas locales
workspaces-sparse-checkout = Checkout parcial
workspaces-turn-on = Activar
workspaces-update = Actualizar
workspaces-turn-off = Desactivar
workspaces-only-files-matching-these-patterns-stay = Solo los archivos que coinciden con estos patrones se quedan en la carpeta de trabajo (uno por línea, al estilo de .gitignore). Todo lo demás sigue en el repositorio.
workspaces-favorites = Favoritos
workspaces-open = Abiertos
workspaces-recent = Recientes
workspaces-search-repositories = Buscar repositorios
workspaces-scan-folder = Examinar carpeta
workspaces-choose-a-folder-to-scan-for = Elige una carpeta en la que buscar repositorios de Git
workspaces-read-the-working-copy-and-branch = Volver a leer el estado de la copia de trabajo y de las ramas
workspaces-refresh-status = Actualizar estado
workspaces-fetch-all = Obtener todo
workspaces-fetch-all-repositories = Obtener todos los repositorios
workspaces-pull-all = Traer todo
workspaces-pull-all-repositories = Traer todos los repositorios
workspaces-location = Ubicación
workspaces-repository = Repositorio
workspaces-resize-column = Cambiar el tamaño de la columna { $title }
workspaces-branch = Rama
workspaces-remove-all = Quitar todos
workspaces-fetch = Obtener { $count }
workspaces-open-repositories =
    { $count ->
        [one] Abrir { $count } repositorio
       *[other] Abrir { $count } repositorios
    }
workspaces-no-results-found = No se encontraron resultados
workspaces-none-yet = Ninguno todavía
workspaces-git-operation-running = Operación de Git en curso
workspaces-add-repository-to-favorites = Añadir el repositorio a favoritos
workspaces-remove-repository-from-favorites = Quitar el repositorio de favoritos
workspaces-worktree-of = worktree de { $repository }
workspaces-fetch-repository = Obtener repositorio
workspaces-open-in-file-manager = Abrir en el gestor de archivos
workspaces-pull-repository = Traer repositorio
workspaces-remove-repository = Quitar repositorio
workspaces-checked = Comprobado { $age }
workspaces-checking = Comprobando…
workspaces-the-repository-is-unavailable = El repositorio no está disponible.
workspaces-conflicts = Conflictos
workspaces-clean = Limpio
workspaces-change-count =
    { $count ->
        [one] { $count } cambio
       *[other] { $count } cambios
    }
workspaces-repository-management = Gestión de repositorios
workspaces-no-repositories-to-fetch = No hay repositorios que obtener
workspaces-no-repositories-to-pull = No hay repositorios que traer
workspaces-wait-for-the-repositories-being-pulled = Espera a que terminen los repositorios que se están trayendo u obteniendo
workspaces-wait-for-the-current-repository-operation = Espera a que termine la operación actual del repositorio antes de obtener o traer esta selección
workspaces-bulk-progress =
    { $action ->
        [pull] Trayendo repositorios (completados: { $done } de { $total })…
       *[fetch] Obteniendo repositorios (completados: { $done } de { $total })…
    }
workspaces-skipped-the-folder-no-longer-contains = Se omitió { $path }. La carpeta ya no contiene el repositorio del espacio de trabajo.
workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Traído { $done } de { $total } repositorio
                       *[other] Traídos { $done } de { $total } repositorios
                    }
               *[fetch]
                    { $total ->
                        [one] Obtenido { $done } de { $total } repositorio
                       *[other] Obtenidos { $done } de { $total } repositorios
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Traído { $done } de { $total } repositorio; { $failed } con errores
                       *[other] Traídos { $done } de { $total } repositorios; { $failed } con errores
                    }
               *[fetch]
                    { $total ->
                        [one] Obtenido { $done } de { $total } repositorio; { $failed } con errores
                       *[other] Obtenidos { $done } de { $total } repositorios; { $failed } con errores
                    }
            }
    }
workspaces-all-repositories = Todos los repositorios
workspaces-all-operations = Todas las operaciones
workspaces-any-result = Cualquier resultado
workspaces-copy-summary = Copiar resumen
workspaces-copy-the-time-operation-and-result = Copia la hora, la operación y el resultado de cada entrada que coincida. Se omiten los comandos, la salida y las rutas de los repositorios.
workspaces-entries-shown =
    { $count ->
        [one] { $shown } de { $count } entrada
       *[other] { $shown } de { $count } entradas
    }
workspaces-no-activity-matches-these-filters = Ninguna actividad coincide con estos filtros.
workspaces-no-git-activity-yet = Todavía no hay actividad de Git.
workspaces-command-duration = Duración del comando
workspaces-command-took-at-least-2-seconds = El comando tardó al menos 2 segundos
workspaces-open-conflict = Abrir conflicto
workspaces-review-stash = Revisar stash
workspaces-activity-log = Registro de actividad
workspaces-plan-main-window = Ventana principal y Git del día a día
workspaces-stage-1 = Etapa 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Pestañas, barra de herramientas, paneles, gráfico de commits · Preparar, confirmar, enmendar, descartar · Ramas, etiquetas, stashes · Obtener, traer, enviar · Deshacer y rehacer, búsqueda, registro de actividad
workspaces-plan-deeper-graph-and-diffs = Gráfico y diffs más completos
workspaces-hunk-inline-split-diffs-line-staging = Diffs por fragmentos, en línea y divididos, preparación por líneas, editar y guardar · Historial y autoría de archivos · Más columnas en el gráfico, aislar y ocultar ramas · Comparar commits, cargar más historial, diffs de imágenes
workspaces-stage-2 = Etapa 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interactivo · Herramienta de conflictos de fusión · Reformular, squash, descartar
workspaces-rewriting-history-and-conflicts = Reescritura del historial y conflictos
workspaces-stage-3 = Etapa 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotos, worktrees, submódulos · Gitflow, LFS · Credential Manager, SSH, GPG · Cola de tareas con progreso
workspaces-repository-management-and-accounts = Gestión de repositorios y cuentas
workspaces-stage-4 = Etapa 4
workspaces-command-palette-built-in-terminal-workspaces = Paleta de comandos · Terminal integrada · Espacios de trabajo, perfiles, preferencias · Temas
workspaces-productivity = Productividad
workspaces-stage-5 = Etapa 5
workspaces-online-services-ai-and-shipping = Servicios en línea, IA y publicación
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, incidencias, Launchpad · Parches en la nube, equipos · Ayudas de IA, vista de agentes · Instaladores y actualizaciones
workspaces-stage-6 = Etapa 6
workspaces-gitcraft-feature-plan = Plan de funciones de GitCraft
workspaces-plan-done = Hecho
workspaces-plan-in-progress = En curso
workspaces-plan-planned = Planificado

workspaces-workspace-heading = ESPACIO DE TRABAJO
workspaces-repositories-shown = Mostrando { $shown } de { $total }

workspaces-workspaces = Espacios de trabajo
workspaces-workspace = Espacio de trabajo
workspaces-deleted-the-workspace = Espacio de trabajo eliminado
workspaces-workspaces-heading = ESPACIOS DE TRABAJO
workspaces-new-workspace = Nuevo espacio de trabajo
workspaces-import = Importar
workspaces-editor-workspace-file = Archivo de espacio de trabajo del editor…
workspaces-gitcraft-workspace-file = Archivo de espacio de trabajo de GitCraft…
workspaces-all-workspaces = ← Todos los espacios de trabajo
workspaces-choose-a-code-workspace-file = Elige un archivo .code-workspace
workspaces-editor-workspace = Espacio de trabajo del editor
workspaces-created-the-workspace = Se creó el espacio de trabajo { $name }
workspaces-search-workspaces = Buscar espacios de trabajo
workspaces-no-workspaces-yet-create-one-to = Todavía no hay espacios de trabajo. Crea uno para agrupar repositorios.
workspaces-no-workspaces-match-this-search = Ningún espacio de trabajo coincide con esta búsqueda.
workspaces-repository-count =
    { $count ->
        [one] { $count } repositorio
       *[other] { $count } repositorios
    }
workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repositorio · ausentes: { $missing }
       *[other] { $count } repositorios · ausentes: { $missing }
    }
workspaces-delete-workspace = Eliminar espacio de trabajo
workspaces-export-workspace = Exportar espacio de trabajo
workspaces-edit-workspace = Editar espacio de trabajo
workspaces-edit-the-workspace-name-and = Cambiar el nombre y el color del espacio de trabajo
workspaces-save-changes = Guardar cambios
workspaces-concurrent-edit = El perfil o la lista de espacios de trabajo cambió en otra ventana. Revisa el espacio de trabajo actual e inténtalo de nuevo.
workspaces-updated-the-workspace = Se actualizó el espacio de trabajo { $name }
workspaces-this-workspace = este espacio de trabajo
workspaces-delete-the-workspace = ¿Eliminar el espacio de trabajo { $name }?
workspaces-its-repositories-stay-on-disk-only = Sus repositorios se quedan en el disco. Solo se elimina el espacio de trabajo.
workspaces-cancel = Cancelar
workspaces-select-a-workspace-to-see-its = Selecciona un espacio de trabajo para ver sus repositorios y acciones.
workspaces-workspace-name = Nombre del espacio de trabajo
workspaces-open-or-clone-some-repositories-first = Primero abre o clona algunos repositorios, o añádelos desde el panel del espacio de trabajo.
workspaces-repositories = Repositorios
workspaces-clear = Limpiar
workspaces-select-all = Seleccionar todo
workspaces-create-workspace = Crear espacio de trabajo
