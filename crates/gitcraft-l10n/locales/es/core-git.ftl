# Spanish. A message missing here shows in English. See docs/TRANSLATING.md.
#
# Undo and Redo name an action as a noun phrase in lower case, after "Deshacer" in the
# Edit menu and after "Deshacer completado:" in notifications.

core-git-the-branch-commit-or-push-destination = La rama, el commit o el destino de envío cambiaron mientras se comprobaba el remoto.
core-git-force-push-requires-a-local-branch = Forzar el envío requiere una rama local.
core-git-the-current-branch-is-no-longer = La rama actual ya no está disponible.
core-git-set-a-single-push-destination-for = Establece un único destino de envío para esta rama antes de forzar un envío.
core-git-this-push-mapping-requires-an-explicit = Esta asignación de envío necesita un destino explícito antes de forzar el envío.
core-git-the-push-destination-could-not-be = No se pudo determinar el destino de envío.
core-git-force-push-requires-a-branch-destination = Forzar el envío requiere una rama de destino.
core-git-force-push-requires-one-explicitly-reviewed = Forzar el envío requiere una única URL de envío revisada explícitamente.
core-git-enter-a-name =
    { $kind ->
        [branch] Escribe un nombre de rama.
       *[tag] Escribe un nombre de etiqueta.
    }
core-git-unknown-git-reference-type = Tipo de referencia de Git desconocido.
core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Escribe un nombre de rama válido. Git reserva los guiones iniciales y algunos caracteres.
       *[tag] Escribe un nombre de etiqueta válido. Git reserva los guiones iniciales y algunos caracteres.
    }
core-git-no-local-changes-to-save = No hay cambios locales que guardar
core-git-there-are-no-changes-to-discard = No hay cambios que descartar.
core-git-resolve-the-conflicts-in-working-changes = Resuelve los conflictos en Cambios de trabajo. Se conservó el stash.
core-git-pulled-successfully-but-reapplying-your-local = Se trajeron los cambios, pero volver a aplicar tus cambios locales provocó conflictos.
core-git-checkout-and-restore-stashed-changes = cambio a { $to } y restauración de los cambios del stash
core-git-undo-checkout = cambio a { $to }
core-git-create-branch = creación de la rama { $name }
core-git-delete-branch = eliminación de la rama { $name }
core-git-undo-rename-branch = cambio de nombre de { $from } a { $to }
core-git-create-tag = creación de la etiqueta { $name }
core-git-undo-reset = restablecimiento
core-git-delete-tag = eliminación de la etiqueta { $name }
core-git-discard-changes = descarte de cambios
core-git-undo-history-exceeds-the-storage-limit = El historial de deshacer supera el límite de almacenamiento.
core-git-undo-history-is-not-a-regular-file = El historial de deshacer no es un archivo normal.
core-git-invalid-undo-storage-path = Ruta de almacenamiento de deshacer no válida.
core-git-operation-branch = Rama
core-git-operation-checkout = Checkout
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configuración
core-git-operation-fetch = Obtener
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspección
core-git-operation-merge = Fusión
core-git-operation-other = Otras
core-git-operation-patch = Parche
core-git-operation-pull = Traer
core-git-operation-push = Enviar
core-git-operation-rebase = Rebase
core-git-operation-remote = Remoto
core-git-operation-repository-setup = Configuración del repositorio
core-git-operation-revert = Reversión
core-git-operation-stage = Preparación
core-git-operation-stash = Stash
core-git-operation-submodule = Submódulo
core-git-operation-tag = Etiqueta
core-git-operation-undo = Deshacer
core-git-operation-working-changes = Cambios de trabajo
core-git-operation-worktree = Worktree
core-git-save-undo-history = Guardar el historial de deshacer
core-git-cancelled = Cancelado
core-git-finish-or-abort-the-current-merge = Termina o cancela la fusión, el rebase o la reaplicación en curso antes de guardar en un stash. Se conservó su estado de conflicto.
core-git-choose-how-to-handle-your-uncommitted = Elige qué hacer con tus cambios sin confirmar antes del checkout.
core-git-could-not-save-local-changes-in =
    No se pudieron guardar los cambios locales en un stash.

    { $message }
core-git-could-not-verify-the-stash-git = No se pudo verificar el stash que creó Git. Revisa Stashes antes de cambiar.
core-git-your-local-changes-are-saved-in = Tus cambios locales están guardados en el stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } ya no está disponible. Actualiza el repositorio y vuelve a intentarlo.
core-git-squashed-review-and-commit-the-staged = Squash de { $ref_name } hecho; revisa y confirma los cambios preparados
core-git-merged = { $ref_name } fusionada
core-git-the-checkout-target-is-unavailable-refresh = El destino del checkout no está disponible. Actualiza el repositorio y vuelve a intentarlo.
core-git-already-checked-out = Ya estás en { $target }
core-git-changes-before-checking-out = Cambios antes de cambiar a { $target }
core-git-checked-out = Cambiado a { $target }
core-git-local-changes-block-this-checkout =
    Hay cambios locales que impiden este checkout.

    { $message }
core-git-that-remote-branch-is-no-longer = Esa rama remota ya no está disponible. Actualiza el repositorio y vuelve a intentarlo.
core-git-local-branch-does-not-track-create = La rama local '{ $local }' no sigue a '{ $remote_branch }'. Crea una rama local con otro nombre a partir del commit remoto seleccionado o cambia explícitamente su upstream antes de cambiar a ella.
core-git-changes-before-checking-out-2 = Cambios antes de cambiar a { $remote_branch }
core-git-the-local-branch-changed-during-checkout = La rama local cambió durante el checkout. Actualiza y vuelve a intentarlo.
core-git-the-local-branch-is-checked-out =
    { $error }

    Estás en la rama local { $local }.
core-git-the-local-branch-changed-during-the = La rama local cambió durante el avance rápido. Actualiza y revisa su estado actual.
core-git-checked-out-and-fast-forwarded-it = Cambiado a { $local } y avanzado rápidamente hasta { $remote_branch }
core-git-fast-forwarded-to = { $local } avanzada rápidamente hasta { $remote_branch }
core-git-undo-fast-forward = avance rápido de { $branch }
core-git-checked-out-2 = Cambiado a { $local }
core-git-is-already-up-to-date-with = { $local } ya está al día con { $remote_branch }.
core-git-is-ahead-of = { $local } va por delante de { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } se ha separado de { $remote_branch }. Fusiona o haz rebase para combinarlas.
core-git-checked-out-3 = Cambiado a { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } cambió durante el checkout, así que { $local } no se vinculó a ella. Vuelve a cambiar a la rama para vincularla.
core-git-could-not-be-linked-to = { $message } No se pudo vincular { $local } a { $remote_branch }: { $detail }
core-git-linked-to = { $local } vinculada a { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Elige un padre de este commit de fusión (1–{ $count }).
core-git-cherry-picked-commit = Commit aplicado con cherry-pick
core-git-reverted-commit = Commit revertido
core-git-the-selected-stash-no-longer-exists = El stash seleccionado ya no existe. Actualiza la lista de stashes y vuelve a intentarlo.
core-git-staged = Preparado
core-git-unstaged = Retirado
core-git-staged-all-changes = Todos los cambios preparados
core-git-unstaged-all-changes = Todos los cambios retirados
core-git-the-file-has-no-containing-folder = El archivo no está dentro de ninguna carpeta.
core-git-only-regular-files-inside-the-current = Solo se pueden eliminar archivos normales dentro del directorio de trabajo actual.
core-git-this-file-is-no-longer-in = Este archivo ya no está en los cambios de trabajo. Actualiza antes de eliminarlo.
core-git-could-not-delete = No se pudo eliminar { $file }: { $error }
core-git-deleted-from-the-working-directory = { $file } eliminado del directorio de trabajo
core-git-the-working-changes-no-longer-match = Los cambios de trabajo ya no coinciden con esta vista previa. Vuelve a revisarlos antes de descartar.
core-git-restored-discarded-changes = Cambios descartados restaurados
core-git-resolve-and-stage-every-conflicted-file = Resuelve y prepara cada archivo en conflicto antes de confirmar. Confirmar todo no puede resolver conflictos automáticamente.
core-git-type-a-commit-summary-first = Escribe primero un resumen del commit
core-git-amend-commit = enmienda del commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Commit anterior enmendado
core-git-committed = Confirmado
core-git-the-pull-request-has-an-invalid = El pull request tiene un commit de origen no válido.
core-git-the-pull-request-changed-during-checkout = El pull request cambió durante el checkout. Actualízalo y vuelve a intentarlo.
core-git-checked-out-the-pull-requests-source = Checkout del commit de origen del pull request hecho
core-git-created-branch-but-could-not-check =
    Se creó la rama { $name }, pero no se pudo cambiar a ella.

    { $message }
core-git-created-and-checked-out = { $name } creada y en uso
core-git-created-branch = Rama { $name } creada
core-git-the-local-branch-is-protected-or = La rama local está protegida o ya no coincide con el commit fusionado.
core-git-deleted = { $name } eliminada
core-git-the-remote-branch-is-no-longer = La rama remota ya no está configurada.
core-git-the-remote-branch-name-is-invalid = El nombre de la rama remota no es válido.
core-git-deleted-2 = { $remote_branch } eliminada
core-git-the-branchs-upstream-changed-refresh-and = El upstream de la rama cambió. Actualiza y vuelve a intentarlo.
core-git-the-branchs-upstream-configuration-has-several = La configuración del upstream de la rama tiene varias entradas. Corrígela antes de eliminar la rama remota.
core-git-the-branchs-upstream-isnt-a-remote = El upstream de la rama no es una rama remota.
core-git-pushes-to-several-or-no-addresses = { $remote } envía a varias direcciones o a ninguna. Elimina { $remote_branch } por separado.
core-git-could-not-check-s-default-branch = No se pudo comprobar la rama predeterminada de { $remote }, así que no se eliminó nada: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } no indica una rama predeterminada, así que no se eliminó nada. Elimina { $remote_branch } por separado.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } es la rama predeterminada del remoto. Elimina solo { $name } o cambia antes la rama predeterminada en el servicio de alojamiento.
core-git-deleted-locally-could-not-delete = { $name } eliminada localmente. No se pudo eliminar { $remote_branch }: { $message }
core-git-deleted-and = { $name } y { $remote_branch } eliminadas
core-git-renamed-to = { $old } renombrada a { $new }
core-git-created-tag = Etiqueta { $name } creada
core-git-deleted-tag = Etiqueta { $name } eliminada
core-git-choose-a-valid-tag-name = Elige un nombre de etiqueta válido.
core-git-the-selected-remote-no-longer-exists = El remoto seleccionado ya no existe.
core-git-local-tag-no-longer-exists = La etiqueta local { $name } ya no existe.
core-git-pushed-tag =
    { $action ->
        [delete] Etiqueta { $name } eliminada de { $remote }
       *[push] Etiqueta { $name } enviada a { $remote }
    }
core-git-fetched-all-remotes = Se obtuvo de todos los remotos
core-git-check-out-a-local-branch-before = Cambia a una rama local antes de traer.
core-git-set-an-upstream-branch-before-pulling = Establece una rama upstream antes de traer.
core-git-pulled-fast-forward-only = Cambios traídos (solo avance rápido)
core-git-pulled-rebase = Cambios traídos (rebase)
core-git-pulled = Cambios traídos
core-git-pull-local-branch = traer (rama local)
core-git-review-the-branch-and-destination-again = Vuelve a revisar la rama y el destino antes de forzar un envío.
core-git-the-branch-commit-push-destination-or = La rama, el commit, el destino de envío o la punta remota cambiaron después de confirmar. Vuelve a revisar el envío.
core-git-pushed-the-reviewed-commit = Se envió el commit revisado
core-git-push-is-not-available-when-in = Enviar no está disponible con un HEAD separado
core-git-this-repository-has-no-remote-to = Este repositorio no tiene ningún remoto al que enviar. Añade uno primero.
core-git-pushed-2 = { $branch } enviada
core-git-force-pushed = Envío forzado de { $name } hecho
core-git-local-branch-no-longer-exists = La rama local { $branch } ya no existe.
core-git-choose-a-server-remote-for-this = Elige un remoto de servidor para esta rama antes de enviar.
core-git-the-branch-upstream-must-point-to = El upstream de la rama debe apuntar a una rama remota.
core-git-the-branch-no-longer-exists = La rama ya no existe.
core-git-the-branchs-upstream-changed-during-the = El upstream de la rama cambió durante la obtención. Vuelve a intentarlo.
core-git-the-branch-or-its-upstream-no = La rama o su upstream ya no existen.
core-git-is-up-to-date-with = { $branch } está al día con { $ref_name }
core-git-stashed-changes = Cambios guardados en un stash
core-git-finish-or-abort-the-current-git = Termina o cancela la operación de Git en curso antes de guardar un fragmento en un stash.
core-git-stashed-the-selected-changes = Cambios seleccionados guardados en un stash
core-git-popped-stash = Stash recuperado
core-git-applied-stash = Stash aplicado
core-git-created-from-stash = { $name } creada a partir del stash
core-git-resolve-the-unmerged-files-before-deleting = Resuelve los archivos sin fusionar antes de eliminar el stash.
core-git-deleted-stash = Stash eliminado
core-git-choose-a-soft-mixed-or-hard = Elige un restablecimiento soft, mixed o hard.
core-git-reset-branch = Rama restablecida
core-git-rebase-onto = rebase sobre { $ref_name }
core-git-rebased-onto = Rebase sobre { $ref_name } hecho
core-git-the-git-operation-changed-review-the = La operación de Git cambió. Revisa el estado actual antes de cancelarla.
core-git-merge-aborted = Fusión cancelada
core-git-unsupported-recovery-command = Comando de recuperación no compatible.
core-git-git-operation-updated = Operación de Git actualizada
core-git-rebase-aborted = Rebase cancelado
core-git-rebase-paused-amend-or-split-the = Rebase en pausa. Enmienda o divide el commit y luego elige Continuar rebase.
core-git-undo-rebase = rebase
core-git-rebase-continued = Rebase reanudado
core-git-skipped-commit = Commit omitido
core-git-remote-refs-changed = Las referencias remotas cambiaron
core-git-reset-the-current-bisect-before-starting = Restablece el bisect actual antes de iniciar otro.
core-git-no-bisect-is-in-progress = No hay ningún bisect en curso.
core-git-finish-the-current-git-operation-and = Termina primero la operación de Git en curso y confirma o guarda en un stash los cambios con seguimiento.
core-git-choose-a-commit-for-this-bisect = Elige un commit para este paso del bisect.
core-git-git-could-not-resolve-the-selected = Git no pudo resolver el commit seleccionado.
core-git-choose-a-known-good-ancestor-of = Elige un antecesor del commit malo que se sepa bueno.
core-git-the-first-bad-commit-is-known = Ya se conoce el primer commit malo. Restablece este bisect para terminar.
core-git-unknown-bisect-action = Acción de bisect desconocida.
core-git-bisect-reset = Bisect restablecido
core-git-bisect-updated = Bisect actualizado
core-git-repository-maintenance-completed = Mantenimiento del repositorio completado
core-git-commit-graph-updated = Gráfico de commits actualizado
core-git-choose-a-supported-maintenance-task = Elige una tarea de mantenimiento compatible.
core-git-choose-an-existing-remote = Elige un remoto existente.
core-git-this-fetch-option-is-no-longer = Esta opción de obtención ya no está disponible para el remoto seleccionado.
core-git-fetched-repository-history = Historial del repositorio obtenido
core-git-fetched = Obtenido de { $remote }: { $changes }
core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } rama actualizada
               *[other] { $count } ramas actualizadas
            }
        [added]
            { $count ->
                [one] { $count } rama añadida
               *[other] { $count } ramas añadidas
            }
       *[deleted]
            { $count ->
                [one] { $count } rama eliminada
               *[other] { $count } ramas eliminadas
            }
    }
core-git-fetched-remote-branches-already-up-to = Obtenido de { $remote }: las ramas remotas ya estaban al día
core-git-fetched-2 = Obtenido de { $remote }
core-git-remote-updated = Remoto actualizado
core-git-removed-remote = Remoto { $name } eliminado
core-git-worktree-created-at = Worktree creado en { $path }
core-git-worktree-locked = Worktree bloqueado
core-git-worktree-unlocked = Worktree desbloqueado
core-git-submodule-added = Submódulo añadido
core-git-submodules-updated = Submódulos actualizados
core-git-updated-the-submodule-url = URL del submódulo actualizada
core-git-the-submodule-has-local-work-commit = El submódulo tiene trabajo local. Confírmalo, guárdalo en un stash o haz una copia de seguridad antes de eliminarlo.
core-git-the-submodule-folder-contains-local-files = La carpeta del submódulo contiene archivos locales. Haz una copia de seguridad antes de eliminarlo.
core-git-removed-submodule = Submódulo { $path } eliminado
core-git-its-upstream-changed = { $branch } (su upstream cambió)
core-git-deleted-branches =
    { $count ->
        [one] { $count } rama eliminada
       *[other] { $count } ramas eliminadas
    }
core-git-could-not-delete-2 = No se pudo eliminar: { $failed }
core-git-opening-in-the-diff-tool = Abriendo { $file } en la herramienta de diff
core-git-opening-in-the-merge-tool = Abriendo { $file } en la herramienta de fusión
core-git-the-branch-changed-while-recompose-was = La rama cambió mientras Recomponer estaba abierto. Vuelve a revisar los cambios.
core-git-the-staged-files-changed-while-recompose = Los archivos preparados cambiaron mientras Recomponer estaba abierto. Vuelve a revisar los cambios.
core-git-the-proposed-commits-no-longer-cover = Los commits propuestos ya no cubren los archivos que hay que recomponer.
core-git-partially-composed-commits = commits compuestos en parte
core-git-commit-of-completed-commits-remain-and = Commit { $number } de { $total }: { $message }. Los commits completados se mantienen y se pueden deshacer.
core-git-the-recomposed-tree-differs-from-the = El árbol recompuesto es distinto del original
core-git-composed-commits =
    { $count ->
        [one] { $count } commit compuesto
       *[other] { $count } commits compuestos
    }
core-git-created-commits =
    { $count ->
        [one] { $count } commit creado
       *[other] { $count } commits creados
    }
core-git-stash-the-selected-rename-by-itself = Guarda el cambio de nombre seleccionado en un stash por separado.
core-git-discard-the-selected-rename-by-itself = Descarta el cambio de nombre seleccionado por separado.
core-git-stashed-rename-to = Cambio de nombre a { $destination } guardado en un stash
core-git-stashed-1-file = 1 archivo guardado en un stash
core-git-cannot-stash-changes-one-of-the = no se pueden guardar los cambios en un stash: uno de los archivos no tiene cambios que guardar.
core-git-stashed-files =
    { $count ->
        [one] { $count } archivo guardado en un stash
       *[other] { $count } archivos guardados en un stash
    }
core-git-commit-or-unstage-your-staged-changes = Confirma o retira tus cambios preparados antes de aplicar un archivo del stash.
core-git-stash-or-commit-the-current-changes = Guarda en un stash o confirma los cambios actuales de { $path } antes de aplicar su versión del stash.
core-git-took-from-the-stash = { $path } tomado del stash
core-git-that-change-could-not-be-found = No se encontró ese cambio en el commit.
core-git-could-not-revert-the-hunk-has = No se pudo revertir el fragmento: { $error } ({ $file } ha cambiado desde ese commit)
core-git-revert-hunk-in = reversión de un fragmento de { $file }
core-git-reverted-the-change-in-it-is = Se revirtió el cambio en { $file }; ahora es un cambio sin confirmar
core-git-the-hunk-could-not-be-reverted = No se pudo revertir el fragmento porque { $file } ha cambiado desde entonces: { $error }
core-git-patch-applied = Parche aplicado
core-git-git-lfs-enabled-for-this-repository = Git LFS activado en este repositorio
core-git-lfs-now-tracks = LFS ahora sigue { $pattern }
core-git-lfs-no-longer-tracks = LFS ya no sigue { $pattern }
core-git-lfs-files-downloaded = Archivos LFS descargados
core-git-download-lfs-object = Descargar objeto LFS
core-git-lfs-object-downloaded-to-the-local = Objeto LFS descargado en la caché local
core-git-restore-lfs-file = Restaurar archivo LFS
core-git-restored-the-lfs-working-file = Archivo de trabajo LFS restaurado
core-git-cache-cleanup-requires-a-remote-that = Limpiar la caché requiere un remoto compatible con la verificación batch de Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = La caché de LFS cambió. Vuelve a previsualizar la limpieza antes de podar.
core-git-git-lfs-cache-cleaned-up = Caché de Git LFS limpiada
core-git-locked = { $path } bloqueado
core-git-unlocked = { $path } desbloqueado
core-git-added-to-gitignore = { $pattern } añadido a .gitignore
core-git-sparse-checkout-updated = Checkout parcial actualizado
core-git-sparse-checkout-turned-off = Checkout parcial desactivado
core-git-gitflow-has-been-initialized = Gitflow se ha inicializado
core-git-started =
    { $kind ->
        [feature] Funcionalidad '{ $name }' iniciada
        [release] Release '{ $name }' iniciada
       *[hotfix] Corrección urgente '{ $name }' iniciada
    }
core-git-a-branch-or-tag-changed-after = Una rama o una etiqueta cambió después de la revisión. Vuelve a abrir la vista previa del cierre de Gitflow.
core-git-finished =
    { $kind ->
        [feature] Funcionalidad '{ $name }' terminada
        [release] Release '{ $name }' terminada
       *[hotfix] Corrección urgente '{ $name }' terminada
    }
core-git-choose-a-commit-on-the-checked = Elige un commit de la rama actual para corregirlo con fixup.
core-git-finish-the-current-git-operation-before = Termina la operación de Git en curso antes de crear un commit fixup.
core-git-fixup-commit = commit fixup
core-git-created-fixup-commit-from-staged-changes = Commit fixup creado a partir de los cambios preparados
core-git-the-branch-tip-or-base-changed = La rama, la punta o la base cambiaron después de preparar este plan. Vuelve a abrir el planificador y revisa el historial actual.
core-git-interactive-rebase = rebase interactivo
core-git-rebase-complete = Rebase completado
core-git-the-rebase-paused-check-conflicts-or = El rebase está en pausa. Revisa los conflictos o el registro de actividad de Git y luego continúa, omite o cancela el rebase.
core-git-the-cherry-pick-target-changed-review = El destino del cherry-pick cambió. Vuelve a revisar los commits seleccionados.
core-git-interactive-cherry-pick = cherry-pick interactivo
core-git-cherry-pick-complete = Cherry-pick completado
core-git-choose-the-files-to-restore = Elige los archivos que quieres restaurar.
core-git-none-of-these-files-exist-in = Ninguno de estos archivos existe en ese commit.
core-git-the-changes-were-kept-in-stashes = Los cambios se conservaron en Stashes. No se pudo guardar la copia de seguridad de la restauración: { $message }
core-git-restored-files-from =
    { $count ->
        [one] { $count } archivo restaurado desde { $commit }
       *[other] { $count } archivos restaurados desde { $commit }
    }
core-git-choose-current-or-incoming-conflict-contents = Elige el contenido actual o el entrante del conflicto.
core-git-is-no-longer-an-unresolved-file = { $path } ya no es un archivo sin resolver. Actualiza primero sus cambios.
core-git-could-not-back-up = No se pudo hacer una copia de seguridad de { $path }: { $error }
core-git-could-not-restore-original-contents-are =
    { $message }
    No se pudo restaurar { $path }: { $error }. El contenido original se conserva en { $recovery }
core-git-took-current = Se tomó el actual
core-git-took-incoming = Se tomó el entrante
core-git-marked-resolved = Marcado como resuelto
core-git-marked-conflicted = Marcado como en conflicto
core-git-conflict-content-cannot-be-decoded = El contenido del conflicto tiene bytes que no se pueden decodificar. Elige la codificación del repositorio o convierte explícitamente la salida revisada a UTF-8.
core-git-saved-and-resolved = { $file } guardado y resuelto
core-git-the-branch-or-target-no-longer = La rama o el destino ya no existen. Actualiza el repositorio y vuelve a intentarlo.
core-git-fast-forwarded-to-2 = { $ref_name } avanzada rápidamente hasta { $target }
core-git-open-the-worktree-that-has-checked = Abre el worktree que tiene { $ref_name } en checkout antes de hacer avance rápido.
core-git-cannot-be-fast-forwarded-to = { $ref_name } no puede avanzar rápidamente hasta { $target }.
core-git-upstream-removed = Upstream quitado
core-git-now-tracks = { $branch } ahora sigue a { $upstream }
core-git-stash-message-updated = Mensaje del stash actualizado
core-git-remote-added = Remoto añadido
core-git-undo-discard =
    { $what ->
        [lines] descarte de líneas en { $file }
       *[hunk] descarte de un fragmento en { $file }
    }
core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Líneas preparadas
               *[hunk] Fragmento preparado
            }
        [unstage]
            { $what ->
                [lines] Líneas retiradas
               *[hunk] Fragmento retirado
            }
       *[discard]
            { $what ->
                [lines] Líneas descartadas
               *[hunk] Fragmento descartado
            }
    }
core-git-select-commits-to-cherry-pick = Selecciona los commits que quieres aplicar con cherry-pick.
core-git-this-selection-includes-a-merge-commit = Esta selección incluye un commit de fusión. Aplícalo con cherry-pick por separado para elegir su padre principal.
core-git-cherry-picked-commits =
    { $count ->
        [one] { $count } commit aplicado con cherry-pick
       *[other] { $count } commits aplicados con cherry-pick
    }
core-git-auto-fetch-timed-out-fetch-manually = Se agotó el tiempo de la obtención automática. Obtén manualmente para reintentar.
core-git-auto-fetch-failed-fetch-manually-for = La obtención automática falló. Obtén manualmente para ver más información.
core-git-removed-stale-worktree-registration = Se eliminó el registro obsoleto del worktree.
core-git-this-worktree-is-no-longer-stale = Este worktree ya no está obsoleto o su enlace de Git cambió. Actualiza y vuelve a revisar la eliminación.
core-git-worktree-removed = Worktree eliminado.
core-git-this-worktree-or-its-branch-changed = Este worktree o su rama cambiaron. Actualiza y vuelve a revisar la eliminación.
core-git-the-branchs-upstream-changed-refresh-and-2 = El upstream de la rama cambió. Actualiza y vuelve a revisar la eliminación.
core-git-could-not-delete-3 = { $message } No se pudo eliminar { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } eliminada localmente. No se pudo eliminar la rama remota: { $detail }
core-git-deleted-4 = { $message } { $branch } eliminada.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Aún quedan cambios sin resolver en Cambios de trabajo.
core-git-working-tree-is-clean = { $operation }. El árbol de trabajo está limpio.
core-git-review-working-changes-staged-and-unstaged =
    { $operation }. Revisa Cambios de trabajo. { $staged_count ->
        [one] Queda { $staged_count } entrada preparada
       *[other] Quedan { $staged_count } entradas preparadas
    } y { $unstaged_count } sin preparar.
core-git-refresh-working-changes-to-verify-what = { $operation }. Actualiza Cambios de trabajo para comprobar lo que queda.
core-git-stash-git-saved-the-local-tracked = Stash · Git guardó temporalmente los cambios locales con seguimiento.
core-git-pull-integration-stopped-on-conflicts = Traer · La integración se detuvo por conflictos.
core-git-pull-the-command-stopped-see-the = Traer · El comando se detuvo. Consulta la salida de Git más abajo.
core-git-pull-the-branch-tip-stayed-the = Traer · La punta de la rama no cambió.
core-git-pull-updated-the-checked-out-branch = Traer · Se actualizó la rama actual.
core-git-reapply-git-hit-conflicts-and-kept = Reaplicar · Git encontró conflictos y guardó una copia en Stashes.
core-git-reapply-git-hit-conflicts-look-in = Reaplicar · Git encontró conflictos. Busca la copia conservada en Stashes.
core-git-reapply-git-restored-the-local-changes = Reaplicar · Git restauró los cambios locales.
core-git-reapply-git-did-not-report-a = Reaplicar · Git no informó de que la restauración terminara.
core-git-pull = Traer · { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Confirma o retira tus cambios preparados antes de restaurar este cambio de nombre del stash.
core-git-resolve-the-existing-conflicts-before-restoring = Resuelve los conflictos existentes antes de restaurar otro stash.
core-git-the-stash-list-changed-select-the = La lista de stashes cambió. Vuelve a seleccionar el stash antes de restaurarlo.
core-git-git-could-not-restore-the-original = { $success }. Git no pudo restaurar el estado de preparación original.
core-git-cannot-discard-changes-while-is-in = No se pueden descartar los cambios mientras «{ $path }» está en uso. Cierra el programa que lo usa y vuelve a intentarlo.
core-git-git-saved-a-backup-in-stashes =
    Git guardó una copia de seguridad en Stashes antes de que fallara la limpieza. Puede que algunos cambios ya se hayan eliminado.
    { $message }
core-git-discarded-changes-a-backup-is-available = Cambios descartados. Hay una copia de seguridad disponible en Acciones.
core-git-discarded-changes-the-backup-was-kept = Cambios descartados. La copia de seguridad se conservó en Stashes.
core-git-return-to-the-original-branch-and = Vuelve a la rama y al commit originales antes de deshacer o rehacer esta acción; el repositorio ha cambiado.
core-git-this-branch-or-its-settings-changed = Esta rama o su configuración cambiaron después de Deshacer; no se eliminará.
core-git-the-deleted-branch-or-its-settings = La rama eliminada o su configuración se volvieron a crear desde fuera. No se sobrescribirán.
core-git-the-renamed-branch-moved-or-no = La rama renombrada se movió o ya no existe.
core-git-this-branch-has-changed-since-the = Esta rama cambió desde la acción registrada; no se eliminarán sus commits nuevos.
core-git-return-to-the-created-branch-before = Vuelve a la rama creada antes de deshacer su creación.
core-git-return-to-the-original-checkout-before = Vuelve al checkout original antes de rehacer la creación de la rama.
core-git-return-to-the-branch-and-commit = Vuelve a la rama y al commit donde se hizo este restablecimiento antes de deshacerlo o rehacerlo.
core-git-stash-or-commit-your-changes-before = Guarda en un stash o confirma tus cambios antes de deshacer o rehacer un restablecimiento hard.
core-git-the-working-tree-changed-after-undo = El árbol de trabajo cambió después de Deshacer. Vuelve a descartar los archivos que querías en lugar de rehacer esta acción.
core-git-check-out-another-branch-before-undoing = Cambia a otra rama antes de deshacer o rehacer este avance rápido.
core-git-the-branch-moved-after-this-fast = La rama se movió después de este avance rápido; no se deshará ni se rehará.
core-git-the-checkout-stash-is-no-longer = El stash del checkout ya no está en Stashes.
core-git-could-not-find-the-checkout-stash = No se encontró el stash del checkout: { $error }
core-git-the-working-tree-has-changes-or = El árbol de trabajo tiene cambios o no se pudo comprobar. Se conservó el stash.
core-git-could-not-restore-the-checkout-stash = No se pudo restaurar el stash del checkout. Se conservó. { $message }
core-git-restored-the-stashed-changes = Cambios del stash restaurados.
core-git-restored-the-stashed-changes-review-stashes = Cambios del stash restaurados. Revisa Stashes para ver la copia guardada.
core-git-nothing-to-undo = Nada que deshacer
core-git-undo-successful = Deshacer completado: { $label }
core-git-undo-failed = No se pudo deshacer: { $message }
core-git-nothing-to-redo = Nada que rehacer
core-git-redo-successful = Rehacer completado: { $label }
core-git-redo-failed = No se pudo rehacer: { $message }
core-git-cannot-safely-verify-a-non-utf = No se puede verificar con seguridad un nombre de archivo que no es UTF-8 para Rehacer.
core-git-saved-tag-target-invalid = El destino guardado de la etiqueta no es válido. La etiqueta no se modificó.
core-git-persistent-undo-unavailable = No se pudo cargar el historial de deshacer guardado en { $path }: { $error }. Se conservan los archivos existentes. Corrige el problema de almacenamiento y reinicia GitCraft antes de guardar el historial.
core-git-show-whitespace-changes-to-change-parts = Muestra todos los cambios de espacios en blanco para preparar, descartar, guardar en un stash o revertir parte de este diff.
core-git-select-paths-first = Selecciona al menos un archivo.
core-git-resolution-saved-not-staged = Se guardó { $file }, pero GitCraft no pudo preparar la resolución. Revisa el archivo y el índice. { $message }
core-git-keep-one-commit = Conserva al menos un commit al reescribir toda la rama.
core-git-empty-pick = No quedan cambios que confirmar en este cherry-pick. Elige Omitir commit para avanzar.
core-git-revert-side = Reversión de { $subject }
core-git-pick-paused = Cherry-pick en pausa. Resuelve los conflictos y continúa u omite este commit.
core-git-stash-path-collision = Mueve o cambia el nombre de { $file } antes de restaurar este stash. Un archivo sin seguimiento del stash sobrescribiría una ruta existente.
core-git-discard-needs-history = Para descartar cambios, GitCraft necesita un commit inicial que le permita hacer una copia de seguridad de tus archivos. Primero crea un commit.
core-git-push-reset-upstreams = Esta rama tiene varias ramas de seguimiento. Elimina la configuración de seguimiento actual, elige una sola rama y vuelve a enviar los cambios.
core-git-pull-upstream-gone = Falta la rama de seguimiento { $upstream }. Actualiza las ramas remotas con Obtener o usa Establecer upstream para elegir otra.
