graph-filter-branches-and-tags = ブランチとタグをフィルタ
graph-no-matching-branches-or-tags = 一致するブランチまたはタグが見つかりません。
graph-check-out = チェックアウト
graph-check-out-detached = チェックアウト
graph-check-out-2 = { $name } をチェックアウト
graph-preset-name = プリセット名
graph-save-graph-preset = グラフのプリセットを保存
graph-save-preset = プリセットを保存
graph-a-graph-preset-already-uses-that = グラフのプリセットは既にその名前を使用しています。
graph-the-checked-out-commit-is-outside = チェックアウトされたコミットはロードされた履歴の外です。
graph-go-to-checked-out-commit = チェックアウトされたコミットに移動

graph-column-width =
    { $column ->
        [refs] ブランチ/タグの列幅
        [graph] グラフの列幅
        [message] コミット説明の列幅
        [author] 作者の列の幅
        [date] コミット日時/時間の列幅
        [sha] シャの列幅
       *[changes] 列の幅を変更
    }

graph-drag-or-use-the-left-and = 左右の矢印キーを使ってサイズを変更します。リセットするにはダブルクリックまたは Delete を押してください。
graph-column-branch-tag = ブランチ/タグ
graph-go-to-the-pinned-branch = ピンされたブランチに移動
graph-column-commit-message = コミットメッセージ
graph-column-settings = 列の設定
graph-columns = 列
graph-author = 作成者
graph-branch-tag = ブランチ/タグ
graph-changes = 変更
graph-commit-date-time = コミット日時/時間
graph-commit-description = コミットの説明
graph-graph = グラフ
graph-sha = Sha
graph-reset-column-widths = 列の幅をリセット
graph-reset-columns-to-default-layout = 列をデフォルトのレイアウトにリセット
graph-reset-columns-to-compact-layout = 列をコンパクトレイアウトにリセット
graph-customize-this-repository = このリポジトリをカスタマイズ
graph-smart-branch-visibility-2 = スマートブランチの可視化
graph-save-current-layout = 現在のレイアウトを保存…
graph-use-profile-defaults = プロファイルのデフォルトを使う
graph-repository-graph-presets = リポジトリグラフのプリセット
graph-lazy-load-commits = グラフにおける遅延ロードコミット
graph-show-commit-description-in-graph = コミットの説明をグラフに表示
graph-hidden-branches-tags = 隠しブランチ/タグ
graph-show = ショー{ $name }
graph-show-all = すべて表示
graph-column-author = 作成者
graph-column-commit-date-time = コミット日時/時間
graph-column-sha = SHA
graph-column-changes = 変更
graph-clear-filters = フィルタをクリア
graph-edit = 編集
graph-committer-dates-through-utc = コミッターの日付 { $from } から { $through } UTC
graph-committer-date-from-utc = { $from } UTC のコミッター日時
graph-committer-date-through-utc = { $through } UTCまでのコミット日
graph-filtered-history = フィルタリングされた履歴
graph-filtered-history-2 = フィルタリングされた履歴· { $detail }
graph-soloing-branches = 独立{ $count }ブランチ{ $names }
graph-stop-soloing = 単独停止
graph-first-bad-commit = 最初のバッドコミット { $sha }
graph-bisect-in-progress-marked-testing = Bisect中 · { $count } 件マーク済み · { $sha } テスト中
graph-reset-bisect = 二分探索を終了
graph-no-commits-yet-make-the-first = まだコミットはありません。右の最初のコミットを作成します。
graph-wip-hint = // WIP
graph-could-not-load-history-retry = 履歴を読み込めませんでした。やり直します。
graph-load-more-commits = もっと多くのコミットをロード
graph-loading-more-commits = もっと多くのコミットを読み込み中…
graph-browse-branches-and-tags-on-this = このコミットのブランチとタグをブラウズ
graph-search-branches-and-tags-on-this = このコミットのブランチとタグを検索
graph-remote-branch = リモートブランチ: { $name }
graph-worktree-uncommitted-changes = { $path } のワークツリーで{ $count }件の未コミットの変更があります。クリックして開きます。
graph-file-count = { $count } ファイル
graph-search-commits-by-message-author-or = メッセージ、作者、または sha でコミットを検索
graph-previous-shift-enter = 前の (Shift+Enter)
graph-next-enter = 次へ (Enter)
graph-close-esc = 閉じる (Esc)
graph-history-filters = 履歴フィルタ

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
               *[other] { $count }件の対応するマッチ
            }
       *[all]
            { $count ->
               *[other] { $count }件のマッチ
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $count } 件中 { $position } 件
       *[all] 全 { $count } 件中 { $position } 件目
    }

graph-searching-older-commits = 古いコミットの検索…
graph-search-older-commits = 古いコミットを検索
graph-could-not-load-older-commits = 古いコミットを読み込めませんでした

graph-pull-request =
    { "" }
    プルリクエスト #{ $number }

graph-tag = タグ
graph-remote-branch-2 = リモートブランチ
graph-current-branch = 現行ブランチ
graph-local-branch = ローカルブランチ
graph-upstream-is-missing-locally-fetch-with = アップストリーム { $upstream } がローカルに見つかりません。pruningでフェッチするか、新しいアップストリームを設定してください。
graph-no-upstream-branch-configured = アップストリームブランチが設定されていません。
graph-up-to-date-with-upstream = { $upstream } のローカル参照と最新の状態です。
graph-ahead-of-upstream = { $upstream }のローカルリファレンスより { $count }コミット先です
graph-behind-upstream = { $upstream }のローカルリファレンスの後ろに{ $count }のコミットがある
graph-ahead-and-behind-upstream = { $upstream } のローカル参照より { $ahead } 件進み、{ $behind } 件遅れています。
graph-merging-into = { $incoming } を { $current } にマージ中
graph-rebasing-onto = { $incoming } を { $current } にリベース中
graph-merge-in-progress = マージ中
graph-rebase-in-progress = リベース中

graph-operation-in-progress =
    { $state ->
        [cherry-picking] チェリーピック中
        [reverting] リバート中
        [applying-mailbox] パッチインポート中
       *[other] Git操作中
    }

graph-with-merge-conflicts = { $status } — マージコンフリクトを検出
graph-abort-merge = マージ中止

graph-abort-operation =
    { $operation ->
        [cherry-pick] チェリーピック中止
        [revert] リバート中止
        [am] パッチインポート中止
       *[other] リベース中止
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] チェリーピック続行
        [revert] リバート続行
        [am] パッチインポート続行
       *[other] リベース続行
    }

graph-recovery = 回復
graph-skip-commit = コミットをスキップ
graph-git-could-not-verify-the-merge = Git はマージを検証できませんでした。リポジトリを更新してもう一度試してください。
graph-git-could-not-verify-the-operation = Git は操作を検証できませんでした。リポジトリを更新してもう一度試してください。
graph-git-will-try-to-restore-the = Git はマージ前のインデックスとワーキングツリーを復元しようとします。その後、ワーキングチェンジをチェックしてください。特にローカルの編集でマージが始まった場合は。
graph-git-will-return-the-branch-to = Git はブランチをリベース前の状態に戻します。リベース中に行った編集は失われます。後で自動ストレージを再適用する場合は、ワーキング チェンジを確認してください。
graph-git-will-stop-this-operation-and = Git はこの操作を停止し、初期状態に戻そうとします。操作中に作成されたコンフリクト解決は失われます。
graph-the-git-operation-changed-review-the = Git 操作が変更されました。中止する前に現在の状態を確認してください。
