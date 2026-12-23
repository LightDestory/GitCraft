# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.
# Undo labels are short verb phrases, shown after "復原" and "重做" and after "復原成功：".

core-git-the-branch-commit-or-push-destination = 檢查遠端時，分支、提交或推送目標發生了變化。
core-git-force-push-requires-a-local-branch = 強制推送需要一個本地分支。
core-git-the-current-branch-is-no-longer = 目前分支已不可用。
core-git-set-a-single-push-destination-for = 強制推送前，請為此分支設定唯一的推送目標。
core-git-this-push-mapping-requires-an-explicit = 此推送對映需要先明確指定目標，才能強制推送。
core-git-the-push-destination-could-not-be = 無法解析推送目標。
core-git-force-push-requires-a-branch-destination = 強制推送需要一個分支作為目標。
core-git-force-push-requires-one-explicitly-reviewed = 強制推送需要一個經過明確審閱的推送 URL。
# $kind is the reference type: branch or tag.
core-git-enter-a-name =
    { $kind ->
        [branch] 請輸入分支名稱。
       *[tag] 請輸入標籤名稱。
    }
core-git-unknown-git-reference-type = 未知的 Git 引用型別。
# $kind is the reference type: branch or tag.
core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] 請輸入有效的分支名稱。Git 保留開頭的短橫線和部分字元。
       *[tag] 請輸入有效的標籤名稱。Git 保留開頭的短橫線和部分字元。
    }
core-git-no-local-changes-to-save = 沒有要儲存的本地更改
core-git-there-are-no-changes-to-discard = 沒有可放棄的更改。
core-git-resolve-the-conflicts-in-working-changes = 請在「工作區更改」中解決衝突。貯藏已保留。
core-git-pulled-successfully-but-reapplying-your-local = 拉取成功，但重新套用本地更改時產生了衝突。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-checkout-and-restore-stashed-changes = 簽出 { $to } 並恢復貯藏的更改
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-checkout = 簽出 { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-branch = 建立分支 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-branch = 刪除分支 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rename-branch = 將 { $from } 重新命名為 { $to }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-create-tag = 建立標籤 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-reset = 重設
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-delete-tag = 刪除標籤 { $name }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-discard-changes = 放棄更改
core-git-undo-history-exceeds-the-storage-limit = 復原歷史超出了儲存上限。
core-git-undo-history-is-not-a-regular-file = 復原歷史不是一般檔案。
core-git-invalid-undo-storage-path = 復原儲存路徑無效。
core-git-operation-branch = 分支
core-git-operation-checkout = 簽出
core-git-operation-cherry-pick = 揀選
core-git-operation-commit = 提交
core-git-operation-configuration = 設定
core-git-operation-fetch = 取得
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = 檢視
core-git-operation-merge = 合併
core-git-operation-other = 其他
core-git-operation-patch = 補丁
core-git-operation-pull = 拉取
core-git-operation-push = 推送
core-git-operation-rebase = 重定基底
core-git-operation-remote = 遠端
core-git-operation-repository-setup = 儲存庫設定
core-git-operation-revert = 還原
# A kind of Git operation, as the Activity Log filters them.
core-git-operation-stage = 暫存
core-git-operation-stash = 貯藏
core-git-operation-submodule = 子模組
core-git-operation-tag = 標籤
core-git-operation-undo = 復原
core-git-operation-working-changes = 工作區更改
core-git-operation-worktree = 工作樹
core-git-save-undo-history = 儲存復原歷史
# The result of a Git operation that was stopped before it finished.
core-git-cancelled = 已取消
core-git-finish-or-abort-the-current-merge = 貯藏前請先完成或中止目前的合併、重定基底或重放。其衝突狀態已保留。
core-git-choose-how-to-handle-your-uncommitted = 簽出前請選擇如何處理未提交的更改。
core-git-could-not-save-local-changes-in =
    無法將本地更改儲存到貯藏中。

    { $message }
core-git-could-not-verify-the-stash-git = 無法驗證 Git 建立的貯藏。切換前請檢查「貯藏」。
core-git-your-local-changes-are-saved-in = 你的本地更改已儲存在貯藏 { $name } 中。
core-git-is-no-longer-available-refresh-the = { $ref_name } 已不可用。請重新整理儲存庫後重試。
core-git-squashed-review-and-commit-the-staged = 已壓縮 { $ref_name }，請審閱並提交已暫存的更改
core-git-merged = 已合併 { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = 簽出目標不可用。請重新整理儲存庫後重試。
core-git-already-checked-out = 已經簽出 { $target }
core-git-changes-before-checking-out = 簽出 { $target } 前的更改
core-git-checked-out = 已簽出 { $target }
core-git-local-changes-block-this-checkout =
    本地更改阻止了此次簽出。

    { $message }
core-git-that-remote-branch-is-no-longer = 該遠端分支已不可用。請重新整理儲存庫後重試。
core-git-local-branch-does-not-track-create = 本地分支「{ $local }」沒有追蹤「{ $remote_branch }」。請從所選遠端提交建立一個不同名稱的本地分支，或在簽出前明確更改它的上游。
core-git-changes-before-checking-out-2 = 簽出 { $remote_branch } 前的更改
core-git-the-local-branch-changed-during-checkout = 簽出期間本地分支發生了變化。請重新整理後重試。
core-git-the-local-branch-is-checked-out =
    { $error }

    本地分支 { $local } 已簽出。
core-git-the-local-branch-changed-during-the = 快轉期間本地分支發生了變化。請重新整理並檢查其目前狀態。
core-git-checked-out-and-fast-forwarded-it = 已簽出 { $local } 並將其快轉到 { $remote_branch }
core-git-fast-forwarded-to = 已將 { $local } 快轉到 { $remote_branch }
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-fast-forward = 快轉 { $branch }
core-git-checked-out-2 = 已簽出 { $local }
core-git-is-already-up-to-date-with = { $local } 已與 { $remote_branch } 保持同步。
core-git-is-ahead-of = { $local } 領先於 { $remote_branch }。
core-git-has-diverged-from-merge-or-rebase = { $local } 與 { $remote_branch } 已分叉。請合併或重定基底來整合它們。
core-git-checked-out-3 = 已簽出 { $local }。{ $summary }
core-git-changed-during-checkout-so-was-not = { $message } 簽出期間 { $remote_branch } 發生了變化，因此 { $local } 沒有與它關聯。請再次簽出以建立關聯。
core-git-could-not-be-linked-to = { $message } 無法將 { $local } 關聯到 { $remote_branch }：{ $detail }
core-git-linked-to = 已將 { $local } 關聯到 { $remote_branch }。{ $message }
core-git-choose-a-parent-of-this-merge = 請選擇此合併提交的一個父提交（1–{ $count }）。
core-git-cherry-picked-commit = 已揀選提交
core-git-reverted-commit = 已還原提交
core-git-the-selected-stash-no-longer-exists = 所選貯藏已不存在。請重新整理貯藏列表後重試。
core-git-staged = 已暫存
core-git-unstaged = 已取消暫存
core-git-staged-all-changes = 已暫存所有更改
core-git-unstaged-all-changes = 已取消暫存所有更改
core-git-the-file-has-no-containing-folder = 該檔案沒有所在資料夾。
core-git-only-regular-files-inside-the-current = 只能刪除目前工作目錄中的普通檔案。
core-git-this-file-is-no-longer-in = 此檔案已不在工作區更改中。刪除前請先重新整理。
core-git-could-not-delete = 無法刪除 { $file }：{ $error }
core-git-deleted-from-the-working-directory = 已從工作目錄中刪除 { $file }
core-git-the-working-changes-no-longer-match = 工作區更改與此預覽不再一致。放棄前請重新審閱。
core-git-restored-discarded-changes = 已恢復放棄的更改
core-git-resolve-and-stage-every-conflicted-file = 提交前請解決並暫存所有衝突檔案。「全部提交」無法自動解決衝突。
core-git-type-a-commit-summary-first = 請先輸入提交摘要
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-amend-commit = 修補提交
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-commit = 提交
core-git-amended-previous-commit = 已修補上一個提交
core-git-committed = 已提交
core-git-the-pull-request-has-an-invalid = 拉取請求的來源提交無效。
core-git-the-pull-request-changed-during-checkout = 簽出期間拉取請求發生了變化。請重新整理後重試。
core-git-checked-out-the-pull-requests-source = 已簽出拉取請求的來源提交
core-git-created-branch-but-could-not-check =
    已建立分支 { $name }，但無法簽出。

    { $message }
core-git-created-and-checked-out = 已建立並簽出 { $name }
core-git-created-branch = 已建立分支 { $name }
core-git-the-local-branch-is-protected-or = 本地分支受保護，或已與合併的提交不一致。
core-git-deleted = 已刪除 { $name }
core-git-the-remote-branch-is-no-longer = 遠端分支已不再設定。
core-git-the-remote-branch-name-is-invalid = 遠端分支名稱無效。
core-git-deleted-2 = 已刪除 { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = 分支的上游已更改。請重新整理後重試。
core-git-the-branchs-upstream-configuration-has-several = 分支的上游設定有多個項目。刪除遠端分支前請先修正。
core-git-the-branchs-upstream-isnt-a-remote = 分支的上游不是遠端分支。
core-git-pushes-to-several-or-no-addresses = { $remote } 推送到多個位址或沒有位址。請單獨刪除 { $remote_branch }。
core-git-could-not-check-s-default-branch = 無法檢查 { $remote } 的預設分支，因此沒有刪除任何內容：{ $message }
core-git-doesnt-report-a-default-branch-so = { $remote } 沒有報告預設分支，因此沒有刪除任何內容。請單獨刪除 { $remote_branch }。
core-git-is-the-remotes-default-branch-delete = { $remote_branch } 是遠端的預設分支。請只刪除 { $name }，或先在託管服務上更改預設分支。
core-git-deleted-locally-could-not-delete = 已在本地刪除 { $name }。無法刪除 { $remote_branch }：{ $message }
core-git-deleted-and = 已刪除 { $name } 和 { $remote_branch }
core-git-renamed-to = 已將 { $old } 重新命名為 { $new }
core-git-created-tag = 已建立標籤 { $name }
core-git-deleted-tag = 已刪除標籤 { $name }
core-git-choose-a-valid-tag-name = 請選擇有效的標籤名稱。
core-git-the-selected-remote-no-longer-exists = 所選遠端已不存在。
core-git-local-tag-no-longer-exists = 本地標籤 { $name } 已不存在。
# After pushing a tag or deleting it from a remote. $action is push or delete.
core-git-pushed-tag =
    { $action ->
        [delete] 已從 { $remote } 刪除標籤 { $name }
       *[push] 已將標籤 { $name } 推送到 { $remote }
    }
core-git-fetched-all-remotes = 已取得所有遠端
core-git-check-out-a-local-branch-before = 拉取前請先簽出一個本地分支。
core-git-set-an-upstream-branch-before-pulling = 拉取前請先設定上游分支。
core-git-pulled-fast-forward-only = 已拉取（僅快轉）
core-git-pulled-rebase = 已拉取（重定基底）
core-git-pulled = 已拉取
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-pull-local-branch = 拉取（本地分支）
core-git-review-the-branch-and-destination-again = 強制推送前請再次審閱分支和目標。
core-git-the-branch-commit-push-destination-or = 確認後分支、提交、推送目標或遠端頂端發生了變化。請重新審閱此次推送。
core-git-pushed-the-reviewed-commit = 已推送審閱過的提交
core-git-push-is-not-available-when-in = 處於分離頭指標狀態時無法推送
core-git-this-repository-has-no-remote-to = 此儲存庫沒有可推送的遠端。請先新增一個。
core-git-pushed-2 = 已推送 { $branch }
core-git-force-pushed = 已強制推送 { $name }
core-git-local-branch-no-longer-exists = 本地分支 { $branch } 已不存在。
core-git-choose-a-server-remote-for-this = 推送前請為此分支選擇一個伺服器上的遠端。
core-git-the-branch-upstream-must-point-to = 分支的上游必須指向遠端分支。
core-git-the-branch-no-longer-exists = 該分支已不存在。
core-git-the-branchs-upstream-changed-during-the = 取得期間分支的上游發生了變化。請重試。
core-git-the-branch-or-its-upstream-no = 該分支或其上游已不存在。
core-git-is-up-to-date-with = { $branch } 已與 { $ref_name } 保持同步
core-git-stashed-changes = 已貯藏更改
core-git-finish-or-abort-the-current-git = 貯藏程式碼區塊前請先完成或中止目前的 Git 操作。
core-git-stashed-the-selected-changes = 已貯藏所選更改
core-git-popped-stash = 已彈出貯藏
core-git-applied-stash = 已套用貯藏
core-git-created-from-stash = 已從貯藏建立 { $name }
core-git-resolve-the-unmerged-files-before-deleting = 刪除貯藏前請先解決未合併的檔案。
core-git-deleted-stash = 已刪除貯藏
core-git-choose-a-soft-mixed-or-hard = 請選擇 soft、mixed 或 hard 重設。
core-git-reset-branch = 重設分支
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-rebase-onto = 重定基底到 { $ref_name }
core-git-rebased-onto = 已重定基底到 { $ref_name }
core-git-the-git-operation-changed-review-the = Git 操作已變化。中止前請檢查目前狀態。
core-git-merge-aborted = 已中止合併
core-git-unsupported-recovery-command = 不支援的恢復命令。
core-git-git-operation-updated = Git 操作已更新
core-git-rebase-aborted = 已中止重定基底
core-git-rebase-paused-amend-or-split-the = 重定基底已暫停。請修補或拆分該提交，然後選擇「繼續重定基底」。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-undo-rebase = 重定基底
core-git-rebase-continued = 已繼續重定基底
core-git-skipped-commit = 已跳過提交
core-git-remote-refs-changed = 遠端引用已更改
core-git-reset-the-current-bisect-before-starting = 開始新的二分搜尋前，請先重設目前的二分搜尋。
core-git-no-bisect-is-in-progress = 沒有正在進行的二分搜尋。
core-git-finish-the-current-git-operation-and = 請先完成目前的 Git 操作，並提交或貯藏已追蹤的更改。
core-git-choose-a-commit-for-this-bisect = 請為這一步二分搜尋選擇一個提交。
core-git-git-could-not-resolve-the-selected = Git 無法解析所選提交。
core-git-choose-a-known-good-ancestor-of = 請選擇壞提交的一個已知良好的祖先提交。
core-git-the-first-bad-commit-is-known = 已找到第一個壞提交。請重設此二分搜尋以結束。
core-git-unknown-bisect-action = 未知的二分搜尋操作。
core-git-bisect-reset = 已重設二分搜尋
core-git-bisect-updated = 二分搜尋已更新
core-git-repository-maintenance-completed = 儲存庫維護已完成
core-git-commit-graph-updated = 提交圖已更新
core-git-choose-a-supported-maintenance-task = 請選擇受支援的維護任務。
core-git-choose-an-existing-remote = 請選擇一個現有的遠端。
core-git-this-fetch-option-is-no-longer = 此取得選項已不適用於所選遠端。
core-git-fetched-repository-history = 已取得儲存庫歷史
core-git-fetched = 已取得 { $remote }：{ $changes }
# Part of the result of a fetch, in a list after "Fetched origin:". $change is updated, added or deleted.
core-git-fetched-branch-changes =
    { $change ->
        [updated] 更新了 { $count } 個分支
        [added] 新增了 { $count } 個分支
       *[deleted] 刪除了 { $count } 個分支
    }
core-git-fetched-remote-branches-already-up-to = 已取得 { $remote }：遠端分支已是最新
core-git-fetched-2 = 已取得 { $remote }
core-git-remote-updated = 遠端已更新
core-git-removed-remote = 已移除遠端 { $name }
core-git-worktree-created-at = 已在 { $path } 建立工作樹
core-git-worktree-locked = 工作樹已鎖定
core-git-worktree-unlocked = 工作樹已解鎖
core-git-submodule-added = 已新增子模組
core-git-submodules-updated = 子模組已更新
core-git-updated-the-submodule-url = 已更新子模組 URL
core-git-the-submodule-has-local-work-commit = 子模組中有本地工作。移除前請先提交、貯藏或備份。
core-git-the-submodule-folder-contains-local-files = 子模組資料夾中有本地檔案。移除前請先備份。
core-git-removed-submodule = 已移除子模組 { $path }
core-git-its-upstream-changed = { $branch }（其上游已更改）
core-git-deleted-branches = 已刪除 { $count } 個分支
core-git-could-not-delete-2 = 無法刪除：{ $failed }
core-git-opening-in-the-diff-tool = 正在差異工具中開啟 { $file }
core-git-opening-in-the-merge-tool = 正在合併工具中開啟 { $file }
core-git-the-branch-changed-while-recompose-was = 「重新組合」開啟期間分支發生了變化。請重新審閱更改。
core-git-the-staged-files-changed-while-recompose = 「重新組合」開啟期間已暫存的檔案發生了變化。請重新審閱更改。
core-git-the-proposed-commits-no-longer-cover = 建議的提交已不再涵蓋要重新組合的檔案。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-partially-composed-commits = 部分組合的提交
core-git-commit-of-completed-commits-remain-and = 第 { $number } 個提交（共 { $total } 個）：{ $message }。已完成的提交會保留，可以復原。
core-git-the-recomposed-tree-differs-from-the = 重新組合後的檔案樹與原來的不同
# An Undo label: "Undo Successful: 3 composed commits".
core-git-composed-commits = { $count } 個組合的提交
core-git-created-commits = 已建立 { $count } 個提交
core-git-stash-the-selected-rename-by-itself = 請單獨貯藏所選的重新命名。
core-git-discard-the-selected-rename-by-itself = 請單獨放棄所選的重新命名。
core-git-stashed-rename-to = 已貯藏到 { $destination } 的重新命名
core-git-stashed-1-file = 已貯藏 1 個檔案
core-git-cannot-stash-changes-one-of-the = 無法貯藏更改：其中一個檔案沒有可貯藏的更改。
core-git-stashed-files = 已貯藏 { $count } 個檔案
core-git-commit-or-unstage-your-staged-changes = 套用貯藏的檔案前，請先提交已暫存的更改或取消暫存。
core-git-stash-or-commit-the-current-changes = 套用 { $path } 的貯藏版本前，請先貯藏或提交它目前的更改。
core-git-took-from-the-stash = 已從貯藏中取出 { $path }
core-git-that-change-could-not-be-found = 在該提交中找不到這處更改。
core-git-could-not-revert-the-hunk-has = 無法還原始碼塊：{ $error }（{ $file } 在該提交之後已更改）
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-revert-hunk-in = 還原 { $file } 中的程式碼區塊
core-git-reverted-the-change-in-it-is = 已還原 { $file } 中的更改，它現在是未提交的更改
core-git-the-hunk-could-not-be-reverted = 無法還原始碼塊，因為 { $file } 之後已更改：{ $error }
core-git-patch-applied = 已套用補丁
core-git-git-lfs-enabled-for-this-repository = 已為此儲存庫啟用 Git LFS
core-git-lfs-now-tracks = LFS 現在追蹤 { $pattern }
core-git-lfs-no-longer-tracks = LFS 不再追蹤 { $pattern }
core-git-lfs-files-downloaded = LFS 檔案已下載
core-git-download-lfs-object = 下載 LFS 物件
core-git-lfs-object-downloaded-to-the-local = LFS 物件已下載到本地快取
core-git-restore-lfs-file = 恢復 LFS 檔案
core-git-restored-the-lfs-working-file = 已恢復 LFS 工作檔案
core-git-cache-cleanup-requires-a-remote-that = 清理快取需要一個支援 Git LFS 批次驗證的遠端。
core-git-the-lfs-cache-changed-preview-cleanup = LFS 快取已變化。清理前請重新預覽。
core-git-git-lfs-cache-cleaned-up = Git LFS 快取已清理
core-git-locked = 已鎖定 { $path }
core-git-unlocked = 已解鎖 { $path }
core-git-added-to-gitignore = 已將 { $pattern } 新增到 .gitignore
core-git-sparse-checkout-updated = 稀疏簽出已更新
core-git-sparse-checkout-turned-off = 稀疏簽出已關閉
core-git-gitflow-has-been-initialized = Gitflow 已初始化
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-started =
    { $kind ->
        [feature] 已開始功能「{ $name }」
        [release] 已開始發布「{ $name }」
       *[hotfix] 已開始熱修復「{ $name }」
    }
core-git-a-branch-or-tag-changed-after = 審閱後有分支或標籤發生了變化。請重新開啟 Gitflow 完成預覽。
# $kind is the Gitflow branch type: feature, release or hotfix.
core-git-finished =
    { $kind ->
        [feature] 已完成功能「{ $name }」
        [release] 已完成發布「{ $name }」
       *[hotfix] 已完成熱修復「{ $name }」
    }
core-git-choose-a-commit-on-the-checked = 請選擇目前簽出分支上要修正的提交。
core-git-finish-the-current-git-operation-before = 建立修正提交前請先完成目前的 Git 操作。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-fixup-commit = 修正提交
core-git-created-fixup-commit-from-staged-changes = 已從已暫存的更改建立修正提交
core-git-the-branch-tip-or-base-changed = 準備此計畫後，分支、頂端或基礎發生了變化。請重新開啟計畫器並審閱目前歷史。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-rebase = 互動式重定基底
core-git-rebase-complete = 重定基底完成
core-git-the-rebase-paused-check-conflicts-or = 重定基底已暫停。請檢查衝突或 Git 活動記錄，然後繼續、跳過或中止重定基底。
core-git-the-cherry-pick-target-changed-review = 揀選目標已更改。請重新審閱所選提交。
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case.
core-git-interactive-cherry-pick = 互動式揀選
core-git-cherry-pick-complete = 揀選完成
core-git-choose-the-files-to-restore = 請選擇要恢復的檔案。
core-git-none-of-these-files-exist-in = 這些檔案都不在該提交中。
core-git-the-changes-were-kept-in-stashes = 更改已保留在「貯藏」中。無法儲存恢復備份：{ $message }
core-git-restored-files-from = 已從 { $commit } 恢復 { $count } 個檔案
core-git-choose-current-or-incoming-conflict-contents = 請選擇目前或傳入的衝突內容。
core-git-is-no-longer-an-unresolved-file = { $path } 已不再是未解決的檔案。請先重新整理它的更改。
core-git-could-not-back-up = 無法備份 { $path }：{ $error }
core-git-could-not-restore-original-contents-are =
    { $message }
    無法恢復 { $path }：{ $error }。原始內容保留在 { $recovery }
core-git-took-current = 已採用目前內容
core-git-took-incoming = 已採用傳入內容
core-git-marked-resolved = 已標記為已解決
core-git-marked-conflicted = 已標記為有衝突
# Shown after the code ENCODING_DECODE_LOSS, which stays in English.
core-git-conflict-content-cannot-be-decoded = 衝突內容包含無法解碼的位元組。請選擇儲存庫編碼，或明確將審閱後的輸出轉換為 UTF-8。
core-git-saved-and-resolved = 已儲存並解決 { $file }
core-git-the-branch-or-target-no-longer = 分支或目標已不存在。請重新整理儲存庫後重試。
core-git-fast-forwarded-to-2 = 已將 { $ref_name } 快轉到 { $target }
core-git-open-the-worktree-that-has-checked = 快轉前請先開啟簽出了 { $ref_name } 的工作樹。
core-git-cannot-be-fast-forwarded-to = 無法將 { $ref_name } 快轉到 { $target }。
core-git-upstream-removed = 已移除上游
core-git-now-tracks = { $branch } 現在追蹤 { $upstream }
core-git-stash-message-updated = 貯藏說明已更新
core-git-remote-added = 已新增遠端
# What Undo and Redo name, after "Undo Successful:" and in the Edit menu. Starts in lower case. $what is lines or hunk.
core-git-undo-discard =
    { $what ->
        [lines] 放棄 { $file } 中的行
       *[hunk] 放棄 { $file } 中的程式碼區塊
    }
core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] 已暫存所選行
               *[hunk] 已暫存程式碼區塊
            }
        [unstage]
            { $what ->
                [lines] 已取消暫存所選行
               *[hunk] 已取消暫存程式碼區塊
            }
       *[discard]
            { $what ->
                [lines] 已放棄所選行
               *[hunk] 已放棄程式碼區塊
            }
    }
core-git-select-commits-to-cherry-pick = 請選擇要揀選的提交。
core-git-this-selection-includes-a-merge-commit = 所選內容包含合併提交。請單獨揀選它，以便選擇主線父提交。
core-git-cherry-picked-commits = 已揀選 { $count } 個提交
core-git-auto-fetch-timed-out-fetch-manually = 自動取得超時。請手動取得以重試。
core-git-auto-fetch-failed-fetch-manually-for = 自動取得失敗。請手動取得以瞭解詳情。
core-git-removed-stale-worktree-registration = 已移除過時的工作樹註冊資訊。
core-git-this-worktree-is-no-longer-stale = 此工作樹已不再過時，或其 Git 連結已更改。請重新整理並重新審閱移除操作。
core-git-worktree-removed = 工作樹已移除。
core-git-this-worktree-or-its-branch-changed = 此工作樹或其分支已更改。請重新整理並重新審閱移除操作。
core-git-the-branchs-upstream-changed-refresh-and-2 = 分支的上游已更改。請重新整理並重新審閱移除操作。
core-git-could-not-delete-3 = { $message } 無法刪除 { $branch }：{ $detail }
core-git-deleted-locally-could-not-delete-the = { $message } 已在本地刪除 { $branch }。無法刪除遠端分支：{ $detail }
core-git-deleted-4 = { $message } 已刪除 { $branch }。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-unresolved-changes-still-need-attention-in = { $operation }。「工作區更改」中仍有未解決的更改需要處理。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-working-tree-is-clean = { $operation }。工作區是乾淨的。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-review-working-changes-staged-and-unstaged = { $operation }。請檢視「工作區更改」。還有 { $staged_count } 個已暫存和 { $unstaged_count } 個未暫存的項目。
# $operation is a finished-operation sentence such as "Merge aborted".
core-git-refresh-working-changes-to-verify-what = { $operation }。請重新整理「工作區更改」以確認剩餘內容。
core-git-stash-git-saved-the-local-tracked = 貯藏 · Git 暫時儲存了本地已追蹤的更改。
core-git-pull-integration-stopped-on-conflicts = 拉取 · 整合因衝突而停止。
core-git-pull-the-command-stopped-see-the = 拉取 · 命令已停止。請檢視下方的 Git 輸出。
core-git-pull-the-branch-tip-stayed-the = 拉取 · 分支頂端沒有變化。
core-git-pull-updated-the-checked-out-branch = 拉取 · 已更新目前簽出的分支。
core-git-reapply-git-hit-conflicts-and-kept = 重新套用 · Git 遇到衝突，並在「貯藏」中保留了一份副本。
core-git-reapply-git-hit-conflicts-look-in = 重新套用 · Git 遇到衝突。保留的副本請在「貯藏」中查詢。
core-git-reapply-git-restored-the-local-changes = 重新套用 · Git 已恢復本地更改。
core-git-reapply-git-did-not-report-a = 重新套用 · Git 沒有報告恢復完成。
core-git-pull = 拉取 · { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = 恢復此貯藏的重新命名前，請先提交已暫存的更改或取消暫存。
core-git-resolve-the-existing-conflicts-before-restoring = 恢復其他貯藏前，請先解決現有衝突。
core-git-the-stash-list-changed-select-the = 貯藏列表已變化。恢復前請重新選擇該貯藏。
core-git-git-could-not-restore-the-original = { $success }。Git 無法恢復原來的暫存狀態。
core-git-cannot-discard-changes-while-is-in = 「{ $path }」正在使用中，無法放棄更改。請關閉正在使用它的程式，然後重試。
core-git-git-saved-a-backup-in-stashes =
    清理失敗前，Git 已在「貯藏」中儲存了一份備份。部分更改可能已被刪除。
    { $message }
core-git-discarded-changes-a-backup-is-available = 已放棄更改。可以在「操作」下找到備份。
core-git-discarded-changes-the-backup-was-kept = 已放棄更改。備份已保留在「貯藏」中。
core-git-return-to-the-original-branch-and = 儲存庫已發生變化。復原或重做此操作前，請回到原來的分支和提交。
core-git-this-branch-or-its-settings-changed = 復原後此分支或其設定發生了變化，因此拒絕刪除它。
core-git-the-deleted-branch-or-its-settings = 已刪除的分支或其設定已在外部重新建立。拒絕覆蓋它們。
core-git-the-renamed-branch-moved-or-no = 重新命名的分支已移動或已不存在。
core-git-this-branch-has-changed-since-the = 記錄此操作後該分支已發生變化，因此拒絕刪除它的新提交。
core-git-return-to-the-created-branch-before = 復原建立前，請先回到建立的分支。
core-git-return-to-the-original-checkout-before = 重做分支建立前，請先回到原來的簽出。
core-git-return-to-the-branch-and-commit = 復原或重做此次重設前，請先回到執行重設時的分支和提交。
core-git-stash-or-commit-your-changes-before = 復原或重做硬重設前，請先貯藏或提交你的更改。
core-git-the-working-tree-changed-after-undo = 復原後工作區發生了變化。請重新放棄目標檔案，而不是重做此操作。
core-git-check-out-another-branch-before-undoing = 復原或重做此次快轉前，請先簽出另一個分支。
core-git-the-branch-moved-after-this-fast = 此次快轉後分支已移動，因此拒絕復原或重做。
core-git-the-checkout-stash-is-no-longer = 簽出時的貯藏已不在「貯藏」中。
core-git-could-not-find-the-checkout-stash = 找不到簽出時的貯藏：{ $error }
core-git-the-working-tree-has-changes-or = 工作區有更改或無法檢查。貯藏已保留。
core-git-could-not-restore-the-checkout-stash = 無法恢復簽出時的貯藏，它已被保留。{ $message }
core-git-restored-the-stashed-changes = 已恢復貯藏的更改。
core-git-restored-the-stashed-changes-review-stashes = 已恢復貯藏的更改。儲存的副本請在「貯藏」中檢視。
core-git-nothing-to-undo = 沒有可復原的操作
core-git-undo-successful = 復原成功：{ $label }
core-git-undo-failed = 復原失敗：{ $message }
core-git-nothing-to-redo = 沒有可重做的操作
core-git-redo-successful = 重做成功：{ $label }
core-git-redo-failed = 重做失敗：{ $message }
core-git-cannot-safely-verify-a-non-utf = 無法安全地驗證非 UTF-8 檔名以進行重做。
core-git-saved-tag-target-invalid = 已儲存的標籤目標無效。標籤未變更。
core-git-persistent-undo-unavailable = 無法載入儲存在 { $path } 的復原歷程記錄：{ $error }。已保留現有檔案。請先解決儲存問題並重新啟動 GitCraft，再儲存歷程記錄。
core-git-show-whitespace-changes-to-change-parts = 請顯示所有空白變更，才能暫存、捨棄、貯藏或還原此差異的一部分。
core-git-select-paths-first = 請至少選取一個檔案。
core-git-resolution-saved-not-staged = 已儲存工作區檔案 { $file }，但 GitCraft 無法暫存解決結果。請檢查工作區檔案和索引。{ $message }
core-git-keep-one-commit = 重寫整個分支時，請至少保留一個提交。
core-git-empty-pick = 此次揀選已沒有可提交的變更。請選擇「跳過提交」以繼續。
core-git-revert-side = 還原 { $subject }
core-git-pick-paused = 揀選已暫停。請解決衝突後繼續，或跳過此提交。
core-git-stash-path-collision = 還原此貯藏前，請移動或重新命名 { $file }。貯藏中未追蹤的檔案會覆寫現有路徑。
core-git-discard-needs-history = GitCraft 需要初始提交才能在捨棄變更前備份檔案。請先建立一個提交。
core-git-push-reset-upstreams = 此分支有多個上游分支。請移除現有的上游設定，設定一個上游分支，再重新推送。
core-git-pull-upstream-gone = 找不到上游分支 { $upstream }。請使用「取得」來重新整理遠端分支，或使用「設定上游」選擇其他分支。
