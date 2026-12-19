# Spanish. A message missing here shows in English. See docs/TRANSLATING.md.

repo-base-version = Versión base
repo-common-ancestor = Antecesor común
repo-copy-base-version = Copiar la versión base
repo-the-base-file-is-empty = El archivo base está vacío.
repo-review-this-encoding-before-saving = Revisa esta codificación antes de guardar
repo-some-original-bytes-could-not-be = Algunos bytes originales no se pudieron decodificar. Elige la codificación correcta del repositorio para conservarlos. Convertir esta salida a UTF-8 guarda el texto que se muestra y puede reemplazar los bytes que no se pueden decodificar.
repo-convert-output-to-utf-8 = Convertir la salida a UTF-8
repo-saved-conflict-markers-remain-to-resolve = { $file } guardado; quedan marcadores de conflicto por resolver
repo-save-this-file-as-utf-8 = ¿Guardar este archivo como UTF-8?
repo-the-current-encoding-cannot-preserve-all = La codificación actual no puede conservar todos los caracteres. El archivo original no ha cambiado. ¿Convertirlo a UTF-8 con marca de orden de bytes?
repo-save-as-utf-8 = Guardar como UTF-8
repo-loading-conflict = Cargando el conflicto…
repo-keep-deletion = Mantener la eliminación
repo-keep-modified-file = Mantener el archivo modificado
repo-take-current = Tomar el actual ({ $branch })
repo-take-incoming = Tomar el entrante ({ $branch })
repo-keep-current = Mantener el actual
repo-keep-incoming = Mantener el entrante
repo-previous-conflict = Conflicto anterior
repo-next-conflict = Conflicto siguiente
repo-conflict-of = Conflicto { $current } de { $total }
repo-next-unresolved-file = Siguiente archivo sin resolver
repo-hide-base = Ocultar la base
repo-show-base = Mostrar la base
repo-inspect-the-common-ancestor-from-gits = Inspeccionar el antecesor común del índice de conflictos de Git
repo-no-base-added-on-both-sides = Sin base · Añadido en ambos lados
repo-no-base-version = No hay versión base
repo-base-preview-unavailable-for-binary-conflicts = La vista previa de la base no está disponible en conflictos binarios
repo-files-left =
    { $count ->
        [one] Queda { $count } archivo
       *[other] Quedan { $count } archivos
    }
repo-deleted-in-modified-in = Eliminado en { $deleted }, modificado en { $modified }.
repo-this-is-a-binary-file-so = Es un archivo binario, así que sus líneas no se pueden fusionar aquí. Elige qué versión conservar con Tomar el actual o Tomar el entrante.
repo-this-file-has-no-conflict-markers = Este archivo no tiene marcadores de conflicto. Elige qué versión conservar o márcalo como resuelto desde la lista de archivos.
repo-take-all = Tomar todo
repo-no-lines-on-this-side = (no hay líneas en este lado)
repo-take-this-line = Tomar esta línea
repo-conflict-markers-remain = quedan marcadores de conflicto
repo-conflicts-left =
    { $count ->
        [one] queda { $count } conflicto
       *[other] quedan { $count } conflictos
    }
repo-edited-by-hand = editado a mano
repo-all-conflicts-decided = todos los conflictos decididos
repo-output = Salida
repo-create-conflict-chunks = Crear bloques de conflicto
repo-save-output = Guardar la salida
repo-type-in-the-output-directly = Escribe directamente en la salida
repo-auto-resolve-with-ai = Resolver automáticamente con IA
repo-resolving = Resolviendo…
repo-ask-the-ai-preferences-ai-to = Pide a la IA ({ core-ai-settings }) que fusione ambos lados; revisa el resultado antes de guardar
repo-ai-confidence =
    { $confidence ->
        [high] Confianza alta
        [medium] Confianza media
       *[low] Confianza baja
    }
repo-the-conflict-or-your-output-changed = El conflicto o tu salida cambiaron. No se aplicó la sugerencia desactualizada de la IA.
repo-the-output-was-being-saved-so = La salida se estaba guardando, así que no se aplicó la sugerencia de la IA. Vuelve a pedirla cuando termine de guardarse.
repo-the-update-is-installing-so-the-ai = GitCraft está instalando una actualización, así que no se aplicó la sugerencia de la IA.
repo-ai-suggestion-is-in-the-output = La sugerencia de la IA está en la Salida: revísala y luego pulsa Guardar la salida

repo-file-history = Historial del archivo
repo-close-esc = Cerrar (Esc)
repo-apply-gits-blame-ignore-lists-including = Aplicar las listas de revisiones ignoradas de Git para la autoría, incluido .git-blame-ignore-revs si existe
repo-ignore-revisions = Ignorar revisiones
repo-blame = Autoría
repo-history = Historial
repo-could-not-load-file-history = No se pudo cargar el historial del archivo: { $error }
repo-retry = Reintentar
repo-loading-history = Cargando el historial…
repo-no-commits-touch-this-file = Ningún commit modifica este archivo.
repo-working-folder-current = Carpeta de trabajo (actual)
repo-copied-from = Copiado de
repo-renamed-from = Renombrado desde
repo-path-then = Ruta entonces: { $path }
repo-double-click-to-view-on-the = Haz doble clic para verlo en el gráfico
repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Haz doble clic para verlo en el gráfico
repo-load-older-history = Cargar historial más antiguo
repo-loading-older-history = Cargando historial más antiguo…
repo-retry-older-history = Reintentar el historial más antiguo
repo-view-on-graph = Ver en el gráfico
repo-loading-blame = Cargando la autoría…
repo-loading-file-history = Cargando el historial del archivo…
repo-select-a-revision-from-this-files = Selecciona una revisión del historial cargado de este archivo para ver su autoría.
repo-this-commit-is-outside-the-loaded = Este commit está fuera del gráfico cargado o de sus filtros actuales. El historial del archivo sigue abierto.
repo-loading = Cargando…
repo-this-file-exceeds-the-preview-limit = Este archivo supera el límite de vista previa. Ábrelo en un editor externo para inspeccionarlo.
repo-binary-file = Archivo binario
repo-blame-line-count =
    { $count ->
        [one] { $count } línea
       *[other] { $count } líneas
    }
repo-copy-file-text = Copiar el texto del archivo
repo-you = Tú
repo-blame-uncommitted = sin confirmar
repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Haz clic para verlo en el gráfico
repo-not-committed-yet = Sin confirmar todavía
repo-blame-revision-actions = Acciones de la revisión
repo-view-previous-revision = Ver la revisión anterior
repo-no-previous-revision = No hay revisión anterior
repo-view-originating-commit = Ver el commit de origen
repo-copy-commit-sha = Copiar SHA del commit

repo-detached = Separado { $sha }
repo-no-remote = Sin remoto
repo-last-fetch-failed = La última obtención falló
repo-auto-fetch-off = Obtención automática desactivada
repo-fetch-pending = Obtención pendiente
repo-fetch-overdue = Obtención atrasada
repo-fetched-recently = Obtenido hace poco
repo-local-work = Trabajo local
repo-reviews = Revisiones
repo-open-a-repository-to-see-its = Abre un repositorio para ver sus cambios de trabajo, sus worktrees y el estado de la obtención.
repo-open-a-repository = Abrir un repositorio
repo-filter-repositories-or-branches = Filtrar repositorios o ramas
repo-no-open-repositories-match-this-filter = Ningún repositorio abierto coincide con este filtro.
repo-open-a-git-repository = Abrir un repositorio de Git
repo-merge-in-progress = Fusión en curso
repo-rebase-in-progress = Rebase en curso
repo-cherry-pick-in-progress = Cherry-pick en curso
repo-revert-in-progress = Reversión en curso
repo-git-operation-in-progress = Operación de Git en curso
repo-repository-unavailable = Repositorio no disponible
repo-repository-unavailable-showing-last-known-detail = Repositorio no disponible. Se muestran los últimos datos conocidos.
repo-working-tree-clean = Árbol de trabajo limpio
repo-staged-and-unstaged =
    { $staged ->
        [one] { $staged } preparado
       *[other] { $staged } preparados
    } · { $unstaged } sin preparar
repo-linked-worktrees =
    { $count ->
        [one] { $count } worktree vinculado
       *[other] { $count } worktrees vinculados
    }
repo-last-successful-fetch = Última obtención correcta { $time }
repo-repository-details-pending = Detalles del repositorio pendientes
repo-open-working-changes = Abrir Cambios de trabajo
repo-open-working-changes-for = Abrir Cambios de trabajo de { $repository }

repo-there-are-no-commits-to-rebase = No hay commits para hacer rebase.
repo-some-selected-commits-are-no-longer = Algunos commits seleccionados ya no están en el gráfico. Vuelve a seleccionarlos.
repo-cherry-pick-a-merge-commit-individually = Aplica un commit de fusión con cherry-pick por separado para elegir el padre con el que compararlo.
repo-no-commits-to-review = No hay commits que revisar
repo-and-more = Y { $count } más.
repo-merge-commits-excluded =
    Los commits de fusión necesitan un cherry-pick individual para elegir un padre. ¿Revisar los demás commits seleccionados?

    Excluidos del plan
    { $names }
repo-review-commits =
    { $count ->
        [one] Revisar { $count } commit
       *[other] Revisar { $count } commits
    }
repo-review-selected-commits = Revisar los commits seleccionados
repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Cambiar el mensaje cambia el id de este commit. Revisa el mensaje antes de guardar. Puedes deshacerlo con Deshacer.
        [one] Cambiar el mensaje cambia el id de este commit y el de { $newer } commit más reciente. Revisa el mensaje antes de guardar. Puedes deshacerlo con Deshacer.
       *[other] Cambiar el mensaje cambia el id de este commit y los de { $newer } commits más recientes. Revisa el mensaje antes de guardar. Puedes deshacerlo con Deshacer.
    }
repo-commit-message-first-line-is-the = Mensaje del commit (la primera línea es el resumen)
repo-rename-commit = Cambiar mensaje del commit
repo-drop-commits-confirm =
    { $count ->
        [one] ¿Seguro que quieres descartar { $count } commit?
       *[other] ¿Seguro que quieres descartar { $count } commits?
    }
repo-pick-commits-next-to-each-other = Elige commits contiguos de la rama actual para combinarlos con squash.
repo-pick-commits-next-to-each-other-2 = Elige commits contiguos para combinarlos con squash.
repo-there-is-no-older-commit-to = No hay ningún commit anterior con el que combinar.
repo-pick = Usar
repo-reword = Reformular
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Editar
repo-drop = Descartar
repo-interactive-cherry-pick = Cherry-pick interactivo
repo-interactive-rebase = Rebase interactivo
repo-cherry-picking-commits-onto =
    { $count ->
        [one] Aplicando { $count } commit con cherry-pick sobre { $onto }
       *[other] Aplicando { $count } commits con cherry-pick sobre { $onto }
    }
repo-rebasing-commits-onto =
    { $count ->
        [one] Rebase de { $count } commit sobre { $onto }
       *[other] Rebase de { $count } commits sobre { $onto }
    }
repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebase de { $count } commit sobre el inicio del historial
       *[other] Rebase de { $count } commits sobre el inicio del historial
    }
repo-cancel-esc = Cancelar (Esc)
repo-newest-at-the-top-drag-rows = Los más recientes arriba. Arrastra las filas o usa Ctrl+↑ ↓ para reordenarlas. Squash combina los mensajes, Fixup conserva el mensaje anterior y Editar se detiene para hacer cambios.
repo-skip-checks-that-git-allows-rewording = Omitir las comprobaciones que Git permite saltarse al reformular
repo-move-down-ctrl = Bajar (Ctrl+↓)
repo-move-up-ctrl = Subir (Ctrl+↑)
repo-finish-editing-the-message-first = Termina primero de editar el mensaje
repo-run-after-this-commit = Ejecutar después de este commit
repo-optional-shell-command = Comando de shell opcional
repo-run = Ejecutar { $command }
repo-update-message = Actualizar mensaje
repo-cancel = Cancelar
repo-start-cherry-pick = Iniciar cherry-pick
repo-start-rebase = Iniciar rebase
repo-cancel-cherry-pick = Cancelar cherry-pick
repo-cancel-rebase = Cancelar rebase
repo-reset = Restablecer
repo-autosquash = Autosquash
repo-commits-kept =
    { $total ->
        [one] { $kept } de { $total } commit conservado
       *[other] { $kept } de { $total } commits conservados
    }
repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } de { $total } commit conservado · el primer commit se usará tal cual porque no hay ningún commit anterior con el que combinarlo
       *[other] { $kept } de { $total } commits conservados · el primer commit se usará tal cual porque no hay ningún commit anterior con el que combinarlo
    }

repo-failed-at = { $name } falló a las { $time }.
repo-last-succeeded-at = { $name } terminó bien por última vez a las { $time }.
repo-fetch = Obtener { $remote }
repo-fetch-all = Obtener todo
repo-no-matching-fetch-recorded-in-this = No hay ninguna obtención que coincida registrada en esta sesión de GitCraft.
repo-create-branch = Crear rama
repo-rename-branch = Cambiar nombre de la rama
repo-delete-branch = Eliminar rama
repo-checkout = Checkout
repo-set-upstream = Establecer upstream
repo-fetch-2 = Obtener
repo-pull = Traer
repo-push = Enviar
repo-merge = Fusionar
repo-abort-merge = Cancelar fusión
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Recuperar stash
repo-apply-stash = Aplicar stash
repo-create-branch-from-stash = Crear rama a partir del stash
repo-discard-changes = Descartar cambios
repo-delete-file = Eliminar archivo
repo-download-lfs-object = Descargar objeto LFS
repo-restore-lfs-working-file = Restaurar archivo de trabajo LFS
repo-update-submodule-url = Actualizar la URL del submódulo
repo-git-operation = Operación de Git
repo-staging = Preparando…
repo-staging-all-changes = Preparando todos los cambios…
repo-unstaging = Retirando…
repo-unstaging-all-changes = Retirando todos los cambios…
repo-updating = Actualizando…
repo-fetching = Obteniendo…
repo-fetching-history = Obteniendo historial…
repo-pulling = Trayendo…
repo-pushing = Enviando…
repo-pushing-tag = Enviando etiqueta…
repo-deleting-remote-tag = Eliminando la etiqueta remota…
repo-committing = Confirmando…
repo-checking-out = Cambiando de rama…
repo-checking-out-remote-branch = Cambiando a la rama remota…
repo-merging = Fusionando…
repo-rebasing = Haciendo rebase…
repo-downloading-lfs-object = Descargando objeto LFS…
repo-restoring-lfs-working-file = Restaurando archivo de trabajo LFS…
repo-stashing = Guardando en un stash…
repo-working = Trabajando…
repo-the-repository-read-stopped-unexpectedly = La lectura del repositorio se detuvo inesperadamente.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft dejó de recibir avisos de cambios de archivos del sistema, así que los cambios hechos fuera de GitCraft pueden no aparecer hasta que actualices: { $error }
repo-changes-made-outside-gitcraft-wont-show = Los cambios hechos fuera de GitCraft no aparecerán hasta que actualices: { $error }
repo-the-repository-is-no-longer-open = El repositorio ya no está abierto.
repo-choose-what-to-do-with-your = Elige qué hacer con tus cambios sin confirmar antes de cambiar a { $target }.
repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Llevar los cambios: lleva las ediciones compatibles y mantiene preparados los archivos preparados.
repo-checkout-stash-and-commit =
    { "" }

    Stash: guarda el trabajo preparado, sin preparar y sin seguimiento en un stash con nombre.

    Confirmar primero: te quedas en la rama actual y se abre el panel de commit.
repo-checkout-discard-details =
    { "" }

    Descartar: borra los cambios sin confirmar después de confirmarlo.
repo-local-changes-block-checkout = Hay cambios locales que impiden el checkout
repo-switch-with-uncommitted-changes = ¿Cambiar con cambios sin confirmar?
repo-bring-changes = Llevar los cambios
repo-stash-and-continue = Guardar en un stash y continuar
repo-stash-and-switch = Guardar en un stash y cambiar
repo-commit-first = Confirmar primero
repo-discard-and-switch = Descartar y cambiar
repo-discard-changes-and-switch = ¿Descartar los cambios y cambiar?
repo-staged-unstaged-and-untracked-changes-will = Los cambios preparados, sin preparar y sin seguimiento se descartarán antes de cambiar a { $target }. GitCraft guarda una copia de seguridad de recuperación.
repo-pull-integrates-changes-from-your-configured = { " " }Traer integra los cambios del upstream configurado y puede pedirte que antes guardes en un stash las ediciones locales.
repo-the-remote-branch-has-commits-you =
    La rama remota tiene commits que tú no tienes. Obtén { $remote } para revisar las referencias más recientes.{ $pull }

    Forzar envío manda { $branch } a { $remote }/{ $destination } y reemplaza la punta remota revisada. Git rechaza la actualización si el remoto vuelve a cambiar.
repo-push-rejected = Envío rechazado
repo-fetch-remote = Obtener el remoto
repo-force-push = Forzar envío
repo-no-remote-to-push-to = No hay remoto al que enviar
repo-this-repository-has-no-remote-to = Este repositorio no tiene ningún remoto al que enviar. ¿Quieres añadir uno? Conecta una URL existente o crea un repositorio en una cuenta de alojamiento conectada.
repo-add-remote = Añadir remoto
repo-update-push-destination = Actualizar el destino de envío
repo-the-remote-or-push-destination-needs = Hay que volver a revisar el remoto o el destino de envío. Obtén los remotos, comprueba el destino y sus últimos commits, y vuelve a intentar Enviar para revisar el nuevo estado. Traer puede guiarte para guardar temporalmente en un stash las ediciones locales si bloquean la integración.
repo-fetch-remotes = Obtener los remotos
repo-remote-rejected-the-push = El remoto rechazó el envío
repo-review-the-servers-reason-and-use =
    Revisa el motivo del servidor y usa un destino permitido o cumple el requisito indicado antes de reintentar.

    { $details }
repo-open-terminal = Abrir terminal
repo-local-changes-block-the-pull = Hay cambios locales que impiden traer
repo-stash-and-pull = Guardar en un stash y traer
repo-ssh-found-a-different-key-than = SSH encontró una clave distinta de la guardada para este servidor. Pide al administrador del servidor que confirme la nueva huella. Una vez verificada, actualiza la entrada del servidor en tu archivo known_hosts de SSH y vuelve a ejecutar el comando de Git.
repo-ssh-could-not-verify-the-servers = SSH no pudo verificar la identidad del servidor. Comprueba la huella esperada con tu proveedor o con el administrador del servidor. Vuelve a ejecutar el comando de Git en una terminal y acepta la clave solo si la huella que muestra coincide.
repo-fingerprint-reported-by-ssh =
    { $instructions }

    Huella indicada por SSH: { $fingerprint }
repo-ssh-host-key-changed = La clave del servidor SSH cambió
repo-ssh-host-key-needs-verification = Hay que verificar la clave del servidor SSH
repo-working-in-repositories =
    { $count ->
        [one] Trabajando en { $count } repositorio…
       *[other] Trabajando en { $count } repositorios…
    }
repo-removed-orig-backup-files =
    { $count ->
        [one] Se eliminó { $count } archivo de copia .orig
       *[other] Se eliminaron { $count } archivos de copia .orig
    }
repo-squash-merge-into = Fusionar { $branch } en { $into } con squash

repo-all = Todos
repo-changes = Cambios
repo-behind = Por detrás
repo-missing = Ausentes
repo-workspace = Espacio de trabajo
repo-add-from-hosting-services = Añadir desde servicios de alojamiento
repo-close = Cerrar
repo-search-repositories = Buscar repositorios
repo-clone-with = Clonar con
repo-for-newly-added-repositories = para los repositorios añadidos
repo-no-hosting-account-is-connected-connect = No hay ninguna cuenta de alojamiento conectada. Conecta GitHub, GitLab, Bitbucket o Azure DevOps en Preferencias para ver sus repositorios.
repo-loading-repositories = Cargando repositorios…
repo-no-repositories = No hay repositorios.
repo-private = Privado
repo-add-count-repositories =
    { $count ->
        [one] Añadir { $count } repositorio
       *[other] Añadir { $count } repositorios
    }
repo-clone-after-adding = Clonar después de añadir
repo-open-integrations = Abrir Integraciones
repo-select-at-least-one-repository = Selecciona al menos un repositorio
repo-added-repositories-to-workspace =
    { $count ->
        [one] Se añadió { $count } repositorio al espacio de trabajo
       *[other] Se añadieron { $count } repositorios al espacio de trabajo
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Este repositorio ya está en el espacio de trabajo
       *[other] Estos repositorios ya están en el espacio de trabajo
    }
repo-choose-where-to-clone-the-new = Elige dónde clonar los repositorios nuevos
repo-this-workspace-no-longer-exists = Este espacio de trabajo ya no existe.
repo-change-workspace-colour = Cambiar el color del espacio de trabajo
repo-workspace-colour = Color del espacio de trabajo
repo-colour = Color { $number }
repo-export = Exportar
repo-save-this-workspace-as-a-file = Guarda este espacio de trabajo como archivo para compartirlo o hacer una copia de seguridad
repo-add-a-folder-a-remote-url = Añade una carpeta, una URL remota o un repositorio alojado
repo-add-repositories = Añadir repositorios
repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflicto
               *[other] { $count } conflictos
            }
        [changes] { $count } con cambios
        [behind] { $count } por detrás
       *[missing] { $count } ausentes
    }
repo-read-branch-and-working-copy-status = Volver a leer el estado de las ramas y de la copia de trabajo
repo-refresh = Actualizar
repo-fetch-every-cloned-repository = Obtener todos los repositorios clonados
repo-pull-all = Traer todo
repo-pull-every-cloned-repository = Traer todos los repositorios clonados
repo-open-all = Abrir todo
repo-open-every-cloned-repository-in-tabs = Abrir todos los repositorios clonados en pestañas
repo-clone-missing = Clonar los ausentes
repo-clone-the-missing-repositories-that-have = Clonar los repositorios ausentes que tienen un remoto guardado
repo-this-workspace-has-no-repositories-yet = Este espacio de trabajo todavía no tiene repositorios. Añade una carpeta o una URL remota.
repo-no-repositories-to-show = No hay repositorios que mostrar.
repo-no-repositories-match-this-search-or = Ningún repositorio coincide con esta búsqueda o filtro.
repo-choose-where-to-clone-the-missing = Elige dónde clonar los repositorios ausentes
repo-removed-the-repository-from-the-workspace = Se quitó el repositorio del espacio de trabajo
repo-choose-where-to-clone-the-repository = Elige dónde clonar el repositorio
repo-choose-the-repository-folder = Elige la carpeta del repositorio
repo-export-workspace = Exportar espacio de trabajo
repo-gitcraft-workspace = Espacio de trabajo de GitCraft
repo-could-not-write-the-workspace = No se pudo escribir el espacio de trabajo: { $error }
repo-exported-the-workspace-to = Espacio de trabajo exportado a { $file }
repo-choose-a-gitcraft-workspace-file = Elige un archivo de espacio de trabajo de GitCraft
repo-imported-repositories-into =
    { $count ->
        [one] Se importó { $count } repositorio en { $name }
       *[other] Se importaron { $count } repositorios en { $name }
    }
repo-remote-url = URL remota
repo-local-folder = Carpeta local
repo-add-a-local-folder-a-remote = Añade una carpeta local, una URL remota para clonar más tarde o repositorios que ya estén abiertos en GitCraft.
repo-browse-hosted-repositories = Explorar repositorios alojados…
repo-add = Añadir
repo-enter-a-repository-url-or-path = Escribe una URL o ruta de repositorio, sin opciones de comando
repo-is-not-a-git-repository = { $folder } no es un repositorio de Git
repo-choose-a-folder-enter-a-remote = Elige una carpeta, escribe un remoto o selecciona un repositorio
repo-choose-a-repository-to-add = Elige un repositorio para añadir
repo-no-missing-repository-has-a-saved = Ningún repositorio ausente tiene un remoto guardado. Usa Buscar… para vincular una carpeta existente.
repo-every-repository-in-this-workspace-is = Todos los repositorios de este espacio de trabajo ya están en este equipo
repo-cloning-repositories =
    { $count ->
        [one] Clonando { $count } repositorio…
       *[other] Clonando { $count } repositorios…
    }
repo-cloned-but-workspace-changed =
    { $total ->
        [one] Se clonó { $count } de { $total } repositorio, pero mientras tanto el espacio de trabajo cambió. Clones: { $locations }
       *[other] Se clonaron { $count } de { $total } repositorios, pero mientras tanto el espacio de trabajo cambió. Clones: { $locations }
    }
repo-cloned-of-total =
    { $total ->
        [one] Se clonó { $count } de { $total } repositorio
       *[other] Se clonaron { $count } de { $total } repositorios
    }
repo-cloned-of-total-with-errors =
    { $total ->
        [one] Se clonó { $count } de { $total } repositorio. { $errors }
       *[other] Se clonaron { $count } de { $total } repositorios. { $errors }
    }
repo-has-a-different-origin = { $folder } tiene otro origin ({ $remote })
repo-linked = { $name } vinculado
repo-not-cloned = Sin clonar
repo-folder-not-found = No se encontró la carpeta
repo-checking = Comprobando…
repo-double-click-to-open =
    { $remote }
    { $path }
    Haz doble clic para abrirlo
repo-double-click-to-open-2 =
    { $subtitle }
    Haz doble clic para abrirlo
repo-open-repository = Abrir repositorio
repo-fetch-repository = Obtener repositorio
repo-pull-repository = Traer repositorio
repo-open-in-file-manager = Abrir en el gestor de archivos
repo-remove-from-workspace = Quitar del espacio de trabajo
repo-clone-this-repository = Clonar este repositorio
repo-clone = Clonar
repo-use-a-folder-that-already-has = Usar una carpeta que ya tiene este repositorio
repo-locate = Buscar…
repo-unavailable = No disponible
repo-conflicts = Conflictos
repo-clean = Limpio
repo-undo-pick = Deshacer la resolución
repo-redo-pick = Rehacer la resolución
repo-next-unpicked = Siguiente bloque sin resolver
repo-search-output = Buscar en la salida
repo-confirm-output-link = ¿Abrir este enlace del resultado del conflicto en el navegador?
