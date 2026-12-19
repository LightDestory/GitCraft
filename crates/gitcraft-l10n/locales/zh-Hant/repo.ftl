# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.

repo-base-version = 基礎版本
repo-common-ancestor = 共同祖先
repo-copy-base-version = 複製基礎版本
repo-the-base-file-is-empty = 基礎檔案為空。
repo-review-this-encoding-before-saving = 儲存前請審閱此編碼
repo-some-original-bytes-could-not-be = 有些原始位元組無法解碼。請選擇正確的儲存庫編碼以保留它們。將此輸出轉換為 UTF-8 會儲存顯示的文字，並可能替換無法解碼的位元組。
repo-convert-output-to-utf-8 = 將輸出轉換為 UTF-8
repo-saved-conflict-markers-remain-to-resolve = 已儲存 { $file }；仍有衝突標記需要解決
repo-save-this-file-as-utf-8 = 將此檔案儲存為 UTF-8？
repo-the-current-encoding-cannot-preserve-all = 目前編碼無法保留所有字元。原檔案沒有改動。要將其轉換為帶位元組順序標記的 UTF-8 嗎？
repo-save-as-utf-8 = 儲存為 UTF-8
repo-loading-conflict = 正在載入衝突…
repo-keep-deletion = 保留刪除
repo-keep-modified-file = 保留修改後的檔案
repo-take-current = 採用目前（{ $branch }）
repo-take-incoming = 採用傳入（{ $branch }）
repo-keep-current = 保留目前
repo-keep-incoming = 保留傳入
repo-previous-conflict = 上一個衝突
repo-next-conflict = 下一個衝突
repo-conflict-of = 衝突 { $current }/{ $total }
repo-next-unresolved-file = 下一個未解決的檔案
repo-hide-base = 隱藏基礎版本
repo-show-base = 顯示基礎版本
repo-inspect-the-common-ancestor-from-gits = 檢視 Git 衝突索引中的共同祖先
repo-no-base-added-on-both-sides = 無基礎版本 · 雙方均新增
repo-no-base-version = 無基礎版本
repo-base-preview-unavailable-for-binary-conflicts = 二進位衝突無法預覽基礎版本
repo-files-left = 還剩 { $count } 個檔案
repo-deleted-in-modified-in = 在 { $deleted } 中刪除，在 { $modified } 中修改。
repo-this-is-a-binary-file-so = 這是二進位檔案，無法在此合併其中的行。請用「採用目前」或「採用傳入」選擇要保留的版本。
repo-this-file-has-no-conflict-markers = 此檔案沒有衝突標記。請選擇要保留的版本，或在檔案列表中將其標記為已解決。
repo-take-all = 全部採用
repo-no-lines-on-this-side = （此側沒有內容）
repo-take-this-line = 採用此行
repo-conflict-markers-remain = 仍有衝突標記
# In the merge tool, how many conflicts in the file still need a choice.
repo-conflicts-left = 還剩 { $count } 個衝突
repo-edited-by-hand = 已手動編輯
repo-all-conflicts-decided = 所有衝突均已決定
repo-output = 輸出
repo-create-conflict-chunks = 建立衝突塊
repo-save-output = 儲存輸出
repo-type-in-the-output-directly = 直接在輸出中輸入
repo-auto-resolve-with-ai = 用 AI 自動解決
repo-resolving = 正在解決…
repo-ask-the-ai-preferences-ai-to = 讓 AI（{ core-ai-settings }）合併雙方；儲存前請檢查結果
# How sure the AI is about a conflict resolution it suggests. $confidence is high, medium or low.
repo-ai-confidence =
    { $confidence ->
        [high] 置信度高
        [medium] 置信度中
       *[low] 置信度低
    }
repo-the-conflict-or-your-output-changed = 衝突或你的輸出已更改。過時的 AI 建議沒有套用。
repo-the-output-was-being-saved-so = 輸出正在儲存，因此沒有套用 AI 建議。儲存完成後請再試一次。
repo-the-update-is-installing-so-the-ai = GitCraft 正在安裝更新，因此沒有套用 AI 建議。
repo-ai-suggestion-is-in-the-output = AI 建議已放入「輸出」 - 請審閱，然後點選「儲存輸出」

repo-file-history = 檔案歷史
repo-close-esc = 關閉（Esc）
repo-apply-gits-blame-ignore-lists-including = 套用 Git 的追溯忽略列表，包括存在時的 .git-blame-ignore-revs
repo-ignore-revisions = 忽略修訂
repo-blame = 追溯
repo-history = 歷史
repo-could-not-load-file-history = 無法載入檔案歷史：{ $error }
repo-retry = 重試
repo-loading-history = 正在載入歷史…
repo-no-commits-touch-this-file = 沒有提交涉及此檔案。
repo-working-folder-current = 工作目錄（目前）
repo-copied-from = 複製自
repo-renamed-from = 重新命名自
repo-path-then = 當時的路徑：{ $path }
repo-double-click-to-view-on-the = 雙擊在圖表中檢視
repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    雙擊在圖表中檢視
repo-load-older-history = 載入更早的歷史
repo-loading-older-history = 正在載入更早的歷史…
repo-retry-older-history = 重試載入更早的歷史
repo-view-on-graph = 在圖表中檢視
repo-loading-blame = 正在載入追溯…
repo-loading-file-history = 正在載入檔案歷史...
repo-select-a-revision-from-this-files = 從此檔案已載入的歷史中選擇一個修訂以檢視其追溯。
repo-this-commit-is-outside-the-loaded = 此提交不在已載入的圖表或目前篩選範圍內。檔案歷史仍保持開啟。
repo-loading = 正在載入…
repo-this-file-exceeds-the-preview-limit = 此檔案超出了預覽上限。請在外部編輯器中開啟檢視。
repo-binary-file = 二進位檔案
# Above blame, before a link to copy the file text. $count is how many lines the file has.
repo-blame-line-count = { $count } 行
repo-copy-file-text = 複製檔案文字
repo-you = 你
# In blame, in place of the age of a line that is not committed yet.
repo-blame-uncommitted = 未提交
repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    點選在圖表中檢視
repo-not-committed-yet = 尚未提交
repo-blame-revision-actions = 追溯修訂操作
repo-view-previous-revision = 檢視上一個修訂
repo-no-previous-revision = 沒有上一個修訂
repo-view-originating-commit = 檢視來源提交
repo-copy-commit-sha = 複製提交 SHA

repo-detached = 分離於 { $sha }
repo-no-remote = 無遠端
repo-last-fetch-failed = 上次取得失敗
repo-auto-fetch-off = 自動取得已關閉
repo-fetch-pending = 等待取得
repo-fetch-overdue = 取得已逾期
repo-fetched-recently = 最近已取得
repo-local-work = 本地工作
repo-reviews = 審查
repo-open-a-repository-to-see-its = 開啟儲存庫即可檢視其工作區更改、工作樹和取得狀態。
repo-open-a-repository = 開啟儲存庫
repo-filter-repositories-or-branches = 篩選儲存庫或分支
repo-no-open-repositories-match-this-filter = 沒有與此篩選條件符合的已開啟儲存庫。
repo-open-a-git-repository = 開啟 Git 儲存庫
repo-merge-in-progress = 合併進行中
repo-rebase-in-progress = 重定基底進行中
repo-cherry-pick-in-progress = 揀選進行中
repo-revert-in-progress = 還原進行中
repo-git-operation-in-progress = Git 操作進行中
repo-repository-unavailable = 儲存庫不可用
repo-repository-unavailable-showing-last-known-detail = 儲存庫不可用。顯示最後已知的詳情。
repo-working-tree-clean = 工作樹是乾淨的
# How many changes are staged and not staged in a repository.
repo-staged-and-unstaged = { $staged } 個已暫存 · { $unstaged } 個未暫存
repo-linked-worktrees = { $count } 個關聯工作樹
repo-last-successful-fetch = 上次成功取得於 { $time }
repo-repository-details-pending = 儲存庫詳情待載入
repo-open-working-changes = 開啟工作區更改
repo-open-working-changes-for = 開啟 { $repository } 的工作區更改

repo-there-are-no-commits-to-rebase = 沒有可重定基底的提交。
repo-some-selected-commits-are-no-longer = 部分所選提交已不在圖表中。請重新選擇。
repo-cherry-pick-a-merge-commit-individually = 請單獨揀選合併提交，以選擇要與之比較的父提交。
repo-no-commits-to-review = 沒有可審閱的提交
repo-and-more = 還有 { $count } 個。
# $names is a list of commits, one per line.
repo-merge-commits-excluded =
    合併提交需要單獨揀選以選擇父提交。要審閱其他所選提交嗎？

    已從計畫中排除
    { $names }
repo-review-commits = 審閱 { $count } 個提交
repo-review-selected-commits = 審閱所選提交
# $newer is how many newer commits get new IDs too.
repo-renaming-changes-commit-ids =
    { $newer ->
        [0] 重新命名會更改此提交的 ID。儲存前請審閱說明。你可以用「復原」撤回此操作。
       *[other] 重新命名會更改此提交以及 { $newer } 個較新提交的 ID。儲存前請審閱說明。你可以用「復原」撤回此操作。
    }
repo-commit-message-first-line-is-the = 提交說明（第一行為摘要）
repo-rename-commit = 重新命名提交
repo-drop-commits-confirm = 確定要丟棄 { $count } 個提交嗎？
repo-pick-commits-next-to-each-other = 請選擇已簽出分支上相鄰的提交來壓縮它們。
repo-pick-commits-next-to-each-other-2 = 請選擇相鄰的提交來壓縮它們。
repo-there-is-no-older-commit-to = 沒有可壓縮排去的更早提交。
repo-pick = 保留
repo-reword = 改寫說明
repo-squash = 壓縮
repo-fixup = 修正
repo-edit = 編輯
repo-drop = 丟棄
repo-interactive-cherry-pick = 互動式揀選
repo-interactive-rebase = 互動式重定基底
repo-cherry-picking-commits-onto = 正在將 { $count } 個提交揀選到 { $onto }
repo-rebasing-commits-onto = 正在將 { $count } 個提交重定基底到 { $onto }
repo-rebasing-commits-onto-root = 正在將 { $count } 個提交重定基底到歷史起點
repo-cancel-esc = 取消（Esc）
repo-newest-at-the-top-drag-rows = 最新的在頂部。拖曳列或使用 Ctrl+↑ ↓ 調整順序。「壓縮」會合併說明，「修正」保留較早的說明，「編輯」會暫停以便修改。
repo-skip-checks-that-git-allows-rewording = 跳過 Git 允許改寫說明時繞過的檢查
repo-move-down-ctrl = 下移（Ctrl+↓）
repo-move-up-ctrl = 上移（Ctrl+↑）
repo-finish-editing-the-message-first = 請先完成說明的編輯
repo-run-after-this-commit = 在此提交後執行
repo-optional-shell-command = 可選的 shell 命令
repo-run = 執行 { $command }
repo-update-message = 更新說明
repo-cancel = 取消
repo-start-cherry-pick = 開始揀選
repo-start-rebase = 開始重定基底
repo-cancel-cherry-pick = 取消揀選
repo-cancel-rebase = 取消重定基底
repo-reset = 重設
repo-autosquash = 自動壓縮
repo-commits-kept = 保留 { $kept }/{ $total } 個提交
repo-commits-kept-first-picked = 保留 { $kept }/{ $total } 個提交 · 第一個提交將被保留，因為它之前沒有可以合併的提交

repo-failed-at = { $name } 於 { $time } 失敗。
repo-last-succeeded-at = { $name } 上次於 { $time } 成功。
repo-fetch = 取得 { $remote }
repo-fetch-all = 全部取得
repo-no-matching-fetch-recorded-in-this = 本次 GitCraft 工作階段中沒有記錄符合的取得。
repo-create-branch = 建立分支
repo-rename-branch = 重新命名分支
repo-delete-branch = 刪除分支
repo-checkout = 簽出
repo-set-upstream = 設定上游
repo-fetch-2 = 取得
repo-pull = 拉取
repo-push = 推送
repo-merge = 合併
repo-abort-merge = 中止合併
repo-rebase = 重定基底
repo-commit = 提交
repo-pop-stash = 彈出貯藏
repo-apply-stash = 套用貯藏
repo-create-branch-from-stash = 從貯藏建立分支
repo-discard-changes = 丟棄更改
repo-delete-file = 刪除檔案
repo-download-lfs-object = 下載 LFS 物件
repo-restore-lfs-working-file = 恢復 LFS 工作檔案
repo-update-submodule-url = 更新子模組 URL
repo-git-operation = Git 操作
repo-staging = 正在暫存…
repo-staging-all-changes = 正在暫存所有更改…
repo-unstaging = 正在取消暫存…
repo-unstaging-all-changes = 正在取消暫存所有更改…
repo-updating = 正在更新…
repo-fetching = 正在取得…
repo-fetching-history = 正在取得歷史…
repo-pulling = 正在拉取…
repo-pushing = 正在推送…
repo-pushing-tag = 正在推送標籤…
repo-deleting-remote-tag = 正在刪除遠端標籤…
repo-committing = 正在提交…
repo-checking-out = 正在簽出…
repo-checking-out-remote-branch = 正在簽出遠端分支…
repo-merging = 正在合併…
repo-rebasing = 正在重定基底…
repo-downloading-lfs-object = 正在下載 LFS 物件…
repo-restoring-lfs-working-file = 正在恢復 LFS 工作檔案…
repo-stashing = 正在貯藏…
repo-working = 正在處理…
repo-the-repository-read-stopped-unexpectedly = 儲存庫讀取意外停止。
repo-gitcraft-stopped-receiving-file-change-events = GitCraft 已停止接收系統的檔案更改事件，因此在你重新整理之前，GitCraft 外部所做的更改可能不會顯示：{ $error }
repo-changes-made-outside-gitcraft-wont-show = 在你重新整理之前，GitCraft 外部所做的更改不會顯示：{ $error }
repo-the-repository-is-no-longer-open = 儲存庫已不再開啟。
repo-choose-what-to-do-with-your = 簽出 { $target } 前，請選擇如何處理未提交的更改。
repo-bring-changes-carry-compatible-edits-over =
    { "" }

    帶上更改：帶走相容的修改，已暫存的檔案保持暫存。
repo-checkout-stash-and-commit =
    { "" }

    貯藏：將已暫存、未暫存和未追蹤的工作儲存到一個命名貯藏中。

    先提交：留在目前分支並開啟提交面板。
repo-checkout-discard-details =
    { "" }

    丟棄：確認後清除未提交的更改。
repo-local-changes-block-checkout = 本地更改阻止了簽出
repo-switch-with-uncommitted-changes = 帶著未提交的更改切換？
repo-bring-changes = 帶上更改
repo-stash-and-continue = 貯藏並繼續
repo-stash-and-switch = 貯藏並切換
repo-commit-first = 先提交
repo-discard-and-switch = 丟棄並切換
repo-discard-changes-and-switch = 丟棄更改並切換？
repo-staged-unstaged-and-untracked-changes-will = 簽出 { $target } 前，已暫存、未暫存和未追蹤的更改將被丟棄。GitCraft 會保留一份恢復備份。
repo-pull-integrates-changes-from-your-configured = 拉取會整合你設定的上游中的更改，可能需要你先貯藏本地修改。
repo-the-remote-branch-has-commits-you =
    遠端分支有你沒有的提交。請取得 { $remote } 以檢視最新的引用。{ $pull }

    強制推送會將 { $branch } 傳送到 { $remote }/{ $destination }，替換已審閱的遠端末端。如果遠端再次更改，Git 會拒絕此更新。
repo-push-rejected = 推送被拒絕
repo-fetch-remote = 取得遠端
repo-force-push = 強制推送
repo-no-remote-to-push-to = 沒有可推送的遠端
repo-this-repository-has-no-remote-to = 此儲存庫沒有可推送的遠端。要新增一個嗎？你可以連線現有 URL，或在已連線的託管帳戶上建立儲存庫。
repo-add-remote = 新增遠端
repo-update-push-destination = 更新推送目標
repo-the-remote-or-push-destination-needs = 遠端或推送目標需要重新審閱。請取得遠端，檢查目標及其最新提交，然後重新推送以審閱新狀態。如果本地修改阻礙了整合，「拉取」可以引導你臨時貯藏它們。
repo-fetch-remotes = 取得遠端
repo-remote-rejected-the-push = 遠端拒絕了推送
repo-review-the-servers-reason-and-use =
    請檢視伺服器給出的原因，改用允許的目標，或滿足所述要求後再重試。

    { $details }
repo-open-terminal = 開啟終端機
repo-local-changes-block-the-pull = 本地更改阻止了拉取
repo-stash-and-pull = 貯藏並拉取
repo-ssh-found-a-different-key-than = SSH 發現的金鑰與此主機已儲存的金鑰不同。請讓伺服器管理員確認新的指紋。驗證後，更新 SSH known_hosts 檔案中該主機的項目，然後重試 Git 命令。
repo-ssh-could-not-verify-the-servers = SSH 無法驗證伺服器的身份。請向主機或伺服器管理員核對預期的指紋。在終端機中重試 Git 命令，僅當顯示的指紋一致時才接受金鑰。
repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH 報告的指紋：{ $fingerprint }
repo-ssh-host-key-changed = SSH 主機金鑰已更改
repo-ssh-host-key-needs-verification = SSH 主機金鑰需要驗證
repo-working-in-repositories = 正在 { $count } 個儲存庫中處理…
repo-removed-orig-backup-files = 已移除 { $count } 個 .orig 備份檔案
repo-squash-merge-into = 將 { $branch } 壓縮合併到 { $into }

repo-all = 全部
repo-changes = 更改
repo-behind = 落後
repo-missing = 缺失
repo-workspace = 工作區
repo-add-from-hosting-services = 從託管服務新增
repo-close = 關閉
repo-search-repositories = 搜尋儲存庫
repo-clone-with = 複製方式
repo-for-newly-added-repositories = 用於新新增的儲存庫
repo-no-hosting-account-is-connected-connect = 未連線託管帳戶。請在「{ core-hosting-settings }」中連線 GitHub、GitLab、Bitbucket 或 Azure DevOps 以列出其儲存庫。
repo-loading-repositories = 正在載入儲存庫…
repo-no-repositories = 沒有儲存庫。
repo-private = 私有
repo-add-count-repositories = 新增 { $count } 個儲存庫
repo-clone-after-adding = 新增後複製
repo-open-integrations = 開啟整合
repo-select-at-least-one-repository = 請至少選擇一個儲存庫
repo-added-repositories-to-workspace = 已將 { $count } 個儲存庫新增到工作區
repo-repositories-already-in-the-workspace = { $count } 個儲存庫已在工作區中
repo-choose-where-to-clone-the-new = 選擇新儲存庫的複製位置
repo-this-workspace-no-longer-exists = 此工作區已不存在。
repo-change-workspace-colour = 更改工作區顏色
repo-workspace-colour = 工作區顏色
repo-colour = 顏色 { $number }
repo-export = 匯出
repo-save-this-workspace-as-a-file = 將此工作區儲存為檔案，以便分享或備份
repo-add-a-folder-a-remote-url = 新增資料夾、遠端 URL 或託管儲存庫
repo-add-repositories = 新增儲存庫
# Beside the repository count of a workspace. $status is conflicts, changes, behind or missing.
repo-workspace-status-count =
    { $status ->
        [conflicts] { $count } 個衝突
        [changes] { $count } 個有更改
        [behind] { $count } 個落後
       *[missing] { $count } 個缺失
    }
repo-read-branch-and-working-copy-status = 重新讀取分支和工作副本狀態
repo-refresh = 重新整理
repo-fetch-every-cloned-repository = 取得每個已複製的儲存庫
repo-pull-all = 全部拉取
repo-pull-every-cloned-repository = 拉取每個已複製的儲存庫
repo-open-all = 全部開啟
repo-open-every-cloned-repository-in-tabs = 在分頁中開啟每個已複製的儲存庫
repo-clone-missing = 複製缺失的儲存庫
repo-clone-the-missing-repositories-that-have = 複製缺失且已儲存遠端的儲存庫
repo-this-workspace-has-no-repositories-yet = 此工作區還沒有儲存庫。請新增資料夾或遠端 URL。
repo-no-repositories-to-show = 沒有可顯示的儲存庫。
repo-no-repositories-match-this-search-or = 沒有與此搜尋或篩選條件符合的儲存庫。
repo-choose-where-to-clone-the-missing = 選擇缺失儲存庫的複製位置
repo-removed-the-repository-from-the-workspace = 已從工作區移除該儲存庫
repo-choose-where-to-clone-the-repository = 選擇儲存庫的複製位置
repo-choose-the-repository-folder = 選擇儲存庫資料夾
repo-export-workspace = 匯出工作區
repo-gitcraft-workspace = GitCraft 工作區
repo-could-not-write-the-workspace = 無法寫入工作區：{ $error }
repo-exported-the-workspace-to = 已將工作區匯出到 { $file }
repo-choose-a-gitcraft-workspace-file = 選擇 GitCraft 工作區檔案
repo-imported-repositories-into = 已將 { $count } 個儲存庫匯入到 { $name }
repo-remote-url = 遠端 URL
repo-local-folder = 本地資料夾
repo-add-a-local-folder-a-remote = 新增本地資料夾、稍後複製的遠端 URL，或已在 GitCraft 中開啟的儲存庫。
repo-browse-hosted-repositories = 瀏覽託管儲存庫…
repo-add = 新增
repo-enter-a-repository-url-or-path = 請輸入儲存庫 URL 或路徑，不要帶命令選項
repo-is-not-a-git-repository = { $folder } 不是 Git 儲存庫
repo-choose-a-folder-enter-a-remote = 請選擇資料夾、輸入遠端或選擇儲存庫
repo-choose-a-repository-to-add = 選擇要新增的儲存庫
repo-no-missing-repository-has-a-saved = 沒有缺失的儲存庫儲存了遠端。請使用「定位…」關聯現有資料夾。
repo-every-repository-in-this-workspace-is = 此工作區中的所有儲存庫都已在本機上
repo-cloning-repositories = 正在複製 { $count } 個儲存庫…
repo-cloned-but-workspace-changed = 已複製 { $count }/{ $total } 個儲存庫，但期間工作區已更改。複製位置：{ $locations }
repo-cloned-of-total = 已複製 { $count }/{ $total } 個儲存庫
repo-cloned-of-total-with-errors = 已複製 { $count }/{ $total } 個儲存庫。{ $errors }
repo-has-a-different-origin = { $folder } 的 origin 不同（{ $remote }）
repo-linked = 已關聯 { $name }
repo-not-cloned = 未複製
repo-folder-not-found = 找不到資料夾
repo-checking = 正在檢查…
repo-double-click-to-open =
    { $remote }
    { $path }
    雙擊開啟
repo-double-click-to-open-2 =
    { $subtitle }
    雙擊開啟
repo-open-repository = 開啟儲存庫
repo-fetch-repository = 取得儲存庫
repo-pull-repository = 拉取儲存庫
repo-open-in-file-manager = 在檔案管理器中開啟
repo-remove-from-workspace = 從工作區移除
repo-clone-this-repository = 複製此儲存庫
repo-clone = 複製
repo-use-a-folder-that-already-has = 使用已包含此儲存庫的資料夾
repo-locate = 定位…
repo-unavailable = 不可用
repo-conflicts = 衝突
repo-clean = 乾淨
repo-undo-pick = 復原衝突解決操作
repo-redo-pick = 重做衝突解決操作
repo-next-unpicked = 下一個未解決的區塊
repo-search-output = 在輸出中尋找
repo-confirm-output-link = 在瀏覽器中開啟衝突輸出中的此連結嗎？
