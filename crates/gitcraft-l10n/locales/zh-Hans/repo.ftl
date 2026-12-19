# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.

repo-base-version = 基础版本
repo-common-ancestor = 共同祖先
repo-copy-base-version = 复制基础版本
repo-the-base-file-is-empty = 基础文件为空。
repo-review-this-encoding-before-saving = 保存前请审阅此编码
repo-some-original-bytes-could-not-be = 有些原始字节无法解码。请选择正确的仓库编码以保留它们。将此输出转换为 UTF-8 会保存显示的文本，并可能替换无法解码的字节。
repo-convert-output-to-utf-8 = 将输出转换为 UTF-8
repo-saved-conflict-markers-remain-to-resolve = 已保存 { $file }；仍有冲突标记需要解决
repo-save-this-file-as-utf-8 = 将此文件保存为 UTF-8？
repo-the-current-encoding-cannot-preserve-all = 当前编码无法保留所有字符。原文件没有改动。要将其转换为带字节顺序标记的 UTF-8 吗？
repo-save-as-utf-8 = 保存为 UTF-8
repo-loading-conflict = 正在加载冲突…
repo-keep-deletion = 保留删除
repo-keep-modified-file = 保留修改后的文件
repo-take-current = 采用当前（{ $branch }）
repo-take-incoming = 采用传入（{ $branch }）
repo-keep-current = 保留当前
repo-keep-incoming = 保留传入
repo-previous-conflict = 上一个冲突
repo-next-conflict = 下一个冲突
repo-conflict-of = 冲突 { $current }/{ $total }
repo-next-unresolved-file = 下一个未解决的文件
repo-hide-base = 隐藏基础版本
repo-show-base = 显示基础版本
repo-inspect-the-common-ancestor-from-gits = 查看 Git 冲突索引中的共同祖先
repo-no-base-added-on-both-sides = 无基础版本 · 双方均添加
repo-no-base-version = 无基础版本
repo-base-preview-unavailable-for-binary-conflicts = 二进制冲突无法预览基础版本
repo-files-left = 还剩 { $count } 个文件
repo-deleted-in-modified-in = 在 { $deleted } 中删除，在 { $modified } 中修改。
repo-this-is-a-binary-file-so = 这是二进制文件，无法在此合并其中的行。请用“采用当前”或“采用传入”选择要保留的版本。
repo-this-file-has-no-conflict-markers = 此文件没有冲突标记。请选择要保留的版本，或在文件列表中将其标记为已解决。
repo-take-all = 全部采用
repo-no-lines-on-this-side = （此侧没有内容）
repo-take-this-line = 采用此行
repo-conflict-markers-remain = 仍有冲突标记
# In the merge tool, how many conflicts in the file still need a choice.
repo-conflicts-left = 还剩 { $count } 个冲突
repo-edited-by-hand = 已手动编辑
repo-all-conflicts-decided = 所有冲突均已决定
repo-output = 输出
repo-create-conflict-chunks = 创建冲突块
repo-save-output = 保存输出
repo-type-in-the-output-directly = 直接在输出中输入
repo-auto-resolve-with-ai = 用 AI 自动解决
repo-resolving = 正在解决…
repo-ask-the-ai-preferences-ai-to = 让 AI（{ core-ai-settings }）合并双方；保存前请检查结果
# How sure the AI is about a conflict resolution it suggests. $confidence is high, medium or low.
repo-ai-confidence =
    { $confidence ->
        [high] 置信度高
        [medium] 置信度中
       *[low] 置信度低
    }
repo-the-conflict-or-your-output-changed = 冲突或你的输出已更改。过时的 AI 建议没有应用。
repo-the-output-was-being-saved-so = 输出正在保存，因此没有应用 AI 建议。保存完成后请再试一次。
repo-the-update-is-installing-so-the-ai = GitCraft 正在安装更新，因此没有应用 AI 建议。
repo-ai-suggestion-is-in-the-output = AI 建议已放入“输出” - 请审阅，然后点击“保存输出”

repo-file-history = 文件历史
repo-close-esc = 关闭（Esc）
repo-apply-gits-blame-ignore-lists-including = 应用 Git 的追溯忽略列表，包括存在时的 .git-blame-ignore-revs
repo-ignore-revisions = 忽略修订
repo-blame = 追溯
repo-history = 历史
repo-could-not-load-file-history = 无法加载文件历史：{ $error }
repo-retry = 重试
repo-loading-history = 正在加载历史…
repo-no-commits-touch-this-file = 没有提交涉及此文件。
repo-working-folder-current = 工作目录（当前）
repo-copied-from = 复制自
repo-renamed-from = 重命名自
repo-path-then = 当时的路径：{ $path }
repo-double-click-to-view-on-the = 双击在图表中查看
repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    双击在图表中查看
repo-load-older-history = 加载更早的历史
repo-loading-older-history = 正在加载更早的历史…
repo-retry-older-history = 重试加载更早的历史
repo-view-on-graph = 在图表中查看
repo-loading-blame = 正在加载追溯…
repo-loading-file-history = 正在加载文件历史...
repo-select-a-revision-from-this-files = 从此文件已加载的历史中选择一个修订以查看其追溯。
repo-this-commit-is-outside-the-loaded = 此提交不在已加载的图表或当前筛选范围内。文件历史仍保持打开。
repo-loading = 正在加载…
repo-this-file-exceeds-the-preview-limit = 此文件超出了预览上限。请在外部编辑器中打开查看。
repo-binary-file = 二进制文件
# Above blame, before a link to copy the file text. $count is how many lines the file has.
repo-blame-line-count = { $count } 行
repo-copy-file-text = 复制文件文本
repo-you = 你
# In blame, in place of the age of a line that is not committed yet.
repo-blame-uncommitted = 未提交
repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    点击在图表中查看
repo-not-committed-yet = 尚未提交
repo-blame-revision-actions = 追溯修订操作
repo-view-previous-revision = 查看上一个修订
repo-no-previous-revision = 没有上一个修订
repo-view-originating-commit = 查看来源提交
repo-copy-commit-sha = 复制提交 SHA

repo-detached = 分离于 { $sha }
repo-no-remote = 无远程
repo-last-fetch-failed = 上次获取失败
repo-auto-fetch-off = 自动获取已关闭
repo-fetch-pending = 等待获取
repo-fetch-overdue = 获取已逾期
repo-fetched-recently = 最近已获取
repo-local-work = 本地工作
repo-reviews = 审查
repo-open-a-repository-to-see-its = 打开仓库即可查看其工作区更改、工作树和获取状态。
repo-open-a-repository = 打开仓库
repo-filter-repositories-or-branches = 筛选仓库或分支
repo-no-open-repositories-match-this-filter = 没有与此筛选条件匹配的已打开仓库。
repo-open-a-git-repository = 打开 Git 仓库
repo-merge-in-progress = 合并进行中
repo-rebase-in-progress = 变基进行中
repo-cherry-pick-in-progress = 拣选进行中
repo-revert-in-progress = 还原进行中
repo-git-operation-in-progress = Git 操作进行中
repo-repository-unavailable = 仓库不可用
repo-repository-unavailable-showing-last-known-detail = 仓库不可用。显示最后已知的详情。
repo-working-tree-clean = 工作树是干净的
# How many changes are staged and not staged in a repository.
repo-staged-and-unstaged = { $staged } 个已暂存 · { $unstaged } 个未暂存
repo-linked-worktrees = { $count } 个关联工作树
repo-last-successful-fetch = 上次成功获取于 { $time }
repo-repository-details-pending = 仓库详情待加载
repo-open-working-changes = 打开工作区更改
repo-open-working-changes-for = 打开 { $repository } 的工作区更改

repo-there-are-no-commits-to-rebase = 没有可变基的提交。
repo-some-selected-commits-are-no-longer = 部分所选提交已不在图表中。请重新选择。
repo-cherry-pick-a-merge-commit-individually = 请单独拣选合并提交，以选择要与之比较的父提交。
repo-no-commits-to-review = 没有可审阅的提交
repo-and-more = 还有 { $count } 个。
# $names is a list of commits, one per line.
repo-merge-commits-excluded =
    合并提交需要单独拣选以选择父提交。要审阅其他所选提交吗？

    已从计划中排除
    { $names }
repo-review-commits = 审阅 { $count } 个提交
repo-review-selected-commits = 审阅所选提交
# $newer is how many newer commits get new IDs too.
repo-renaming-changes-commit-ids =
    { $newer ->
        [0] 重命名会更改此提交的 ID。保存前请审阅说明。你可以用“撤销”撤回此操作。
       *[other] 重命名会更改此提交以及 { $newer } 个较新提交的 ID。保存前请审阅说明。你可以用“撤销”撤回此操作。
    }
repo-commit-message-first-line-is-the = 提交说明（第一行为摘要）
repo-rename-commit = 重命名提交
repo-drop-commits-confirm = 确定要丢弃 { $count } 个提交吗？
repo-pick-commits-next-to-each-other = 请选择已检出分支上相邻的提交来压缩它们。
repo-pick-commits-next-to-each-other-2 = 请选择相邻的提交来压缩它们。
repo-there-is-no-older-commit-to = 没有可压缩进去的更早提交。
repo-pick = 保留
repo-reword = 改写说明
repo-squash = 压缩
repo-fixup = 修正
repo-edit = 编辑
repo-drop = 丢弃
repo-interactive-cherry-pick = 交互式拣选
repo-interactive-rebase = 交互式变基
repo-cherry-picking-commits-onto = 正在将 { $count } 个提交拣选到 { $onto }
repo-rebasing-commits-onto = 正在将 { $count } 个提交变基到 { $onto }
repo-rebasing-commits-onto-root = 正在将 { $count } 个提交变基到历史起点
repo-cancel-esc = 取消（Esc）
repo-newest-at-the-top-drag-rows = 最新的在顶部。拖动行或使用 Ctrl+↑ ↓ 调整顺序。“压缩”会合并说明，“修正”保留较早的说明，“编辑”会暂停以便修改。
repo-skip-checks-that-git-allows-rewording = 跳过 Git 允许改写说明时绕过的检查
repo-move-down-ctrl = 下移（Ctrl+↓）
repo-move-up-ctrl = 上移（Ctrl+↑）
repo-finish-editing-the-message-first = 请先完成说明的编辑
repo-run-after-this-commit = 在此提交后运行
repo-optional-shell-command = 可选的 shell 命令
repo-run = 运行 { $command }
repo-update-message = 更新说明
repo-cancel = 取消
repo-start-cherry-pick = 开始拣选
repo-start-rebase = 开始变基
repo-cancel-cherry-pick = 取消拣选
repo-cancel-rebase = 取消变基
repo-reset = 重置
repo-autosquash = 自动压缩
repo-commits-kept = 保留 { $kept }/{ $total } 个提交
repo-commits-kept-first-picked = 保留 { $kept }/{ $total } 个提交 · 第一个提交将被保留，因为它之前没有可以合并的提交

repo-failed-at = { $name } 于 { $time } 失败。
repo-last-succeeded-at = { $name } 上次于 { $time } 成功。
repo-fetch = 获取 { $remote }
repo-fetch-all = 全部获取
repo-no-matching-fetch-recorded-in-this = 本次 GitCraft 会话中没有记录匹配的获取。
repo-create-branch = 创建分支
repo-rename-branch = 重命名分支
repo-delete-branch = 删除分支
repo-checkout = 检出
repo-set-upstream = 设置上游
repo-fetch-2 = 获取
repo-pull = 拉取
repo-push = 推送
repo-merge = 合并
repo-abort-merge = 中止合并
repo-rebase = 变基
repo-commit = 提交
repo-pop-stash = 弹出贮藏
repo-apply-stash = 应用贮藏
repo-create-branch-from-stash = 从贮藏创建分支
repo-discard-changes = 丢弃更改
repo-delete-file = 删除文件
repo-download-lfs-object = 下载 LFS 对象
repo-restore-lfs-working-file = 恢复 LFS 工作文件
repo-update-submodule-url = 更新子模块 URL
repo-git-operation = Git 操作
repo-staging = 正在暂存…
repo-staging-all-changes = 正在暂存所有更改…
repo-unstaging = 正在取消暂存…
repo-unstaging-all-changes = 正在取消暂存所有更改…
repo-updating = 正在更新…
repo-fetching = 正在获取…
repo-fetching-history = 正在获取历史…
repo-pulling = 正在拉取…
repo-pushing = 正在推送…
repo-pushing-tag = 正在推送标签…
repo-deleting-remote-tag = 正在删除远程标签…
repo-committing = 正在提交…
repo-checking-out = 正在检出…
repo-checking-out-remote-branch = 正在检出远程分支…
repo-merging = 正在合并…
repo-rebasing = 正在变基…
repo-downloading-lfs-object = 正在下载 LFS 对象…
repo-restoring-lfs-working-file = 正在恢复 LFS 工作文件…
repo-stashing = 正在贮藏…
repo-working = 正在处理…
repo-the-repository-read-stopped-unexpectedly = 仓库读取意外停止。
repo-gitcraft-stopped-receiving-file-change-events = GitCraft 已停止接收系统的文件更改事件，因此在你刷新之前，GitCraft 外部所做的更改可能不会显示：{ $error }
repo-changes-made-outside-gitcraft-wont-show = 在你刷新之前，GitCraft 外部所做的更改不会显示：{ $error }
repo-the-repository-is-no-longer-open = 仓库已不再打开。
repo-choose-what-to-do-with-your = 检出 { $target } 前，请选择如何处理未提交的更改。
repo-bring-changes-carry-compatible-edits-over =
    { "" }

    带上更改：带走兼容的修改，已暂存的文件保持暂存。
repo-checkout-stash-and-commit =
    { "" }

    贮藏：将已暂存、未暂存和未跟踪的工作保存到一个命名贮藏中。

    先提交：留在当前分支并打开提交面板。
repo-checkout-discard-details =
    { "" }

    丢弃：确认后清除未提交的更改。
repo-local-changes-block-checkout = 本地更改阻止了检出
repo-switch-with-uncommitted-changes = 带着未提交的更改切换？
repo-bring-changes = 带上更改
repo-stash-and-continue = 贮藏并继续
repo-stash-and-switch = 贮藏并切换
repo-commit-first = 先提交
repo-discard-and-switch = 丢弃并切换
repo-discard-changes-and-switch = 丢弃更改并切换？
repo-staged-unstaged-and-untracked-changes-will = 检出 { $target } 前，已暂存、未暂存和未跟踪的更改将被丢弃。GitCraft 会保留一份恢复备份。
repo-pull-integrates-changes-from-your-configured = 拉取会整合你配置的上游中的更改，可能需要你先贮藏本地修改。
repo-the-remote-branch-has-commits-you =
    远程分支有你没有的提交。请获取 { $remote } 以查看最新的引用。{ $pull }

    强制推送会将 { $branch } 发送到 { $remote }/{ $destination }，替换已审阅的远程末端。如果远程再次更改，Git 会拒绝此更新。
repo-push-rejected = 推送被拒绝
repo-fetch-remote = 获取远程
repo-force-push = 强制推送
repo-no-remote-to-push-to = 没有可推送的远程
repo-this-repository-has-no-remote-to = 此仓库没有可推送的远程。要添加一个吗？你可以连接现有 URL，或在已连接的托管账户上创建仓库。
repo-add-remote = 添加远程
repo-update-push-destination = 更新推送目标
repo-the-remote-or-push-destination-needs = 远程或推送目标需要重新审阅。请获取远程，检查目标及其最新提交，然后重新推送以审阅新状态。如果本地修改阻碍了整合，“拉取”可以引导你临时贮藏它们。
repo-fetch-remotes = 获取远程
repo-remote-rejected-the-push = 远程拒绝了推送
repo-review-the-servers-reason-and-use =
    请查看服务器给出的原因，改用允许的目标，或满足所述要求后再重试。

    { $details }
repo-open-terminal = 打开终端
repo-local-changes-block-the-pull = 本地更改阻止了拉取
repo-stash-and-pull = 贮藏并拉取
repo-ssh-found-a-different-key-than = SSH 发现的密钥与此主机已保存的密钥不同。请让服务器管理员确认新的指纹。验证后，更新 SSH known_hosts 文件中该主机的条目，然后重试 Git 命令。
repo-ssh-could-not-verify-the-servers = SSH 无法验证服务器的身份。请向主机或服务器管理员核对预期的指纹。在终端中重试 Git 命令，仅当显示的指纹一致时才接受密钥。
repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH 报告的指纹：{ $fingerprint }
repo-ssh-host-key-changed = SSH 主机密钥已更改
repo-ssh-host-key-needs-verification = SSH 主机密钥需要验证
repo-working-in-repositories = 正在 { $count } 个仓库中处理…
repo-removed-orig-backup-files = 已移除 { $count } 个 .orig 备份文件
repo-squash-merge-into = 将 { $branch } 压缩合并到 { $into }

repo-all = 全部
repo-changes = 更改
repo-behind = 落后
repo-missing = 缺失
repo-workspace = 工作区
repo-add-from-hosting-services = 从托管服务添加
repo-close = 关闭
repo-search-repositories = 搜索仓库
repo-clone-with = 克隆方式
repo-for-newly-added-repositories = 用于新添加的仓库
repo-no-hosting-account-is-connected-connect = 未连接托管账户。请在“{ core-hosting-settings }”中连接 GitHub、GitLab、Bitbucket 或 Azure DevOps 以列出其仓库。
repo-loading-repositories = 正在加载仓库…
repo-no-repositories = 没有仓库。
repo-private = 私有
repo-add-count-repositories = 添加 { $count } 个仓库
repo-clone-after-adding = 添加后克隆
repo-open-integrations = 打开集成
repo-select-at-least-one-repository = 请至少选择一个仓库
repo-added-repositories-to-workspace = 已将 { $count } 个仓库添加到工作区
repo-repositories-already-in-the-workspace = { $count } 个仓库已在工作区中
repo-choose-where-to-clone-the-new = 选择新仓库的克隆位置
repo-this-workspace-no-longer-exists = 此工作区已不存在。
repo-change-workspace-colour = 更改工作区颜色
repo-workspace-colour = 工作区颜色
repo-colour = 颜色 { $number }
repo-export = 导出
repo-save-this-workspace-as-a-file = 将此工作区保存为文件，以便分享或备份
repo-add-a-folder-a-remote-url = 添加文件夹、远程 URL 或托管仓库
repo-add-repositories = 添加仓库
# Beside the repository count of a workspace. $status is conflicts, changes, behind or missing.
repo-workspace-status-count =
    { $status ->
        [conflicts] { $count } 个冲突
        [changes] { $count } 个有更改
        [behind] { $count } 个落后
       *[missing] { $count } 个缺失
    }
repo-read-branch-and-working-copy-status = 重新读取分支和工作副本状态
repo-refresh = 刷新
repo-fetch-every-cloned-repository = 获取每个已克隆的仓库
repo-pull-all = 全部拉取
repo-pull-every-cloned-repository = 拉取每个已克隆的仓库
repo-open-all = 全部打开
repo-open-every-cloned-repository-in-tabs = 在标签页中打开每个已克隆的仓库
repo-clone-missing = 克隆缺失的仓库
repo-clone-the-missing-repositories-that-have = 克隆缺失且已保存远程的仓库
repo-this-workspace-has-no-repositories-yet = 此工作区还没有仓库。请添加文件夹或远程 URL。
repo-no-repositories-to-show = 没有可显示的仓库。
repo-no-repositories-match-this-search-or = 没有与此搜索或筛选条件匹配的仓库。
repo-choose-where-to-clone-the-missing = 选择缺失仓库的克隆位置
repo-removed-the-repository-from-the-workspace = 已从工作区移除该仓库
repo-choose-where-to-clone-the-repository = 选择仓库的克隆位置
repo-choose-the-repository-folder = 选择仓库文件夹
repo-export-workspace = 导出工作区
repo-gitcraft-workspace = GitCraft 工作区
repo-could-not-write-the-workspace = 无法写入工作区：{ $error }
repo-exported-the-workspace-to = 已将工作区导出到 { $file }
repo-choose-a-gitcraft-workspace-file = 选择 GitCraft 工作区文件
repo-imported-repositories-into = 已将 { $count } 个仓库导入到 { $name }
repo-remote-url = 远程 URL
repo-local-folder = 本地文件夹
repo-add-a-local-folder-a-remote = 添加本地文件夹、稍后克隆的远程 URL，或已在 GitCraft 中打开的仓库。
repo-browse-hosted-repositories = 浏览托管仓库…
repo-add = 添加
repo-enter-a-repository-url-or-path = 请输入仓库 URL 或路径，不要带命令选项
repo-is-not-a-git-repository = { $folder } 不是 Git 仓库
repo-choose-a-folder-enter-a-remote = 请选择文件夹、输入远程或选择仓库
repo-choose-a-repository-to-add = 选择要添加的仓库
repo-no-missing-repository-has-a-saved = 没有缺失的仓库保存了远程。请使用“定位…”关联现有文件夹。
repo-every-repository-in-this-workspace-is = 此工作区中的所有仓库都已在本机上
repo-cloning-repositories = 正在克隆 { $count } 个仓库…
repo-cloned-but-workspace-changed = 已克隆 { $count }/{ $total } 个仓库，但期间工作区已更改。克隆位置：{ $locations }
repo-cloned-of-total = 已克隆 { $count }/{ $total } 个仓库
repo-cloned-of-total-with-errors = 已克隆 { $count }/{ $total } 个仓库。{ $errors }
repo-has-a-different-origin = { $folder } 的 origin 不同（{ $remote }）
repo-linked = 已关联 { $name }
repo-not-cloned = 未克隆
repo-folder-not-found = 找不到文件夹
repo-checking = 正在检查…
repo-double-click-to-open =
    { $remote }
    { $path }
    双击打开
repo-double-click-to-open-2 =
    { $subtitle }
    双击打开
repo-open-repository = 打开仓库
repo-fetch-repository = 获取仓库
repo-pull-repository = 拉取仓库
repo-open-in-file-manager = 在文件管理器中打开
repo-remove-from-workspace = 从工作区移除
repo-clone-this-repository = 克隆此仓库
repo-clone = 克隆
repo-use-a-folder-that-already-has = 使用已包含此仓库的文件夹
repo-locate = 定位…
repo-unavailable = 不可用
repo-conflicts = 冲突
repo-clean = 干净
repo-undo-pick = 撤销冲突解决操作
repo-redo-pick = 重做冲突解决操作
repo-next-unpicked = 下一个未解决的区块
repo-search-output = 在输出中查找
repo-confirm-output-link = 在浏览器中打开冲突输出中的此链接吗？
