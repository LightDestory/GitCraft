# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.

graph-filter-branches-and-tags = 篩選分支和標籤
graph-no-matching-branches-or-tags = 沒有符合的分支或標籤。
graph-check-out = 簽出
graph-check-out-detached = 以分離頭指標簽出
graph-check-out-2 = 簽出 { $name }
graph-preset-name = 預設名稱
graph-save-graph-preset = 儲存圖表預設
graph-save-preset = 儲存預設
graph-a-graph-preset-already-uses-that = 已有圖表預設使用該名稱。
graph-the-checked-out-commit-is-outside = 已簽出的提交不在已載入的歷史中。
graph-go-to-checked-out-commit = 轉到已簽出的提交
# Read by screen readers for the column resize handles; the names match the column titles.
graph-column-width =
    { $column ->
        [refs] 分支 / 標籤欄寬
        [graph] 圖表欄寬
        [message] 提交描述欄寬
        [author] 作者欄寬
        [date] 提交日期 / 時間欄寬
        [sha] SHA 欄寬
       *[changes] 更改欄寬
    }
graph-drag-or-use-the-left-and = 拖曳或使用左右方向鍵調整大小。雙擊或按 Delete 鍵可重設。
# A column heading above the commit graph, in capitals where the language has them.
graph-column-branch-tag = 分支 / 標籤
graph-go-to-the-pinned-branch = 轉到固定的分支
# A column heading above the commit graph.
graph-column-commit-message = 提交說明
graph-column-settings = 欄設定
graph-columns = 欄
graph-author = 作者
graph-branch-tag = 分支 / 標籤
graph-changes = 更改
graph-commit-date-time = 提交日期 / 時間
graph-commit-description = 提交描述
graph-graph = 圖表
graph-sha = SHA
graph-reset-column-widths = 重設欄寬
graph-reset-columns-to-default-layout = 將欄重設為預設版面配置
graph-reset-columns-to-compact-layout = 將欄重設為精簡版面配置
graph-customize-this-repository = 自訂此儲存庫
graph-smart-branch-visibility-2 = 智慧分支可見性
graph-save-current-layout = 儲存目前版面配置…
graph-use-profile-defaults = 使用個人資料預設設定
graph-repository-graph-presets = 儲存庫圖表預設
graph-lazy-load-commits = 在圖表中延遲載入提交
graph-show-commit-description-in-graph = 在圖表中顯示提交描述
graph-hidden-branches-tags = 隱藏的分支 / 標籤
graph-show = 顯示 { $name }
graph-show-all = 全部顯示
# A column heading above the commit graph.
graph-column-author = 作者
# A column heading above the commit graph.
graph-column-commit-date-time = 提交日期 / 時間
# A column heading above the commit graph: the commit ID.
graph-column-sha = SHA
# A column heading above the commit graph: lines added and removed.
graph-column-changes = 更改
graph-clear-filters = 清除篩選
graph-edit = 編輯
graph-committer-dates-through-utc = 提交者日期 { $from } 至 { $through }（UTC）
graph-committer-date-from-utc = 提交者日期自 { $from }（UTC）起
graph-committer-date-through-utc = 提交者日期截至 { $through }（UTC）
graph-filtered-history = 篩選後的歷史
graph-filtered-history-2 = 篩選後的歷史 · { $detail }
graph-soloing-branches = 僅顯示 { $count } 個分支：{ $names }
graph-stop-soloing = 停止僅顯示
graph-first-bad-commit = 第一個有問題的提交 { $sha }
graph-bisect-in-progress-marked-testing = 二分搜尋進行中 · 已標記 { $count } 個 · 正在測試 { $sha }
graph-reset-bisect = 重設二分搜尋
graph-no-commits-yet-make-the-first = 還沒有提交——在右側建立第一個提交。
# Placeholder in the summary box of the uncommitted changes row. WIP means work in progress.
graph-wip-hint = // 進行中
graph-could-not-load-history-retry = 無法載入歷史。重試
graph-load-more-commits = 載入更多提交
graph-loading-more-commits = 正在載入更多提交…
graph-browse-branches-and-tags-on-this = 瀏覽此提交上的分支和標籤
graph-search-branches-and-tags-on-this = 搜尋此提交上的分支和標籤
graph-remote-branch = 遠端分支：{ $name }
graph-worktree-uncommitted-changes = 位於 { $path } 的工作樹中有 { $count } 處未提交的更改。點選開啟。
# How many files a commit changes, beside it in the graph.
graph-file-count = { $count } 個檔案
graph-search-commits-by-message-author-or = 按說明、作者或 SHA 搜尋提交
graph-previous-shift-enter = 上一個（Shift+Enter）
graph-next-enter = 下一個（Enter）
graph-close-esc = 關閉（Esc）
graph-history-filters = 歷史篩選
# How many commits match the search in the graph. $scope is loaded while older history can still be searched, otherwise all.
graph-search-match-count =
    { $scope ->
        [loaded] 已載入的 { $count } 個符合項
       *[all] { $count } 個符合項
    }
# The selected search result and how many commits match. $scope is loaded or all, as above.
graph-search-match-position =
    { $scope ->
        [loaded] 第 { $position } 個，共 { $count } 個已載入的符合項
       *[all] 第 { $position } 個，共 { $count } 個符合項
    }
graph-searching-older-commits = 正在搜尋更早的提交…
graph-search-older-commits = 搜尋更早的提交
graph-could-not-load-older-commits = 無法載入更早的提交
graph-pull-request =
    { "" }
    拉取請求 #{ $number }
graph-tag = 標籤
graph-remote-branch-2 = 遠端分支
graph-current-branch = 目前分支
graph-local-branch = 本地分支
graph-upstream-is-missing-locally-fetch-with = 本地缺少上游 { $upstream }。請使用修剪選項取得，或設定新的上游。
graph-no-upstream-branch-configured = 未設定上游分支。
graph-up-to-date-with-upstream = 與 { $upstream } 的本地引用一致。
graph-ahead-of-upstream = 領先 { $upstream } 的本地引用 { $count } 個提交。
graph-behind-upstream = 落後 { $upstream } 的本地引用 { $count } 個提交。
graph-ahead-and-behind-upstream = 領先 { $upstream } 的本地引用 { $ahead } 個提交，落後 { $behind } 個提交。
graph-merging-into = 正在將 { $incoming } 合併到 { $current }
graph-rebasing-onto = 正在將 { $incoming } 重定基底到 { $current }
graph-merge-in-progress = 合併進行中
graph-rebase-in-progress = 重定基底進行中
# $state is the Git operation: cherry-picking, reverting or applying-mailbox (git am).
graph-operation-in-progress =
    { $state ->
        [cherry-picking] 揀選進行中
        [reverting] 還原進行中
        [applying-mailbox] 補丁匯入進行中
       *[other] Git 操作進行中
    }
# $status is one of the in-progress messages above.
graph-with-merge-conflicts = { $status } — 檢測到合併衝突
graph-abort-merge = 中止合併
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-abort-operation =
    { $operation ->
        [cherry-pick] 中止揀選
        [revert] 中止還原
        [am] 中止補丁匯入
       *[other] 中止重定基底
    }
# $operation is the Git command: cherry-pick, revert, am (patch import) or rebase.
graph-continue-operation =
    { $operation ->
        [cherry-pick] 繼續揀選
        [revert] 繼續還原
        [am] 繼續補丁匯入
       *[other] 繼續重定基底
    }
graph-recovery = 恢復
graph-skip-commit = 跳過提交
graph-git-could-not-verify-the-merge = Git 無法驗證此合併。請重新整理儲存庫後重試。
graph-git-could-not-verify-the-operation = Git 無法驗證此操作。請重新整理儲存庫後重試。
graph-git-will-try-to-restore-the = Git 將嘗試把索引和工作樹恢復到合併之前的狀態。完成後請檢視工作區更改，尤其是合併開始時已有本地修改的情況。
graph-git-will-return-the-branch-to = Git 將把分支恢復到重定基底之前的末端。重定基底期間所做的修改可能會丟失。完成後請檢視工作區更改，確認是否有重新套用的自動貯藏。
graph-git-will-stop-this-operation-and = Git 將停止此操作，並嘗試恢復到開始時的狀態。操作期間解決的衝突可能會丟失。
graph-the-git-operation-changed-review-the = Git 操作已變化。中止前請先檢視目前狀態。
