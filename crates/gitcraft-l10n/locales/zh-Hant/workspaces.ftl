# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.

workspaces-failed = 失敗
workspaces-succeeded = 成功
workspaces-scan-for-repositories = 掃描儲存庫
workspaces-checked-folders = 已檢查 { $count } 個資料夾
workspaces-close = 關閉
# After scanning a folder for repositories.
workspaces-repositories-found = 找到 { $count } 個儲存庫
# After scanning: linked worktrees are shown with their main repository.
workspaces-linked-worktrees-grouped = 已歸組 { $count } 個關聯工作樹
workspaces-folders-could-not-be-read = { $count } 個資料夾無法讀取
workspaces-filter-discovered-repositories = 篩選發現的儲存庫
workspaces-select-visible = 選擇可見項
workspaces-clear-visible = 清除可見項
# How many repositories are selected.
workspaces-selected-count = 已選擇 { $count } 個
workspaces-no-git-working-directories-found = 未找到 Git 工作目錄。
workspaces-no-repositories-match-the-filter = 沒有與篩選條件符合的儲存庫。
workspaces-already-in-favorites = 已在收藏夾中
workspaces-review-discovered-repositories = 審閱發現的儲存庫
workspaces-add-to-favorites = 新增到收藏夾
workspaces-added-to-favorites = 已將 { $count } 個儲存庫新增到收藏夾
workspaces-remote-branches-will-be-deleted = 警告：將刪除 { $count } 個遠端分支。此操作無法復原。
workspaces-older-than-days = 早於（天）：
workspaces-merge-status = 合併狀態：
workspaces-any = 任意
workspaces-merged = 已合併
workspaces-not-merged = 未合併
workspaces-remote-status = 遠端狀態：
workspaces-has-upstream = 有上游
workspaces-doesnt-have-upstream = 沒有上游
workspaces-upstream-gone = 上游已不存在
workspaces-compare-patches-against-the-default-branch = 將補丁與預設分支比較。等效的補丁可能對應不同的提交。
workspaces-include-squash-and-rebase-merged-changes = 包括以壓縮或重定基底方式合併的更改
workspaces-enter-the-age-in-whole-days = 請輸入整數天數。
workspaces-eligible-branches-shown = { $shown }/{ $total } 個符合條件的分支
workspaces-select-all-branches = 選擇所有分支
# A link that shows or hides the repositories left out of a review. $action is show or hide.
workspaces-show-excluded =
    { $action ->
        [hide] 隱藏已排除的項（{ $count }）
       *[show] 顯示已排除的項（{ $count }）
    }
workspaces-default-branch = 預設分支
workspaces-checked-out-at = 已在 { $worktree } 簽出
workspaces-loading = 正在載入…
workspaces-no-branches-match-the-current-filters = 沒有與目前篩選條件符合的分支
workspaces-equivalent-patch = 等效補丁
workspaces-not-merged-2 = 未合併
# A branch whose upstream branch was deleted on the remote.
workspaces-upstream-branch-gone = { $upstream }（已不存在）
workspaces-none = 無
workspaces-upstream = 上游
# A check box beside a branch to delete. When checked, its remote branch is deleted too.
workspaces-delete-remote-option = 遠端
workspaces-also-delete-remote-branch = 同時刪除遠端分支 { $upstream }
workspaces-delete-branches = 刪除 { $count } 個分支
workspaces-clean-up-local-branches = 清理本地分支
workspaces-sparse-checkout = 稀疏簽出
workspaces-turn-on = 開啟
workspaces-update = 更新
workspaces-turn-off = 關閉
workspaces-only-files-matching-these-patterns-stay = 只有符合這些模式的檔案會保留在工作目錄中（每行一個，.gitignore 格式）。其他檔案仍在儲存庫中。
workspaces-favorites = 收藏夾
workspaces-open = 已開啟
workspaces-recent = 最近
workspaces-search-repositories = 搜尋儲存庫
workspaces-scan-folder = 掃描資料夾
workspaces-choose-a-folder-to-scan-for = 選擇要掃描 Git 儲存庫的資料夾
workspaces-read-the-working-copy-and-branch = 重新讀取工作副本和分支狀態
workspaces-refresh-status = 重新整理狀態
workspaces-fetch-all = 全部取得
workspaces-fetch-all-repositories = 取得所有儲存庫
workspaces-pull-all = 全部拉取
workspaces-pull-all-repositories = 拉取所有儲存庫
workspaces-location = 位置
workspaces-repository = 儲存庫
workspaces-resize-column = 調整「{ $title }」欄寬
workspaces-branch = 分支
workspaces-remove-all = 全部移除
# A link that fetches the { $count } repositories listed in the group.
workspaces-fetch = 取得 { $count } 個
workspaces-open-repositories = 開啟 { $count } 個儲存庫
workspaces-no-results-found = 未找到結果
workspaces-none-yet = 暫無
workspaces-git-operation-running = Git 操作正在執行
workspaces-add-repository-to-favorites = 將儲存庫新增到收藏夾
workspaces-remove-repository-from-favorites = 從收藏夾移除儲存庫
workspaces-worktree-of = { $repository } 的工作樹
workspaces-fetch-repository = 取得儲存庫
workspaces-open-in-file-manager = 在檔案管理器中開啟
workspaces-pull-repository = 拉取儲存庫
workspaces-remove-repository = 移除儲存庫
workspaces-checked = 檢查於 { $age }
workspaces-checking = 正在檢查…
workspaces-the-repository-is-unavailable = 儲存庫不可用。
workspaces-conflicts = 衝突
workspaces-clean = 乾淨
# How many uncommitted changes a repository has.
workspaces-change-count = { $count } 處更改
workspaces-repository-management = 儲存庫管理
workspaces-no-repositories-to-fetch = 沒有可取得的儲存庫
workspaces-no-repositories-to-pull = 沒有可拉取的儲存庫
workspaces-wait-for-the-repositories-being-pulled = 請等待正在拉取或取得的儲存庫完成
workspaces-wait-for-the-current-repository-operation = 請等待目前儲存庫操作完成後，再取得或拉取所選儲存庫
# While pulling or fetching every repository in a workspace. $action is pull or fetch.
workspaces-bulk-progress =
    { $action ->
        [pull] 正在拉取儲存庫（已完成 { $done }/{ $total }）…
       *[fetch] 正在取得儲存庫（已完成 { $done }/{ $total }）…
    }
workspaces-skipped-the-folder-no-longer-contains = 已跳過 { $path }。該資料夾中已不再包含工作區儲存庫。
# After pulling or fetching every repository in a workspace. $action is pull or fetch; $failed is how many failed.
workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull] 已拉取 { $done }/{ $total } 個儲存庫
               *[fetch] 已取得 { $done }/{ $total } 個儲存庫
            }
       *[other]
            { $action ->
                [pull] 已拉取 { $done }/{ $total } 個儲存庫；{ $failed } 個失敗
               *[fetch] 已取得 { $done }/{ $total } 個儲存庫；{ $failed } 個失敗
            }
    }
workspaces-all-repositories = 所有儲存庫
workspaces-all-operations = 所有操作
workspaces-any-result = 任意結果
workspaces-copy-summary = 複製摘要
workspaces-copy-the-time-operation-and-result = 複製每個符合項目的時間、操作和結果。不包括命令、輸出和儲存庫路徑。
# How many log entries the filter shows.
workspaces-entries-shown = { $shown }/{ $count } 個項目
workspaces-no-activity-matches-these-filters = 沒有與這些篩選條件符合的活動。
workspaces-no-git-activity-yet = 還沒有 Git 活動。
workspaces-command-duration = 命令耗時
workspaces-command-took-at-least-2-seconds = 命令耗時至少 2 秒
workspaces-open-conflict = 開啟衝突
workspaces-review-stash = 審閱貯藏
workspaces-activity-log = 活動記錄
workspaces-plan-main-window = 主視窗和日常 Git 操作
workspaces-stage-1 = 階段 1
workspaces-tabs-toolbar-panels-commit-graph-stage = 分頁、工具列、面板、提交圖表 · 暫存、提交、修補、丟棄 · 分支、標籤、貯藏 · 取得、拉取、推送 · 復原 / 重做、搜尋、活動記錄
workspaces-plan-deeper-graph-and-diffs = 更深入的圖表和差異
workspaces-hunk-inline-split-diffs-line-staging = 程式碼區塊 / 內嵌 / 分欄差異、按行暫存、編輯和儲存 · 檔案歷史和追溯 · 更多圖表欄、僅顯示 / 隱藏分支 · 比較提交、載入更多歷史、影像差異
workspaces-stage-2 = 階段 2
workspaces-interactive-rebase-merge-conflict-tool-reword = 互動式重定基底 · 合併衝突工具 · 改寫說明、壓縮、丟棄
workspaces-rewriting-history-and-conflicts = 改寫歷史和衝突
workspaces-stage-3 = 階段 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = 遠端、工作樹、子模組 · Gitflow、LFS · 憑證管理器、SSH、GPG · 帶進度的任務佇列
workspaces-repository-management-and-accounts = 儲存庫管理和帳戶
workspaces-stage-4 = 階段 4
workspaces-command-palette-built-in-terminal-workspaces = 命令面板 · 內建終端機 · 工作區、個人資料、偏好設定 · 主題
workspaces-productivity = 效率
workspaces-stage-5 = 階段 5
workspaces-online-services-ai-and-shipping = 線上服務、AI 和發布
workspaces-pull-requests-issues-launchpad-cloud-patches = 拉取請求、議題、Launchpad · 雲端補丁、團隊 · AI 助手、代理檢視 · 安裝程式和更新
workspaces-stage-6 = 階段 6
workspaces-gitcraft-feature-plan = GitCraft 功能計畫
workspaces-plan-done = 已完成
workspaces-plan-in-progress = 進行中
workspaces-plan-planned = 已規劃

# A small heading above a workspace's name.
workspaces-workspace-heading = 工作區
# How many repositories the filter shows.
workspaces-repositories-shown = 顯示 { $shown }/{ $total } 個

workspaces-workspaces = 工作區
workspaces-workspace = 工作區
workspaces-deleted-the-workspace = 已刪除工作區
# A small heading above the Workspaces title.
workspaces-workspaces-heading = 工作區
workspaces-new-workspace = 新建工作區
workspaces-import = 匯入
workspaces-editor-workspace-file = 編輯器工作區檔案…
workspaces-gitcraft-workspace-file = GitCraft 工作區檔案…
workspaces-all-workspaces = ← 所有工作區
workspaces-choose-a-code-workspace-file = 選擇 .code-workspace 檔案
workspaces-editor-workspace = 編輯器工作區
workspaces-created-the-workspace = 已建立工作區 { $name }
workspaces-search-workspaces = 搜尋工作區
workspaces-no-workspaces-yet-create-one-to = 還沒有工作區。建立一個來歸組儲存庫。
workspaces-no-workspaces-match-this-search = 沒有與此搜尋符合的工作區。
# How many repositories a workspace has.
workspaces-repository-count = { $count } 個儲存庫
# How many repositories a workspace has, and how many of their folders are missing.
workspaces-repository-count-missing = { $count } 個儲存庫 · { $missing } 個缺失
workspaces-delete-workspace = 刪除工作區
workspaces-export-workspace = 匯出工作區
workspaces-edit-workspace = 編輯工作區
workspaces-edit-the-workspace-name-and = 變更工作區的名稱和顏色
workspaces-save-changes = 儲存變更
workspaces-concurrent-edit = 另一個視窗中的個人資料或工作區清單已變更。請檢查目前的工作區後再試一次。
workspaces-updated-the-workspace = 已更新工作區 { $name }
workspaces-this-workspace = 此工作區
workspaces-delete-the-workspace = 刪除工作區 { $name }？
workspaces-its-repositories-stay-on-disk-only = 其中的儲存庫仍保留在磁碟上。只會移除工作區。
workspaces-cancel = 取消
workspaces-select-a-workspace-to-see-its = 選擇工作區以檢視其儲存庫和操作。
workspaces-workspace-name = 工作區名稱
workspaces-open-or-clone-some-repositories-first = 請先開啟或複製一些儲存庫，或從工作區面板中新增。
workspaces-repositories = 儲存庫
workspaces-clear = 清除
workspaces-select-all = 全選
workspaces-create-workspace = 建立工作區
