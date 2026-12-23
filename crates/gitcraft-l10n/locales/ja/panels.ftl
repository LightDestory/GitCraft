panels-ai-notes = 人工知能ノート（{ $count }）
panels-local-branches = ローカルブランチ
panels-remotes = リモート
panels-worktrees = ワークツリー
panels-stashes = スタッシュ
panels-patches = パッチ
panels-pull-requests = プルリクエスト
panels-issues = 課題
panels-teams-and-conflict-prevention = チームと紛争防止
panels-tags = タグ
panels-submodules = サブモジュール
panels-sidebar-sections = サイドバーのセクション
panels-choose-which-sections-appear-and-set = どのセクションが表示されるかを選択し、順序を設定します。アクティブな警告はセクションを戻すことができます。

panels-move-section =
    { $direction ->
        [up] { $section }を上に移動
       *[down] { $section }を下へ移動
    }

panels-reset-to-default = 標準にリセット
panels-done = 完了
panels-collapse-panel-ctrl-j = パネルを縮小 (Ctrl+J)
panels-agents = エージェント
panels-list = リスト
panels-loading = 読み込み中…
panels-viewing = 表示中
panels-customize-sidebar-sections = サイドバーのセクションをカスタマイズ
panels-filter-ctrl-alt-f = フィルタ (Ctrl + Alt + f)
panels-clean-up-local-branches = ローカルのブランチをクリーンアップ
panels-local-heading = ローカル
panels-add-a-remote = リモートを追加
panels-remote-heading = リモート
panels-fetch = フェッチ{ $remote }
panels-remote-details-for = { $remote } のリモート詳細
panels-open-remote = リモートを開く: { $remote }
panels-hide-all-remote-branches = すべての { $remote } のブランチを隠す
panels-show-all-remote-branches = すべての{ $remote }のブランチを表示
panels-remove = { $remote } を削除
panels-add-a-new-worktree = 新しいワークツリーを追加
panels-worktrees-heading = ワークツリー
panels-main-worktree = メインワークツリー
panels-open-worktree = ワークツリーを開く
panels-lock-worktree = ワークツリーをロック
panels-unlock-worktree = ワークツリーのロックを解除
panels-remove-worktree = ワークツリーを削除
panels-remove-worktree-and-delete-branch = ワークツリーを削除してブランチを削除…
panels-gitflow-settings = Gitflow設定
panels-start-feature = 機能開始
panels-start-hotfix = ホットフィックス開始
panels-start-release = 開始リリース

panels-right-click-to-finish-gitflow =
    { $kind ->
        [feature] このフィーチャーを完了するには右クリック
        [release] このリリースを完了するには右クリック
       *[hotfix] このホットフィックスを完了するには右クリック
    }

panels-finish = フィニッシュ{ $branch }
panels-stop-tracking = { $pattern }の追跡を停止
panels-another-user = 別のユーザー
panels-you = あなた
panels-locked-by = { $owner }によってロックされています
panels-unlock = アンロック{ $file }
panels-force-unlock = 強制解除
panels-force-unlock-2 = 強制解除
panels-force-unlock-this-file = このファイルを強制的にロック解除しますか？
panels-remove-the-git-lfs-lock-on = { $file } に対する Git LFS ロックを削除しますか？
panels-could-not-verify-git-lfs-locks = Git LFS ロックを検証できませんでした。
panels-no-patterns-tracked-yet-right-click = まだ追跡されているパターンはありません。ファイルを右クリックしてLFSで種類を追跡します。
panels-stashes-heading = スタッシュ
panels-patches-heading = パッチ
panels-save-uncommitted-changes-as-a-patch = 未コミットの変更をパッチとして保存…
panels-apply-a-patch-file = パッチファイルを適用…
panels-share-a-private-patch = プライベートパッチを共有…
panels-teams-heading = チーム
panels-checking-for-conflicts = コンフリクトの確認…
panels-conflict-prevention-is-off-for-this = このリポジトリではコンフリクト防止はオフです。
panels-merge-target = マージ対象 { $target }
panels-last-checked = 最終確認: { $time }
panels-no-conflicts-in-the-committed-changes = コミットされた変更に紛争はありません。
panels-potential-conflicts-in-committed-changes-pick = コミットされた変更に衝突がある可能性があります。両方のヒントを比較するファイルを選択してください。
panels-compare = 比較
panels-compare-with = { $file } と { $target } を比較
panels-compare-2 = { $file }を比較
panels-tags-heading = タグ
panels-add-submodule = サブモジュールを追加
panels-submodules-heading = サブモジュール
panels-this-submodule-is-in-sync-with = このサブモジュールはあなたのリポジトリと同期しています。
panels-this-submodule-is-out-of-sync = このサブモジュールはリポジトリと同期が取れていません。
panels-your-submodule-directory-has-not-been = サブモジュールディレクトリが初期化されていません。
panels-this-submodule-has-a-conflict = このサブモジュールには衝突があります。
panels-inspect-submodule = サブモジュールを検査
panels-open-submodule = サブモジュールを開く: { $path }
panels-initialize = { $path }を初期化
panels-update = アップデート{ $path }
panels-delete-this-submodule = このサブモジュールを削除
panels-remove-2 = 取り除く
panels-remove-local-changes-must-be-committed = { $path } を削除しますか？ ローカルの変更は、コミット、スタッシュ、またはバックアップしてから実行してください。
panels-remove-this-submodule = このサブモジュールを削除しますか？
panels-upstream-gone = 上流は消えた
panels-hide-in-the-graph = グラフに隠す
panels-show-in-the-graph = グラフに表示
panels-the-upstream-branch-no-longer-exists = アップストリームブランチ { $upstream } はローカルに存在しません。pruningでフェッチするか、新しいアップストリームを設定してください。
panels-checked-out = チェックアウト済み
panels-double-click-to-open-its-worktree = ダブルクリックでワークツリーを開く
panels-double-click-to-check-out-and = ダブルクリックしてローカルブランチをチェックアウトし、遅れている場合はファストフォワードします
panels-double-click-to-checkout = ダブルクリックでチェックアウト

panels-hide-all =
    { $what ->
        [local] すべてのローカルブランチを隠す
        [remote] すべてのリモートを隠す
       *[tag] すべてのタグを隠す
    }

panels-show-all =
    { $what ->
        [local] すべてのローカルブランチを表示
        [remote] すべてのリモートを表示
       *[tag] すべてのタグを表示
    }

panels-local = ローカル
panels-remote = リモート
panels-pull-requests-2 = プルリクエスト
panels-teams = チーム
panels-expand-panel-ctrl-j = パネルを拡大 (Ctrl+J)
panels-focus-section = フォーカス{ $section }区間
panels-restore-sidebar-sections = サイドバーのセクションを復元
panels-no-matching-files = 一致するファイルが見つかりません。
panels-this-folder-is-empty = このフォルダは空です。
panels-loading-files = ファイルを読み込み中…
panels-all-changes = すべての変更
panels-tracked-changes-only = 追跡変更のみ
panels-keep-staged-changes = ステージ済みの変更を保持
panels-untracked-files-only = 未追跡ファイルのみ
panels-include-staged-unstaged-and-untracked-files = ステージされたファイル、ステージされていないファイル、トラックされていないファイルを含む。
panels-new-untracked-files-stay-in-the = 新しい追跡されていないファイルはワーキングフォルダに残ります。
panels-stash-changes-and-new-files-while = ステージ済みの変更を保持したまま、変更と新しいファイルをスタッシュします。
panels-leave-tracked-edits-and-the-index = 追跡された編集と索引をそのままにします。

panels-a-file-with-staged-and-unstaged =
    { "" }
    ステージ済みと未ステージの変更があるファイルが両方のカウントに表示されます。

panels-discard-summary =
    { $count ->
       *[other] { $count }ファイルが影響を受けています
    }

    ステージ済み  { $staged }
    未ステージ  { $unstaged }
    未追跡  { $untracked }{ $overlap }

    アクションのUndoまたは破棄したバックアップを使用してファイルを復元します。

panels-resolve-the-files-to-keep-the = 再適用した変更を保持するためにファイルを解決します。
panels-stash-pop-stopped-on-conflicts = コンフリクトでスタッシュポップが停止
panels-stash-apply-stopped-on-conflicts = コンフリクトでスタッシュ適用が停止
panels-resolve-the-files-on-the-new = 新しいブランチのファイルを解決します。
panels-stash-branch-stopped-on-conflicts = コンフリクトでスタッシュブランチが停止
panels-pull-completed-with-autostash-conflicts = 自動スタッシュ競合でプルが完了しました
panels-the-upstream-changes-are-on-the = アップストリームの変更はブランチにあります。Git が再適用したローカルの変更を解決します。
panels-other-conflicts-remain = 他の紛争は残っている
panels-stash-conflicts-resolved = スタッシュのコンフリクトを解決

panels-recovery-summary =
    { $scope ->
        [stash] スタッシュされたパス · { $unresolved } 未解決 · { $staged } ステージ済み · { $unstaged } 未ステージ
       *[conflict] 競合パス · { $unresolved } 未解決 · { $staged } ステージ済み · { $unstaged } 未ステージ
    }

panels-retained-stash = 保管されたスタッシュ · { $sha }· { $message }
panels-check-stashes-for-the-copy-git = 紛争後に保存された Git のコピーを Stashes にチェックします。
panels-the-original-stash-is-absent-from = 元のスタッシュは現在のスタッシュリストにありません。
panels-review-resolved-stash-paths = コミットまたはスタッシュの削除の前に、{ $count }個の解決済みパスおよびその他の再適用された変更を確認してください。
panels-review-stash = レビュースタッシュ
panels-dismiss = 閉じる
panels-partially-staged = 一部をステージ済み
panels-partially-staged-2 = { $path } (一部をステージ済み)

panels-partially-staged-this-file-has-staged =
    { "" }
    部分的にステージ化 · このファイルにはステージ化された変更とステージ化されていない変更があります。

panels-collapse-all = すべて縮小
panels-expand-all = すべて展開
panels-file-changes-in-working-directory = ワーキングディレクトリに { $count } 件のファイル変更
panels-view-changes = 変更を表示
panels-back-to-history = バック・トゥ・ザ・ヒストリー
panels-move-to-bottom = 下へ移動
panels-move-to-right = 右に移動
panels-recompose-with-ai = AIで再構成
panels-sorted-by-path-click-to-sort = パスでソート (状態でソートするにはクリック)
panels-sorted-by-status-click-to-sort = 状態でソート (パスでソートするにはクリック)
panels-path = パス
panels-tree = ツリー
panels-resolve-the-conflicts-or-abort-the = 変更を破棄する前に衝突を解決するか、操作を中止します。
panels-checking-discard = 破棄する変更の確認…
panels-review-discard = 破棄する変更を確認
panels-discard-all = すべての変更を破棄
panels-discard-all-changes = すべての変更を破棄しますか？
panels-cannot-preview-discard = プレビューを削除できません
panels-check-again = もう一度チェック
panels-close = 閉じる
panels-pulled-branch = プルされたブランチ
panels-stashed-local-changes = スタッシュされたローカルの変更
panels-current-changes = 現在の変更
panels-stashed-changes = スタッシュした変更
panels-discard-all-changes-2 = すべての変更を破棄
panels-file-changes-on-branch = { $count } 件のファイル変更、対象ブランチ:
panels-compose-commits-with-ai = AI でコミットを作成
panels-conflicts-in-progress = 進行中の紛争
panels-file-conflicts-were-found = { $count } 件のファイル衝突が見つかりました
panels-conflicted-files = 衝突するファイル ({ $count })
panels-mark-all-resolved = すべて解決にマーク
panels-current = 現在
panels-incoming = 受信中
panels-take-current = 現在の変更を採用 ({ $branch })
panels-take-incoming = 取り込む変更を採用 ({ $branch })
panels-open-in-the-merge-tool = マージツールで開く
panels-mark-resolved = 解決済みとしてマーク
panels-filter-changed-files = 変更されたファイルをフィルタ
panels-clear = クリア
panels-files-shown-of-total = { $label } ({ $shown } / { $total })
panels-unstaged-files = 未ステージのファイル
panels-stage-all-including-hidden = フィルターで隠されたファイルを含むすべての変更をステージ
panels-stage-all = すべてステージ
panels-stage-all-changes = すべてステージ
panels-no-unstaged-changes = 未ステージの変更はありません
panels-no-unstaged-files-match-the-filter = フィルターに一致する未ステージのファイルはありません
panels-working-directory-clean = 作業ディレクトリはクリーンです
panels-stage-file = ファイルをステージ
panels-staged-files = ステージ済みのファイル
panels-unstage-all-including-hidden = フィルターで隠されたファイルを含むすべての変更を未ステージ化
panels-unstage-all = すべてステージ解除
panels-unstage-all-changes = すべてステージ解除
panels-unstage-file = ファイルのステージを解除
panels-no-staged-files-match-the-filter = フィルターに一致するステージ済みファイルはありません
panels-commit = コミット
panels-patch = パッチ
panels-stash = スタッシュ
panels-amend-previous-commit-option = 前のコミットを修正
panels-generate-a-commit-message-with-ai = AI でコミットメッセージを生成
panels-review-ai-context = 評価 AI コンテキスト…
panels-could-not-generate-a-commit-message = コミットメッセージを生成できませんでした。{ $error }
panels-copy-error = コピーエラー
panels-ai-settings = AI の設定
panels-share-your-uncommitted-changes-as-a = 未コミットの変更を.patchファイルとして共有します。ブランチをプッシュしません。未追跡ファイルは先にステージする必要があります。GitCraftまたはgit applyで誰でも適用できます。
panels-stash-title = スタッシュのタイトル
panels-name-the-stash-with-ai = AIでスタッシュ名を設定
panels-commit-options = コミットオプション
panels-compose-with-ai = AIで作成
panels-split-your-changes-into-focused-commits = AIで変更を集中したコミットに分割します。
panels-explain-the-working-changes-with-ai = AIで変更内容を説明します。
panels-unavailable = 利用不可
panels-git-default-key = Git デフォルトキー
panels-off = オフ
panels-author = 著者 · { $author }
panels-this-amend-keeps-as-the-author = このamendは{ $author }を作者として維持します。
panels-signing = 署名 · { $signing }

panels-effective-git-signing-configuration-for-this =
    このワークツリーの有効なGit署名設定
    { $signing }

panels-reading-git-identity = Git のアイデンティティを読み込み…
panels-push-after-committing = コミット後のプッシュ
panels-co-authors = 共著者:
panels-adds-a-co-authored-by-line = 各共同作成者に Co-authored-by 行を追加します（複数の場合はカンマで区切ります）
panels-name-email = 名前 <email>, …
panels-skip-git-hooks = Git フックをスキップ
panels-add-a-signed-off-by-trailer = Git のアイデンティティを使って Signed-off-by トレーラーを追加
panels-sign-off-dco = 開発者証明を追加 (DCO, Signed-off-by)
panels-amend-message-only = メッセージのみ修正
panels-staged-unstaged-stay = { $staged } ステージ済み · { $unstaged } 未ステージのファイルは保持
panels-commit-includes-the-staged-changes-unstaged = コミットはステージ化された変更を含みます。ステージ化されていない編集とトラッキングされていないファイルはワーキングフォルダに残ります。
panels-scope = スコープ
panels-waiting-for-git = Git を待っています
panels-no-tracked-changes-for-a-patch = パッチのトラッキング変更なし
panels-save-patch = パッチを保存
panels-no-changes-in-this-scope = この範囲に変更はありません
panels-stash-changes-to-files = { $count } ファイルの変更をスタッシュ
panels-resolve-conflicts-to-commit = コミットする { $count } つのコンフリクトを解決
panels-commit-and-merge = コミットとマージ
panels-no-changes-to-commit = コミットする変更はありません
panels-stage-files-to-commit = コミットするステージファイル
panels-type-a-message-to-commit = コミットするメッセージを入力
panels-amend-previous-commit = 前のコミットを修正
panels-amend-previous-commit-and-push = 前のコミットを修正してプッシュ
panels-commit-changes-to-files = { $count } ファイルの変更をコミット
panels-commit-changes-to-files-and-push = { $count } ファイルの変更をコミットし、プッシュ
panels-wait-for-the-running-commit-to = 再度コミットする前に、実行中のコミットが完了するのを待ちます。
panels-resolve-and-stage-every-conflicted-file = コミットする前に、すべてのコンフリクトファイルを解決してステージ
panels-amend-a-published-commit = 公開済みコミットを修正しますか？
panels-this-commit-is-already-on-its = このコミットはすでにアップストリームブランチにあります。修正するとIDが変わり、強制プッシュが必要になる場合があります。
panels-amend-commit = コミットを修正
panels-filter-visible-files = 表示されるファイルをフィルタ
panels-retry-folder-load = フォルダを読み込みを再試み
panels-submodule-at = { $commit }号サブモジュール
panels-this-path-contains-bytes-outside-utf = このパスは UTF-8 外のバイトを含んでおり、開けません。
panels-loading-commit = コミットを読み込み中…
panels-commit-label = コミット:
panels-copy-commit-sha = コミット sha をコピー
panels-close-esc = 閉じる (Esc)
panels-explain-this-commit-with-ai = このコミットをAIで説明
panels-verified-signature = 検証された署名
panels-bad-signature = 不正な署名
panels-valid-signature-unknown-trust = 有効な署名、信頼性不明
panels-expired-signature = 署名が失効しました
panels-signature-key-expired = 署名鍵が有効期限を過ぎました
panels-signature-key-revoked = 署名鍵が取り消されました
panels-signature-could-not-be-checked = 署名をチェックできませんでした
panels-authored-date = { $date }で作成
panels-based-on = ベース
panels-parent = 親
panels-more-parents = { $count }人増えた
panels-compare-with-2 = と比較
panels-parent-2 = 親 { $number } · { $sha }
panels-delete-reviewed-stash = レビュードスタッシュを削除
panels-delete-the-saved-copy-after-reviewing = 保存したコピーをファイルを見た後に削除
panels-resolve-the-conflicts-first = まず衝突を解決する
panels-modified-count = { $count } 件変更
panels-added-count = +{ $count } 追加
panels-deleted-count = − { $count } 件削除
panels-files = ファイル
panels-include-unchanged-files = 変更されていないファイルを含める
panels-browse-every-file-in-this-commit = このコミット内のすべてのファイル（変更していないファイルを含む）を閲覧します。
panels-loading-files-2 = ファイルを読み込み中…
panels-no-file-changes-to-show = 表示するファイルの変更はありません。
panels-the-stash-or-conflict-state-changed = スタッシュまたはコンフリクト状態が変更されました。削除する前に再度確認してください。
panels-delete-the-saved-stash-after-reviewing = 再適用されたファイルをレビューした後、保存したスタッシュ { $sha } ({ $message }) を削除しますか？
panels-delete-reviewed-stash-2 = レビュードスタッシュを削除しますか？
panels-delete-stash = スタッシュを削除
panels-resolve-the-current-conflicts-before-deleting = 保存したスタッシュを削除する前に、現在のコンフリクトを解決してください。
panels-compare-with-upstream = アップストリームと比較
panels-viewing-diff-between-a-commit-and = コミットと WIP の差異を表示
panels-combined-changes = 変更の結合
panels-viewing-diff-between-2-commits = 2つのコミット間の差分を表示
panels-close-comparison-esc = 近接比較 (Esc)
panels-from = 送信者
panels-to = 二
panels-working-directory = ワーキングディレクトリ
panels-copy = { $sha }をコピー
panels-the-upstream-is-a-local-branch = アップストリームはローカルブランチです
panels-comparison-uses-a-snapshot-of-fetch = 比較は { $remote } のスナップショットを使用。リクエスト時のフェッチステータス: { $status }
panels-swap-endpoints = スワップエンドポイント
panels-files-changed = { $count } ファイルが変更されました
panels-clear-selection-esc = 選択をクリア (Esc)
panels-selected-commit-actions = 選択したコミットアクション
panels-interactive-rebase = インタラクティブリベース
panels-drop-commits = { $count } コミットを削除
panels-commits-selected = 選択されたコミットは { $count } 件
panels-select-consecutive-commits-to-see-their = 次のコミットを選択して、それらの変更を合わせて見ることができます。
panels-commit-summary = コミットの要約
panels-description = 説明
panels-no-spelling-suggestions = スペルチェックの提案はありません
