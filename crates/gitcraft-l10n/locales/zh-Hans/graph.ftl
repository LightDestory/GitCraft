# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.

graph-filter-branches-and-tags = 筛选分支和标签
graph-no-matching-branches-or-tags = 没有匹配的分支或标签。
graph-check-out = 检出
graph-check-out-detached = 以分离头指针检出
graph-check-out-2 = 检出 { $name }
graph-preset-name = 预设名称
graph-save-graph-preset = 保存图表预设
graph-save-preset = 保存预设
graph-a-graph-preset-already-uses-that = 已有图表预设使用该名称。
graph-the-checked-out-commit-is-outside = 已检出的提交不在已加载的历史中。
graph-go-to-checked-out-commit = 转到已检出的提交
# Read by screen readers for the column resize handles; the names match the column titles.
graph-column-width =
    { $column ->
        [refs] 分支 / 标签列宽
        [graph] 图表列宽
        [message] 提交描述列宽
        [author] 作者列宽
        [date] 提交日期 / 时间列宽
        [sha] SHA 列宽
       *[changes] 更改列宽
    }
graph-drag-or-use-the-left-and = 拖动或使用左右方向键调整大小。双击或按 Delete 键可重置。
# A column heading above the commit graph, in capitals where the language has them.
graph-column-branch-tag = 分支 / 标签
graph-go-to-the-pinned-branch = 转到固定的分支
# A column heading above the commit graph.
graph-column-commit-message = 提交说明
graph-column-settings = 列设置
graph-columns = 列
graph-author = 作者
graph-branch-tag = 分支 / 标签
graph-changes = 更改
graph-commit-date-time = 提交日期 / 时间
graph-commit-description = 提交描述
graph-graph = 图表
graph-sha = SHA
graph-reset-column-widths = 重置列宽
graph-reset-columns-to-default-layout = 将列重置为默认布局
graph-reset-columns-to-compact-layout = 将列重置为紧凑布局
graph-customize-this-repository = 自定义此仓库
graph-smart-branch-visibility-2 = 智能分支可见性
graph-save-current-layout = 保存当前布局…
graph-use-profile-defaults = 使用个人资料默认设置
graph-repository-graph-presets = 仓库图表预设
graph-lazy-load-commits = 在图表中延迟加载提交
graph-show-commit-description-in-graph = 在图表中显示提交描述
graph-hidden-branches-tags = 隐藏的分支 / 标签
graph-show = 显示 { $name }
graph-show-all = 全部显示
# A column heading above the commit graph.
graph-column-author = 作者
# A column heading above the commit graph.
graph-column-commit-date-time = 提交日期 / 时间
# A column heading above the commit graph: the commit ID.
graph-column-sha = SHA
# A column heading above the commit graph: lines added and removed.
graph-column-changes = 更改
graph-clear-filters = 清除筛选
graph-edit = 编辑
graph-committer-dates-through-utc = 提交者日期 { $from } 至 { $through }（UTC）
graph-committer-date-from-utc = 提交者日期自 { $from }（UTC）起
graph-committer-date-through-utc = 提交者日期截至 { $through }（UTC）
graph-filtered-history = 筛选后的历史
graph-filtered-history-2 = 筛选后的历史 · { $detail }
graph-soloing-branches = 仅显示 { $count } 个分支：{ $names }
graph-stop-soloing = 停止仅显示
graph-first-bad-commit = 第一个有问题的提交 { $sha }
graph-bisect-in-progress-marked-testing = 二分查找进行中 · 已标记 { $count } 个 · 正在测试 { $sha }
graph-reset-bisect = 重置二分查找
graph-no-commits-yet-make-the-first = 还没有提交——在右侧创建第一个提交。
# Placeholder in the summary box of the uncommitted changes row. WIP means work in progress.
graph-wip-hint = // 进行中
graph-could-not-load-history-retry = 无法加载历史。重试
graph-load-more-commits = 加载更多提交
graph-loading-more-commits = 正在加载更多提交…
graph-browse-branches-and-tags-on-this = 浏览此提交上的分支和标签
graph-search-branches-and-tags-on-this = 搜索此提交上的分支和标签
graph-remote-branch = 远程分支：{ $name }
graph-worktree-uncommitted-changes = 位于 { $path } 的工作树中有 { $count } 处未提交的更改。点击打开。
# How many files a commit changes, beside it in the graph.
graph-file-count = { $count } 个文件
graph-search-commits-by-message-author-or = 按说明、作者或 SHA 搜索提交
graph-previous-shift-enter = 上一个（Shift+Enter）
graph-next-enter = 下一个（Enter）
graph-close-esc = 关闭（Esc）
graph-history-filters = 历史筛选
# How many commits match the search in the graph. $scope is loaded while older history can still be searched, otherwise all.
graph-search-match-count =
    { $scope ->
        [loaded] 已加载的 { $count } 个匹配项
       *[all] { $count } 个匹配项
    }
# The selected search result and how many commits match. $scope is loaded or all, as above.
graph-search-match-position =
    { $scope ->
        [loaded] 第 { $position } 个，共 { $count } 个已加载的匹配项
       *[all] 第 { $position } 个，共 { $count } 个匹配项
    }
graph-searching-older-commits = 正在搜索更早的提交…
graph-search-older-commits = 搜索更早的提交
graph-could-not-load-older-commits = 无法加载更早的提交
graph-pull-request =
    { "" }
    拉取请求 #{ $number }
graph-tag = 标签
graph-remote-branch-2 = 远程分支
graph-current-branch = 当前分支
graph-local-branch = 本地分支
graph-upstream-is-missing-locally-fetch-with = 本地缺少上游 { $upstream }。请使用修剪选项获取，或设置新的上游。
graph-no-upstream-branch-configured = 未配置上游分支。
graph-up-to-date-with-upstream = 与 { $upstream } 的本地引用一致。
graph-ahead-of-upstream = 领先 { $upstream } 的本地引用 { $count } 个提交。
graph-behind-upstream = 落后 { $upstream } 的本地引用 { $count } 个提交。
graph-ahead-and-behind-upstream = 领先 { $upstream } 的本地引用 { $ahead } 个提交，落后 { $behind } 个提交。
graph-merging-into = 正在将 { $incoming } 合并到 { $current }
graph-rebasing-onto = 正在将 { $incoming } 变基到 { $current }
graph-merge-in-progress = 合并进行中
graph-rebase-in-progress = 变基进行中
# $state is the Git operation: cherry-picking, reverting or applying-mailbox (git am).
graph-operation-in-progress =
    { $state ->
        [cherry-picking] 拣选进行中
        [reverting] 还原进行中
        [applying-mailbox] 补丁导入进行中
       *[other] Git 操作进行中
    }
# $status is one of the in-progress messages above.
graph-with-merge-conflicts = { $status } — 检测到合并冲突
graph-abort-merge = 中止合并
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-abort-operation =
    { $operation ->
        [cherry-pick] 中止拣选
        [revert] 中止还原
        [am] 中止补丁导入
       *[other] 中止变基
    }
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-continue-operation =
    { $operation ->
        [cherry-pick] 继续拣选
        [revert] 继续还原
        [am] 继续补丁导入
       *[other] 继续变基
    }
graph-recovery = 恢复
graph-skip-commit = 跳过提交
graph-git-could-not-verify-the-merge = Git 无法验证此合并。请刷新仓库后重试。
graph-git-could-not-verify-the-operation = Git 无法验证此操作。请刷新仓库后重试。
graph-git-will-try-to-restore-the = Git 将尝试把索引和工作树恢复到合并之前的状态。完成后请查看工作区更改，尤其是合并开始时已有本地修改的情况。
graph-git-will-return-the-branch-to = Git 将把分支恢复到变基之前的末端。变基期间所做的修改可能会丢失。完成后请查看工作区更改，确认是否有重新应用的自动贮藏。
graph-git-will-stop-this-operation-and = Git 将停止此操作，并尝试恢复到开始时的状态。操作期间解决的冲突可能会丢失。
graph-the-git-operation-changed-review-the = Git 操作已变化。中止前请先查看当前状态。
