repo-base-version = Versão base
repo-common-ancestor = Ancestral comum
repo-copy-base-version = Copiar versão base
repo-the-base-file-is-empty = O arquivo base está vazio.
repo-review-this-encoding-before-saving = Revise esta codificação antes de salvar
repo-some-original-bytes-could-not-be = Alguns bytes originais não puderam ser decodificados. Escolha o encoding correto do repositório para preservá-los. Converter esta saída para UTF-8 salva o texto exibido e pode substituir bytes não decodificáveis.
repo-convert-output-to-utf-8 = Converter saída para UTF-8
repo-saved-conflict-markers-remain-to-resolve = Salvado { $file }; marcadores de conflito permanecem para resolver
repo-save-this-file-as-utf-8 = Salvar este arquivo como UTF-8?
repo-the-current-encoding-cannot-preserve-all = A codificação atual não pode preservar todos os caracteres. O arquivo original não foi alterado. Convertê-lo para UTF-8 com uma marca de ordem de bytes?
repo-save-as-utf-8 = Salvar como UTF-8
repo-loading-conflict = Conflito de carregamento…
repo-keep-deletion = Manter a eliminação
repo-keep-modified-file = Manter o arquivo modificado
repo-take-current = Usar versão atual ({ $branch })
repo-take-incoming = Usar versão recebida ({ $branch })
repo-keep-current = Manter atual
repo-keep-incoming = Manter recebida
repo-previous-conflict = Conflito anterior
repo-next-conflict = Próximo conflito
repo-conflict-of = Conflito { $current } de { $total }
repo-next-unresolved-file = Próximo Arquivo Não Resolvido
repo-hide-base = Esconder a base
repo-show-base = Mostrar base
repo-inspect-the-common-ancestor-from-gits = Inspecione o ancestral comum do índice de conflito do Git
repo-no-base-added-on-both-sides = Sem base · Adicionado em ambos os lados
repo-no-base-version = Nenhuma versão base
repo-base-preview-unavailable-for-binary-conflicts = Visualização de base indisponível para conflitos binários

repo-files-left =
    { $count ->
        [one] { $count } arquivo restante
       *[other] { $count } arquivos restantes
    }

repo-deleted-in-modified-in = Excluído em { $deleted }, modificado em { $modified }.
repo-this-is-a-binary-file-so = Este é um arquivo binário e suas linhas não podem ser mescladas aqui. Escolha “Usar versão atual” ou “Usar versão recebida” para indicar qual versão manter.
repo-this-file-has-no-conflict-markers = Este arquivo não possui marcadores de conflito. Escolha qual versão manter ou marque como resolvido na lista de arquivos.
repo-take-all = Pegue tudo
repo-no-lines-on-this-side = (sem linhas deste lado)
repo-take-this-line = Pegue esta linha
repo-conflict-markers-remain = marcadores de conflito permanecem

repo-conflicts-left =
    { $count ->
        [one] { $count } conflito restante
       *[other] { $count } conflitos restantes
    }

repo-edited-by-hand = editado à mão
repo-all-conflicts-decided = todos os conflitos resolvidos
repo-output = Saída
repo-create-conflict-chunks = Criar Conflict Chunks
repo-save-output = Salvar a saída
repo-type-in-the-output-directly = Digite na saída diretamente
repo-auto-resolve-with-ai = Resolver com IA
repo-resolving = Resolvendo…
repo-ask-the-ai-preferences-ai-to = Peça ao AI ({ core-ai-settings }) para mesclar ambos os lados; verifique o resultado antes de salvar

repo-ai-confidence =
    { $confidence ->
        [high] Alta confiança
        [medium] Média confiança
       *[low] Baixa confiança
    }

repo-the-conflict-or-your-output-changed = O conflito ou a saída foram alterados. A sugestão de IA desatualizada não foi aplicada.
repo-the-output-was-being-saved-so = A saída estava sendo salva, então a sugestão da IA não foi aplicada. Peça novamente após a conclusão da gravação.
repo-the-update-is-installing-so-the-ai = O GitCraft está instalando uma atualização, então a sugestão da IA não foi aplicada.
repo-ai-suggestion-is-in-the-output = A sugestão de IA está na saída - revise-a e salve a saída
repo-file-history = Histórico de arquivos
repo-close-esc = Fechar (Esc)
repo-apply-gits-blame-ignore-lists-including = Aplique as listas de ignorância de culpa do Git, incluindo .git-blame-ignore-revs quando presente
repo-ignore-revisions = Ignorar revisões
repo-blame = Blame
repo-history = Histórico
repo-could-not-load-file-history = Não foi possível carregar o histórico de arquivos: { $error }
repo-retry = Tentar novamente
repo-loading-history = Carregando o histórico…
repo-no-commits-touch-this-file = Nenhum commit toca neste arquivo.
repo-working-folder-current = Pasta de trabalho (atual)
repo-copied-from = Copiado de
repo-renamed-from = Renomeado de
repo-path-then = Caminho então: { $path }
repo-double-click-to-view-on-the = Clique duas vezes para ver no gráfico

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Clique duas vezes para ver no gráfico

repo-load-older-history = Carregar histórico mais antigo
repo-loading-older-history = Carregando histórico mais antigo…
repo-retry-older-history = Tentar histórico anterior
repo-view-on-graph = Visualizar no gráfico
repo-loading-blame = Carregando blame…
repo-loading-file-history = Carregando o histórico de arquivos…
repo-select-a-revision-from-this-files = Selecionar uma revisão do histórico carregado deste arquivo para ver seu blame.
repo-this-commit-is-outside-the-loaded = Este commit está fora do gráfico carregado ou de seus filtros atuais. O histórico de arquivos ainda está aberto.
repo-loading = Carregando…
repo-this-file-exceeds-the-preview-limit = Este arquivo excede o limite de visualização. Abra-o em um editor externo para inspecioná-lo.
repo-binary-file = Arquivo binário

repo-blame-line-count =
    { $count ->
        [one] { $count } linha
       *[other] { $count } linhas
    }

repo-copy-file-text = Copiar texto do arquivo
repo-you = Você
repo-blame-uncommitted = Não commitado

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Clique para ver no gráfico

repo-not-committed-yet = Ainda não commitado
repo-blame-revision-actions = Ações da revisão do blame
repo-view-previous-revision = Visualizar revisão anterior
repo-no-previous-revision = Nenhuma revisão anterior
repo-view-originating-commit = Ver commit originário
repo-copy-commit-sha = Copiar commit SHA
repo-detached = HEAD destacado em { $sha }
repo-no-remote = Sem remoto
repo-last-fetch-failed = Último fetch falhou
repo-auto-fetch-off = Auto- fetch off
repo-fetch-pending = Fetch pendente
repo-fetch-overdue = Fetch atrasado
repo-fetched-recently = Buscado recentemente
repo-local-work = Trabalho local
repo-reviews = Revisões
repo-open-a-repository-to-see-its = Abrir um repositório para ver suas alterações de trabalho, árvores de trabalho e status de fetch.
repo-open-a-repository = Abrir um repositório
repo-filter-repositories-or-branches = Filtrar repositórios ou branches
repo-no-open-repositories-match-this-filter = Nenhum repositório aberto corresponde a este filtro.
repo-open-a-git-repository = Abrir um repositório Git
repo-merge-in-progress = Mesclando em andamento
repo-rebase-in-progress = Rebase em andamento
repo-cherry-pick-in-progress = Cherry-pick em andamento
repo-revert-in-progress = Reverter em andamento
repo-git-operation-in-progress = Operação Git em andamento
repo-repository-unavailable = Repositório indisponível
repo-repository-unavailable-showing-last-known-detail = Repositório indisponível. Mostrando últimos detalhes conhecidos.
repo-working-tree-clean = Árvore de trabalho limpa
repo-staged-and-unstaged = Preparados { $staged } · Não preparados { $unstaged }

repo-linked-worktrees =
    { $count ->
        [one] { $count } árvore de trabalho vinculada
       *[other] { $count } árvores de trabalho vinculadas
    }

repo-last-successful-fetch = Último fetch bem-sucedido { $time }
repo-repository-details-pending = Detalhes do repositório pendentes
repo-open-working-changes = Mudanças de Trabalho Aberto
repo-open-working-changes-for = Mudanças de Trabalho Abertas para { $repository }
repo-there-are-no-commits-to-rebase = Não há commits para rebase.
repo-some-selected-commits-are-no-longer = Alguns commits selecionados não estão mais no gráfico. Selecione-os novamente.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick um commit de merge individualmente para escolher o pai com o qual comparar.
repo-no-commits-to-review = Nenhum commit para revisar
repo-and-more = E mais { $count }

repo-merge-commits-excluded =
    Commits de merge precisam de um cherry-pick individual para escolher um pai. Revisar os outros commits selecionados?

    Excluído do plano
    { $names }

repo-review-commits =
    { $count ->
        [one] Revisar { $count } Commit
       *[other] Revisar { $count } Commits
    }

repo-review-selected-commits = Revisar commits selecionados

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Renomear muda o ID deste commit. Revise a mensagem antes de salvar. Você pode desfazer isso com Desfazer.
        [one] Renomear muda o ID deste commit e os IDs de { $newer } commit mais recente. Revise a mensagem antes de salvar. Você pode desfazer isso com Desfazer.
       *[other] Renomear muda o ID deste commit e os IDs de { $newer } commits mais recentes. Revise a mensagem antes de salvar. Você pode desfazer isso com Desfazer.
    }

repo-commit-message-first-line-is-the = Mensagem de commit (a primeira linha é o resumo)
repo-rename-commit = Renomear commit

repo-drop-commits-confirm =
    { $count ->
        [one] Tem certeza que deseja descartar { $count } commit?
       *[other] Tem certeza que deseja descartar { $count } commits?
    }

repo-pick-commits-next-to-each-other = Pick commits próximos uns dos outros no branch checked-out para esmagá-los.
repo-pick-commits-next-to-each-other-2 = Escolha os commits próximos um do outro para esmagá-los.
repo-there-is-no-older-commit-to = Não há nenhum commit mais antigo para fazer squash.
repo-pick = Escolha
repo-reword = Reescrever
repo-squash = Squash
repo-fixup = Fixup
repo-edit = Editar
repo-drop = Excluir
repo-interactive-cherry-pick = Cherry Pick Interativo
repo-interactive-rebase = Rebase Interativo

repo-cherry-picking-commits-onto =
    { $count ->
        [one] Cherry picking { $count } commit em { $onto }
       *[other] Cherry picking { $count } commits em { $onto }
    }

repo-rebasing-commits-onto =
    { $count ->
        [one] Reposicionando { $count } commit para { $onto }
       *[other] Reposicionando { $count } commits para { $onto }
    }

repo-rebasing-commits-onto-root =
    { $count ->
        [one] Rebasing de { $count } commit para o início do histórico
       *[other] Rebasing de { $count } commits para o início do histórico
    }

repo-cancel-esc = Cancelar (Esc)
repo-newest-at-the-top-drag-rows = Arraste as linhas ou use Ctrl+↑ ↓ para reordenar. Squash combina as mensagens, Fixup mantém a mensagem anterior e Edit faz pausas para alterações.
repo-skip-checks-that-git-allows-rewording = Pular as verificações que o Git permite ignorar ao alterar a mensagem do commit
repo-move-down-ctrl = Mover para baixo (Ctrl+↓)
repo-move-up-ctrl = Mover para cima (Ctrl+↑)
repo-finish-editing-the-message-first = Terminar de editar a mensagem primeiro
repo-run-after-this-commit = Executar após este commit
repo-optional-shell-command = Comando shell opcional
repo-run = Executar { $command }
repo-update-message = Atualizar mensagem
repo-cancel = Cancelar
repo-start-cherry-pick = Começar a Cherry Pick
repo-start-rebase = Iniciar Rebase
repo-cancel-cherry-pick = Cancel Cherry PickTradução
repo-cancel-rebase = Cancelar Rebase
repo-reset = Redefinir
repo-autosquash = Autosquash

repo-commits-kept =
    { $total ->
        [one] { $kept } de { $total } commit mantidos
       *[other] { $kept } de { $total } commits mantidos
    }

repo-commits-kept-first-picked =
    { $total ->
        [one] { $kept } de { $total } commit mantidos · o primeiro commit será escolhido porque não tem nenhum commit anterior para combinar com
       *[other] { $kept } de { $total } commits mantidos · o primeiro commit será escolhido porque não tem nenhum commit anterior para combinar com
    }

repo-failed-at = { $name } falhou em { $time }.
repo-last-succeeded-at = { $name } último sucesso em { $time }.
repo-fetch = Fetch { $remote }
repo-fetch-all = Buscar tudo
repo-no-matching-fetch-recorded-in-this = Nenhum fetch correspondente registrado nesta sessão do GitCraft.
repo-create-branch = Criar branch
repo-rename-branch = Renomear branch
repo-delete-branch = Excluir branch
repo-checkout = Fazer checkout
repo-set-upstream = Definir upstream
repo-fetch-2 = Fetch
repo-pull = Pull
repo-push = Push
repo-merge = Mesclar
repo-abort-merge = Abortar a fusão
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Aplicar stash
repo-create-branch-from-stash = Criar branch a partir de stash
repo-discard-changes = Descartar as alterações
repo-delete-file = Excluir arquivo
repo-download-lfs-object = Baixar LFS object
repo-restore-lfs-working-file = Restaurar arquivo de trabalho LFS
repo-update-submodule-url = Atualizar submódulo URL
repo-git-operation = Operação de Git
repo-staging = Staging…
repo-staging-all-changes = Staging todas as alterações…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Unstaging todas as alterações…
repo-updating = Atualizando…
repo-fetching = Fetch…
repo-fetching-history = Buscando histórico…
repo-pulling = Puxando…
repo-pushing = Push…
repo-pushing-tag = Push de tag…
repo-deleting-remote-tag = Excluindo a tag remota…
repo-committing = Commit…
repo-checking-out = Checking out em:…
repo-checking-out-remote-branch = Fazendo check-out de uma branch remota…
repo-merging = Mesclando…
repo-rebasing = Rebase…
repo-downloading-lfs-object = Baixando objeto LFS…
repo-restoring-lfs-working-file = Restaurando arquivo de trabalho LFS…
repo-stashing = Stash…
repo-working = Trabalhando…
repo-the-repository-read-stopped-unexpectedly = A leitura do repositório parou inesperadamente.
repo-gitcraft-stopped-receiving-file-change-events = O GitCraft parou de receber eventos de alteração de arquivo do sistema, então as alterações feitas fora dele podem não aparecer até que você atualize: { $error }
repo-changes-made-outside-gitcraft-wont-show = As alterações feitas fora do GitCraft não serão exibidas até que você atualize: { $error }
repo-the-repository-is-no-longer-open = O repositório não está mais aberto.
repo-choose-what-to-do-with-your = Escolha o que fazer com suas alterações não confirmadas antes de fazer o checkout do { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Traga as mudanças: mantenha as edições compatíveis e mantenha os arquivos preparados preparados.

repo-checkout-stash-and-commit =
    { "" }

    Stash: salve o trabalho preparado, não preparado e não rastreado em um stash nomeado.

    Commit primeiro: permaneça no branch atual e abra o painel de commit.

repo-checkout-discard-details =
    { "" }

    Descartar: limpar as alterações não confirmadas após a confirmação.

repo-local-changes-block-checkout = Bloqueio de checkout de alterações locais
repo-switch-with-uncommitted-changes = Mudar com alterações não confirmadas?
repo-bring-changes = Trazer as mudanças
repo-stash-and-continue = Stash e continuar
repo-stash-and-switch = Stash e mudar
repo-commit-first = Faça o commit primeiro
repo-discard-and-switch = Descartar e mudar
repo-discard-changes-and-switch = Descartar alterações e mudar?
repo-staged-unstaged-and-untracked-changes-will = Mudanças preparadas, não preparadas e não rastreadas serão descartadas antes de fazer checkout de { $target }. GitCraft mantém um backup de recuperação.
repo-pull-integrates-changes-from-your-configured = { " " }Pull integra mudanças do seu upstream configurado e pode pedir para você fazer stash das edições locais primeiro.

repo-the-remote-branch-has-commits-you =
    O branch remoto tem commits que você não tem. Fetch { $remote } para rever as últimas referências.{ $pull }

    O Force Push envia { $branch } para { $remote }/{ $destination }, substituindo a dica remota que foi revisada, e o Git recusa a atualização se o remoto mudar novamente.

repo-push-rejected = Push rejeitado
repo-fetch-remote = Fetch Remoto
repo-force-push = Forçar push
repo-no-remote-to-push-to = Nenhum remoto para pushar
repo-this-repository-has-no-remote-to = Este repositório não tem um remote para pushar. Deseja adicionar um? Conecte uma URL existente ou crie um repositório em uma conta de hospedagem conectada.
repo-add-remote = Adicionar remoto
repo-update-push-destination = Atualizar destino do push
repo-the-remote-or-push-destination-needs = O destino remoto ou push precisa de uma revisão nova. Faça fetch dos remotes, verifique o destino e seus commits mais recentes, e tente Push novamente para revisar o novo estado. Pull pode guiá-lo através do stash temporário das edições locais se elas bloquearem a integração.
repo-fetch-remotes = Fetch Remotos
repo-remote-rejected-the-push = O remoto rejeitou o push

repo-review-the-servers-reason-and-use =
    Reveja o motivo do servidor e use um destino permitido ou resolva o requisito indicado antes de tentar novamente.

    { $details }

repo-open-terminal = Abrir o Terminal
repo-local-changes-block-the-pull = Mudanças locais bloqueiam o pull
repo-stash-and-pull = Stash e Puxar
repo-ssh-found-a-different-key-than = O SSH encontrou uma chave diferente daquela salva para esse host. Peça ao administrador do servidor para confirmar a nova impressão digital. Uma vez verificada, atualize a entrada do host no arquivo SSH known_hosts e tente novamente o comando Git.
repo-ssh-could-not-verify-the-servers = SSH não conseguiu verificar a identidade do servidor. Verifique a impressão digital esperada com seu host ou administrador do servidor. Tente o comando Git em um terminal e aceite a chave somente se a impressão digital exibida corresponder.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Impressão digital relatada pelo SSH: { $fingerprint }

repo-ssh-host-key-changed = Chave de host SSH alterada
repo-ssh-host-key-needs-verification = Chave de host SSH precisa de verificação

repo-working-in-repositories =
    { $count ->
        [one] Trabalhando em { $count } repositório…
       *[other] Trabalhando em { $count } repositórios…
    }

repo-removed-orig-backup-files =
    { $count ->
        [one] Removido { $count } arquivo de backup .orig
       *[other] Removido { $count } arquivos de backup .orig
    }

repo-squash-merge-into = Squash mesclar { $branch } em { $into }
repo-all = Todos
repo-changes = Mudanças
repo-behind = Atrasado
repo-missing = Faltando
repo-workspace = Espaço de trabalho
repo-add-from-hosting-services = Adicionar a partir de serviços de hospedagem
repo-close = Fechar
repo-search-repositories = Pesquisar repositórios
repo-clone-with = Clonar com
repo-for-newly-added-repositories = para repositórios recém-adicionados
repo-no-hosting-account-is-connected-connect = Nenhuma conta de hospedagem está conectada. Conecte GitHub, GitLab, Bitbucket ou Azure DevOps nas Preferências para listar seus repositórios.
repo-loading-repositories = Carregando repositórios…
repo-no-repositories = Não há repositórios.
repo-private = Privado

repo-add-count-repositories =
    { $count ->
        [one] Adicionar { $count } repositório
       *[other] Adicionar { $count } repositórios
    }

repo-clone-after-adding = Clonar após adicionar
repo-open-integrations = Integrações abertas
repo-select-at-least-one-repository = Selecione pelo menos um repositório

repo-added-repositories-to-workspace =
    { $count ->
        [one] Adicionado { $count } repositório ao espaço de trabalho
       *[other] Adicionados { $count } repositórios ao espaço de trabalho
    }
repo-repositories-already-in-the-workspace =
    { $count ->
        [one] Este repositório já está no espaço de trabalho
       *[other] Estes repositórios já estão no espaço de trabalho
    }

repo-choose-where-to-clone-the-new = Escolha onde clonar os novos repositórios
repo-this-workspace-no-longer-exists = Este espaço de trabalho já não existe.
repo-change-workspace-colour = Alterar a cor do espaço de trabalho
repo-workspace-colour = Cor da área de trabalho
repo-colour = Cor { $number }
repo-export = Exportar
repo-save-this-workspace-as-a-file = Salvar este espaço de trabalho como um arquivo para compartilhar ou fazer backup
repo-add-a-folder-a-remote-url = Adicionar uma pasta, um URL remoto ou um repositório hospedado
repo-add-repositories = Adicionar repositórios

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
                [one] { $count } conflito
               *[other] { $count } conflitos
            }
        [changes] { $count } com alterações
        [behind] { $count } atrasado
       *[missing] { $count } faltando
    }

repo-read-branch-and-working-copy-status = Ler o status do branch e da cópia de trabalho novamente
repo-refresh = Atualizar
repo-fetch-every-cloned-repository = Fetch de todo repositório clonado
repo-pull-all = Puxe tudo
repo-pull-every-cloned-repository = Puxe cada repositório clonado
repo-open-all = Abrir todos os
repo-open-every-cloned-repository-in-tabs = Abrir cada repositório clonado em abas
repo-clone-missing = Clone em falta
repo-clone-the-missing-repositories-that-have = Clonar os repositórios ausentes que têm um remoto salvo
repo-this-workspace-has-no-repositories-yet = Este espaço de trabalho não tem repositórios ainda. Adicione uma pasta ou uma URL remota.
repo-no-repositories-to-show = Nenhum repositório para mostrar.
repo-no-repositories-match-this-search-or = Nenhum repositório corresponde a esta pesquisa ou filtro.
repo-choose-where-to-clone-the-missing = Escolha onde clonar os repositórios ausentes
repo-removed-the-repository-from-the-workspace = Removido o repositório do espaço de trabalho
repo-choose-where-to-clone-the-repository = Escolha onde clonar o repositório
repo-choose-the-repository-folder = Escolha a pasta do repositório
repo-export-workspace = Exportar espaço de trabalho
repo-gitcraft-workspace = Espaço de trabalho GitCraft
repo-could-not-write-the-workspace = Não foi possível escrever no espaço de trabalho: { $error }
repo-exported-the-workspace-to = Exportou o espaço de trabalho para { $file }
repo-choose-a-gitcraft-workspace-file = Escolha um arquivo de espaço de trabalho GitCraft

repo-imported-repositories-into =
    { $count ->
        [one] Importado { $count } repositório para { $name }
       *[other] Importou { $count } repositórios para { $name }
    }

repo-remote-url = URL remoto
repo-local-folder = Pasta local
repo-add-a-local-folder-a-remote = Adicione uma pasta local, um URL remoto para clonar mais tarde ou repositórios já abertos no GitCraft.
repo-browse-hosted-repositories = Procurar repositórios hospedados…
repo-add = Adicionar
repo-enter-a-repository-url-or-path = Digite um URL ou caminho de repositório, sem opções de comando
repo-is-not-a-git-repository = { $folder } não é um repositório Git
repo-choose-a-folder-enter-a-remote = Escolha uma pasta, insira um remoto ou selecione um repositório
repo-choose-a-repository-to-add = Escolha um repositório para adicionar
repo-no-missing-repository-has-a-saved = Nenhum repositório em falta tem um remoto salvo. Use Localizar… para vincular uma pasta existente.
repo-every-repository-in-this-workspace-is = Cada repositório neste espaço de trabalho já está nesta máquina

repo-cloning-repositories =
    { $count ->
        [one] Clonando { $count } repositório…
       *[other] Clonando { $count } repositórios…
    }

repo-cloned-but-workspace-changed =
    { $total ->
        [one] Clonado { $count } de { $total } repositórios, mas o workspace mudou enquanto isso. Clones: { $locations }
       *[other] Clonados { $count } de { $total } repositórios, mas o workspace mudou enquanto isso. Clones: { $locations }
    }

repo-cloned-of-total =
    { $total ->
        [one] Clone { $count } de { $total } repositórios
       *[other] Clone { $count } de { $total } repositórios
    }

repo-cloned-of-total-with-errors =
    { $total ->
        [one] Clonou { $count } de { $total } repositórios. { $errors }
       *[other] Clonados { $count } de { $total } repositórios. { $errors }
    }

repo-has-a-different-origin = { $folder } tem uma origem diferente ({ $remote })
repo-linked = Ligado { $name }
repo-not-cloned = Não clonado
repo-folder-not-found = Pasta não encontrada
repo-checking = Verificação…

repo-double-click-to-open =
    { $remote }
    { $path }
    Clique duas vezes para abrir

repo-double-click-to-open-2 =
    { $subtitle }
    Clique duas vezes para abrir

repo-open-repository = Abrir repositório
repo-fetch-repository = Fetch de repositório
repo-pull-repository = Pull do repositório
repo-open-in-file-manager = Abrir no gerenciador de arquivos
repo-remove-from-workspace = Remover do espaço de trabalho
repo-clone-this-repository = Clonar este repositório
repo-clone = Clonar
repo-use-a-folder-that-already-has = Use uma pasta que já tenha esse repositório
repo-locate = Localizar…
repo-unavailable = Indisponível
repo-conflicts = Conflitos
repo-clean = Limpo
repo-undo-pick = Desfazer a resolução
repo-redo-pick = Resolução de Redo
repo-next-unpicked = Próximo Bloco Não Resolvido
repo-search-output = Encontrar em Output
repo-confirm-output-link = Abrir este link a partir de uma saída de conflito no seu navegador?
