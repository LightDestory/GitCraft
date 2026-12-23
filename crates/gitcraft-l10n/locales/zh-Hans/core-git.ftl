# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.
# Undo labels are short verb phrases, shown after "撤销" and "重做" and after "撤销成功：".

core-git-the-branch-commit-or-push-destination = 检查远程时，分支、提交或推送目标发生了变化。
core-git-force-push-requires-a-local-branch = 强制推送需要一个本地分支。
core-git-the-current-branch-is-no-longer = 当前分支已不可用。
core-git-set-a-single-push-destination-for = 强制推送前，请为此分支设置唯一的推送目标。
core-git-this-push-mapping-requires-an-explicit = 此推送映射需要先明确指定目标，才能强制推送。
core-git-the-push-destination-could-not-be = 无法解析推送目标。
core-git-force-push-requires-a-branch-destination = 强制推送需要一个分支作为目标。
core-git-force-push-requires-one-explicitly-reviewed = 强制推送需要一个经过明确审阅的推送 URL。
# $kind is the reference type: branch or tag.
core-git-enter-a-name =
    { $kind ->
        [branch] 请输入分支名称。
       *[tag] 请输入标签名称。
    }
core-git-unknown-git-reference-type = 未知的 Git 引用类型。
# $kind is the reference type: branch or tag.
core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] 请输入有效的分支名称。Git 保留开头的短横线和部分字符。
       *[tag] 请输入有效的标签名称。Git 保留开头的短横线和部分字符。
    }
core-git-no-local-changes-to-save = 没有要保存的本地更改
core-git-there-are-no-changes-to-discard = 没有可放弃的更改。
core-git-resolve-the-conflicts-in-working-changes = 请在“工作区更改”中解决冲突。贮藏已保留。
core-git-pulled-successfully-but-reapplying-your-local = 拉取成功，但重新应用本地更改时产生了冲突。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-checkout-and-restore-stashed-changes = 检出 { $to } 并恢复贮藏的更改
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-checkout = 检出 { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-branch = 创建分支 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-branch = 删除分支 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rename-branch = 将 { $from } 重命名为 { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-tag = 创建标签 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-reset = 重置
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-tag = 删除标签 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-discard-changes = 放弃更改
core-git-undo-history-exceeds-the-storage-limit = 撤销历史超出了存储上限。
core-git-undo-history-is-not-a-regular-file = 撤销历史不是常规文件。
core-git-invalid-undo-storage-path = 撤销存储路径无效。
core-git-operation-branch = 分支
core-git-operation-checkout = 检出
core-git-operation-cherry-pick = 拣选
core-git-operation-commit = 提交
core-git-operation-configuration = 配置
core-git-operation-fetch = 获取
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = 查看
core-git-operation-merge = 合并
core-git-operation-other = 其他
core-git-operation-patch = 补丁
core-git-operation-pull = 拉取
core-git-operation-push = 推送
core-git-operation-rebase = 变基
core-git-operation-remote = 远程
core-git-operation-repository-setup = 仓库设置
core-git-operation-revert = 还原
# A kind of Git operation, as the Activity Log filters them.
core-git-operation-stage = 暂存
core-git-operation-stash = 贮藏
core-git-operation-submodule = 子模块
core-git-operation-tag = 标签
core-git-operation-undo = 撤销
core-git-operation-working-changes = 工作区更改
core-git-operation-worktree = 工作树
core-git-save-undo-history = 保存撤销历史
# The result of a Git operation that was stopped before it finished.
core-git-cancelled = 已取消
core-git-finish-or-abort-the-current-merge = 贮藏前请先完成或中止当前的合并、变基或重放。其冲突状态已保留。
core-git-choose-how-to-handle-your-uncommitted = 检出前请选择如何处理未提交的更改。
core-git-could-not-save-local-changes-in =
    无法将本地更改保存到贮藏中。

    { $message }
core-git-could-not-verify-the-stash-git = 无法验证 Git 创建的贮藏。切换前请检查“贮藏”。
core-git-your-local-changes-are-saved-in = 你的本地更改已保存在贮藏 { $name } 中。
core-git-is-no-longer-available-refresh-the = { $ref_name } 已不可用。请刷新仓库后重试。
core-git-squashed-review-and-commit-the-staged = 已压缩 { $ref_name }，请审阅并提交已暂存的更改
core-git-merged = 已合并 { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = 检出目标不可用。请刷新仓库后重试。
core-git-already-checked-out = 已经检出 { $target }
core-git-changes-before-checking-out = 检出 { $target } 前的更改
core-git-checked-out = 已检出 { $target }
core-git-local-changes-block-this-checkout =
    本地更改阻止了此次检出。

    { $message }
core-git-that-remote-branch-is-no-longer = 该远程分支已不可用。请刷新仓库后重试。
core-git-local-branch-does-not-track-create = 本地分支“{ $local }”没有跟踪“{ $remote_branch }”。请从所选远程提交创建一个不同名称的本地分支，或在检出前明确更改它的上游。
core-git-changes-before-checking-out-2 = 检出 { $remote_branch } 前的更改
core-git-the-local-branch-changed-during-checkout = 检出期间本地分支发生了变化。请刷新后重试。
core-git-the-local-branch-is-checked-out =
    { $error }

    本地分支 { $local } 已检出。
core-git-the-local-branch-changed-during-the = 快进期间本地分支发生了变化。请刷新并检查其当前状态。
core-git-checked-out-and-fast-forwarded-it = 已检出 { $local } 并将其快进到 { $remote_branch }
core-git-fast-forwarded-to = 已将 { $local } 快进到 { $remote_branch }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-fast-forward = 快进 { $branch }
core-git-checked-out-2 = 已检出 { $local }
core-git-is-already-up-to-date-with = { $local } 已与 { $remote_branch } 保持同步。
core-git-is-ahead-of = { $local } 领先于 { $remote_branch }。
core-git-has-diverged-from-merge-or-rebase = { $local } 与 { $remote_branch } 已分叉。请合并或变基来整合它们。
core-git-checked-out-3 = 已检出 { $local }。{ $summary }
core-git-changed-during-checkout-so-was-not = { $message } 检出期间 { $remote_branch } 发生了变化，因此 { $local } 没有与它关联。请再次检出以建立关联。
core-git-could-not-be-linked-to = { $message } 无法将 { $local } 关联到 { $remote_branch }：{ $detail }
core-git-linked-to = 已将 { $local } 关联到 { $remote_branch }。{ $message }
core-git-choose-a-parent-of-this-merge = 请选择此合并提交的一个父提交（1–{ $count }）。
core-git-cherry-picked-commit = 已拣选提交
core-git-reverted-commit = 已还原提交
core-git-the-selected-stash-no-longer-exists = 所选贮藏已不存在。请刷新贮藏列表后重试。
core-git-staged = 已暂存
core-git-unstaged = 已取消暂存
core-git-staged-all-changes = 已暂存所有更改
core-git-unstaged-all-changes = 已取消暂存所有更改
core-git-the-file-has-no-containing-folder = 该文件没有所在文件夹。
core-git-only-regular-files-inside-the-current = 只能删除当前工作目录中的普通文件。
core-git-this-file-is-no-longer-in = 此文件已不在工作区更改中。删除前请先刷新。
core-git-could-not-delete = 无法删除 { $file }：{ $error }
core-git-deleted-from-the-working-directory = 已从工作目录中删除 { $file }
core-git-the-working-changes-no-longer-match = 工作区更改与此预览不再一致。放弃前请重新审阅。
core-git-restored-discarded-changes = 已恢复放弃的更改
core-git-resolve-and-stage-every-conflicted-file = 提交前请解决并暂存所有冲突文件。“全部提交”无法自动解决冲突。
core-git-type-a-commit-summary-first = 请先输入提交摘要
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-amend-commit = 修补提交
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-commit = 提交
core-git-amended-previous-commit = 已修补上一个提交
core-git-committed = 已提交
core-git-the-pull-request-has-an-invalid = 拉取请求的来源提交无效。
core-git-the-pull-request-changed-during-checkout = 检出期间拉取请求发生了变化。请刷新后重试。
core-git-checked-out-the-pull-requests-source = 已检出拉取请求的来源提交
core-git-created-branch-but-could-not-check =
    已创建分支 { $name }，但无法检出。

    { $message }
core-git-created-and-checked-out = 已创建并检出 { $name }
core-git-created-branch = 已创建分支 { $name }
core-git-the-local-branch-is-protected-or = 本地分支受保护，或已与合并的提交不一致。
core-git-deleted = 已删除 { $name }
core-git-the-remote-branch-is-no-longer = 远程分支已不再配置。
core-git-the-remote-branch-name-is-invalid = 远程分支名称无效。
core-git-deleted-2 = 已删除 { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = 分支的上游已更改。请刷新后重试。
core-git-the-branchs-upstream-configuration-has-several = 分支的上游配置有多个条目。删除远程分支前请先修正。
core-git-the-branchs-upstream-isnt-a-remote = 分支的上游不是远程分支。
core-git-pushes-to-several-or-no-addresses = { $remote } 推送到多个地址或没有地址。请单独删除 { $remote_branch }。
core-git-could-not-check-s-default-branch = 无法检查 { $remote } 的默认分支，因此没有删除任何内容：{ $message }
core-git-doesnt-report-a-default-branch-so = { $remote } 没有报告默认分支，因此没有删除任何内容。请单独删除 { $remote_branch }。
core-git-is-the-remotes-default-branch-delete = { $remote_branch } 是远程的默认分支。请只删除 { $name }，或先在托管服务上更改默认分支。
core-git-deleted-locally-could-not-delete = 已在本地删除 { $name }。无法删除 { $remote_branch }：{ $message }
core-git-deleted-and = 已删除 { $name } 和 { $remote_branch }
core-git-renamed-to = 已将 { $old } 重命名为 { $new }
core-git-created-tag = 已创建标签 { $name }
core-git-deleted-tag = 已删除标签 { $name }
core-git-choose-a-valid-tag-name = 请选择有效的标签名称。
core-git-the-selected-remote-no-longer-exists = 所选远程已不存在。
core-git-local-tag-no-longer-exists = 本地标签 { $name } 已不存在。
# After pushing a tag or deleting it from a remote. $action is push or delete.
core-git-pushed-tag =
    { $action ->
        [delete] 已从 { $remote } 删除标签 { $name }
       *[push] 已将标签 { $name } 推送到 { $remote }
    }
core-git-fetched-all-remotes = 已获取所有远程
core-git-check-out-a-local-branch-before = 拉取前请先检出一个本地分支。
core-git-set-an-upstream-branch-before-pulling = 拉取前请先设置上游分支。
core-git-pulled-fast-forward-only = 已拉取（仅快进）
core-git-pulled-rebase = 已拉取（变基）
core-git-pulled = 已拉取
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-pull-local-branch = 拉取（本地分支）
core-git-review-the-branch-and-destination-again = 强制推送前请再次审阅分支和目标。
core-git-the-branch-commit-push-destination-or = 确认后分支、提交、推送目标或远程顶端发生了变化。请重新审阅此次推送。
core-git-pushed-the-reviewed-commit = 已推送审阅过的提交
core-git-push-is-not-available-when-in = 处于分离头指针状态时无法推送
core-git-this-repository-has-no-remote-to = 此仓库没有可推送的远程。请先添加一个。
core-git-pushed-2 = 已推送 { $branch }
core-git-force-pushed = 已强制推送 { $name }
core-git-local-branch-no-longer-exists = 本地分支 { $branch } 已不存在。
core-git-choose-a-server-remote-for-this = 推送前请为此分支选择一个服务器上的远程。
core-git-the-branch-upstream-must-point-to = 分支的上游必须指向远程分支。
core-git-the-branch-no-longer-exists = 该分支已不存在。
core-git-the-branchs-upstream-changed-during-the = 获取期间分支的上游发生了变化。请重试。
core-git-the-branch-or-its-upstream-no = 该分支或其上游已不存在。
core-git-is-up-to-date-with = { $branch } 已与 { $ref_name } 保持同步
core-git-stashed-changes = 已贮藏更改
core-git-finish-or-abort-the-current-git = 贮藏代码块前请先完成或中止当前的 Git 操作。
core-git-stashed-the-selected-changes = 已贮藏所选更改
core-git-popped-stash = 已弹出贮藏
core-git-applied-stash = 已应用贮藏
core-git-created-from-stash = 已从贮藏创建 { $name }
core-git-resolve-the-unmerged-files-before-deleting = 删除贮藏前请先解决未合并的文件。
core-git-deleted-stash = 已删除贮藏
core-git-choose-a-soft-mixed-or-hard = 请选择 soft、mixed 或 hard 重置。
core-git-reset-branch = 重置分支
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-rebase-onto = 变基到 { $ref_name }
core-git-rebased-onto = 已变基到 { $ref_name }
core-git-the-git-operation-changed-review-the = Git 操作已变化。中止前请检查当前状态。
core-git-merge-aborted = 已中止合并
core-git-unsupported-recovery-command = 不支持的恢复命令。
core-git-git-operation-updated = Git 操作已更新
core-git-rebase-aborted = 已中止变基
core-git-rebase-paused-amend-or-split-the = 变基已暂停。请修补或拆分该提交，然后选择“继续变基”。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rebase = 变基
core-git-rebase-continued = 已继续变基
core-git-skipped-commit = 已跳过提交
core-git-remote-refs-changed = 远程引用已更改
core-git-reset-the-current-bisect-before-starting = 开始新的二分查找前，请先重置当前的二分查找。
core-git-no-bisect-is-in-progress = 没有正在进行的二分查找。
core-git-finish-the-current-git-operation-and = 请先完成当前的 Git 操作，并提交或贮藏已跟踪的更改。
core-git-choose-a-commit-for-this-bisect = 请为这一步二分查找选择一个提交。
core-git-git-could-not-resolve-the-selected = Git 无法解析所选提交。
core-git-choose-a-known-good-ancestor-of = 请选择坏提交的一个已知良好的祖先提交。
core-git-the-first-bad-commit-is-known = 已找到第一个坏提交。请重置此二分查找以结束。
core-git-unknown-bisect-action = 未知的二分查找操作。
core-git-bisect-reset = 已重置二分查找
core-git-bisect-updated = 二分查找已更新
core-git-repository-maintenance-completed = 仓库维护已完成
core-git-commit-graph-updated = 提交图已更新
core-git-choose-a-supported-maintenance-task = 请选择受支持的维护任务。
core-git-choose-an-existing-remote = 请选择一个现有的远程。
core-git-this-fetch-option-is-no-longer = 此获取选项已不适用于所选远程。
core-git-fetched-repository-history = 已获取仓库历史
core-git-fetched = 已获取 { $remote }：{ $changes }
# Part of the result of a fetch, in a list after "Fetched origin:". $change is updated, added or deleted.
core-git-fetched-branch-changes =
    { $change ->
        [updated] 更新了 { $count } 个分支
        [added] 新增了 { $count } 个分支
       *[deleted] 删除了 { $count } 个分支
    }
core-git-fetched-remote-branches-already-up-to = 已获取 { $remote }：远程分支已是最新
core-git-fetched-2 = 已获取 { $remote }
core-git-remote-updated = 远程已更新
core-git-removed-remote = 已移除远程 { $name }
core-git-worktree-created-at = 已在 { $path } 创建工作树
core-git-worktree-locked = 工作树已锁定
core-git-worktree-unlocked = 工作树已解锁
core-git-submodule-added = 已添加子模块
core-git-submodules-updated = 子模块已更新
core-git-updated-the-submodule-url = 已更新子模块 URL
core-git-the-submodule-has-local-work-commit = 子模块中有本地工作。移除前请先提交、贮藏或备份。
core-git-the-submodule-folder-contains-local-files = 子模块文件夹中有本地文件。移除前请先备份。
core-git-removed-submodule = 已移除子模块 { $path }
core-git-its-upstream-changed = { $branch }（其上游已更改）
core-git-deleted-branches = 已删除 { $count } 个分支
core-git-could-not-delete-2 = 无法删除：{ $failed }
core-git-opening-in-the-diff-tool = 正在差异工具中打开 { $file }
core-git-opening-in-the-merge-tool = 正在合并工具中打开 { $file }
core-git-the-branch-changed-while-recompose-was = “重新组合”打开期间分支发生了变化。请重新审阅更改。
core-git-the-staged-files-changed-while-recompose = “重新组合”打开期间已暂存的文件发生了变化。请重新审阅更改。
core-git-the-proposed-commits-no-longer-cover = 建议的提交已不再涵盖要重新组合的文件。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-partially-composed-commits = 部分组合的提交
core-git-commit-of-completed-commits-remain-and = 第 { $number } 个提交（共 { $total } 个）：{ $message }。已完成的提交会保留，可以撤销。
core-git-the-recomposed-tree-differs-from-the = 重新组合后的文件树与原来的不同
# An Undo label: "Undo Successful: 3 composed commits".
core-git-composed-commits = { $count } 个组合的提交
core-git-created-commits = 已创建 { $count } 个提交
core-git-stash-the-selected-rename-by-itself = 请单独贮藏所选的重命名。
core-git-discard-the-selected-rename-by-itself = 请单独放弃所选的重命名。
core-git-stashed-rename-to = 已贮藏到 { $destination } 的重命名
core-git-stashed-1-file = 已贮藏 1 个文件
core-git-cannot-stash-changes-one-of-the = 无法贮藏更改：其中一个文件没有可贮藏的更改。
core-git-stashed-files = 已贮藏 { $count } 个文件
core-git-commit-or-unstage-your-staged-changes = 应用贮藏的文件前，请先提交已暂存的更改或取消暂存。
core-git-stash-or-commit-the-current-changes = 应用 { $path } 的贮藏版本前，请先贮藏或提交它当前的更改。
core-git-took-from-the-stash = 已从贮藏中取出 { $path }
core-git-that-change-could-not-be-found = 在该提交中找不到这处更改。
core-git-could-not-revert-the-hunk-has = 无法还原代码块：{ $error }（{ $file } 在该提交之后已更改）
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-revert-hunk-in = 还原 { $file } 中的代码块
core-git-reverted-the-change-in-it-is = 已还原 { $file } 中的更改，它现在是未提交的更改
core-git-the-hunk-could-not-be-reverted = 无法还原代码块，因为 { $file } 之后已更改：{ $error }
core-git-patch-applied = 已应用补丁
core-git-git-lfs-enabled-for-this-repository = 已为此仓库启用 Git LFS
core-git-lfs-now-tracks = LFS 现在跟踪 { $pattern }
core-git-lfs-no-longer-tracks = LFS 不再跟踪 { $pattern }
core-git-lfs-files-downloaded = LFS 文件已下载
core-git-download-lfs-object = 下载 LFS 对象
core-git-lfs-object-downloaded-to-the-local = LFS 对象已下载到本地缓存
core-git-restore-lfs-file = 恢复 LFS 文件
core-git-restored-the-lfs-working-file = 已恢复 LFS 工作文件
core-git-cache-cleanup-requires-a-remote-that = 清理缓存需要一个支持 Git LFS 批量验证的远程。
core-git-the-lfs-cache-changed-preview-cleanup = LFS 缓存已变化。清理前请重新预览。
core-git-git-lfs-cache-cleaned-up = Git LFS 缓存已清理
core-git-locked = 已锁定 { $path }
core-git-unlocked = 已解锁 { $path }
core-git-added-to-gitignore = 已将 { $pattern } 添加到 .gitignore
core-git-sparse-checkout-updated = 稀疏检出已更新
core-git-sparse-checkout-turned-off = 稀疏检出已关闭
core-git-gitflow-has-been-initialized = Gitflow 已初始化
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-started =
    { $kind ->
        [feature] 已开始功能“{ $name }”
        [release] 已开始发布“{ $name }”
       *[hotfix] 已开始热修复“{ $name }”
    }
core-git-a-branch-or-tag-changed-after = 审阅后有分支或标签发生了变化。请重新打开 Gitflow 完成预览。
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-finished =
    { $kind ->
        [feature] 已完成功能“{ $name }”
        [release] 已完成发布“{ $name }”
       *[hotfix] 已完成热修复“{ $name }”
    }
core-git-choose-a-commit-on-the-checked = 请选择当前检出分支上要修正的提交。
core-git-finish-the-current-git-operation-before = 创建修正提交前请先完成当前的 Git 操作。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-fixup-commit = 修正提交
core-git-created-fixup-commit-from-staged-changes = 已从已暂存的更改创建修正提交
core-git-the-branch-tip-or-base-changed = 准备此计划后，分支、顶端或基础发生了变化。请重新打开计划器并审阅当前历史。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-rebase = 交互式变基
core-git-rebase-complete = 变基完成
core-git-the-rebase-paused-check-conflicts-or = 变基已暂停。请检查冲突或 Git 活动日志，然后继续、跳过或中止变基。
core-git-the-cherry-pick-target-changed-review = 拣选目标已更改。请重新审阅所选提交。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-cherry-pick = 交互式拣选
core-git-cherry-pick-complete = 拣选完成
core-git-choose-the-files-to-restore = 请选择要恢复的文件。
core-git-none-of-these-files-exist-in = 这些文件都不在该提交中。
core-git-the-changes-were-kept-in-stashes = 更改已保留在“贮藏”中。无法保存恢复备份：{ $message }
core-git-restored-files-from = 已从 { $commit } 恢复 { $count } 个文件
core-git-choose-current-or-incoming-conflict-contents = 请选择当前或传入的冲突内容。
core-git-is-no-longer-an-unresolved-file = { $path } 已不再是未解决的文件。请先刷新它的更改。
core-git-could-not-back-up = 无法备份 { $path }：{ $error }
core-git-could-not-restore-original-contents-are =
    { $message }
    无法恢复 { $path }：{ $error }。原始内容保留在 { $recovery }
core-git-took-current = 已采用当前内容
core-git-took-incoming = 已采用传入内容
core-git-marked-resolved = 已标记为已解决
core-git-marked-conflicted = 已标记为有冲突
# Shown after the code ENCODING_DECODE_LOSS, which stays in English.
core-git-conflict-content-cannot-be-decoded = 冲突内容包含无法解码的字节。请选择仓库编码，或明确将审阅后的输出转换为 UTF-8。
core-git-saved-and-resolved = 已保存并解决 { $file }
core-git-the-branch-or-target-no-longer = 分支或目标已不存在。请刷新仓库后重试。
core-git-fast-forwarded-to-2 = 已将 { $ref_name } 快进到 { $target }
core-git-open-the-worktree-that-has-checked = 快进前请先打开检出了 { $ref_name } 的工作树。
core-git-cannot-be-fast-forwarded-to = 无法将 { $ref_name } 快进到 { $target }。
core-git-upstream-removed = 已移除上游
core-git-now-tracks = { $branch } 现在跟踪 { $upstream }
core-git-stash-message-updated = 贮藏说明已更新
core-git-remote-added = 已添加远程
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case. $what is lines or hunk.
core-git-undo-discard =
    { $what ->
        [lines] 放弃 { $file } 中的行
       *[hunk] 放弃 { $file } 中的代码块
    }
core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] 已暂存所选行
               *[hunk] 已暂存代码块
            }
        [unstage]
            { $what ->
                [lines] 已取消暂存所选行
               *[hunk] 已取消暂存代码块
            }
       *[discard]
            { $what ->
                [lines] 已放弃所选行
               *[hunk] 已放弃代码块
            }
    }
core-git-select-commits-to-cherry-pick = 请选择要拣选的提交。
core-git-this-selection-includes-a-merge-commit = 所选内容包含合并提交。请单独拣选它，以便选择主线父提交。
core-git-cherry-picked-commits = 已拣选 { $count } 个提交
core-git-auto-fetch-timed-out-fetch-manually = 自动获取超时。请手动获取以重试。
core-git-auto-fetch-failed-fetch-manually-for = 自动获取失败。请手动获取以了解详情。
core-git-removed-stale-worktree-registration = 已移除过时的工作树注册信息。
core-git-this-worktree-is-no-longer-stale = 此工作树已不再过时，或其 Git 链接已更改。请刷新并重新审阅移除操作。
core-git-worktree-removed = 工作树已移除。
core-git-this-worktree-or-its-branch-changed = 此工作树或其分支已更改。请刷新并重新审阅移除操作。
core-git-the-branchs-upstream-changed-refresh-and-2 = 分支的上游已更改。请刷新并重新审阅移除操作。
core-git-could-not-delete-3 = { $message } 无法删除 { $branch }：{ $detail }
core-git-deleted-locally-could-not-delete-the = { $message } 已在本地删除 { $branch }。无法删除远程分支：{ $detail }
core-git-deleted-4 = { $message } 已删除 { $branch }。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-unresolved-changes-still-need-attention-in = { $operation }。“工作区更改”中仍有未解决的更改需要处理。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-working-tree-is-clean = { $operation }。工作区是干净的。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-review-working-changes-staged-and-unstaged = { $operation }。请查看“工作区更改”。还有 { $staged_count } 个已暂存和 { $unstaged_count } 个未暂存的条目。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-refresh-working-changes-to-verify-what = { $operation }。请刷新“工作区更改”以确认剩余内容。
core-git-stash-git-saved-the-local-tracked = 贮藏 · Git 暂时保存了本地已跟踪的更改。
core-git-pull-integration-stopped-on-conflicts = 拉取 · 整合因冲突而停止。
core-git-pull-the-command-stopped-see-the = 拉取 · 命令已停止。请查看下方的 Git 输出。
core-git-pull-the-branch-tip-stayed-the = 拉取 · 分支顶端没有变化。
core-git-pull-updated-the-checked-out-branch = 拉取 · 已更新当前检出的分支。
core-git-reapply-git-hit-conflicts-and-kept = 重新应用 · Git 遇到冲突，并在“贮藏”中保留了一份副本。
core-git-reapply-git-hit-conflicts-look-in = 重新应用 · Git 遇到冲突。保留的副本请在“贮藏”中查找。
core-git-reapply-git-restored-the-local-changes = 重新应用 · Git 已恢复本地更改。
core-git-reapply-git-did-not-report-a = 重新应用 · Git 没有报告恢复完成。
core-git-pull = 拉取 · { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = 恢复此贮藏的重命名前，请先提交已暂存的更改或取消暂存。
core-git-resolve-the-existing-conflicts-before-restoring = 恢复其他贮藏前，请先解决现有冲突。
core-git-the-stash-list-changed-select-the = 贮藏列表已变化。恢复前请重新选择该贮藏。
core-git-git-could-not-restore-the-original = { $success }。Git 无法恢复原来的暂存状态。
core-git-cannot-discard-changes-while-is-in = “{ $path }”正在使用中，无法放弃更改。请关闭正在使用它的程序，然后重试。
core-git-git-saved-a-backup-in-stashes =
    清理失败前，Git 已在“贮藏”中保存了一份备份。部分更改可能已被删除。
    { $message }
core-git-discarded-changes-a-backup-is-available = 已放弃更改。可以在“操作”下找到备份。
core-git-discarded-changes-the-backup-was-kept = 已放弃更改。备份已保留在“贮藏”中。
core-git-return-to-the-original-branch-and = 仓库已发生变化。撤销或重做此操作前，请回到原来的分支和提交。
core-git-this-branch-or-its-settings-changed = 撤销后此分支或其设置发生了变化，因此拒绝删除它。
core-git-the-deleted-branch-or-its-settings = 已删除的分支或其设置已在外部重新创建。拒绝覆盖它们。
core-git-the-renamed-branch-moved-or-no = 重命名的分支已移动或已不存在。
core-git-this-branch-has-changed-since-the = 记录此操作后该分支已发生变化，因此拒绝删除它的新提交。
core-git-return-to-the-created-branch-before = 撤销创建前，请先回到创建的分支。
core-git-return-to-the-original-checkout-before = 重做分支创建前，请先回到原来的检出。
core-git-return-to-the-branch-and-commit = 撤销或重做此次重置前，请先回到执行重置时的分支和提交。
core-git-stash-or-commit-your-changes-before = 撤销或重做硬重置前，请先贮藏或提交你的更改。
core-git-the-working-tree-changed-after-undo = 撤销后工作区发生了变化。请重新放弃目标文件，而不是重做此操作。
core-git-check-out-another-branch-before-undoing = 撤销或重做此次快进前，请先检出另一个分支。
core-git-the-branch-moved-after-this-fast = 此次快进后分支已移动，因此拒绝撤销或重做。
core-git-the-checkout-stash-is-no-longer = 检出时的贮藏已不在“贮藏”中。
core-git-could-not-find-the-checkout-stash = 找不到检出时的贮藏：{ $error }
core-git-the-working-tree-has-changes-or = 工作区有更改或无法检查。贮藏已保留。
core-git-could-not-restore-the-checkout-stash = 无法恢复检出时的贮藏，它已被保留。{ $message }
core-git-restored-the-stashed-changes = 已恢复贮藏的更改。
core-git-restored-the-stashed-changes-review-stashes = 已恢复贮藏的更改。保存的副本请在“贮藏”中查看。
core-git-nothing-to-undo = 没有可撤销的操作
core-git-undo-successful = 撤销成功：{ $label }
core-git-undo-failed = 撤销失败：{ $message }
core-git-nothing-to-redo = 没有可重做的操作
core-git-redo-successful = 重做成功：{ $label }
core-git-redo-failed = 重做失败：{ $message }
core-git-cannot-safely-verify-a-non-utf = 无法安全地验证非 UTF-8 文件名以进行重做。
core-git-saved-tag-target-invalid = 已保存的标签目标无效。标签未更改。
core-git-persistent-undo-unavailable = 无法加载保存在 { $path } 的撤销历史记录：{ $error }。现有文件已保留。请先解决存储问题并重启 GitCraft，再保存历史记录。
core-git-show-whitespace-changes-to-change-parts = 请显示所有空白更改，才能暂存、丢弃、贮藏或还原此差异的一部分。
core-git-select-paths-first = 请至少选择一个文件。
core-git-resolution-saved-not-staged = 已保存工作区文件 { $file }，但 GitCraft 无法暂存解决结果。请检查工作区文件和索引。{ $message }
core-git-keep-one-commit = 重写整个分支时，请至少保留一个提交。
core-git-empty-pick = 此次拣选已没有可提交的更改。请选择“跳过提交”以继续。
core-git-revert-side = 还原 { $subject }
core-git-pick-paused = 拣选已暂停。请解决冲突后继续，或跳过此提交。
core-git-stash-path-collision = 恢复此贮藏前，请移动或重命名 { $file }。贮藏中未跟踪的文件会覆盖现有路径。
core-git-discard-needs-history = GitCraft 需要初始提交才能在丢弃更改前备份文件。请先创建一个提交。
core-git-push-reset-upstreams = 此分支有多个上游分支。请移除现有的上游配置，设置一个上游分支，然后重新推送。
core-git-pull-upstream-gone = 找不到上游分支 { $upstream }。请获取以刷新远程分支，或使用“设置上游”选择其他分支。
