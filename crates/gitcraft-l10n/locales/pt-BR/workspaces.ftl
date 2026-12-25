workspaces-failed = Falhou
workspaces-succeeded = Sucesso
workspaces-scan-for-repositories = Escanear repositórios

workspaces-checked-folders =
    { $count ->
        [one] Verificado { $count } pasta
       *[other] Verificado { $count } pastas
    }

workspaces-close = Fechar

workspaces-repositories-found =
    { $count ->
        [one] { $count } repositório encontrado
       *[other] { $count } repositórios encontrados
    }

workspaces-linked-worktrees-grouped =
    { $count ->
        [one] { $count } árvore de trabalho vinculada agrupada
       *[other] { $count } árvores de trabalho vinculadas agrupadas
    }

workspaces-folders-could-not-be-read =
    { $count ->
        [one] { $count } pasta não pôde ser lida
       *[other] { $count } pastas não puderam ser lidas
    }

workspaces-filter-discovered-repositories = Filtrar repositórios descobertos
workspaces-select-visible = Selecione visível
workspaces-clear-visible = Limpar visível
workspaces-selected-count = { $count } selecionados
workspaces-no-git-working-directories-found = Nenhum diretório de trabalho Git encontrado.
workspaces-no-repositories-match-the-filter = Nenhum repositório corresponde ao filtro.
workspaces-already-in-favorites = Já em Favoritos
workspaces-review-discovered-repositories = Revise os repositórios descobertos
workspaces-add-to-favorites = Adicionar aos Favoritos

workspaces-added-to-favorites =
    { $count ->
        [one] Adicionado { $count } repositório aos Favoritos
       *[other] Adicionado { $count } repositórios aos Favoritos
    }

workspaces-remote-branches-will-be-deleted =
    { $count ->
        [one] Aviso: { $count } branch remoto será excluído. Isso não pode ser desfeito.
       *[other] Aviso: { $count } branches remotos serão excluídos. Isso não pode ser desfeito.
    }

workspaces-older-than-days = Mais velho que (dias):
workspaces-merge-status = Status da mesclagem:
workspaces-any = Qualquer
workspaces-merged = Mesclado
workspaces-not-merged = Não mesclado
workspaces-remote-status = Status de remoto:
workspaces-has-upstream = Tem upstream
workspaces-doesnt-have-upstream = Não tem upstream
workspaces-upstream-gone = Upstream perdido
workspaces-compare-patches-against-the-default-branch = Compare patches com o branch padrão. Patches equivalentes podem ter commits diferentes.
workspaces-include-squash-and-rebase-merged-changes = Incluir alterações mescladas por squash e rebase
workspaces-enter-the-age-in-whole-days = Insira a idade em dias inteiros.

workspaces-eligible-branches-shown =
    { $total ->
        [one] { $shown } de { $total } branch elegível
       *[other] { $shown } de { $total } branches elegíveis
    }

workspaces-select-all-branches = Selecionar todos os branches

workspaces-show-excluded =
    { $action ->
        [hide] Esconder excluído ({ $count })
       *[show] Mostrar excluído ({ $count })
    }

workspaces-default-branch = Branch padrão
workspaces-checked-out-at = Check-out às { $worktree }
workspaces-loading = Carregando…
workspaces-no-branches-match-the-current-filters = Nenhum branch corresponde aos filtros atuais
workspaces-equivalent-patch = patch equivalente
workspaces-not-merged-2 = não mesclado
workspaces-upstream-branch-gone = { $upstream } (perdido)
workspaces-none = Nenhum
workspaces-upstream = A montante
workspaces-delete-remote-option = Remoto
workspaces-also-delete-remote-branch = Também excluir branch remoto { $upstream }

workspaces-delete-branches =
    { $count ->
        [one] Excluir { $count } branch
       *[other] Excluir { $count } branches
    }

workspaces-clean-up-local-branches = Limpe as branches locais
workspaces-sparse-checkout = Sparse CheckoutTradução
workspaces-turn-on = Ligar
workspaces-update = Atualização
workspaces-turn-off = Desligar
workspaces-only-files-matching-these-patterns-stay = Apenas os arquivos que correspondem a esses padrões permanecem na pasta de trabalho (um por linha, estilo .gitignore), tudo o resto ainda está no repositório.
workspaces-favorites = Favoritos
workspaces-open = Abrir
workspaces-recent = Recentes
workspaces-search-repositories = Pesquisar repositórios
workspaces-scan-folder = Escanear Pasta
workspaces-choose-a-folder-to-scan-for = Escolha uma pasta para procurar repositórios Git
workspaces-read-the-working-copy-and-branch = Ler a cópia de trabalho e o status do branch novamente
workspaces-refresh-status = Atualizar o status
workspaces-fetch-all = Buscar tudo
workspaces-fetch-all-repositories = Fetchar todos os repositórios
workspaces-pull-all = Puxe tudo
workspaces-pull-all-repositories = Puxar todos os repositórios
workspaces-location = Localização
workspaces-repository = Repositório
workspaces-resize-column = Redimensionar { $title } coluna
workspaces-branch = Branch
workspaces-remove-all = Remover tudo
workspaces-fetch = Fetch { $count }

workspaces-open-repositories =
    { $count ->
        [one] Abrir { $count } repositório
       *[other] Abrir { $count } repositórios
    }

workspaces-no-results-found = Nenhum resultado encontrado
workspaces-none-yet = Nenhum ainda
workspaces-git-operation-running = Operação Git em execução
workspaces-add-repository-to-favorites = Adicionar repositório aos favoritos
workspaces-remove-repository-from-favorites = Remover repositório dos favoritos
workspaces-worktree-of = árvore de trabalho do { $repository }
workspaces-fetch-repository = Fetch de repositório
workspaces-open-in-file-manager = Abrir no Gerenciador de Arquivos
workspaces-pull-repository = Pull do repositório
workspaces-remove-repository = Remover o repositório
workspaces-checked = Verificado { $age }
workspaces-checking = Verificação…
workspaces-the-repository-is-unavailable = O repositório está indisponível.
workspaces-conflicts = Conflitos
workspaces-clean = Limpo

workspaces-change-count =
    { $count ->
        [one] { $count } mudança
       *[other] { $count } mudanças
    }

workspaces-repository-management = Gerenciar repositórios
workspaces-no-repositories-to-fetch = Nenhum repositório para buscar
workspaces-no-repositories-to-pull = Nenhum repositório para puxar
workspaces-wait-for-the-repositories-being-pulled = Aguarde que os repositórios que estão sendo puxados ou buscados terminem
workspaces-wait-for-the-current-repository-operation = Aguarde a conclusão da operação do repositório atual antes de buscar ou puxar esta seleção

workspaces-bulk-progress =
    { $action ->
        [pull] Puxando repositórios ({ $done } de { $total } completos)…
       *[fetch] Buscando repositórios ({ $done } de { $total } completos)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path }. A pasta não contém mais o repositório do espaço de trabalho.

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                        [one] Pulled { $done } de { $total } repositório
                       *[other] Pulled { $done } de { $total } repositórios
                    }
               *[fetch]
                    { $total ->
                        [one] Obtido { $done } de { $total } repositório
                       *[other] Obtido { $done } de { $total } repositórios
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                        [one] Puxado { $done } de { $total } repositório; { $failed } falhou
                       *[other] Puxado { $done } de { $total } repositórios; { $failed } falharam
                    }
               *[fetch]
                    { $total ->
                        [one] Obtido { $done } de { $total } repositório; { $failed } falhou
                       *[other] Obtido { $done } de { $total } repositórios; { $failed } falharam
                    }
            }
    }

workspaces-all-repositories = Todos os repositórios
workspaces-all-operations = Todas as operações
workspaces-any-result = Qualquer resultado
workspaces-copy-summary = Copiar o resumo
workspaces-copy-the-time-operation-and-result = Copia a hora, operação e resultado para cada entrada correspondente, com omissão de comandos, saída e caminhos de repositório.

workspaces-entries-shown =
    { $count ->
        [one] { $shown } de { $count } entrada
       *[other] { $shown } de { $count } entradas
    }

workspaces-no-activity-matches-these-filters = Nenhuma atividade corresponde a estes filtros.
workspaces-no-git-activity-yet = Nenhuma atividade Git ainda.
workspaces-command-duration = Duração do comando
workspaces-command-took-at-least-2-seconds = O comando demorou pelo menos 2 segundos
workspaces-open-conflict = Conflito aberto
workspaces-review-stash = Revisar Stash
workspaces-activity-log = Registro de Atividade
workspaces-plan-main-window = Janela principal e Git diário
workspaces-stage-1 = Etapa 1
workspaces-tabs-toolbar-panels-commit-graph-stage = Abas, barra de ferramentas, painéis, gráfico de commit · Stage, commit, amend, discard · Branches, tags, stashes · Fetch, pull, push · Desfazer / refazer, pesquisa, log de atividade
workspaces-plan-deeper-graph-and-diffs = Grafo e diffs mais detalhados
workspaces-hunk-inline-split-diffs-line-staging = Diffs Hunk / inline / split, staging de linha, editar e salvar · Histórico de arquivos e blame · Mais colunas do gráfico, solo / ocultar branches · Comparar commits, carregar mais histórico, diffs de imagem
workspaces-stage-2 = Etapa 2
workspaces-interactive-rebase-merge-conflict-tool-reword = Rebase interativo · Ferramenta de conflito de mesclagem · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = Reescrever a história e os conflitos
workspaces-stage-3 = Etapa 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = Remotes, worktrees, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · Fila de trabalho com progresso
workspaces-repository-management-and-accounts = Gerenciamento de repositório e contas
workspaces-stage-4 = Etapa 4
workspaces-command-palette-built-in-terminal-workspaces = Paleta de comandos · Terminal incorporado · Espaços de trabalho, perfis, preferências · Temas
workspaces-productivity = Produtividade
workspaces-stage-5 = Etapa 5
workspaces-online-services-ai-and-shipping = Serviços online, IA e envio
workspaces-pull-requests-issues-launchpad-cloud-patches = Pull requests, issues, Launchpad · Patches na nuvem, equipes · Ajudantes de IA, visualização de agentes · Instaladores e atualizações
workspaces-stage-6 = Etapa 6
workspaces-gitcraft-feature-plan = Plano de recursos do GitCraft
workspaces-plan-done = Feito
workspaces-plan-in-progress = Em andamento
workspaces-plan-planned = Planejado
workspaces-workspace-heading = ESPAÇO DE TRABALHO
workspaces-repositories-shown = { $shown } de { $total } mostrados
workspaces-workspaces = Espaços de trabalho
workspaces-workspace = Espaço de trabalho
workspaces-deleted-the-workspace = Excluído o workspace
workspaces-workspaces-heading = Espaços de trabalho
workspaces-new-workspace = Novo espaço de trabalho
workspaces-import = Importar
workspaces-editor-workspace-file = Arquivo de espaço de trabalho do editor…
workspaces-gitcraft-workspace-file = Arquivo de espaço de trabalho GitCraft…
workspaces-all-workspaces = ← Todos os workspaces
workspaces-choose-a-code-workspace-file = Escolha um arquivo .code-workspace
workspaces-editor-workspace = Espaço de trabalho do editor
workspaces-created-the-workspace = Criado o espaço de trabalho { $name }
workspaces-search-workspaces = Pesquisar workspaces
workspaces-no-workspaces-yet-create-one-to = Ainda não há espaços de trabalho. Crie um para agrupar repositórios.
workspaces-no-workspaces-match-this-search = Nenhum workspace corresponde a esta pesquisa.

workspaces-repository-count =
    { $count ->
        [one] { $count } repositório
       *[other] { $count } repositórios
    }

workspaces-repository-count-missing =
    { $count ->
        [one] { $count } repositório · { $missing } faltando
       *[other] { $count } repositórios · { $missing } faltando
    }

workspaces-delete-workspace = Excluir o workspace
workspaces-export-workspace = Exportar espaço de trabalho
workspaces-edit-workspace = Editar espaço de trabalho
workspaces-edit-the-workspace-name-and = Alterar o nome e a cor do espaço de trabalho
workspaces-save-changes = Salvar as alterações
workspaces-concurrent-edit = O perfil ou a lista de espaços de trabalho mudou em outra janela. Verifique o espaço de trabalho atual e tente novamente.
workspaces-updated-the-workspace = Espaço de trabalho { $name } atualizado
workspaces-this-workspace = este espaço de trabalho
workspaces-delete-the-workspace = Excluir o espaço de trabalho { $name }?
workspaces-its-repositories-stay-on-disk-only = Seus repositórios permanecem no disco. Apenas o espaço de trabalho é removido.
workspaces-cancel = Cancelar
workspaces-select-a-workspace-to-see-its = Selecione um workspace para ver seus repositórios e ações.
workspaces-workspace-name = Nome do espaço de trabalho
workspaces-open-or-clone-some-repositories-first = Abra ou clone alguns repositórios primeiro, ou adicione-os no painel do espaço de trabalho.
workspaces-repositories = Repositórios
workspaces-clear = Limpar
workspaces-select-all = Selecionar tudo
workspaces-create-workspace = Criar espaço de trabalho
