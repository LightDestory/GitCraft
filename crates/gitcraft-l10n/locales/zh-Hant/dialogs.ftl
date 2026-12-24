# Traditional Chinese, as written in Taiwan. A message missing here shows in English. See docs/TRANSLATING.md.

dialogs-cancel = 取消
dialogs-close = 關閉
dialogs-the-file-dialog-couldnt-be-shown = 無法顯示檔案對話方塊。{ $reason }
dialogs-is-not-a-git-repository = { $path } 不是 Git 儲存庫
dialogs-open-a-git-repository = 開啟 Git 儲存庫
dialogs-where-to-clone-to = 複製到
# The label of the field for the address of the repository to clone.
dialogs-url = URL
dialogs-folder-name = 資料夾名稱
dialogs-suggested-from-the-repository-url = 根據儲存庫 URL 建議
dialogs-destination = 目標位置
dialogs-initialize-submodules = 初始化子模組
dialogs-shallow-clone = 淺層複製
dialogs-commit-depth = 提交深度
dialogs-limit-history-by = 限制歷史的方式
dialogs-since-date = 起始日期
dialogs-depth = 深度
dialogs-how-many-commits-to-clone-from = 從目標分支複製多少個提交。
dialogs-commits-older-than-this-date-will = 早於此日期的提交不會被複製。
dialogs-branch-to-clone = 要複製的分支
dialogs-default-branch = 預設分支
dialogs-the-default-branch-is-usually-main = 預設分支通常是 main 或 master，但你也可以指定其他分支。
dialogs-any-additional-flags-for-git-clone = git clone 的其他引數，按命令列中的寫法原樣輸入。
dialogs-custom-flags = 自訂引數
dialogs-blobless-clone = 無 blob 複製
dialogs-fetch-file-contents-as-git-needs = 在 Git 需要時再取得檔案內容。
dialogs-sparse-checkout = 稀疏簽出
dialogs-one-path-per-line-only-these = 每行一個路徑。只簽出這些路徑；不填寫時只簽出頂層資料夾中的檔案。
dialogs-paths-to-include = 要包含的路徑
# Placeholder in the box for the paths a sparse checkout includes, one per line. Translate only "e.g.".
dialogs-sparse-paths-example =
    例如
    src/
    docs/
    README.md
dialogs-clone-with-url = 透過 URL 複製
dialogs-clone-a-repo = 複製儲存庫
dialogs-clone-a-repository = 複製儲存庫
dialogs-enter-a-single-folder-name-inside = 請在所選目錄中輸入一個資料夾名稱。
dialogs-enter-a-valid-date-in-yyyy = 請按「YYYY-MM-DD」格式輸入有效日期
dialogs-date-cannot-be-in-the-future = 日期不能晚於今天
dialogs-enter-a-commit-depth-of-at = 請輸入至少為 1 的提交深度。
dialogs-clone-repository = 複製儲存庫
dialogs-cloning = 正在複製…
dialogs-clone-finished = 複製完成
dialogs-ssh-host-key-changed-verify-the =
    SSH 主機金鑰已更改。更新 SSH known_hosts 檔案前，請與伺服器管理員核實新的指紋。
    { "" }
dialogs-ssh-could-not-verify-the-host =
    SSH 無法驗證主機。請在終端機中重試，並在與伺服器管理員核實指紋後再接受其金鑰。
    { "" }
dialogs-select = 選擇...
dialogs-name = 名稱
dialogs-initialize-in = 初始化位置
dialogs-full-path = 完整路徑
dialogs-default-branch-name = 預設分支名稱
dialogs-gitignore-template-optional = .gitignore 範本（可選）
dialogs-license-optional = 許可證（可選）
dialogs-initialize-with-lfs = 使用 LFS 初始化
dialogs-add-a-readme = 新增 README
dialogs-local-only = 僅本地
dialogs-initialize-a-repo = 初始化儲存庫
dialogs-initialize-a-repository = 初始化儲存庫
dialogs-create-repository = 建立儲存庫
dialogs-creating = 正在建立…
dialogs-remote-name = 遠端名稱
dialogs-remote-url = 遠端 URL
dialogs-existing-url = 現有 URL
dialogs-add-a-remote = 新增遠端
dialogs-choose-a-remote-name-that-is = 請選擇此儲存庫中未使用的遠端名稱。
dialogs-check-out-a-local-branch-before = 發布前請先簽出一個本地分支。
dialogs-attach-remote = 關聯遠端
dialogs-branch-initial-push-will-be-available =
    分支  { $reference }
    首次提交後才能進行首次推送。
dialogs-local-branch-commit-destination-branch =
    本地分支  { $reference }
    提交  { $commit }
    目標分支  { $reference }
dialogs-service-destination-repository-visibility-local =
    服務  { $service }
    目標  { $destination }
    儲存庫  { $name }
    可見性  { $visibility }
    本地遠端名稱  { $remote }

    { $branch }
dialogs-create-and-attach = 建立並關聯
dialogs-create-and-push = 建立並推送
dialogs-review-hosted-publishing = 審閱託管發布
dialogs-back = 返回
dialogs-connecting-remote = 正在連線遠端…
dialogs-creating-repository = 正在建立儲存庫…
dialogs-retry-connection-and-push = 重試連線和推送
dialogs-repository-created-and-branch-pushed = 儲存庫已建立，分支已推送
dialogs-repository-created-and-remote-attached = 儲存庫已建立，遠端已關聯
dialogs-review-publishing = 審閱發布
dialogs-repository-created = 儲存庫已建立
dialogs-loading-destinations = 正在載入目標…
dialogs-connect-your-account-to-create-a = 連線你的 { $service } 帳戶，才能在那裡建立儲存庫。
dialogs-no-destinations-are-available-for-this = 此連線沒有可用的目標。
dialogs-connect-account = 連線帳戶
dialogs-manage-connection = 管理連線
dialogs-retry = 重試
dialogs-no-matching-entries = 沒有符合的項目。
dialogs-attach-an-existing-repository = 關聯現有儲存庫
dialogs-repository-name = 儲存庫名稱
dialogs-create-a-hosted-repository = 建立託管儲存庫
dialogs-workspace = 工作區
dialogs-project = 專案
dialogs-owner = 所有者
dialogs-select-2 = 選擇…
dialogs-visibility = 可見性
dialogs-description-optional = 描述（可選）
dialogs-browse = 瀏覽
dialogs-checking-destination = 正在檢查目標...
dialogs-choose-a-parent-folder = 選擇上級資料夾
dialogs-could-not-save-the-patch = 無法儲存補丁：{ $error }
dialogs-patch = 補丁
dialogs-save-patch = 儲存補丁
dialogs-patch-saved-to = 補丁已儲存到 { $file }
dialogs-save-file-patch = 儲存檔案補丁
dialogs-choose-a-patch-to-preview = 選擇要預覽的補丁
dialogs-private-github-repository = 私有 GitHub 儲存庫
dialogs-destination-branch = 目標分支
dialogs-patch-filename = 補丁檔名
dialogs-choose-a-private-repository-that-you = 請選擇一個你擁有或管理的私有儲存庫。補丁將新增到所選分支的 gitcraft-patches 下。
dialogs-share-a-private-patch = 分享私有補丁
dialogs-review-patch = 審閱補丁
dialogs-checking-the-destination-and-preparing-the = 正在檢查目標並準備補丁...
# The first four lines are a table: keep the values lined up in one column.
dialogs-private-patch-summary =
    GitHub 帳戶   { $account }
    私有儲存庫      { $repository }
    分支          { $branch }（{ $commit }…）
    新檔案        gitcraft-patches/{ $file }

    有權存取此儲存庫的人都能讀取該補丁。上傳會在目標分支上建立一個提交。

    受影響的路徑：{ $paths } 個 · { $bytes } 位元組
dialogs-patch-preview =
    { "" }
    補丁預覽

    { "" }
dialogs-invalid-utf-8-bytes-are-shown =
    { "" }

    無效的 UTF-8 位元組顯示為替換字元。
dialogs-preview-ends-here-local-patch-export =
    { "" }

    預覽到此結束。匯出的本地補丁包含全部更改。
dialogs-review-private-patch-upload = 審閱私有補丁上傳
dialogs-upload-patch = 上傳補丁
dialogs-uploading-the-reviewed-patch = 正在上傳審閱過的補丁...
dialogs-patch-uploaded-to = 補丁已上傳到 { $link }
dialogs-patch-uploaded = 補丁已上傳
dialogs-copy-link = 複製連結
dialogs-open-on-github = 在 GitHub 上開啟
dialogs-preview-patch = 預覽補丁
dialogs-reading-the-patch-and-checking-its = 正在讀取補丁並檢查其更改…
dialogs-could-not-preview-patch = 無法預覽補丁
dialogs-apply-patch = 套用補丁
dialogs-import-commits = 匯入提交
dialogs-mailbox-patch-git-checks-each-commit = 郵件補丁。Git 匯入該系列時會按順序檢查每個提交。
dialogs-some-changes-do-not-apply-directly = 有些更改無法直接套用。
dialogs-git-can-try-a-three-way = Git 可以嘗試三方套用，但可能會留下需要解決的衝突。
dialogs-the-direct-apply-check-passed = 直接套用檢查已透過。
dialogs-git-checks-again-when-you-apply = 套用補丁時 Git 會再檢查一次。
dialogs-affected-files = 受影響的檔案
dialogs-patch-contents = 補丁內容
dialogs-patch-excerpt-first-24-kib = 補丁摘錄 · 前 24 KiB
dialogs-recheck = 重新檢查
dialogs-ssh-verify-host = 驗證 SSH 主機金鑰
dialogs-git-username = Git 使用者名稱
dialogs-git-password = Git 密碼或存取權杖
dialogs-ssh-server-response = SSH 伺服器驗證
dialogs-ssh-remote-answer = 你的回答會傳送給 SSH 伺服器。切勿在此輸入私鑰密碼。
dialogs-ssh-check-fingerprint = 儲存主機金鑰前，請與可信任的來源核對指紋。
dialogs-check-request = 只有當您發起了此作業並且認得目的地時才回覆。
dialogs-ssh-trust = 信任主機
dialogs-send-response = 繼續
