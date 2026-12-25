workspaces-failed = 失敗
workspaces-succeeded = 成功
workspaces-scan-for-repositories = リポジトリをスキャン
workspaces-checked-folders = { $count } フォルダをチェック
workspaces-close = 閉じる
workspaces-repositories-found = { $count } のリポジトリが見つかりました
workspaces-linked-worktrees-grouped = { $count }個のリンクされたワークツリーがグループ化されています
workspaces-folders-could-not-be-read = { $count } フォルダを読めませんでした
workspaces-filter-discovered-repositories = 発見されたリポジトリをフィルタ
workspaces-select-visible = 見えるものを選択
workspaces-clear-visible = クリア・ヴィジブル
workspaces-selected-count = { $count } 件選択
workspaces-no-git-working-directories-found = Gitワーキングディレクトリが見つかりません。
workspaces-no-repositories-match-the-filter = フィルタに合うリポジトリはありません。
workspaces-already-in-favorites = お気に入り済み
workspaces-review-discovered-repositories = 発見されたリポジトリを確認
workspaces-add-to-favorites = お気に入りに追加
workspaces-added-to-favorites = { $count } のリポジトリをお気に入りに追加しました
workspaces-remote-branches-will-be-deleted = 警告: { $count } のリモートブランチが削除されます。これは元に戻せません。
workspaces-older-than-days = より古い (日):
workspaces-merge-status = 合併の状態:
workspaces-any = 全て
workspaces-merged = マージ済み
workspaces-not-merged = 合併されていません
workspaces-remote-status = リモートの状態:
workspaces-has-upstream = アップストリームあり
workspaces-doesnt-have-upstream = アップストリームなし
workspaces-upstream-gone = 上流は消えた
workspaces-compare-patches-against-the-default-branch = パッチをデフォルトのブランチと比較してください。同等のパッチは異なるコミットを持つかもしれません。
workspaces-include-squash-and-rebase-merged-changes = スカッシュとリベースでマージされた変更を含める
workspaces-enter-the-age-in-whole-days = 年齢を日数で入力します。
workspaces-eligible-branches-shown = { $total }ブランチ中{ $shown }ブランチ
workspaces-select-all-branches = すべてのブランチを選択

workspaces-show-excluded =
    { $action ->
        [hide] 除外を隠す ({ $count })
       *[show] 除外したものを表示({ $count })
    }

workspaces-default-branch = デフォルトのブランチ
workspaces-checked-out-at = { $worktree } でチェックアウト済み
workspaces-loading = 読み込み中…
workspaces-no-branches-match-the-current-filters = 現在のフィルタにマッチするブランチはありません
workspaces-equivalent-patch = 等価パッチ
workspaces-not-merged-2 = 合併されてない
workspaces-upstream-branch-gone = { $upstream } (削除済み)
workspaces-none = なし
workspaces-upstream = 上流
workspaces-delete-remote-option = リモート
workspaces-also-delete-remote-branch = リモートブランチ { $upstream } も削除しますか？
workspaces-delete-branches = { $count } のブランチを削除
workspaces-clean-up-local-branches = ローカルのブランチをクリーンアップ
workspaces-sparse-checkout = スパースチェックアウト
workspaces-turn-on = オン
workspaces-update = 更新
workspaces-turn-off = オフ
workspaces-only-files-matching-these-patterns-stay = これらのパターンに一致するファイルのみが作業フォルダに残ります（1行につき1つ、.gitignoreスタイル）。その他のファイルはリポジトリ内にあります。
workspaces-favorites = お気に入り
workspaces-open = 開く
workspaces-recent = 最近使用した項目
workspaces-search-repositories = リポジトリを検索
workspaces-scan-folder = フォルダをスキャン
workspaces-choose-a-folder-to-scan-for = Git リポジトリを検索するフォルダを選択
workspaces-read-the-working-copy-and-branch = ワーキングコピーとブランチの状態を再読み込み
workspaces-refresh-status = 状態を更新
workspaces-fetch-all = すべてフェッチ
workspaces-fetch-all-repositories = すべてのリポジトリをフェッチ
workspaces-pull-all = すべてプル
workspaces-pull-all-repositories = すべてのリポジトリをプル
workspaces-location = 位置
workspaces-repository = リポジトリ
workspaces-resize-column = { $title }列のサイズを変更
workspaces-branch = ブランチ
workspaces-remove-all = すべて削除
workspaces-fetch = フェッチ{ $count }
workspaces-open-repositories = { $count } のリポジトリを開く
workspaces-no-results-found = 結果が見つかりません
workspaces-none-yet = まだなし
workspaces-git-operation-running = 実行中の Git 操作
workspaces-add-repository-to-favorites = リポジトリをお気に入りに追加
workspaces-remove-repository-from-favorites = リポジトリをお気に入りから削除
workspaces-worktree-of = { $repository } のワークツリー
workspaces-fetch-repository = フェッチリポジトリ
workspaces-open-in-file-manager = ファイルマネージャで開く
workspaces-pull-repository = リポジトリをプル
workspaces-remove-repository = リポジトリを削除
workspaces-checked = { $age } チェック済み
workspaces-checking = 確認中…
workspaces-the-repository-is-unavailable = リポジトリが利用できません。
workspaces-conflicts = 紛争
workspaces-clean = クリーン
workspaces-change-count = { $count }の変更
workspaces-repository-management = リポジトリ管理
workspaces-no-repositories-to-fetch = 取得するリポジトリがありません
workspaces-no-repositories-to-pull = 引き出すリポジトリがありません
workspaces-wait-for-the-repositories-being-pulled = プルまたはフェッチが完了するまでお待ちください
workspaces-wait-for-the-current-repository-operation = 選択したファイルを取得または引き出す前に、現在のリポジトリ操作が終了するまで待つ

workspaces-bulk-progress =
    { $action ->
        [pull] リポジトリのプル中 ({ $done } / { $total } 完了)…
       *[fetch] リポジトリのフェッチ中 ({ $done } / { $total } 完了)…
    }

workspaces-skipped-the-folder-no-longer-contains = { $path } をスキップしました。フォルダにはもはやワークスペースリポジトリが含まれていません。

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                       *[other] { $total } のリポジトリのうち { $done } を引き出しました
                    }
               *[fetch]
                    { $total ->
                       *[other] { $total } のリポジトリのうち { $done } を取得しました
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                       *[other] { $total } のリポジトリのうち { $done } を引き出しました。{ $failed } が失敗しました。
                    }
               *[fetch]
                    { $total ->
                       *[other] { $total } のリポジトリのうち { $done } を取得しました。{ $failed } は失敗しました。
                    }
            }
    }

workspaces-all-repositories = すべてのリポジトリ
workspaces-all-operations = すべての操作
workspaces-any-result = 全結果
workspaces-copy-summary = 要約をコピー
workspaces-copy-the-time-operation-and-result = 各エントリの時間、操作、結果をコピーします。コマンド、出力、リポジトリパスは省略します。
workspaces-entries-shown = { $count }件中{ $shown }件目
workspaces-no-activity-matches-these-filters = これらのフィルタに一致するアクティビティはありません。
workspaces-no-git-activity-yet = まだ Git の活動はありません。
workspaces-command-duration = コマンドの持続時間
workspaces-command-took-at-least-2-seconds = コマンドには少なくとも 2 秒かかりました
workspaces-open-conflict = 開かれた紛争
workspaces-review-stash = レビュースタッシュ
workspaces-activity-log = アクティビティログ
workspaces-plan-main-window = メインウィンドウと日常の Git
workspaces-stage-1 = フェーズ 1
workspaces-tabs-toolbar-panels-commit-graph-stage = タブ、ツールバー、パネル、コミットグラフ · ステージ、コミット、修正、破棄 · ブランチ、タグ、スタッシュ · フェッチ、プル、プッシュ · 元に戻す/やり直し、検索、アクティビティログ
workspaces-plan-deeper-graph-and-diffs = より詳細なグラフと差分
workspaces-hunk-inline-split-diffs-line-staging = ハング/インライン/分割diff、行のステージング、編集と保存 · ファイル履歴とblame · 詳細なグラフ列、単独/非表示ブランチ · コミットの比較、履歴の読み込み、画像diff
workspaces-stage-2 = フェーズ 2
workspaces-interactive-rebase-merge-conflict-tool-reword = インタラクティブリベース · マージコンフリクトツール · リワード、スクワッシュ、ドロップ
workspaces-rewriting-history-and-conflicts = 歴史と紛争を書き直す
workspaces-stage-3 = フェーズ 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = リモート、ワークツリー、サブモジュール · Gitflow、LFS · 認証情報マネージャー、SSH、GPG · 進捗付きジョブキュー
workspaces-repository-management-and-accounts = リポジトリ管理とアカウント
workspaces-stage-4 = フェーズ 4
workspaces-command-palette-built-in-terminal-workspaces = コマンドパレット · 内蔵ターミナル · ワークスペース、プロファイル、設定 · テーマ
workspaces-productivity = 生産性
workspaces-stage-5 = フェーズ 5
workspaces-online-services-ai-and-shipping = オンラインサービス、AI、海運
workspaces-pull-requests-issues-launchpad-cloud-patches = プルリクエスト、イシュー、Launchpad · クラウドパッチ、チーム · AIヘルパー、エージェントビュー · インストーラーとアップデート
workspaces-stage-6 = フェーズ 6
workspaces-gitcraft-feature-plan = GitCraftの機能計画
workspaces-plan-done = 完了
workspaces-plan-in-progress = 進行中
workspaces-plan-planned = 予定
workspaces-workspace-heading = ワークスペース
workspaces-repositories-shown = { $total }個中 { $shown } 個を表示
workspaces-workspaces = ワークスペース
workspaces-workspace = ワークスペース
workspaces-deleted-the-workspace = ワークスペースを削除しました
workspaces-workspaces-heading = ワークスペース
workspaces-new-workspace = 新しいワークスペース
workspaces-import = インポート
workspaces-editor-workspace-file = エディタワークスペースファイル…
workspaces-gitcraft-workspace-file = GitCraft ワークスペースファイル…
workspaces-all-workspaces = すべてのワークスペース
workspaces-choose-a-code-workspace-file = .code-workspaceファイルを選択
workspaces-editor-workspace = エディタワークスペース
workspaces-created-the-workspace = { $name } ワークスペースを作成しました
workspaces-search-workspaces = ワークスペースを検索
workspaces-no-workspaces-yet-create-one-to = まだワークスペースがありません。リポジトリをグループ化するために作成してください。
workspaces-no-workspaces-match-this-search = この検索にマッチするワークスペースはありません。
workspaces-repository-count = { $count }のリポジトリ
workspaces-repository-count-missing = { $count }のリポジトリ · { $missing }が不明
workspaces-delete-workspace = ワークスペースを削除
workspaces-export-workspace = ワークスペースをエクスポート
workspaces-edit-workspace = ワークスペースを編集
workspaces-edit-the-workspace-name-and = ワークスペースの名前と色を変更
workspaces-save-changes = 変更を保存
workspaces-concurrent-edit = 別のウィンドウでプロファイルまたはワークスペースの一覧が変更されました。現在のワークスペースを確認して、もう一度お試しください。
workspaces-updated-the-workspace = { $name } ワークスペースを更新しました
workspaces-this-workspace = この作業スペースは
workspaces-delete-the-workspace = { $name } ワークスペースを削除しますか？
workspaces-its-repositories-stay-on-disk-only = ディスク上のリポジトリは残ります。ワークスペースのみが削除されます。
workspaces-cancel = キャンセル
workspaces-select-a-workspace-to-see-its = ワークスペースを選択してそのリポジトリとアクションを表示します。
workspaces-workspace-name = ワークスペース名
workspaces-open-or-clone-some-repositories-first = まず、いくつかのリポジトリを開くかクローンするか、ワークスペースのダッシュボードから追加します。
workspaces-repositories = リポジトリ
workspaces-clear = クリア
workspaces-select-all = すべて選択
workspaces-create-workspace = ワークスペースを作成
