# Git terminology: repository = Repositório, branch = Branch, commit = Commit, staged files = Arquivos preparados.
# Machine-assisted translation. See docs/TRANSLATING.md for review and fallback.

app-connect-github-gitlab-bitbucket-and-more = Conecte GitHub, GitLab, Bitbucket e muito mais
app-open-the-launchpad = Abra o Launchpad
app-ready = Pronto
app-waiting-for-ai = Esperando por AI…
app-stop-ai = Parar a IA
app-cancel = Cancelar
app-stop-this-job = Parar este trabalho
app-report-a-problem-or-ask-for = Relatar um problema ou pedir ajuda
app-support = Suporte
app-zoom = Zoom
app-reset-zoom = Redefinir o zoom
app-whats-new-release-notes = O que há de novo (notas de versão)
app-feature-plan = Recursos planejados
app-keyboard-shortcuts = Atalhos de teclado
app-activity-log = Log de atividade
app-install-gitcraft-and-restart = Instale o GitCraft { $version } e reinicie
app-update-to-version = Atualizar para v{ $version }
app-checking-update = Verificando se há atualizações…
app-update-retry-when-idle = O GitCraft está ocupado. Clique no botão de atualização novamente quando a operação atual terminar.
app-update-unconfirmed = Não foi possível confirmar a versão mais recente. Tente novamente antes de reiniciar.
app-downloading-update = Baixando atualização…
app-downloading-update-2 = Baixando atualização { $percent }%
app-installing-gitcraft-update = Instalando a atualização do GitCraft…
app-wait-for-the-update-to-finish = Aguarde a conclusão da atualização antes de iniciar outra operação.
app-repositories = Repositórios
app-open = Abrir
app-drop-a-folder-or-file-to-open-its-repository = Solte uma pasta ou arquivo para abrir seu repositório Git
app-drop-a-folder-or-file-to-add-to-the-workspace = Solte uma pasta ou arquivo para adicionar seu repositório Git ao espaço de trabalho
app-clone = Clonar
app-create = Criar
app-search-repositories = Pesquisar repositórios
app-favorites = Favoritos
app-recent = Recentes
app-repository-management = Gerenciar repositórios
app-no-recent-repositories-yet = Ainda não há repositórios recentes.
app-no-repositories-match = Nenhum repositório corresponde a “{ $filter }”.
app-preparing-the-sample-project = Preparando o projeto de amostra…
app-try-the-sample-project = Experimentar o projeto de exemplo
app-connect-more-integrations = Conectar mais integrações
app-connect-a-hosting-or-issue-tracking = Conecte uma conta de hospedagem de código ou de acompanhamento de issues para ver pull requests e issues no painel esquerdo e no Launchpad.
app-connect-integrations = Conectar integrações
app-resources = Recursos
app-preparing = Preparando…
app-intro-tutorials = Tutoriais introdutórios
app-release-notes = Notas da versão
app-documentation = Documentação
app-keyboard-shortcuts-2 = Atalhos de teclado
app-feature-plan-2 = Recursos planejados
app-about-gitcraft = Sobre o GitCraft
app-preparing-a-sample-repository = Preparando um repositório de amostra…
app-guided-sample-workflows = Fluxos de trabalho de amostra guiados
app-practice-in-a-disposable-local-repository = Pratique em um repositório local descartável com seus próprios arquivos e histórico, e cada fluxo de trabalho começa com uma nova amostra.
app-close = Fechar
app-resume-last-sample = Retomar última amostra
app-resolve-a-conflict = Resolver conflito
app-recover-a-stash = Recuperar um stash
app-review-a-commit = Revisar commit
app-review-the-merge-sample = Revise a amostra de mesclagem
app-the-sample-has-no-active-merge = O sample não tem merge ativo. Revise o resultado no gráfico ou inicie um conflito novo a partir de Ajuda.
app-resolve-a-merge-conflict = Resolver um conflito de mesclagem

app-the-sample-is-paused-in-a =
    A amostra é pausada em uma mesclagem. Abra settings.txt na lista de arquivos em conflito.

    Escolha as alterações a manter ou edite o resultado diretamente. Depois de resolver o conflito, escolha “{ panels-commit-and-merge }” no painel de commit.

app-recover-changes-from-a-stash = Recuperar alterações de um stash

app-expand-stashes-and-select-draft-release =
    Expanda “{ panels-stashes-heading }” e selecione “Draft release note edits” para ver a alteração salva. Abra o menu dessa entrada e escolha “{ commands-pop-stash }”.

    O branch atual edita a mesma linha. Resolve o notes.txt da lista de arquivos em conflito. Verifique se as alterações recuperadas estão presentes antes de remover o stash salvo.

app-select-document-the-release-checks-in =
    Selecione “Document the release checks” no gráfico. Abra guide.md na lista de arquivos alterados para revisar as diferenças.

    Ative “{ panels-include-unchanged-files }” e abra checklist.md para ler a versão registrada neste commit.

app-start-practicing = Comece a praticar
app-close-sample-tab = Fechar aba de amostra
app-dismiss-notification = Dispensar notificação
app-copy-error-message = Copiar mensagem de erro
app-minimize = Minimizar
app-restore = Restaurar
app-maximize = Maximizar
app-save-or-discard-the-changes-to = Salve ou descarte as alterações para { $file } primeiro.
app-wait-for-the-file-to-finish = Aguarde que o arquivo termine de salvar.
app-save-changes-before-closing = Salvar alterações antes de fechar?
app-save-changes-before-leaving = Salvar alterações antes de sair?

app-your-changes-are-lost-if-you =
    { $files }

    Suas alterações serão perdidas se você não salvá-las.

app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    Salvar está indisponível enquanto o GitCraft instala sua atualização. Descarte estas alterações ou cancele e tente novamente quando a instalação terminar.

app-discard = Descartar
app-save = Salvar

app-age-short =
    { $unit ->
        [year] { $count } a
        [month]
            { $count ->
                [one] { $count } mês
               *[other] { $count } meses
            }
        [week] { $count } sem.
        [day] { $count } d
        [hour] { $count } h
        [minute] { $count } min
       *[second] { $count } s
    }

app-check-for-updates-checked-just-now = Verificar atualizações · verificado agora mesmo
app-check-for-updates-checked-minutes-ago = Verificar atualizações · verificado { $minutes }m atrás
app-check-for-updates = Verificar se há atualizações
app-new-tab = Nova aba
app-close-tab = Fechar aba
app-reopen-closed-tab = Reabrir aba fechada
app-clone-repo = Clonar repositório…
app-init-repo = Criar repositório…
app-open-repo = Abrir repositório…
app-open-repo-in-new-window = Abrir Repositório em Nova Janela…
app-open-repo-management = Gerenciar repositórios
app-manage-workspaces = Gerenciar espaços de trabalho…
app-open-repo-in = Abrir Repositório em { $editor }
app-open-external-terminal = Abrir o Terminal Externo
app-open-in-file-manager = Abrir no Gerenciador de Arquivos
app-file-history-blame = Histórico de arquivos / Blame…
app-preferences = Preferências…
app-sign-out = Sair
app-exit = Sair
app-quit = Sair
app-redo = Refazer
app-undo = Desfazer
app-show-left-panel = Mostrar o painel esquerdo
app-show-commit-details-panel = Mostrar Painel de Detalhes de Commit
app-commit-details-below-graph = Detalhes de Commit abaixo do gráfico
app-show-toolbar-labels = Mostrar rótulos da barra de ferramentas
app-show-menus-in-title-bar = Mostrar menus na barra de título
app-show-terminal-panel = Mostrar painel de terminal
app-increase-zoom = Aumentar Zoom
app-decrease-zoom = Diminuir Zoom
app-reset-zoom-2 = Redefinir o zoom
app-toggle-full-screen = Alternar tela cheia
app-activity-log-2 = Registro de Atividade
app-command-palette = Paleta de Comandos
app-guided-sample-workflows-2 = Fluxos de trabalho de amostra guiados
app-copy-diagnostics = Diagnósticos de cópia
app-view-activity-logs = Ver registros de atividade
app-view-release-notes = Ver notas de lançamento
app-join-discord = Junte-se ao Discord
app-file = Arquivo
app-edit = Editar
app-view = Exibir
app-help = Ajuda
app-diagnostics-copied = Diagnósticos copiados
app-version-stage-6 = Versão { $version } · Stage 6
app-a-graphical-git-client-built-with = Um cliente gráfico Git construído com Rust. Cada ação executa a linha de comando Git real.
app-could-not-save-preferences = Não foi possível salvar as preferências: { $error }
app-rebased = Rebaseado em { $branch }
app-rebased-detached-head = Rebase em HEAD desanexado
app-dismiss-rebase-result = Descartar resultado do rebase
app-compare = Comparar
app-compare-the-tips-before-and-after = Compare as dicas antes e depois da rebase
app-history-filters-could-not-be-applied = Os filtros de histórico não puderam ser aplicados
app-this-repository-could-not-be-opened = Este repositório não pôde ser aberto
app-clear-history-filters = Limpar filtros de histórico
app-try-again = Tentar novamente
app-locate-folder = Localizar pasta…
app-locate-the-repository-folder = Localize a pasta do repositório
app-loading-repository = Carregando repositório…
app-default-profile = Perfil padrão
app-repositories-start-screen = Repositórios (tela inicial)
app-launchpad = Launchpad
app-workspaces = Espaços de trabalho
app-new-tab-2 = Nova aba ({ $shortcut })
app-preferences-2 = Preferências
app-notifications = Notificações
app-action-in-repository = { $repository } · { $action }
app-notifications-unread = Notificações ({ $badge } não lidos)
app-tabs-list = Lista de abas
app-tabs-list-2 = Lista de abas ({ $shortcut })
app-close-2 = Fechar { $title }

app-tab-workspaces =
    { $count ->
        [one] Espaço de trabalho: { $names }
       *[other] Espaços de trabalho: { $names }
    }

app-close-tab-2 = Fechar aba
app-close-other-tabs = Fechar outras abas
app-close-tabs-to-the-right = Fechar abas para a direita
app-rename-tab = Renomear a aba
app-move-tab-left = Mover aba para a esquerda
app-move-tab-right = Mover aba para a direita
app-drag-to-resize-the-tab-escape = Arraste para redimensionar a aba { $title }. Escape cancela. Clique duas vezes para ajustar o título.
app-tab-name = Nome da aba
app-rename = Renomear
app-open-tabs = Abrir separadores
app-closed-recently = Fechado recentemente
app-profiles-heading = Perfis
app-manage-profiles = Gerenciar os perfis…
app-accounts = Contas…
app-follow-system = Siga o sistema
app-dark = Escuro
app-light = Claro
app-dark-high-contrast = Escuro (alto contraste)
app-light-high-contrast = Luz (alto contraste)
app-fetch-all = Buscar tudo
app-pull-fast-forward-if-possible = Pull (fast-forward se possível)
app-pull-fast-forward-only = Pull (somente fast-forward)
app-pull-rebase = Pull (rebase)
app-toolbar-repository = repositório
app-open-repositories = Repositórios abertos
app-toolbar-branch = branch
app-toolbar-detached = { $sha } (desanexado)
app-filter-branches = Filtrar branches
app-checkout-a-local-branch = Checkout de um branch local
app-open-worktree = { $name } (abrir worktree)
app-no-matching-branches = Nenhum branch correspondente
app-create-branch-b = Criar branch…    { $menu }+B
app-nothing-to-undo = Nada a desfazer
app-undo-2 = Desfazer { $action }
app-nothing-to-redo = Nada para refazer
app-redo-2 = Refazer { $action }
app-pull = Pull
app-pull-is-not-available-when-in = Pull não está disponível quando em um estado HEAD separado
app-fetch = Fetch
app-pull-options = Opções de pull
app-select-the-default-pull-fetch-operation = Selecione a operação pull/fetch padrão a ser executada ao clicar neste botão
app-set-as-default = Definir como padrão
app-push = Push
app-push-is-not-available-when-in = O push não está disponível quando em um estado HEAD separado
app-branch = Branch
app-create-branch-b-2 = Criar branch ({ $menu }+B)
app-stash = Stash
app-stash-changes = Mudanças de Stash
app-stash-options = Opções de Stash
app-stash-with-a-title = Stash com um título
app-stash-and-keep-staged-changes = Criar stash e manter alterações preparadas
app-stash-untracked-files-only = Guardar no stash apenas arquivos não rastreados
app-pop = Pop
app-pop-the-latest-stash = Pop do stash mais recente
app-terminal = Terminal
app-toggle-the-terminal-panel-ctrl = Alternar o painel do terminal (Ctrl+`)
app-actions = Ações
app-search = Pesquisar
app-search-commits-f = Pesquisar commits ({ $menu }+F)
app-fetch-all-remotes-l = Buscar de todos os remotos    { $menu }+L
app-fetch-more-history = Buscar mais histórico…
app-add-remote = Adicionar remoto…
app-repository-maintenance = Manutenção do repositório…
app-compare-commit-ranges = Comparar intervalos de commit…
app-recover-commits-from-reflog = Recuperar commits do reflog…
app-recover-discarded-changes = Recuperar alterações descartadas…
app-initialize-edit-gitflow = Inicializar / editar Gitflow…
app-add-submodule = Adicionar submódulo…
app-add-a-new-worktree = Adicionar um novo worktree…
app-clean-up-local-branches = Limpe as branches locais…
app-sparse-checkout = Sparse CheckoutTradução…
app-git-lfs-enable-for-this-repository = Git LFS: habilitar para este repositório
app-git-lfs-track-a-pattern = Git LFS: rastrear um padrão…
app-git-lfs-pull-lfs-files = Git LFS: puxar arquivos LFS
app-git-lfs-review-cache-cleanup = Git LFS: revisão da limpeza de cache…
app-save-or-cancel-the-changes-to = Salve ou cancele as alterações neste arquivo para procurar commits.
app-an-update-is-ready-restart-gitcraft = Uma atualização está pronta. Reinicie o GitCraft para instalá-la.
app-gitcraft-is-the-newest-version = GitCraft { $version } é a versão mais recente.
app-could-not-check-for-updates = Não foi possível verificar se há atualizações: { $error }
app-the-update-could-not-be-downloaded = A atualização não pôde ser baixada: { $error }
app-could-not-save-preferences-before-restarting = Não foi possível salvar as preferências antes de reiniciar: { $error }
app-the-update-could-not-be-installed = A atualização não pôde ser instalada: { $error }
app-isnt-on-a-website-gitcraft-can = { $remote } não está em um site que o GitCraft possa vincular.
app-on-remote = { $link } no controle remoto: { $remote }
app-on-remote-2 = No controle remoto: { $remote }

app-month-name =
    { $month ->
        [1] janeiro
        [2] fevereiro
        [3] março
        [4] abril
        [5] maio
        [6] junho
        [7] julho
        [8] agosto
        [9] setembro
        [10] outubro
        [11] novembro
       *[12] dezembro
    }

app-month-short =
    { $month ->
        [1] jan.
        [2] fev.
        [3] mar.
        [4] abr.
        [5] mai.
        [6] jun.
        [7] jul.
        [8] ago.
        [9] set.
        [10] out.
        [11] nov.
       *[12] dez.
    }

app-weekday-name =
    { $day ->
        [1] segunda-feira
        [2] terça-feira
        [3] quarta-feira
        [4] quinta-feira
        [5] sexta-feira
        [6] sábado
       *[7] domingo
    }

app-weekday-short =
    { $day ->
        [1] seg.
        [2] ter.
        [3] qua.
        [4] qui.
        [5] sex.
        [6] sáb.
       *[7] dom.
    }

app-time-hours-ago =
    { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }

app-time-days-ago =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }

app-time-weeks-ago =
    { $count ->
        [one] há { $count } semana
       *[other] há { $count } semanas
    }

app-time-months-ago =
    { $count ->
        [one] há { $count } mês
       *[other] há { $count } meses
    }

app-time-years-ago =
    { $count ->
        [one] há { $count } ano
       *[other] há { $count } anos
    }

app-time-years-or-more-ago = há { $count }+ anos
