graph-filter-branches-and-tags = Filtrar branches e tags
graph-no-matching-branches-or-tags = Nenhum branch ou tag correspondente.
graph-check-out = Fazer checkout
graph-check-out-detached = Fazer Checkout Desanexado
graph-check-out-2 = Fazer checkout de { $name }
graph-preset-name = Nome do Preset
graph-save-graph-preset = Salvar preset do gráfico
graph-save-preset = Salvar Preset
graph-a-graph-preset-already-uses-that = Uma predefinição de gráfico já usa esse nome.
graph-the-checked-out-commit-is-outside = O commit checked-out está fora do histórico carregado.
graph-go-to-checked-out-commit = Ir para Checked-out Commit

graph-column-width =
    { $column ->
        [refs] Largura da coluna Branch / Tag
        [graph] Largura da coluna do grafo
        [message] Largura da coluna Descrição do Commit
        [author] Largura da coluna do autor
        [date] Largura da coluna Data/Hora do Commit
        [sha] Largura da coluna do Sha
       *[changes] Largura da coluna de Mudanças
    }

graph-drag-or-use-the-left-and = Arraste ou use as teclas de seta para a esquerda e para a direita para redimensionar. Clique duas vezes ou pressione Delete para redefinir.
graph-column-branch-tag = branch / tag
graph-go-to-the-pinned-branch = Ir para o branch fixado
graph-column-commit-message = Mensagem de commit
graph-column-settings = Configurações de coluna
graph-columns = Colunas
graph-author = Autor
graph-branch-tag = Branch / Tag
graph-changes = Mudanças
graph-commit-date-time = Data/Hora do Commit
graph-commit-description = Descrição do commit
graph-graph = Gráfico
graph-sha = Sha
graph-reset-column-widths = Redefinir larguras de coluna
graph-reset-columns-to-default-layout = Redefinir colunas para o layout padrão
graph-reset-columns-to-compact-layout = Redefinir colunas para layout compacto
graph-customize-this-repository = Personalizar este repositório
graph-smart-branch-visibility-2 = Visibilidade de Sucursal Inteligente
graph-save-current-layout = Salvar o layout atual…
graph-use-profile-defaults = Usar padrões de perfil
graph-repository-graph-presets = Presets de gráfico de repositório
graph-lazy-load-commits = Lazy Load Commits no gráfico
graph-show-commit-description-in-graph = Mostrar descrição de commit no gráfico
graph-hidden-branches-tags = branches ocultas / Tags
graph-show = Mostrar { $name }
graph-show-all = Mostrar tudo
graph-column-author = Autor
graph-column-commit-date-time = DATA/HORA DO COMMIT
graph-column-sha = SHA
graph-column-changes = MUDANÇAS
graph-clear-filters = Limpar os filtros
graph-edit = Editar
graph-committer-dates-through-utc = Datas do commit { $from } a { $through } UTC
graph-committer-date-from-utc = Data do committer a partir de { $from } UTC
graph-committer-date-through-utc = Data do committer através de { $through } UTC
graph-filtered-history = Histórico filtrado
graph-filtered-history-2 = História filtrada· { $detail }

graph-soloing-branches =
    { $count ->
        [one] Isolando { $count } branch: { $names }
       *[other] Isolando { $count } branches: { $names }
    }

graph-stop-soloing = Pare de soloing
graph-first-bad-commit = Primeiro bad commit { $sha }
graph-bisect-in-progress-marked-testing = Bisect em andamento · { $count } marcados · testes { $sha }
graph-reset-bisect = Encerrar bisseção
graph-no-commits-yet-make-the-first = Nenhum commit ainda — faça o primeiro à direita.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Não foi possível carregar o histórico.
graph-load-more-commits = Carregar mais commits
graph-loading-more-commits = Carregando mais commits…
graph-browse-branches-and-tags-on-this = Procurar branches e tags neste commit
graph-search-branches-and-tags-on-this = Pesquisar branches e tags neste commit
graph-remote-branch = branch remota: { $name }

graph-worktree-uncommitted-changes =
    { $count ->
        [one] { $count } alteração não commitada na árvore de trabalho em { $path }. Clique para abrir.
       *[other] { $count } alterações não commitadas na árvore de trabalho em { $path }. Clique para abrir.
    }

graph-file-count =
    { $count ->
        [one] { $count } arquivo
       *[other] { $count } arquivos
    }

graph-search-commits-by-message-author-or = Procurar commits por mensagem, autor ou sha
graph-previous-shift-enter = Anterior (Shift+Enter)
graph-next-enter = Próximo (Enter)
graph-close-esc = Fechar (Esc)
graph-history-filters = Filtros de história

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
                [one] { $count } correspondência carregada
               *[other] { $count } correspondências carregadas
            }
       *[all]
            { $count ->
                [one] { $count } correspondência
               *[other] { $count } correspondências
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } de { $count } jogos carregados
       *[all] { $position } de { $count } jogos
    }

graph-searching-older-commits = Procurando commits mais antigos…
graph-search-older-commits = Pesquisar commits mais antigos
graph-could-not-load-older-commits = Não foi possível carregar commits mais antigos

graph-pull-request =
    { "" }
    Pull request #{ $number }

graph-tag = Tag
graph-remote-branch-2 = branch remota
graph-current-branch = branch atual
graph-local-branch = branch local de
graph-upstream-is-missing-locally-fetch-with = O { $upstream } upstream está ausente localmente. Faça fetch com pruning ou defina um novo upstream.
graph-no-upstream-branch-configured = Nenhum branch upstream configurado.
graph-up-to-date-with-upstream = Atualizado com a referência local para { $upstream }.

graph-ahead-of-upstream =
    { $count ->
        [one] { $count } commit à frente da referência local para { $upstream }.
       *[other] { $count } commits à frente da referência local para { $upstream }.
    }

graph-behind-upstream =
    { $count ->
        [one] { $count } commit atrás da referência local para { $upstream }.
       *[other] { $count } commits atrás da referência local para { $upstream }.
    }

graph-ahead-and-behind-upstream = { $ahead } à frente e { $behind } atrás do ref local para { $upstream }.
graph-merging-into = Mesclando { $incoming } em { $current }
graph-rebasing-onto = Reposicionamento de { $incoming } para { $current }
graph-merge-in-progress = Mesclando em andamento
graph-rebase-in-progress = Rebase em andamento

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Cherry-pick em andamento
        [reverting] Reverter em andamento
        [applying-mailbox] Importação de patch em andamento
       *[other] Operação Git em andamento
    }

graph-with-merge-conflicts = { $status } — conflitos de mesclagem detectados
graph-abort-merge = Abortar a Fusão

graph-abort-operation =
    { $operation ->
        [cherry-pick] Abortar Cherry-pick
        [revert] Abortar Revert
        [am] Abortar Importação de Patch
       *[other] Abortar Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Continuar Cherry-pick
        [revert] Continuar Revert
        [am] Continuar Importação de Patch
       *[other] Continuar Rebase
    }

graph-recovery = Recuperação
graph-skip-commit = Pular Commit
graph-git-could-not-verify-the-merge = O Git não pôde verificar a mesclagem. Atualize o repositório e tente novamente.
graph-git-could-not-verify-the-operation = O Git não pôde verificar a operação. Atualize o repositório e tente novamente.
graph-git-will-try-to-restore-the = Revise as alterações de trabalho depois, especialmente se o merge começou com edições locais, pois o Git irá tentar restaurar o índice e a árvore de trabalho de antes do merge.
graph-git-will-return-the-branch-to = O Git irá retornar o branch para a sua ponta pré-rebase. As edições feitas durante o rebase podem ser perdidas, revise Working Changes depois para qualquer autostash reaplicado.
graph-git-will-stop-this-operation-and = O Git irá parar esta operação e tentar restaurar o seu estado inicial, mas as resoluções de conflitos feitas durante a operação podem ser perdidas.
graph-the-git-operation-changed-review-the = A operação Git mudou. Revise o estado atual antes de abortar.
