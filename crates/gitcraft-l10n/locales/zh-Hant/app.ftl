# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.
#
# Glossary. Keep these terms the same in every file.
#   repository 儲存庫 · branch 分支 · tag 標籤 · remote 遠端 · upstream 上游
#   commit (noun and verb) 提交 · commit message 提交說明 · amend 修補
#   stage 暫存 · unstage 取消暫存 · staged 已暫存 · unstaged 未暫存 · untracked 未追蹤
#   stash (noun and verb) 貯藏 · pop a stash 彈出貯藏
#   fetch 取得 · pull 拉取 · push 推送 · force push 強制推送
#   merge 合併 · rebase 重定基底 · cherry-pick 揀選 · revert 還原 · reset 重設 · squash 壓縮
#   fast-forward 快轉 · detached HEAD 分離頭指標 · check out 簽出 / 切換到
#   clone 複製 · fork 復刻 · worktree 工作樹 · working folder 工作目錄
#   diff 差異 · hunk 程式碼區塊 · blame 追溯 · conflict 衝突 · resolve 解決
#   submodule 子模組 · hook 掛鉤 · bisect 二分搜尋 · sparse checkout 稀疏簽出
#   pull request 拉取請求 (GitLab: 合併請求) · issue 議題 · workspace 工作區
#   profile 個人資料 · Preferences 偏好設定 · Integrations 整合
#   Taiwan usage: column 欄 · row 列 · apply 套用 · application 應用程式 · token 權杖 · generate 產生 · quotes 「」
#   Kept as written: Git, Gitflow, LFS, SSH, GPG, HEAD, SHA, Launchpad, product names.
# Use full-width punctuation in Chinese sentences, and a space between Chinese and Latin text or numbers.

app-connect-github-gitlab-bitbucket-and-more = 連線 GitHub、GitLab、Bitbucket 等
app-open-the-launchpad = 開啟 Launchpad
app-ready = 就緒
app-waiting-for-ai = 正在等待 AI…
app-stop-ai = 停止 AI
app-cancel = 取消
app-stop-this-job = 停止此任務
app-report-a-problem-or-ask-for = 報告問題或尋求幫助
app-support = 支援
app-zoom = 縮放
app-reset-zoom = 重設縮放
app-whats-new-release-notes = 新功能（發行說明）
app-feature-plan = 功能計畫
app-keyboard-shortcuts = 鍵盤快速鍵
app-activity-log = 活動記錄
app-install-gitcraft-and-restart = 安裝 GitCraft { $version } 並重新啟動
app-update-to-version = 更新至 v{ $version }
app-checking-update = 正在檢查更新…
app-update-retry-when-idle = GitCraft 忙碌中。請在目前的操作完成後再次按一下更新按鈕。
app-update-unconfirmed = 無法確認最新版本。請在重新啟動前重試。
app-downloading-update = 正在下載更新…
app-downloading-update-2 = 正在下載更新 { $percent }%
app-installing-gitcraft-update = 正在安裝 GitCraft 更新…
app-wait-for-the-update-to-finish = 請等待更新完成後再開始其他操作。
app-repositories = 儲存庫
app-open = 開啟
app-drop-a-folder-or-file-to-open-its-repository = 拖入資料夾或檔案以開啟其 Git 儲存庫
app-drop-a-folder-or-file-to-add-to-the-workspace = 拖入資料夾或檔案以將其 Git 儲存庫新增到工作區
app-clone = 複製
app-create = 建立
app-search-repositories = 搜尋儲存庫
app-favorites = 收藏
app-recent = 最近
app-repository-management = 儲存庫管理
app-no-recent-repositories-yet = 還沒有最近開啟的儲存庫。
app-no-repositories-match = 沒有與「{ $filter }」符合的儲存庫。
app-preparing-the-sample-project = 正在準備範例專案…
app-try-the-sample-project = 試用範例專案
app-connect-more-integrations = 連線更多整合
app-connect-a-hosting-or-issue-tracking = 連線程式碼託管或議題追蹤帳戶，即可在左側面板和 Launchpad 中檢視其拉取請求和議題。
app-connect-integrations = 連線整合
app-resources = 資源
app-preparing = 正在準備…
app-intro-tutorials = 入門教程
app-release-notes = 發行說明
app-documentation = 文件
app-keyboard-shortcuts-2 = 鍵盤快速鍵
app-feature-plan-2 = 功能計畫
app-about-gitcraft = 關於 GitCraft
app-preparing-a-sample-repository = 正在準備範例儲存庫…
app-guided-sample-workflows = 引導式範例流程
app-practice-in-a-disposable-local-repository = 在一個有自己檔案和歷史的一次性本地儲存庫中練習。每個流程都從一個全新的範例開始。
app-close = 關閉
app-resume-last-sample = 繼續上一個範例
app-resolve-a-conflict = 解決衝突
app-recover-a-stash = 恢復貯藏
app-review-a-commit = 審閱提交
app-review-the-merge-sample = 審閱合併範例
app-the-sample-has-no-active-merge = 範例中沒有進行中的合併。請在圖中檢視結果，或從「幫助」開始一個新的衝突。
app-resolve-a-merge-conflict = 解決合併衝突
app-the-sample-is-paused-in-a =
    範例停在一次合併中。請在衝突檔案列表中開啟 settings.txt。

    選擇要保留的更改，或直接編輯結果。解決該檔案後，在提交面板中選擇「提交併合併」。
app-recover-changes-from-a-stash = 從貯藏中恢復更改
app-expand-stashes-and-select-draft-release =
    展開「貯藏」並選擇「Draft release note edits」檢視儲存的更改。開啟它的選單並選擇「彈出貯藏」。

    目前分支修改了同一行。請從衝突檔案列表中解決 notes.txt。刪除儲存的貯藏前，請確認恢復的更改都在。
app-select-document-the-release-checks-in =
    在圖中選擇「Document the release checks」。從已更改檔案列表中開啟 guide.md 檢視差異。

    開啟「包含未更改的檔案」並開啟 checklist.md，閱讀此提交中記錄的版本。
app-start-practicing = 開始練習
app-close-sample-tab = 關閉範例分頁
app-dismiss-notification = 關閉通知
app-copy-error-message = 複製錯誤資訊
app-minimize = 最小化
app-restore = 還原
app-maximize = 最大化
app-save-or-discard-the-changes-to = 請先儲存或放棄對 { $file } 的更改。
app-wait-for-the-file-to-finish = 請等待檔案儲存完成。
app-save-changes-before-closing = 關閉前儲存更改？
app-save-changes-before-leaving = 離開前儲存更改？
app-your-changes-are-lost-if-you =
    { $files }

    如果不儲存，你的更改將會丟失。
app-save-is-unavailable-while-gitcraft-installs =
    { $files }

    GitCraft 正在安裝更新，此時無法儲存。請放棄這些變更，或取消並在安裝完成後重試。
app-discard = 放棄
app-save = 儲存
# How long ago something happened, as short as possible: in file history, blame, agents and pull requests. $unit is year, month, week, day, hour, minute or second.
app-age-short =
    { $unit ->
        [year] { $count }年
        [month] { $count }個月
        [week] { $count }周
        [day] { $count }天
        [hour] { $count }小時
        [minute] { $count }分
       *[second] { $count }秒
    }
app-check-for-updates-checked-just-now = 檢查更新 · 剛剛檢查過
app-check-for-updates-checked-minutes-ago = 檢查更新 · { $minutes } 分鐘前檢查過
app-check-for-updates = 檢查更新
app-new-tab = 新建分頁
app-close-tab = 關閉分頁
app-reopen-closed-tab = 重新開啟關閉的分頁
app-clone-repo = 複製儲存庫...
app-init-repo = 初始化儲存庫...
app-open-repo = 開啟儲存庫...
app-open-repo-in-new-window = 在新視窗中開啟儲存庫…
app-open-repo-management = 開啟儲存庫管理
app-manage-workspaces = 管理工作區…
app-open-repo-in = 在 { $editor } 中開啟儲存庫
app-open-external-terminal = 開啟外部終端機
app-open-in-file-manager = 在檔案管理器中開啟
app-file-history-blame = 檔案歷史 / 追溯...
app-preferences = 偏好設定...
app-sign-out = 登出
app-exit = 結束
app-quit = 結束
app-redo = 重做
app-undo = 復原
app-show-left-panel = 顯示左側面板
app-show-commit-details-panel = 顯示提交詳情面板
app-commit-details-below-graph = 在圖下方顯示提交詳情
app-show-toolbar-labels = 顯示工具列標籤
app-show-menus-in-title-bar = 在標題列中顯示選單
app-show-terminal-panel = 顯示終端機面板
app-increase-zoom = 放大
app-decrease-zoom = 縮小
app-reset-zoom-2 = 重設縮放
app-toggle-full-screen = 切換全屏
app-activity-log-2 = 活動記錄
app-command-palette = 命令面板
app-guided-sample-workflows-2 = 引導式範例流程
app-copy-diagnostics = 複製診斷資訊
app-view-activity-logs = 檢視活動記錄
app-view-release-notes = 檢視發行說明
app-join-discord = 加入 Discord
app-file = 檔案
app-edit = 編輯
app-view = 檢視
app-help = 幫助
app-diagnostics-copied = 已複製診斷資訊
app-version-stage-6 = 版本 { $version } · 第 6 階段
app-a-graphical-git-client-built-with = 一個用 Rust 構建的圖形化 Git 客戶端。每個操作都執行真正的 Git 命令列。
app-could-not-save-preferences = 無法儲存偏好設定：{ $error }
app-rebased = 已重定基底 { $branch }
app-rebased-detached-head = 已重定基底分離頭指標
app-dismiss-rebase-result = 關閉重定基底結果
app-compare = 比較
app-compare-the-tips-before-and-after = 比較重定基底前後的分支頂端
app-history-filters-could-not-be-applied = 無法套用歷史篩選
app-this-repository-could-not-be-opened = 無法開啟此儲存庫
app-clear-history-filters = 清除歷史篩選
app-try-again = 重試
app-locate-folder = 查詢資料夾…
app-locate-the-repository-folder = 查詢儲存庫資料夾
app-loading-repository = 正在載入儲存庫…
app-default-profile = 預設個人資料
app-repositories-start-screen = 儲存庫（開始螢幕）
app-launchpad = Launchpad
app-workspaces = 工作區
app-new-tab-2 = 新建分頁（{ $shortcut }）
app-preferences-2 = 偏好設定
app-notifications = 通知
# The title of a notification about a failed Git operation. $action is the operation, such as "Pushing…".
app-action-in-repository = { $repository } 中的{ $action }
app-notifications-unread = 通知（{ $badge } 條未讀）
app-tabs-list = 分頁列表
app-tabs-list-2 = 分頁列表（{ $shortcut }）
app-close-2 = 關閉 { $title }
# A line in a repository tab's tooltip. $names lists the workspaces the repository belongs to.
app-tab-workspaces = 工作區：{ $names }
app-close-tab-2 = 關閉分頁
app-close-other-tabs = 關閉其他分頁
app-close-tabs-to-the-right = 關閉右側分頁
app-rename-tab = 重新命名分頁
app-move-tab-left = 分頁左移
app-move-tab-right = 分頁右移
app-drag-to-resize-the-tab-escape = 拖曳可調整 { $title } 分頁的寬度。按 Esc 取消。雙擊可適應標題寬度。
app-tab-name = 分頁名稱
app-rename = 重新命名
app-open-tabs = 開啟的分頁
app-closed-recently = 最近關閉
# The heading of the profile menu in the tab bar.
app-profiles-heading = 個人資料
app-manage-profiles = 管理個人資料...
app-accounts = 帳戶...
app-follow-system = 跟隨系統
app-dark = 深色
app-light = 淺色
app-dark-high-contrast = 深色（高對比度）
app-light-high-contrast = 淺色（高對比度）
app-fetch-all = 全部取得
app-pull-fast-forward-if-possible = 拉取（儘可能快轉）
app-pull-fast-forward-only = 拉取（僅快轉）
app-pull-rebase = 拉取（重定基底）
# A small label above the repository name in the toolbar.
app-toolbar-repository = 儲存庫
app-open-repositories = 開啟的儲存庫
# A small label above the branch name in the toolbar.
app-toolbar-branch = 分支
# In the toolbar in place of the branch name when no branch is checked out. $sha is a short commit SHA.
app-toolbar-detached = { $sha }（分離）
app-filter-branches = 篩選分支
app-checkout-a-local-branch = 簽出本地分支
app-open-worktree = { $name }（開啟工作樹）
app-no-matching-branches = 沒有符合的分支
app-create-branch-b = 建立分支...    { $menu }+B
app-nothing-to-undo = 沒有可復原的操作
app-undo-2 = 復原{ $action }
app-nothing-to-redo = 沒有可重做的操作
app-redo-2 = 重做{ $action }
app-pull = 拉取
app-pull-is-not-available-when-in = 處於分離頭指標狀態時無法拉取
app-fetch = 取得
app-pull-options = 拉取選項
app-select-the-default-pull-fetch-operation = 選擇點選此按鈕時預設執行的拉取或取得操作
app-set-as-default = 設為預設
app-push = 推送
app-push-is-not-available-when-in = 處於分離頭指標狀態時無法推送
app-branch = 分支
app-create-branch-b-2 = 建立分支（{ $menu }+B）
app-stash = 貯藏
app-stash-changes = 貯藏更改
app-stash-options = 貯藏選項
app-stash-with-a-title = 帶標題貯藏
app-stash-and-keep-staged-changes = 貯藏並保留已暫存的更改
app-stash-untracked-files-only = 僅貯藏未追蹤的檔案
app-pop = 彈出
app-pop-the-latest-stash = 彈出最新的貯藏
app-terminal = 終端機
app-toggle-the-terminal-panel-ctrl = 切換終端機面板（Ctrl+`）
app-actions = 操作
app-search = 搜尋
app-search-commits-f = 搜尋提交（{ $menu }+F）
app-fetch-all-remotes-l = 取得所有遠端    { $menu }+L
app-fetch-more-history = 取得更多歷史…
app-add-remote = 新增遠端...
app-repository-maintenance = 儲存庫維護…
app-compare-commit-ranges = 比較提交範圍…
app-recover-commits-from-reflog = 從引用記錄恢復提交…
app-recover-discarded-changes = 恢復已放棄的更改…
app-initialize-edit-gitflow = 初始化 / 編輯 Gitflow...
app-add-submodule = 新增子模組...
app-add-a-new-worktree = 新增新工作樹...
app-clean-up-local-branches = 清理本地分支...
app-sparse-checkout = 稀疏簽出...
app-git-lfs-enable-for-this-repository = Git LFS：為此儲存庫啟用
app-git-lfs-track-a-pattern = Git LFS：追蹤模式...
app-git-lfs-pull-lfs-files = Git LFS：拉取 LFS 檔案
app-git-lfs-review-cache-cleanup = Git LFS：審閱快取清理...
app-save-or-cancel-the-changes-to = 請儲存或取消對此檔案的更改，然後再搜尋提交。
app-an-update-is-ready-restart-gitcraft = 更新已就緒。重新啟動 GitCraft 即可安裝。
app-gitcraft-is-the-newest-version = GitCraft { $version } 已是最新版本。
app-could-not-check-for-updates = 無法檢查更新：{ $error }
app-the-update-could-not-be-downloaded = 無法下載更新：{ $error }
app-could-not-save-preferences-before-restarting = 重新啟動前無法儲存偏好設定：{ $error }
app-the-update-could-not-be-installed = 無法安裝更新：{ $error }
app-isnt-on-a-website-gitcraft-can = { $remote } 不在 GitCraft 可以連結的網站上。
app-on-remote = 遠端上的{ $link }：{ $remote }
app-on-remote-2 = 遠端：{ $remote }
# A month in a date, for the MMMM token of the date formats in Preferences. $month is 1 for January through 12 for December.
app-month-name =
    { $month ->
        [1] 一月
        [2] 二月
        [3] 三月
        [4] 四月
        [5] 五月
        [6] 六月
        [7] 七月
        [8] 八月
        [9] 九月
        [10] 十月
        [11] 十一月
       *[12] 十二月
    }
# A short month in a date, for the MMM token. $month is 1 for January through 12 for December.
app-month-short =
    { $month ->
        [1] 1月
        [2] 2月
        [3] 3月
        [4] 4月
        [5] 5月
        [6] 6月
        [7] 7月
        [8] 8月
        [9] 9月
        [10] 10月
        [11] 11月
       *[12] 12月
    }
# A weekday in a date, for the dddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-name =
    { $day ->
        [1] 星期一
        [2] 星期二
        [3] 星期三
        [4] 星期四
        [5] 星期五
        [6] 星期六
       *[7] 星期日
    }
# A short weekday in a date, for the ddd token. $day is 1 for Monday through 7 for Sunday.
app-weekday-short =
    { $day ->
        [1] 週一
        [2] 週二
        [3] 週三
        [4] 週四
        [5] 週五
        [6] 週六
       *[7] 週日
    }
app-time-hours-ago = { $count } 小時前
app-time-days-ago =
    { $count ->
        [1] 昨天
       *[other] { $count } 天前
    }
app-time-weeks-ago = { $count } 周前
app-time-months-ago = { $count } 個月前
app-time-years-ago = { $count } 年前
app-time-years-or-more-ago = { $count } 年多以前
