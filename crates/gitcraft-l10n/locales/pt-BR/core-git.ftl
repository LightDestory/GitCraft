core-git-the-branch-commit-or-push-destination = O destino de branch, commit ou push foi alterado enquanto verificava o remoto.
core-git-force-push-requires-a-local-branch = Push forçado requer um branch local.
core-git-the-current-branch-is-no-longer = O branch atual não está mais disponível.
core-git-set-a-single-push-destination-for = Defina um destino de push único para esta branch antes de forçar um push.
core-git-this-push-mapping-requires-an-explicit = Este push mapping requer um destino explícito antes do force push.
core-git-the-push-destination-could-not-be = O destino do push não pôde ser resolvido.
core-git-force-push-requires-a-branch-destination = Force push requer um destino de branch.
core-git-force-push-requires-one-explicitly-reviewed = Force push requer uma URL de push explicitamente revisada.

core-git-enter-a-name =
    { $kind ->
        [branch] Insira um nome de branch.
       *[tag] Insira um nome de tag.
    }

core-git-unknown-git-reference-type = Tipo de referência Git desconhecido.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Digite um nome de branch válido. Git reserva traços à frente e alguns caracteres.
       *[tag] Digite um nome de tag válido. Git reserva traços iniciais e alguns caracteres.
    }

core-git-no-local-changes-to-save = Nenhuma alteração local para salvar
core-git-there-are-no-changes-to-discard = Não há alterações para descartar.
core-git-resolve-the-conflicts-in-working-changes = Resolva os conflitos em Working Changes. O stash foi mantido.
core-git-pulled-successfully-but-reapplying-your-local = Puxado com sucesso, mas reaplicar suas alterações locais causou conflitos.
core-git-checkout-and-restore-stashed-changes = checkout { $to } e restaurar alterações stashadas
core-git-undo-checkout = Fazer checkout de { $to }
core-git-create-branch = criar branch { $name }
core-git-delete-branch = excluir branch { $name }
core-git-undo-rename-branch = renomear { $from } para { $to }
core-git-create-tag = Criar tag { $name }
core-git-undo-reset = reset
core-git-delete-tag = excluir tag { $name }
core-git-discard-changes = descartar as alterações
core-git-undo-history-exceeds-the-storage-limit = O histórico de desfazer excede o limite de armazenamento.
core-git-undo-history-is-not-a-regular-file = O histórico de desfazer não é um arquivo regular.
core-git-invalid-undo-storage-path = Caminho de armazenamento de desfazer inválido.
core-git-operation-branch = Branch
core-git-operation-checkout = Fazer checkout
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Configuração
core-git-operation-fetch = Fetch
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Inspecionar
core-git-operation-merge = Mesclar
core-git-operation-other = Outros
core-git-operation-patch = Patch
core-git-operation-pull = Pull
core-git-operation-push = Push
core-git-operation-rebase = Rebase
core-git-operation-remote = Remoto
core-git-operation-repository-setup = Configuração do Repositório
core-git-operation-revert = Reverter
core-git-operation-stage = Preparar
core-git-operation-stash = Stash
core-git-operation-submodule = Submódulo
core-git-operation-tag = Tag
core-git-operation-undo = Desfazer
core-git-operation-working-changes = Alterações em trabalho
core-git-operation-worktree = Árvore de trabalho
core-git-save-undo-history = Salvar o histórico de desfazer
core-git-cancelled = Cancelado
core-git-finish-or-abort-the-current-merge = Finalize ou abortar a mesclagem, rebase ou reprodução atual antes de fazer stash. O estado de conflito foi mantido.
core-git-choose-how-to-handle-your-uncommitted = Escolha como lidar com suas alterações não commitadas antes do checkout.

core-git-could-not-save-local-changes-in =
    Não foi possível salvar as alterações locais em um stash.

    { $message }

core-git-could-not-verify-the-stash-git = Não foi possível verificar o stash Git criado. Revise os Stashes antes de mudar.
core-git-your-local-changes-are-saved-in = Suas alterações locais são salvas no stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } não está mais disponível. Atualize o repositório e tente novamente.
core-git-squashed-review-and-commit-the-staged = Mesclar { $ref_name }; revise e faça commit das alterações preparadas
core-git-merged = Mesclar { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = O alvo do checkout não está disponível. Atualize o repositório e tente novamente.
core-git-already-checked-out = Já fez check-out { $target }
core-git-changes-before-checking-out = Alterações antes de fazer o check-out { $target }
core-git-checked-out = Fazendo checkout de { $target }

core-git-local-changes-block-this-checkout =
    As alterações locais bloqueiam este checkout.

    { $message }

core-git-that-remote-branch-is-no-longer = Esse branch remoto não está mais disponível. Atualize o repositório e tente novamente.
core-git-local-branch-does-not-track-create = O branch local '{ $local }' não rastreia '{ $remote_branch }'. Crie um branch local com nome diferente do commit remoto selecionado, ou altere explicitamente seu upstream antes de fazer checkout.
core-git-changes-before-checking-out-2 = Alterações antes de fazer o check-out { $remote_branch }
core-git-the-local-branch-changed-during-checkout = A branch local foi alterada durante o checkout. Atualize e tente novamente.

core-git-the-local-branch-is-checked-out =
    { $error }

    O branch local { $local } é verificado.

core-git-the-local-branch-changed-during-the = O branch local mudou durante o avanço rápido. Atualize e revise seu estado atual.
core-git-checked-out-and-fast-forwarded-it = Verificou { $local } e encaminhou-o para { $remote_branch }
core-git-fast-forwarded-to = Fast-forwarded { $local } para { $remote_branch }
core-git-undo-fast-forward = Avançar { $branch } com fast-forward
core-git-checked-out-2 = Fazendo checkout de { $local }
core-git-is-already-up-to-date-with = { $local } já está atualizado com { $remote_branch }.
core-git-is-ahead-of = { $local } está à frente de { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } divergiu de { $remote_branch }. Mesclar ou rebase para combiná-los.
core-git-checked-out-3 = Checkout de { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } mudou durante o checkout, então { $local } não estava vinculado a ele. Faça o checkout novamente para vinculá-lo.
core-git-could-not-be-linked-to = { $message } { $local } não pôde ser vinculado a { $remote_branch }: { $detail }
core-git-linked-to = Ligado { $local } a { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Escolha um pai deste commit de mesclagem (1–{ $count }).
core-git-cherry-picked-commit = Commit Cherry-picked
core-git-reverted-commit = Commit revertido
core-git-the-selected-stash-no-longer-exists = O stash selecionado não existe mais. Atualize a lista de stashs e tente novamente.
core-git-staged = Preparados
core-git-unstaged = Não preparados
core-git-staged-all-changes = Preparar todas as alterações
core-git-unstaged-all-changes = Despreparar todas as alterações
core-git-the-file-has-no-containing-folder = O arquivo não tem pasta contendo.
core-git-only-regular-files-inside-the-current = Apenas arquivos regulares dentro do diretório de trabalho atual podem ser excluídos.
core-git-this-file-is-no-longer-in = Este arquivo já não está nas alterações de trabalho. Atualize antes de o apagar.
core-git-could-not-delete = Não foi possível excluir { $file }: { $error }
core-git-deleted-from-the-working-directory = Excluído { $file } do diretório de trabalho
core-git-the-working-changes-no-longer-match = As alterações de trabalho não correspondem mais a esta visualização. Revise-as novamente antes de descartá-las.
core-git-restored-discarded-changes = Restaurar alterações descartadas
core-git-resolve-and-stage-every-conflicted-file = Resolva e prepare todos os arquivos em conflito antes de fazer commit. Commit All não resolve conflitos automaticamente.
core-git-type-a-commit-summary-first = Digite um resumo de commit primeiro
core-git-amend-commit = Alterar commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Alterado commit anterior
core-git-committed = Commitado
core-git-the-pull-request-has-an-invalid = A solicitação de pull tem um commit de fonte inválido.
core-git-the-pull-request-changed-during-checkout = O pull request mudou durante o checkout. Atualize-o e tente novamente.
core-git-checked-out-the-pull-requests-source = Checado o commit de origem do pull request

core-git-created-branch-but-could-not-check =
    Criou o branch { $name }, mas não conseguiu fazer o check-out.

    { $message }

core-git-created-and-checked-out = Criado e verificado { $name }
core-git-created-branch = Criado branch { $name }
core-git-the-local-branch-is-protected-or = O branch local está protegido ou não corresponde mais ao commit mesclado.
core-git-deleted = Excluído { $name }
core-git-the-remote-branch-is-no-longer = O branch remoto não está mais configurado.
core-git-the-remote-branch-name-is-invalid = O nome da branch remota é inválido.
core-git-deleted-2 = Excluído { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = O branch upstream foi alterado. Atualize e tente novamente.
core-git-the-branchs-upstream-configuration-has-several = A configuração upstream do branch tem várias entradas. Corrija-as antes de excluir o branch remoto.
core-git-the-branchs-upstream-isnt-a-remote = O branch upstream não é um branch remoto.
core-git-pushes-to-several-or-no-addresses = { $remote } envia para vários ou nenhum endereço. Exclua { $remote_branch } separadamente.
core-git-could-not-check-s-default-branch = Não foi possível verificar o branch padrão do { $remote }, então nada foi excluído: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } não relata um branch padrão, então nada foi excluído. Exclua { $remote_branch } separadamente.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } é o branch padrão do remoto, exclua apenas o { $name } ou altere o branch padrões no serviço de hospedagem primeiro.
core-git-deleted-locally-could-not-delete = Excluído { $name } localmente. Não foi possível excluir { $remote_branch }: { $message }
core-git-deleted-and = Apagados { $name } e { $remote_branch }
core-git-renamed-to = Renomeado de { $old } para { $new }
core-git-created-tag = Criado tag { $name }
core-git-deleted-tag = Tag excluída { $name }
core-git-choose-a-valid-tag-name = Escolha um nome de tag válido.
core-git-the-selected-remote-no-longer-exists = O telecomando selecionado já não existe.
core-git-local-tag-no-longer-exists = A tag local { $name } não existe mais.

core-git-pushed-tag =
    { $action ->
        [delete] Excluir tag { $name } de { $remote }
       *[push] Pushar tag { $name } para { $remote }
    }

core-git-fetched-all-remotes = Obteve todos os controles remotos
core-git-check-out-a-local-branch-before = Confira um branch local antes de puxar.
core-git-set-an-upstream-branch-before-pulling = Defina um branch upstream antes de puxar.
core-git-pulled-fast-forward-only = Puxado (apenas avanço rápido)
core-git-pulled-rebase = Pulled (rebase) (em inglês)
core-git-pulled = Puxar
core-git-pull-local-branch = pull (brancha local)
core-git-review-the-branch-and-destination-again = Revise a branch e o destino novamente antes de forçar um push.
core-git-the-branch-commit-push-destination-or = A branch, commit, destino de push ou ponta remota mudou após a confirmação. Revise o push novamente.
core-git-pushed-the-reviewed-commit = Enviado o commit revisado
core-git-push-is-not-available-when-in = O push não está disponível quando em um estado HEAD separado
core-git-this-repository-has-no-remote-to = Este repositório não tem nenhum remoto para fazer push. Adicione um primeiro.
core-git-pushed-2 = Enviado { $branch }
core-git-force-pushed = Forçado o push de { $name }
core-git-local-branch-no-longer-exists = A branch local { $branch } não existe mais.
core-git-choose-a-server-remote-for-this = Escolha um servidor remoto para este branch antes de fazer o push.
core-git-the-branch-upstream-must-point-to = O branch upstream deve apontar para um branch remoto.
core-git-the-branch-no-longer-exists = A branch não existe mais.
core-git-the-branchs-upstream-changed-during-the = O upstream do branch mudou durante o fetch. Tente novamente.
core-git-the-branch-or-its-upstream-no = O branch ou seu upstream não existe mais.
core-git-is-up-to-date-with = { $branch } está atualizado com { $ref_name }
core-git-stashed-changes = Alterações no stash
core-git-finish-or-abort-the-current-git = Finalize ou abortar a operação Git atual antes de fazer stash de um hunk.
core-git-stashed-the-selected-changes = Stash dos arquivos selecionados
core-git-popped-stash = Recuperar stash
core-git-applied-stash = Aplicado stash
core-git-created-from-stash = Criado { $name } a partir do stash
core-git-resolve-the-unmerged-files-before-deleting = Resolva os arquivos desmercados antes de excluir o stash.
core-git-deleted-stash = Excluído stash
core-git-choose-a-soft-mixed-or-hard = Escolha uma redefinição suave, mista ou dura.
core-git-reset-branch = Redefinir branch
core-git-rebase-onto = rebase em { $ref_name }
core-git-rebased-onto = Rebaseado em { $ref_name }
core-git-the-git-operation-changed-review-the = A operação Git mudou. Revise o estado atual antes de abortar.
core-git-merge-aborted = Merge abortado
core-git-unsupported-recovery-command = Comando de recuperação não suportado.
core-git-git-operation-updated = Operação Git atualizada
core-git-rebase-aborted = Rebase abortado
core-git-rebase-paused-amend-or-split-the = Altere ou divida o commit e, em seguida, escolha Continuar Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Rebase continuado
core-git-skipped-commit = Commit pulado
core-git-remote-refs-changed = Referenciais remotos alterados
core-git-reset-the-current-bisect-before-starting = Redefinir a bisect atual antes de iniciar outra.
core-git-no-bisect-is-in-progress = Nenhuma bisect está em andamento.
core-git-finish-the-current-git-operation-and = Termine a operação Git atual e faça commit ou stash das alterações rastreadas primeiro.
core-git-choose-a-commit-for-this-bisect = Escolha um commit para esta etapa de bisect.
core-git-git-could-not-resolve-the-selected = O Git não pôde resolver o commit selecionado.
core-git-choose-a-known-good-ancestor-of = Escolha um ancestral conhecido-bom do commit ruim.
core-git-the-first-bad-commit-is-known = O primeiro commit ruim é conhecido. Resete esta bisect para terminar.
core-git-unknown-bisect-action = Ação de bisecto desconhecida.
core-git-bisect-reset = Bissect reset
core-git-bisect-updated = Bisect atualizado
core-git-repository-maintenance-completed = Manutenção do repositório concluída
core-git-commit-graph-updated = Commit gráfico atualizado
core-git-choose-a-supported-maintenance-task = Escolha uma tarefa de manutenção suportada.
core-git-choose-an-existing-remote = Escolha um controle remoto existente.
core-git-this-fetch-option-is-no-longer = Esta opção de fetch não está mais disponível para o remote selecionado.
core-git-fetched-repository-history = Histórico de repositório obtido
core-git-fetched = Fetch de { $remote } concluído: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
                [one] { $count } branch atualizado
               *[other] { $count } branches atualizados
            }
        [added]
            { $count ->
                [one] { $count } branch adicionado
               *[other] { $count } branches adicionados
            }
       *[deleted]
            { $count ->
                [one] { $count } branch excluído
               *[other] { $count } branches excluídos
            }
    }

core-git-fetched-remote-branches-already-up-to = Fetch de { $remote }: branches remotas já estão atualizadas
core-git-fetched-2 = Fetch de { $remote }
core-git-remote-updated = Remote atualizado
core-git-removed-remote = Removido remoto { $name }
core-git-worktree-created-at = Worktree criado em { $path }
core-git-worktree-locked = Worktree bloqueado
core-git-worktree-unlocked = Worktree desbloqueado
core-git-submodule-added = Submódulo adicionado
core-git-submodules-updated = Submódulos atualizados
core-git-updated-the-submodule-url = Atualizado o URL do submódulo
core-git-the-submodule-has-local-work-commit = O submódulo tem trabalho local. Faça commit, stash ou faça backup antes de removê-lo.
core-git-the-submodule-folder-contains-local-files = A pasta do submódulo contém arquivos locais. Faça backup deles antes de removê-lo.
core-git-removed-submodule = Removido submódulo { $path }
core-git-its-upstream-changed = { $branch } (seu upstream mudou)

core-git-deleted-branches =
    { $count ->
        [one] Excluído { $count } branch
       *[other] Excluídos { $count } branches
    }

core-git-could-not-delete-2 = Não foi possível excluir: { $failed }
core-git-opening-in-the-diff-tool = Abrir { $file } na ferramenta de diff
core-git-opening-in-the-merge-tool = Abrir { $file } na ferramenta de mesclagem
core-git-the-branch-changed-while-recompose-was = O branch foi alterado enquanto o Recompose estava aberto. Revise as alterações novamente.
core-git-the-staged-files-changed-while-recompose = Os arquivos preparados foram alterados enquanto o Recompose estava aberto. Revise as alterações novamente.
core-git-the-proposed-commits-no-longer-cover = Os commits propostos não cobrem mais os arquivos a serem recompostos.
core-git-partially-composed-commits = Commits parcialmente compostos
core-git-commit-of-completed-commits-remain-and = Commit { $number } de { $total }: { $message }. Commits concluídos permanecem e podem ser desfeitos.
core-git-the-recomposed-tree-differs-from-the = A árvore recomposta difere da original

core-git-composed-commits =
    { $count ->
        [one] { $count } commit composto
       *[other] { $count } commits compostos
    }

core-git-created-commits =
    { $count ->
        [one] Criado { $count } commit
       *[other] Criado { $count } commits
    }

core-git-stash-the-selected-rename-by-itself = Coloque apenas a renomeação selecionada em um stash separado.
core-git-discard-the-selected-rename-by-itself = Descartar o renome selecionado por si só.
core-git-stashed-rename-to = Stash renomeação para { $destination }
core-git-stashed-1-file = 1 arquivo stashado
core-git-cannot-stash-changes-one-of-the = não pode fazer stash das alterações - um dos arquivos não tem alterações para fazer stash.

core-git-stashed-files =
    { $count ->
        [one] { $count } arquivo stashado
       *[other] { $count } arquivos stashados
    }

core-git-commit-or-unstage-your-staged-changes = Faça commit ou desprepare suas alterações preparadas antes de aplicar um arquivo stashado.
core-git-stash-or-commit-the-current-changes = Faça stash ou commit das alterações atuais em { $path } antes de aplicar sua versão stashada.
core-git-took-from-the-stash = Pegou { $path } do stash
core-git-that-change-could-not-be-found = Essa alteração não pôde ser encontrada no commit.
core-git-could-not-revert-the-hunk-has = Não foi possível reverter o pedaço: { $error } ({ $file } mudou desde esse commit)
core-git-revert-hunk-in = revert hunk em { $file }
core-git-reverted-the-change-in-it-is = Reverteu a alteração em { $file }; agora é uma alteração não confirmada
core-git-the-hunk-could-not-be-reverted = O pedaço não pôde ser revertido porque { $file } mudou desde: { $error }
core-git-patch-applied = Patch aplicado
core-git-git-lfs-enabled-for-this-repository = Git LFS habilitado para este repositório
core-git-lfs-now-tracks = LFS agora rastreia { $pattern }
core-git-lfs-no-longer-tracks = LFS não rastreia mais { $pattern }
core-git-lfs-files-downloaded = Arquivos LFS baixados
core-git-download-lfs-object = Baixar LFS object
core-git-lfs-object-downloaded-to-the-local = Objeto LFS baixado para o cache local
core-git-restore-lfs-file = Restaurar arquivo LFS
core-git-restored-the-lfs-working-file = Restaurou o arquivo de trabalho LFS
core-git-cache-cleanup-requires-a-remote-that = A limpeza de cache requer um remoto que suporte a verificação em lote do Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = O cache do LFS mudou. Visualize a limpeza novamente antes de podar.
core-git-git-lfs-cache-cleaned-up = Cache do Git LFS limpo
core-git-locked = { $path } bloqueado
core-git-unlocked = Desbloqueado { $path } vezes
core-git-added-to-gitignore = Adicionado { $pattern } para .gitignore
core-git-sparse-checkout-updated = Sparse checkout atualizado
core-git-sparse-checkout-turned-off = Sparse checkout desligado
core-git-gitflow-has-been-initialized = O Gitflow foi inicializado

core-git-started =
    { $kind ->
        [feature] Iniciado recurso '{ $name }'
        [release] Iniciado lançamento '{ $name }'
       *[hotfix] Iniciado hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Um branch ou tag mudou após a revisão. Abra a prévia do Gitflow novamente.

core-git-finished =
    { $kind ->
        [feature] Feature terminado '{ $name }'
        [release] Finalizado lançamento '{ $name }'
       *[hotfix] Terminado hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Escolha um commit no branch atual para corrigir.
core-git-finish-the-current-git-operation-before = Termine a operação Git atual antes de criar um commit de correção.
core-git-fixup-commit = commit de fixup
core-git-created-fixup-commit-from-staged-changes = Criado commit fixup a partir das alterações preparadas
core-git-the-branch-tip-or-base-changed = O branch, a ponta ou a base mudou após este plano ser preparado. Reabra o planejador e revise o histórico atual.
core-git-interactive-rebase = rebase interativo
core-git-rebase-complete = Rebase completo
core-git-the-rebase-paused-check-conflicts-or = Verifique se há conflitos ou o log de atividades do Git e, em seguida, continue, pule ou aborte o rebase.
core-git-the-cherry-pick-target-changed-review = O alvo de cherry-pick mudou. Revise os commits selecionados novamente.
core-git-interactive-cherry-pick = interativo cherry pick
core-git-cherry-pick-complete = Cherry pick completo
core-git-choose-the-files-to-restore = Escolha os arquivos a serem restaurados.
core-git-none-of-these-files-exist-in = Nenhum desses arquivos existem naquele commit.
core-git-the-changes-were-kept-in-stashes = As alterações foram mantidas no Stashes. Não foi possível salvar o backup de restauração: { $message }

core-git-restored-files-from =
    { $count ->
        [one] Restaurado { $count } arquivo de { $commit }
       *[other] Restaurado { $count } arquivos de { $commit }
    }

core-git-choose-current-or-incoming-conflict-contents = Escolha o conteúdo de conflito atual ou de chegada.
core-git-is-no-longer-an-unresolved-file = { $path } não é mais um arquivo não resolvido. Atualize suas alterações primeiro.
core-git-could-not-back-up = Não foi possível fazer backup de { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Não foi possível restaurar { $path }: { $error }. O conteúdo original é mantido em { $recovery }

core-git-took-current = Tomou a corrente
core-git-took-incoming = Recebido
core-git-marked-resolved = Marcado como resolvido
core-git-marked-conflicted = Marcado como conflito
core-git-conflict-content-cannot-be-decoded = O conteúdo do conflito contém bytes não decodificáveis. Escolha o encoding do repositório ou converta explicitamente a saída revisada para UTF-8.
core-git-saved-and-resolved = Salvado e resolvido { $file }
core-git-the-branch-or-target-no-longer = O branch ou o destino não existe mais. Atualize o repositório e tente novamente.
core-git-fast-forwarded-to-2 = Fast-forwarded { $ref_name } para { $target }
core-git-open-the-worktree-that-has-checked = Abra a árvore de trabalho que tem { $ref_name } checkout antes de fazer fast-forward.
core-git-cannot-be-fast-forwarded-to = { $ref_name } não pode ser encaminhado para { $target }.
core-git-upstream-removed = Removido do upstream
core-git-now-tracks = { $branch } agora acompanha { $upstream }
core-git-stash-message-updated = Mensagem do stash atualizada
core-git-remote-added = Remote adicionado

core-git-undo-discard =
    { $what ->
        [lines] descartar linhas em { $file }
       *[hunk] descartar pedaço em { $file }
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] Linhas preparadas
               *[hunk] Pedaço preparado
            }
        [unstage]
            { $what ->
                [lines] Linhas removidas da preparação
               *[hunk] Pedaço removido da preparação
            }
       *[discard]
            { $what ->
                [lines] Linhas descartadas
               *[hunk] Pedaço descartado
            }
    }
core-git-select-commits-to-cherry-pick = Selecione commits para cherry-pick.
core-git-this-selection-includes-a-merge-commit = Esta seleção inclui um commit de merge. Cherry-pick individualmente para escolher seu pai mainline.

core-git-cherry-picked-commits =
    { $count ->
        [one] Cherry-picked { $count } commit
       *[other] Cherry-picked { $count } commits
    }

core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch expirou. Faça o fetch manualmente para tentar novamente.
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch falhou. Faça o fetch manualmente para mais informações.
core-git-removed-stale-worktree-registration = Registro de worktree obsoleto removido.
core-git-this-worktree-is-no-longer-stale = Esta árvore de trabalho não está mais obsoleta ou seu link Git mudou. Atualize e revise a remoção novamente.
core-git-worktree-removed = Worktree removido.
core-git-this-worktree-or-its-branch-changed = Esta árvore de trabalho ou seu branch mudou. Atualize e revise a remoção novamente.
core-git-the-branchs-upstream-changed-refresh-and-2 = O upstream do branch mudou. Atualize e revise a remoção novamente.
core-git-could-not-delete-3 = { $message } Não foi possível excluir { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Excluído { $branch } localmente. Não foi possível excluir o branch remoto: { $detail }
core-git-deleted-4 = { $message } Apagado { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Mudanças não resolvidas ainda precisam de atenção em Mudanças de Trabalho.
core-git-working-tree-is-clean = { $operation }. Árvore de trabalho está limpa.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Revise Alterações em Andamento. { $staged_count } entradas preparadas e { $unstaged_count } entradas não preparadas permanecem.
core-git-refresh-working-changes-to-verify-what = { $operation }. Atualizar Alterações de Trabalho para verificar o que resta.
core-git-stash-git-saved-the-local-tracked = Stash · O Git salvou temporariamente as alterações rastreadas locais.
core-git-pull-integration-stopped-on-conflicts = Pull · A integração parou em conflitos.
core-git-pull-the-command-stopped-see-the = Pull · O comando parou. Veja a saída do Git abaixo.
core-git-pull-the-branch-tip-stayed-the = Puxar · A ponta do branch permaneceu a mesma.
core-git-pull-updated-the-checked-out-branch = Pull · Atualizou o branch checked-out.
core-git-reapply-git-hit-conflicts-and-kept = · O Git encontrou conflitos e manteve uma cópia no Stashes.
core-git-reapply-git-hit-conflicts-look-in = · Git atingiu conflitos. Olhe em Stashes para a cópia retida.
core-git-reapply-git-restored-the-local-changes = · O Git restaurou as alterações locais.
core-git-reapply-git-did-not-report-a = · O Git não relatou uma restauração concluída.
core-git-pull = Pull· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit ou desprepare suas alterações preparadas antes de restaurar esta renomeação stash.
core-git-resolve-the-existing-conflicts-before-restoring = Resolva os conflitos existentes antes de restaurar outro stash.
core-git-the-stash-list-changed-select-the = A lista de stashes mudou. Selecione o stash novamente antes de restaurá-lo.
core-git-git-could-not-restore-the-original = { $success }. O Git não conseguiu restaurar o estado de staging original.
core-git-cannot-discard-changes-while-is-in = Não é possível descartar alterações enquanto "{ $path }" estiver em uso. Feche o programa usando-o e tente novamente.

core-git-git-saved-a-backup-in-stashes =
    O Git salvou um backup no Stashes antes da limpeza falhar. Algumas alterações podem já ter sido removidas.
    { $message }

core-git-discarded-changes-a-backup-is-available = Alterações descartadas. Um backup está disponível em Ações.
core-git-discarded-changes-the-backup-was-kept = Alterações descartadas. O backup foi mantido em Stashes.
core-git-return-to-the-original-branch-and = O repositório mudou. Volte à branch e ao commit originais antes de desfazer ou refazer esta ação.
core-git-this-branch-or-its-settings-changed = Este branch ou suas configurações foram alteradas após o Undo; recusando-se a excluí-lo.
core-git-the-deleted-branch-or-its-settings = O branch excluído ou suas configurações foram recriados externamente. Recusa de sobrescrevê-los.
core-git-the-renamed-branch-moved-or-no = O branch renomeado foi movido ou não existe mais.
core-git-this-branch-has-changed-since-the = Este branch mudou desde a ação registrada; recusando-se a excluir seus novos commits.
core-git-return-to-the-created-branch-before = Retorne ao branch criado antes de desfazer sua criação.
core-git-return-to-the-original-checkout-before = Retorne ao checkout original antes de refazer a criação do branch.
core-git-return-to-the-branch-and-commit = Volte à branch e ao commit em que o reset foi feito antes de desfazê-lo ou refazê-lo.
core-git-stash-or-commit-your-changes-before = Stash ou commite suas alterações antes de desfazer ou refazer um hard reset.
core-git-the-working-tree-changed-after-undo = A árvore de trabalho mudou após Desfazer. Descartar os arquivos pretendidos novamente em vez de refazer esta ação.
core-git-check-out-another-branch-before-undoing = Faça checkout de outro branch antes de desfazer ou refazer este avanço rápido.
core-git-the-branch-moved-after-this-fast = O branch foi movido após esse avanço rápido; recusando-se a desfazer ou refazer.
core-git-the-checkout-stash-is-no-longer = O stash do checkout não está mais em Stashes.
core-git-could-not-find-the-checkout-stash = Não foi possível encontrar o stash de checkout: { $error }
core-git-the-working-tree-has-changes-or = A árvore de trabalho tem alterações ou não pôde ser verificada. O stash foi mantido.
core-git-could-not-restore-the-checkout-stash = Não foi possível restaurar o stash do checkout. Ele foi mantido. { $message }
core-git-restored-the-stashed-changes = Alterações do stash restauradas.
core-git-restored-the-stashed-changes-review-stashes = Alterações do stash restauradas. Verifique Stashes para a cópia salva.
core-git-nothing-to-undo = Nada a desfazer
core-git-undo-successful = Desfazer com sucesso: { $label }
core-git-undo-failed = Desfazer falhou: { $message }
core-git-nothing-to-redo = Nada para refazer
core-git-redo-successful = Refazer com sucesso: { $label }
core-git-redo-failed = Falha ao Refazer: { $message }
core-git-cannot-safely-verify-a-non-utf = Não é possível verificar com segurança um nome de arquivo não-UTF-8 para Redo.
core-git-saved-tag-target-invalid = O destino da tag salva é inválido. A tag não foi alterada.
core-git-persistent-undo-unavailable = Não foi possível carregar o desfazer persistente em { $path }: { $error }. Os arquivos existentes são preservados. Corrija o armazenamento e reinicie o GitCraft antes de salvar o histórico.
core-git-show-whitespace-changes-to-change-parts = Mostra todas as alterações de espaço em branco para stage, descartar, stash ou reverter parte deste diff.
core-git-select-paths-first = Selecione pelo menos um arquivo.
core-git-resolution-saved-not-staged = { $file } salvo no working tree, mas o GitCraft não conseguiu preparar a resolução. Verifique o arquivo de trabalho e o index. { $message }
core-git-keep-one-commit = Mantenha pelo menos um commit ao reescrever toda a branch.
core-git-empty-pick = Não há mais alterações para registrar neste cherry-pick. Escolha Pular Commit para avançar.
core-git-revert-side = Reversão de { $subject }
core-git-pick-paused = Cherry-pick pausado. Resolva os conflitos e continue ou pule este commit.
core-git-stash-path-collision = Mova ou renomeie { $file } antes de restaurar este stash. Um arquivo não rastreado do stash sobrescreveria um caminho existente.
core-git-discard-needs-history = O GitCraft precisa de um commit inicial para fazer backup dos arquivos antes de descartar as alterações. Crie um commit primeiro.
core-git-push-reset-upstreams = Esta branch tem várias branches upstream. Remova a configuração de upstream atual, defina apenas uma upstream e tente o push novamente.
core-git-pull-upstream-gone = A branch upstream { $upstream } não foi encontrada. Faça um fetch para atualizar as branches remotas ou use Definir Upstream para escolher outra branch.
