# Simplified Chinese. A message missing here shows in English. See docs/TRANSLATING.md.

dialogs-cancel = 取消
dialogs-close = 关闭
dialogs-the-file-dialog-couldnt-be-shown = 无法显示文件对话框。{ $reason }
dialogs-is-not-a-git-repository = { $path } 不是 Git 仓库
dialogs-open-a-git-repository = 打开 Git 仓库
dialogs-where-to-clone-to = 克隆到
# The label of the field for the address of the repository to clone.
dialogs-url = URL
dialogs-folder-name = 文件夹名称
dialogs-suggested-from-the-repository-url = 根据仓库 URL 建议
dialogs-destination = 目标位置
dialogs-initialize-submodules = 初始化子模块
dialogs-shallow-clone = 浅克隆
dialogs-commit-depth = 提交深度
dialogs-limit-history-by = 限制历史的方式
dialogs-since-date = 起始日期
dialogs-depth = 深度
dialogs-how-many-commits-to-clone-from = 从目标分支克隆多少个提交。
dialogs-commits-older-than-this-date-will = 早于此日期的提交不会被克隆。
dialogs-branch-to-clone = 要克隆的分支
dialogs-default-branch = 默认分支
dialogs-the-default-branch-is-usually-main = 默认分支通常是 main 或 master，但你也可以指定其他分支。
dialogs-any-additional-flags-for-git-clone = git clone 的其他参数，按命令行中的写法原样输入。
dialogs-custom-flags = 自定义参数
dialogs-blobless-clone = 无 blob 克隆
dialogs-fetch-file-contents-as-git-needs = 在 Git 需要时再获取文件内容。
dialogs-sparse-checkout = 稀疏检出
dialogs-one-path-per-line-only-these = 每行一个路径。只检出这些路径；不填写时只检出顶层文件夹中的文件。
dialogs-paths-to-include = 要包含的路径
# Placeholder in the box for the paths a sparse checkout includes, one per line. Translate only "e.g.".
dialogs-sparse-paths-example =
    例如
    src/
    docs/
    README.md
dialogs-clone-with-url = 通过 URL 克隆
dialogs-clone-a-repo = 克隆仓库
dialogs-clone-a-repository = 克隆仓库
dialogs-enter-a-single-folder-name-inside = 请在所选目录中输入一个文件夹名称。
dialogs-enter-a-valid-date-in-yyyy = 请按“YYYY-MM-DD”格式输入有效日期
dialogs-date-cannot-be-in-the-future = 日期不能晚于今天
dialogs-enter-a-commit-depth-of-at = 请输入至少为 1 的提交深度。
dialogs-clone-repository = 克隆仓库
dialogs-cloning = 正在克隆…
dialogs-clone-finished = 克隆完成
dialogs-ssh-host-key-changed-verify-the =
    SSH 主机密钥已更改。更新 SSH known_hosts 文件前，请与服务器管理员核实新的指纹。
    { "" }
dialogs-ssh-could-not-verify-the-host =
    SSH 无法验证主机。请在终端中重试，并在与服务器管理员核实指纹后再接受其密钥。
    { "" }
dialogs-select = 选择...
dialogs-name = 名称
dialogs-initialize-in = 初始化位置
dialogs-full-path = 完整路径
dialogs-default-branch-name = 默认分支名称
dialogs-gitignore-template-optional = .gitignore 模板（可选）
dialogs-license-optional = 许可证（可选）
dialogs-initialize-with-lfs = 使用 LFS 初始化
dialogs-add-a-readme = 添加 README
dialogs-local-only = 仅本地
dialogs-initialize-a-repo = 初始化仓库
dialogs-initialize-a-repository = 初始化仓库
dialogs-create-repository = 创建仓库
dialogs-creating = 正在创建…
dialogs-remote-name = 远程名称
dialogs-remote-url = 远程 URL
dialogs-existing-url = 现有 URL
dialogs-add-a-remote = 添加远程
dialogs-choose-a-remote-name-that-is = 请选择此仓库中未使用的远程名称。
dialogs-check-out-a-local-branch-before = 发布前请先检出一个本地分支。
dialogs-attach-remote = 关联远程
dialogs-branch-initial-push-will-be-available =
    分支  { $reference }
    首次提交后才能进行首次推送。
dialogs-local-branch-commit-destination-branch =
    本地分支  { $reference }
    提交  { $commit }
    目标分支  { $reference }
dialogs-service-destination-repository-visibility-local =
    服务  { $service }
    目标  { $destination }
    仓库  { $name }
    可见性  { $visibility }
    本地远程名称  { $remote }

    { $branch }
dialogs-create-and-attach = 创建并关联
dialogs-create-and-push = 创建并推送
dialogs-review-hosted-publishing = 审阅托管发布
dialogs-back = 返回
dialogs-connecting-remote = 正在连接远程…
dialogs-creating-repository = 正在创建仓库…
dialogs-retry-connection-and-push = 重试连接和推送
dialogs-repository-created-and-branch-pushed = 仓库已创建，分支已推送
dialogs-repository-created-and-remote-attached = 仓库已创建，远程已关联
dialogs-review-publishing = 审阅发布
dialogs-repository-created = 仓库已创建
dialogs-loading-destinations = 正在加载目标…
dialogs-connect-your-account-to-create-a = 连接你的 { $service } 账户，才能在那里创建仓库。
dialogs-no-destinations-are-available-for-this = 此连接没有可用的目标。
dialogs-connect-account = 连接账户
dialogs-manage-connection = 管理连接
dialogs-retry = 重试
dialogs-no-matching-entries = 没有匹配的条目。
dialogs-attach-an-existing-repository = 关联现有仓库
dialogs-repository-name = 仓库名称
dialogs-create-a-hosted-repository = 创建托管仓库
dialogs-workspace = 工作区
dialogs-project = 项目
dialogs-owner = 所有者
dialogs-select-2 = 选择…
dialogs-visibility = 可见性
dialogs-description-optional = 描述（可选）
dialogs-browse = 浏览
dialogs-checking-destination = 正在检查目标...
dialogs-choose-a-parent-folder = 选择上级文件夹
dialogs-could-not-save-the-patch = 无法保存补丁：{ $error }
dialogs-patch = 补丁
dialogs-save-patch = 保存补丁
dialogs-patch-saved-to = 补丁已保存到 { $file }
dialogs-save-file-patch = 保存文件补丁
dialogs-choose-a-patch-to-preview = 选择要预览的补丁
dialogs-private-github-repository = 私有 GitHub 仓库
dialogs-destination-branch = 目标分支
dialogs-patch-filename = 补丁文件名
dialogs-choose-a-private-repository-that-you = 请选择一个你拥有或管理的私有仓库。补丁将添加到所选分支的 gitcraft-patches 下。
dialogs-share-a-private-patch = 分享私有补丁
dialogs-review-patch = 审阅补丁
dialogs-checking-the-destination-and-preparing-the = 正在检查目标并准备补丁...
# The first four lines are a table: keep the values lined up in one column.
dialogs-private-patch-summary =
    GitHub 账户   { $account }
    私有仓库      { $repository }
    分支          { $branch }（{ $commit }…）
    新文件        gitcraft-patches/{ $file }

    有权访问此仓库的人都能读取该补丁。上传会在目标分支上创建一个提交。

    受影响的路径：{ $paths } 个 · { $bytes } 字节
dialogs-patch-preview =
    { "" }
    补丁预览

    { "" }
dialogs-invalid-utf-8-bytes-are-shown =
    { "" }

    无效的 UTF-8 字节显示为替换字符。
dialogs-preview-ends-here-local-patch-export =
    { "" }

    预览到此结束。导出的本地补丁包含全部更改。
dialogs-review-private-patch-upload = 审阅私有补丁上传
dialogs-upload-patch = 上传补丁
dialogs-uploading-the-reviewed-patch = 正在上传审阅过的补丁...
dialogs-patch-uploaded-to = 补丁已上传到 { $link }
dialogs-patch-uploaded = 补丁已上传
dialogs-copy-link = 复制链接
dialogs-open-on-github = 在 GitHub 上打开
dialogs-preview-patch = 预览补丁
dialogs-reading-the-patch-and-checking-its = 正在读取补丁并检查其更改…
dialogs-could-not-preview-patch = 无法预览补丁
dialogs-apply-patch = 应用补丁
dialogs-import-commits = 导入提交
dialogs-mailbox-patch-git-checks-each-commit = 邮件补丁。Git 导入该系列时会按顺序检查每个提交。
dialogs-some-changes-do-not-apply-directly = 有些更改无法直接应用。
dialogs-git-can-try-a-three-way = Git 可以尝试三方应用，但可能会留下需要解决的冲突。
dialogs-the-direct-apply-check-passed = 直接应用检查已通过。
dialogs-git-checks-again-when-you-apply = 应用补丁时 Git 会再检查一次。
dialogs-affected-files = 受影响的文件
dialogs-patch-contents = 补丁内容
dialogs-patch-excerpt-first-24-kib = 补丁摘录 · 前 24 KiB
dialogs-recheck = 重新检查
dialogs-ssh-verify-host = 验证 SSH 主机密钥
dialogs-git-username = Git 用户名
dialogs-git-password = Git 密码或访问令牌
dialogs-ssh-server-response = SSH 服务器身份验证
dialogs-ssh-remote-answer = 你的回答会发送给 SSH 服务器。切勿在此输入私钥口令。
dialogs-ssh-check-fingerprint = 保存主机密钥前，请与可信来源核对指纹。
dialogs-check-request = 仅当您发起了此操作并且认识目标地址时才回复。
dialogs-ssh-trust = 信任主机
dialogs-send-response = 继续
