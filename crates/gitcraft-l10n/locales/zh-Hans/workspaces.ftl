# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.

workspaces-failed = 失败
workspaces-succeeded = 成功
workspaces-scan-for-repositories = 扫描仓库
workspaces-checked-folders = 已检查 { $count } 个文件夹
workspaces-close = 关闭
# After scanning a folder for repositories.
workspaces-repositories-found = 找到 { $count } 个仓库
# After scanning: linked worktrees are shown with their main repository.
workspaces-linked-worktrees-grouped = 已归组 { $count } 个关联工作树
workspaces-folders-could-not-be-read = { $count } 个文件夹无法读取
workspaces-filter-discovered-repositories = 筛选发现的仓库
workspaces-select-visible = 选择可见项
workspaces-clear-visible = 清除可见项
# How many repositories are selected.
workspaces-selected-count = 已选择 { $count } 个
workspaces-no-git-working-directories-found = 未找到 Git 工作目录。
workspaces-no-repositories-match-the-filter = 没有与筛选条件匹配的仓库。
workspaces-already-in-favorites = 已在收藏夹中
workspaces-review-discovered-repositories = 审阅发现的仓库
workspaces-add-to-favorites = 添加到收藏夹
workspaces-added-to-favorites = 已将 { $count } 个仓库添加到收藏夹
workspaces-remote-branches-will-be-deleted = 警告：将删除 { $count } 个远程分支。此操作无法撤销。
workspaces-older-than-days = 早于（天）：
workspaces-merge-status = 合并状态：
workspaces-any = 任意
workspaces-merged = 已合并
workspaces-not-merged = 未合并
workspaces-remote-status = 远程状态：
workspaces-has-upstream = 有上游
workspaces-doesnt-have-upstream = 没有上游
workspaces-upstream-gone = 上游已不存在
workspaces-compare-patches-against-the-default-branch = 将补丁与默认分支比较。等效的补丁可能对应不同的提交。
workspaces-include-squash-and-rebase-merged-changes = 包括以压缩或变基方式合并的更改
workspaces-enter-the-age-in-whole-days = 请输入整数天数。
workspaces-eligible-branches-shown = { $shown }/{ $total } 个符合条件的分支
workspaces-select-all-branches = 选择所有分支
# A link that shows or hides the repositories left out of a review. $action is show or hide.
workspaces-show-excluded =
    { $action ->
        [hide] 隐藏已排除的项（{ $count }）
       *[show] 显示已排除的项（{ $count }）
    }
workspaces-default-branch = 默认分支
workspaces-checked-out-at = 已在 { $worktree } 检出
workspaces-loading = 正在加载…
workspaces-no-branches-match-the-current-filters = 没有与当前筛选条件匹配的分支
workspaces-equivalent-patch = 等效补丁
workspaces-not-merged-2 = 未合并
# A branch whose upstream branch was deleted on the remote.
workspaces-upstream-branch-gone = { $upstream }（已不存在）
workspaces-none = 无
workspaces-upstream = 上游
# A check box beside a branch to delete. When checked, its remote branch is deleted too.
workspaces-delete-remote-option = 远程
workspaces-also-delete-remote-branch = 同时删除远程分支 { $upstream }
workspaces-delete-branches = 删除 { $count } 个分支
workspaces-clean-up-local-branches = 清理本地分支
workspaces-sparse-checkout = 稀疏检出
workspaces-turn-on = 开启
workspaces-update = 更新
workspaces-turn-off = 关闭
workspaces-only-files-matching-these-patterns-stay = 只有匹配这些模式的文件会保留在工作目录中（每行一个，.gitignore 格式）。其他文件仍在仓库中。
workspaces-favorites = 收藏夹
workspaces-open = 已打开
workspaces-recent = 最近
workspaces-search-repositories = 搜索仓库
workspaces-scan-folder = 扫描文件夹
workspaces-choose-a-folder-to-scan-for = 选择要扫描 Git 仓库的文件夹
workspaces-read-the-working-copy-and-branch = 重新读取工作副本和分支状态
workspaces-refresh-status = 刷新状态
workspaces-fetch-all = 全部获取
workspaces-fetch-all-repositories = 获取所有仓库
workspaces-pull-all = 全部拉取
workspaces-pull-all-repositories = 拉取所有仓库
workspaces-location = 位置
workspaces-repository = 仓库
workspaces-resize-column = 调整“{ $title }”列宽
workspaces-branch = 分支
workspaces-remove-all = 全部移除
# A link that fetches the { $count } repositories listed in the group.
workspaces-fetch = 获取 { $count } 个
workspaces-open-repositories = 打开 { $count } 个仓库
workspaces-no-results-found = 未找到结果
workspaces-none-yet = 暂无
workspaces-git-operation-running = Git 操作正在运行
workspaces-add-repository-to-favorites = 将仓库添加到收藏夹
workspaces-remove-repository-from-favorites = 从收藏夹移除仓库
workspaces-worktree-of = { $repository } 的工作树
workspaces-fetch-repository = 获取仓库
workspaces-open-in-file-manager = 在文件管理器中打开
workspaces-pull-repository = 拉取仓库
workspaces-remove-repository = 移除仓库
workspaces-checked = 检查于 { $age }
workspaces-checking = 正在检查…
workspaces-the-repository-is-unavailable = 仓库不可用。
workspaces-conflicts = 冲突
workspaces-clean = 干净
# How many uncommitted changes a repository has.
workspaces-change-count = { $count } 处更改
workspaces-repository-management = 仓库管理
workspaces-no-repositories-to-fetch = 没有可获取的仓库
workspaces-no-repositories-to-pull = 没有可拉取的仓库
workspaces-wait-for-the-repositories-being-pulled = 请等待正在拉取或获取的仓库完成
workspaces-wait-for-the-current-repository-operation = 请等待当前仓库操作完成后，再获取或拉取所选仓库
# While pulling or fetching every repository in a workspace. $action is pull or fetch.
workspaces-bulk-progress =
    { $action ->
        [pull] 正在拉取仓库（已完成 { $done }/{ $total }）…
       *[fetch] 正在获取仓库（已完成 { $done }/{ $total }）…
    }
workspaces-skipped-the-folder-no-longer-contains = 已跳过 { $path }。该文件夹中已不再包含工作区仓库。
# After pulling or fetching every repository in a workspace. $action is pull or fetch; $failed is how many failed.
workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull] 已拉取 { $done }/{ $total } 个仓库
               *[fetch] 已获取 { $done }/{ $total } 个仓库
            }
       *[other]
            { $action ->
                [pull] 已拉取 { $done }/{ $total } 个仓库；{ $failed } 个失败
               *[fetch] 已获取 { $done }/{ $total } 个仓库；{ $failed } 个失败
            }
    }
workspaces-all-repositories = 所有仓库
workspaces-all-operations = 所有操作
workspaces-any-result = 任意结果
workspaces-copy-summary = 复制摘要
workspaces-copy-the-time-operation-and-result = 复制每个匹配条目的时间、操作和结果。不包括命令、输出和仓库路径。
# How many log entries the filter shows.
workspaces-entries-shown = { $shown }/{ $count } 个条目
workspaces-no-activity-matches-these-filters = 没有与这些筛选条件匹配的活动。
workspaces-no-git-activity-yet = 还没有 Git 活动。
workspaces-command-duration = 命令耗时
workspaces-command-took-at-least-2-seconds = 命令耗时至少 2 秒
workspaces-open-conflict = 打开冲突
workspaces-review-stash = 审阅贮藏
workspaces-activity-log = 活动日志
workspaces-plan-main-window = 主窗口和日常 Git 操作
workspaces-stage-1 = 阶段 1
workspaces-tabs-toolbar-panels-commit-graph-stage = 标签页、工具栏、面板、提交图表 · 暂存、提交、修补、丢弃 · 分支、标签、贮藏 · 获取、拉取、推送 · 撤销 / 重做、搜索、活动日志
workspaces-plan-deeper-graph-and-diffs = 更深入的图表和差异
workspaces-hunk-inline-split-diffs-line-staging = 代码块 / 内联 / 分栏差异、按行暂存、编辑和保存 · 文件历史和追溯 · 更多图表列、仅显示 / 隐藏分支 · 比较提交、加载更多历史、图像差异
workspaces-stage-2 = 阶段 2
workspaces-interactive-rebase-merge-conflict-tool-reword = 交互式变基 · 合并冲突工具 · 改写说明、压缩、丢弃
workspaces-rewriting-history-and-conflicts = 改写历史和冲突
workspaces-stage-3 = 阶段 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = 远程、工作树、子模块 · Gitflow、LFS · 凭据管理器、SSH、GPG · 带进度的任务队列
workspaces-repository-management-and-accounts = 仓库管理和账户
workspaces-stage-4 = 阶段 4
workspaces-command-palette-built-in-terminal-workspaces = 命令面板 · 内置终端 · 工作区、个人资料、偏好设置 · 主题
workspaces-productivity = 效率
workspaces-stage-5 = 阶段 5
workspaces-online-services-ai-and-shipping = 在线服务、AI 和发布
workspaces-pull-requests-issues-launchpad-cloud-patches = 拉取请求、议题、Launchpad · 云补丁、团队 · AI 助手、代理视图 · 安装程序和更新
workspaces-stage-6 = 阶段 6
workspaces-gitcraft-feature-plan = GitCraft 功能计划
workspaces-plan-done = 已完成
workspaces-plan-in-progress = 进行中
workspaces-plan-planned = 已规划

# A small heading above a workspace's name.
workspaces-workspace-heading = 工作区
# How many repositories the filter shows.
workspaces-repositories-shown = 显示 { $shown }/{ $total } 个

workspaces-workspaces = 工作区
workspaces-workspace = 工作区
workspaces-deleted-the-workspace = 已删除工作区
# A small heading above the Workspaces title.
workspaces-workspaces-heading = 工作区
workspaces-new-workspace = 新建工作区
workspaces-import = 导入
workspaces-editor-workspace-file = 编辑器工作区文件…
workspaces-gitcraft-workspace-file = GitCraft 工作区文件…
workspaces-all-workspaces = ← 所有工作区
workspaces-choose-a-code-workspace-file = 选择 .code-workspace 文件
workspaces-editor-workspace = 编辑器工作区
workspaces-created-the-workspace = 已创建工作区 { $name }
workspaces-search-workspaces = 搜索工作区
workspaces-no-workspaces-yet-create-one-to = 还没有工作区。创建一个来归组仓库。
workspaces-no-workspaces-match-this-search = 没有与此搜索匹配的工作区。
# How many repositories a workspace has.
workspaces-repository-count = { $count } 个仓库
# How many repositories a workspace has, and how many of their folders are missing.
workspaces-repository-count-missing = { $count } 个仓库 · { $missing } 个缺失
workspaces-delete-workspace = 删除工作区
workspaces-export-workspace = 导出工作区
workspaces-edit-workspace = 编辑工作区
workspaces-edit-the-workspace-name-and = 更改工作区名称和颜色
workspaces-save-changes = 保存更改
workspaces-concurrent-edit = 另一个窗口中的个人资料或工作区列表已更改。请检查当前工作区后重试。
workspaces-updated-the-workspace = 已更新工作区 { $name }
workspaces-this-workspace = 此工作区
workspaces-delete-the-workspace = 删除工作区 { $name }？
workspaces-its-repositories-stay-on-disk-only = 其中的仓库仍保留在磁盘上。只会移除工作区。
workspaces-cancel = 取消
workspaces-select-a-workspace-to-see-its = 选择工作区以查看其仓库和操作。
workspaces-workspace-name = 工作区名称
workspaces-open-or-clone-some-repositories-first = 请先打开或克隆一些仓库，或从工作区面板中添加。
workspaces-repositories = 仓库
workspaces-clear = 清除
workspaces-select-all = 全选
workspaces-create-workspace = 创建工作区
