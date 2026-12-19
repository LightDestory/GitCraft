repo-base-version = ベースバージョン
repo-common-ancestor = 共通祖先
repo-copy-base-version = 基本バージョンをコピー
repo-the-base-file-is-empty = 基礎ファイルは空です。
repo-review-this-encoding-before-saving = 保存する前にこのエンコーディングを確認
repo-some-original-bytes-could-not-be = 元のバイトの一部を復号できませんでした。それらを保存するには、正しいリポジトリエンコーディングを選択してください。この出力を UTF-8 に変換すると、表示されているテキストが保存され、復号できないバイトを置き換えることもできます。
repo-convert-output-to-utf-8 = 出力を UTF-8 に変換
repo-saved-conflict-markers-remain-to-resolve = { $file }を保存しました。競合マーカーを解決してください。
repo-save-this-file-as-utf-8 = このファイルを UTF-8 で保存しますか？
repo-the-current-encoding-cannot-preserve-all = 現在のエンコーディングではすべての文字を保存できません。元のファイルは変更されていません。バイト順マーク付きの UTF-8 に変換しますか？
repo-save-as-utf-8 = UTF-8 で保存
repo-loading-conflict = ローディングコンフリクト…
repo-keep-deletion = 削除を保持
repo-keep-modified-file = 変更したファイルを保持
repo-take-current = 現在の変更を採用 ({ $branch })
repo-take-incoming = 取り込む変更を採用 ({ $branch })
repo-keep-current = 現在の変更を残す
repo-keep-incoming = 取り込む変更を残す
repo-previous-conflict = 前の紛争
repo-next-conflict = 次の紛争
repo-conflict-of = { $total }件中{ $current }件の競合
repo-next-unresolved-file = 次の未解決ファイル
repo-hide-base = ベースを非表示
repo-show-base = ベースを表示
repo-inspect-the-common-ancestor-from-gits = Git のコンフリクトインデックスから共通祖先を検査
repo-no-base-added-on-both-sides = 基部なし · 両側に追加
repo-no-base-version = 基礎バージョンなし
repo-base-preview-unavailable-for-binary-conflicts = バイナリ競合ではベースプレビューが利用できません。
repo-files-left = 残り{ $count }ファイル
repo-deleted-in-modified-in = { $deleted } で削除され、{ $modified } で変更されました。
repo-this-is-a-binary-file-so = バイナリファイルのため、ここでは行をマージできません。「現在の変更を採用」または「取り込む変更を採用」で残すバージョンを選択してください。
repo-this-file-has-no-conflict-markers = このファイルには衝突マーカーがありません。どのバージョンを保持するかを選択します。またはファイルリストから解決したとマークします。
repo-take-all = すべて選択
repo-no-lines-on-this-side = (この側には行なし)
repo-take-this-line = この行を選択
repo-conflict-markers-remain = 競合マーカーが残っています
repo-conflicts-left = 競合が{ $count }件残っています
repo-edited-by-hand = 手で編集され
repo-all-conflicts-decided = すべての競合で解決方法を選択済み
repo-output = 出力
repo-create-conflict-chunks = 競合チャンクの作成
repo-save-output = 出力を保存
repo-type-in-the-output-directly = 直接出力にタイプ
repo-auto-resolve-with-ai = AIで自動解決
repo-resolving = 解決中…
repo-ask-the-ai-preferences-ai-to = AI ({ core-ai-settings }) に両方の側をマージするように依頼し、保存前に結果を確認してください。

repo-ai-confidence =
    { $confidence ->
        [high] 高度な確信度
        [medium] 中程度の確信度
       *[low] 低信頼度
    }

repo-the-conflict-or-your-output-changed = 紛争または出力が変更されました。古い AI 提案は適用されませんでした。
repo-the-output-was-being-saved-so = 出力が保存中のため、AIの提案は適用されませんでした。保存が完了してから再度依頼してください。
repo-the-update-is-installing-so-the-ai = GitCraft は更新をインストールしているので、AI の提案は適用されません。
repo-ai-suggestion-is-in-the-output = 出力に AI の提案があります。それを確認して、出力を保存します。
repo-file-history = ファイル履歴
repo-close-esc = 閉じる (Esc)
repo-apply-gits-blame-ignore-lists-including = Git の .git-blame-ignore-revs を含む 責任無視リストを適用
repo-ignore-revisions = リビジョンを無視
repo-blame = ブレーム
repo-history = 履歴
repo-could-not-load-file-history = ファイル履歴を読み込めませんでした: { $error }
repo-retry = 再試行
repo-loading-history = 履歴を読み込み…
repo-no-commits-touch-this-file = このファイルに関するコミットはありません。
repo-working-folder-current = 作業フォルダ (現在)
repo-copied-from = コピー元
repo-renamed-from = 名前変更元
repo-path-then = パスから: { $path }
repo-double-click-to-view-on-the = グラフを表示するにはダブルクリック

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    グラフを表示するにはダブルクリック

repo-load-older-history = 古い履歴を読み込む
repo-loading-older-history = 古い履歴を読み込み中…
repo-retry-older-history = 古い履歴を再試行
repo-view-on-graph = グラフ上のビュー
repo-loading-blame = ブレームをロード中…
repo-loading-file-history = ファイル履歴を読み込み中…
repo-select-a-revision-from-this-files = このファイルのロードされた履歴からリビジョンを選択してblameを表示します。
repo-this-commit-is-outside-the-loaded = このコミットはロードされたグラフまたはその現在のフィルタの外側にあります。ファイル履歴はまだ開いています。
repo-loading = 読み込み中…
repo-this-file-exceeds-the-preview-limit = このファイルはプレビューの制限を超えています。外部エディタで開いて検証してください。
repo-binary-file = バイナリファイル
repo-blame-line-count = { $count }行
repo-copy-file-text = ファイルのテキストをコピー
repo-you = あなた
repo-blame-uncommitted = 未コミット

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    クリックしてグラフを見る

repo-not-committed-yet = まだコミットされていません
repo-blame-revision-actions = ブレームリビジョンアクション
repo-view-previous-revision = 前のリビジョンを表示
repo-no-previous-revision = 前のリビジョンはありません
repo-view-originating-commit = 起源コミットを表示
repo-copy-commit-sha = SHA コミットをコピー
repo-detached = { $sha }で切り離された
repo-no-remote = リモートなし
repo-last-fetch-failed = 最後のフェッチが失敗しました
repo-auto-fetch-off = 自動フェッチをオフ
repo-fetch-pending = ペンディングのフェッチ
repo-fetch-overdue = 期限切れのフェッチ
repo-fetched-recently = 最近フェッチ済み
repo-local-work = ローカルワーク
repo-reviews = レビュー
repo-open-a-repository-to-see-its = リポジトリを開いて、作業中の変更、ワークツリー、フェッチの状態を確認します。
repo-open-a-repository = リポジトリを開く
repo-filter-repositories-or-branches = リポジトリやブランチをフィルタ
repo-no-open-repositories-match-this-filter = このフィルタに合う開いているリポジトリはありません。
repo-open-a-git-repository = Git リポジトリを開く
repo-merge-in-progress = マージ中
repo-rebase-in-progress = リベース中
repo-cherry-pick-in-progress = チェリーピック中
repo-revert-in-progress = リバート中
repo-git-operation-in-progress = Git 操作が進行中
repo-repository-unavailable = リポジトリが利用できません
repo-repository-unavailable-showing-last-known-detail = リポジトリが利用できません。最後に知られた詳細を表示しています。
repo-working-tree-clean = ワーキングツリークリーン
repo-staged-and-unstaged = ステージ済み { $staged } · 未ステージ { $unstaged }
repo-linked-worktrees = { $count } 個のリンクされたワークツリー
repo-last-successful-fetch = 最終成功フェッチ { $time }
repo-repository-details-pending = リポジトリの詳細が待ち受けています
repo-open-working-changes = 開いたワーキング変更
repo-open-working-changes-for = { $repository }のオープンワーキング変更
repo-there-are-no-commits-to-rebase = リベースするコミットはありません。
repo-some-selected-commits-are-no-longer = 選択した一部のコミットはグラフに存在しません。再度選択してください。
repo-cherry-pick-a-merge-commit-individually = マージコミットを個別にcherry-pickして、比較する親を選択します。
repo-no-commits-to-review = 検証するコミットはありません
repo-and-more = その他 { $count } 件

repo-merge-commits-excluded =
    マージコミットは親を選択するために個別のcherry-pickが必要です。選択した他のコミットを確認しますか？

    プランから除外
    { $names }

repo-review-commits = { $count } 件のコミットを見直す
repo-review-selected-commits = 選択したコミットを見直す

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] 名前変更は、このコミットのIDを変更します。保存前にメッセージを確認してください。Undoで元に戻せます。
       *[other] 名前変更は、このコミットのIDと{ $newer }個の新しいコミットのIDを変更します。保存前にメッセージを確認してください。Undoで元に戻せます。
    }

repo-commit-message-first-line-is-the = コミットメッセージ (最初の行は要約)
repo-rename-commit = コミットの名前を変更
repo-drop-commits-confirm = 本当に { $count } 件のコミットを削除しますか？
repo-pick-commits-next-to-each-other = チェックアウトしたブランチ上の隣接するコミットを選択してsquashします。
repo-pick-commits-next-to-each-other-2 = ピックはそれらをスクラッシュするために互いに隣接してコミットする。
repo-there-is-no-older-commit-to = スパッシュする古いコミットはありません。
repo-pick = ピック
repo-reword = 書き換え
repo-squash = スカッシュ
repo-fixup = フィクサップ
repo-edit = 編集
repo-drop = 削除
repo-interactive-cherry-pick = インタラクティブ・チェリーピック
repo-interactive-rebase = インタラクティブリベース
repo-cherry-picking-commits-onto = Cherry が { $onto } に対して { $count } 件のコミットを選択しました
repo-rebasing-commits-onto = { $count } コミットを { $onto } にリベース
repo-rebasing-commits-onto-root = { $count }個のコミットを履歴の開始点にリベースします。
repo-cancel-esc = キャンセル (Esc)
repo-newest-at-the-top-drag-rows = 最近のものが一番上に表示されます。行をドラッグするか、Ctrl+↑↓を使って順序を変更します。Squash はメッセージを合成し、Fixup は最初のメッセジを保持し、Edit は変更を一時停止します。
repo-skip-checks-that-git-allows-rewording = Git がバイパスするために再構文を許可しているかをチェックするスキップ
repo-move-down-ctrl = 下へ移動 (Ctrl+↓)
repo-move-up-ctrl = 上へ移動 (Ctrl+↑)
repo-finish-editing-the-message-first = まずメッセージの編集を終了
repo-run-after-this-commit = このコミットの後に実行
repo-optional-shell-command = オプションのシェルコマンド
repo-run = { $command }を実行
repo-update-message = メッセージを更新
repo-cancel = キャンセル
repo-start-cherry-pick = チェリーピック開始
repo-start-rebase = リベースを開始
repo-cancel-cherry-pick = チェリーピックキャンセル
repo-cancel-rebase = リベースをキャンセル
repo-reset = リセット
repo-autosquash = 自動スカッシュ
repo-commits-kept = { $total } 件のコミットのうち { $kept } 件が保持されました
repo-commits-kept-first-picked = { $total }個のコミットのうち{ $kept }個を保持しました。最初のコミットが選択されます。これは結合する前のコミットがないためです。
repo-failed-at = { $name }は{ $time }で失敗した
repo-last-succeeded-at = { $name } は { $time } に最後に成功しました。
repo-fetch = フェッチ{ $remote }
repo-fetch-all = すべてフェッチ
repo-no-matching-fetch-recorded-in-this = この GitCraft セッションでマッチするフェッチが記録されていません。
repo-create-branch = ブランチを作成
repo-rename-branch = ブランチの名前を変更
repo-delete-branch = ブランチを削除
repo-checkout = チェックアウト
repo-set-upstream = アップストリームを設定
repo-fetch-2 = フェッチ
repo-pull = プル
repo-push = プッシュ
repo-merge = マージ
repo-abort-merge = マージ中止
repo-rebase = リベース
repo-commit = コミット
repo-pop-stash = Stash pop
repo-apply-stash = スタッシュ適用
repo-create-branch-from-stash = スタッシュからブランチを作成
repo-discard-changes = 変更を破棄
repo-delete-file = ファイルを削除
repo-download-lfs-object = LFS オブジェクトをダウンロード
repo-restore-lfs-working-file = LFS 作業ファイルを復元
repo-update-submodule-url = サブモジュール URL を更新
repo-git-operation = Git 操作
repo-staging = ステージング…
repo-staging-all-changes = すべての変更をステージ化…
repo-unstaging = アンステージ…
repo-unstaging-all-changes = 全ての変更のアンステージ…
repo-updating = 更新中…
repo-fetching = フェッチ…
repo-fetching-history = 履歴のフェッチ中…
repo-pulling = プル中…
repo-pushing = プッシュ中…
repo-pushing-tag = タグをプッシュ…
repo-deleting-remote-tag = リモートタグを削除…
repo-committing = コミット…
repo-checking-out = 切り替え中…
repo-checking-out-remote-branch = リモートブランチをチェックアウト…
repo-merging = マージ中…
repo-rebasing = リベーシング…
repo-downloading-lfs-object = LFS オブジェクトをダウンロード中…
repo-restoring-lfs-working-file = LFS ワーキングファイルを復元…
repo-stashing = スタッシュ…
repo-working = ワーキング…
repo-the-repository-read-stopped-unexpectedly = リポジトリの読み込みが予期せずに停止しました。
repo-gitcraft-stopped-receiving-file-change-events = GitCraft はシステムからファイル変更イベントを受け取ることを停止しました。そのため、システム外で行われた変更は、更新するまで表示されない可能性があります。: { $error }
repo-changes-made-outside-gitcraft-wont-show = GitCraft 外で行った変更は、更新するまで表示されません: { $error }
repo-the-repository-is-no-longer-open = リポジトリはもはや開いていません。
repo-choose-what-to-do-with-your = { $target }をチェックアウトする前に、未コミットの変更をどうするかを選択してください。

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    変更を適用します：互換性のある編集を適用し、ステージ済みのファイルをステージ済みのままにします。

repo-checkout-stash-and-commit =
    { "" }

    スタッシュ: ステージされた、ステージされていない、トラッキングされていない作業を名前付けされたスタッシュに保存します。

    次にコミットする: 現在のブランチに留まり、コミットパネルを開きます。

repo-checkout-discard-details =
    { "" }

    削除: 変更を確認した後に未コミットの変更を削除します。

repo-local-changes-block-checkout = ローカル変更ブロックチェックアウト
repo-switch-with-uncommitted-changes = 未コミットの変更を切り替えますか？
repo-bring-changes = 変更を取り込む
repo-stash-and-continue = スタッシュして続行
repo-stash-and-switch = スタッシュして切り替え
repo-commit-first = まずコミット
repo-discard-and-switch = 捨ててスイッチ
repo-discard-changes-and-switch = 変更を破棄して切り替えますか？
repo-staged-unstaged-and-untracked-changes-will = ステージされた変更、ステージされていない変更、トラッキングされていない変 更は、{ $target }をチェックアウトする前に削除されます。GitCraftは、回復バックアップを保持します。
repo-pull-integrates-changes-from-your-configured = { " " }プルは設定されたアップストリームからの変更を統合し、最初にローカルの編集をスタッシュするように求める場合があります。

repo-the-remote-branch-has-commits-you =
    リモートブランチに、まだ持っていないコミットがあります。最新の参照を確認するために{ $remote }をフェッチしてください。{ $pull }

    Force Pushは{ $branch }を{ $remote }/{ $destination }に送信し、レビュー済みのリモート先端を置き換えます。リモートが再度変更された場合、Gitは更新を拒否します。

repo-push-rejected = プッシュ拒否
repo-fetch-remote = リモートフェッチ
repo-force-push = 強制プッシュ
repo-no-remote-to-push-to = プッシュ先リモートなし
repo-this-repository-has-no-remote-to = このリポジトリにはプッシュ先のリモートがありません。追加しますか？既存のURLを接続するか、接続されているホスティングアカウントでリポジトリを作成します。
repo-add-remote = リモートを追加
repo-update-push-destination = プッシュ先を更新
repo-the-remote-or-push-destination-needs = リモートまたはプッシュ先について、新しいレビューが必要です。リモートをフェッチし、宛先とその最新のコミットを確認してから、新しい状態をレビューするためにPushを再試行します。統合を妨げるローカルの編集を一時的にスタッシュする方法について、プルがガイドします。
repo-fetch-remotes = リモートをフェッチ
repo-remote-rejected-the-push = リモートはプッシュを拒否しました

repo-review-the-servers-reason-and-use =
    サーバーの理由を確認し、許可された宛先を使用するか、記載された要件を解決してから再試行してください。

    { $details }

repo-open-terminal = ターミナルを開く
repo-local-changes-block-the-pull = ローカルの変更がプルをブロック
repo-stash-and-pull = スタッシュ・アンド・プル
repo-ssh-found-a-different-key-than = SSH はこのホストに保存されている鍵とは異なる鍵を見つけました。サーバ管理者に新しいフィンガープリントを確認してもらい、確認したら SSH の known_hosts ファイルのホストのエントリを更新して Git コマンドを再試してください。
repo-ssh-could-not-verify-the-servers = SSH はサーバのアイデンティティを検証できませんでした。ホストまたはサーバ管理者に予想されるフィンガープリントを確認してください。ターミナルで Git コマンドを再試して、表示されたフィンガープレートが一致する場合のみ鍵を受け入れてください。

repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH によって報告されたフィンガープリント: { $fingerprint }

repo-ssh-host-key-changed = SSH ホスト鍵が変更されました
repo-ssh-host-key-needs-verification = SSH ホスト鍵の検証が必要です
repo-working-in-repositories = { $count }のリポジトリで作業中…
repo-removed-orig-backup-files = { $count }個の.origバックアップファイルを削除しました
repo-squash-merge-into = { $branch }を{ $into }にスクワッシュマージ
repo-all = すべて
repo-changes = 変更
repo-behind = 遅れている
repo-missing = 欠落
repo-workspace = ワークスペース
repo-add-from-hosting-services = ホストサービスから追加
repo-close = 閉じる
repo-search-repositories = リポジトリを検索
repo-clone-with = クローン
repo-for-newly-added-repositories = 追加されたリポジトリの
repo-no-hosting-account-is-connected-connect = ホストアカウントが接続されていません。リポジトリを表示するには、設定で GitHub、GitLab、Bitbucket、Azure DevOps を接続してください。
repo-loading-repositories = リポジトリを読み込み中…
repo-no-repositories = リポジトリなし
repo-private = プライベート
repo-add-count-repositories = { $count } のリポジトリを追加
repo-clone-after-adding = 追加後にクローン
repo-open-integrations = オープンインテグレーション
repo-select-at-least-one-repository = 少なくとも一つのリポジトリを選択してください
repo-added-repositories-to-workspace = ワークスペースに { $count } のリポジトリを追加しました
repo-repositories-already-in-the-workspace = { $count } 個のリポジトリは既にワークスペースにあります
repo-choose-where-to-clone-the-new = 新しいリポジトリをクローンする場所を選択
repo-this-workspace-no-longer-exists = このワークスペースはもはや存在しません。
repo-change-workspace-colour = ワークスペースの色を変更
repo-workspace-colour = ワークスペースの色
repo-colour = { $number }色
repo-export = エクスポート
repo-save-this-workspace-as-a-file = このワークスペースを共有またはバックアップ用にファイルとして保存します
repo-add-a-folder-a-remote-url = フォルダ、リモート URL、ホストリポジトリを追加
repo-add-repositories = リポジトリを追加

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
               *[other] { $count }件のコンフリクト
            }
        [changes] 変更あり { $count } 件
        [behind] 遅れている { $count } 件
       *[missing] 欠落 { $count } 件
    }

repo-read-branch-and-working-copy-status = ブランチとワーキングコピーのステータスを再度確認します
repo-refresh = 更新
repo-fetch-every-cloned-repository = クローンしたすべてのリポジトリをフェッチ
repo-pull-all = すべてプル
repo-pull-every-cloned-repository = クローンしたすべてのリポジトリをプル
repo-open-all = すべて開く
repo-open-every-cloned-repository-in-tabs = クローンされたすべてのリポジトリをタブで開きます
repo-clone-missing = クローンが欠けている
repo-clone-the-missing-repositories-that-have = 保存されたリモートがある不足しているリポジトリをクローンします
repo-this-workspace-has-no-repositories-yet = このワークスペースにはまだリポジトリがありません。フォルダまたはリモート URL を追加してください。
repo-no-repositories-to-show = 表示するリポジトリがありません。
repo-no-repositories-match-this-search-or = この検索またはフィルタに合うリポジトリはありません。
repo-choose-where-to-clone-the-missing = 欠けているリポジトリをクローンする場所を選択
repo-removed-the-repository-from-the-workspace = ワークスペースからリポジトリを削除しました
repo-choose-where-to-clone-the-repository = リポジトリをクローンする場所を選択
repo-choose-the-repository-folder = リポジトリフォルダを選択
repo-export-workspace = ワークスペースをエクスポート
repo-gitcraft-workspace = GitCraft ワークスペース
repo-could-not-write-the-workspace = ワークスペースに書き込めませんでした: { $error }
repo-exported-the-workspace-to = ワークスペースを { $file } にエクスポートしました
repo-choose-a-gitcraft-workspace-file = GitCraft ワークスペースファイルを選択
repo-imported-repositories-into = { $count } のリポジトリを { $name } にインポートしました
repo-remote-url = リモート URL
repo-local-folder = ローカルフォルダ
repo-add-a-local-folder-a-remote = ローカルフォルダ、後でクローンするリモート URL、または GitCraft で既に開いているリポジトリを追加します。
repo-browse-hosted-repositories = ホストされているリポジトリをブラウズ…
repo-add = 追加
repo-enter-a-repository-url-or-path = コマンドオプションなしでリポジトリのURLまたはパスを入力します
repo-is-not-a-git-repository = { $folder }は Git リポジトリではありません
repo-choose-a-folder-enter-a-remote = フォルダを選択、リモートを入力、またはリポジトリを選択
repo-choose-a-repository-to-add = 追加するリポジトリを選択
repo-no-missing-repository-has-a-saved = 見つからないリポジトリにはリモートが保存されていません。「場所を見つける…」で既存のフォルダーを関連付けてください。
repo-every-repository-in-this-workspace-is = このワークスペース内のすべてのリポジトリはすでにこのマシン上にあります
repo-cloning-repositories = { $count } のリポジトリをクローン…
repo-cloned-but-workspace-changed = { $total } のリポジトリのうち { $count } をクローンしましたが、その間にワークスペースが変更されました。クローン数: { $locations }
repo-cloned-of-total = { $total } のリポジトリのうち { $count } をクローンしました
repo-cloned-of-total-with-errors = { $total }個のリポジトリを{ $count }個クローンしました。{ $errors }
repo-has-a-different-origin = { $folder }は別の起源（{ $remote }）
repo-linked = { $name }とリンク
repo-not-cloned = クローンされていません
repo-folder-not-found = フォルダが見つかりません
repo-checking = 確認中…

repo-double-click-to-open =
    { $remote }
    { $path }
    ダブルクリックで開く

repo-double-click-to-open-2 =
    { $subtitle }
    ダブルクリックで開く

repo-open-repository = リポジトリを開く
repo-fetch-repository = フェッチリポジトリ
repo-pull-repository = リポジトリをプル
repo-open-in-file-manager = ファイルマネージャで開く
repo-remove-from-workspace = ワークスペースから削除
repo-clone-this-repository = このリポジトリをクローン
repo-clone = クローン
repo-use-a-folder-that-already-has = このリポジトリが既にあるフォルダを使う
repo-locate = 場所を見つける…
repo-unavailable = 利用不可
repo-conflicts = 紛争
repo-clean = クリーン
repo-undo-pick = 変更を元に戻す
repo-redo-pick = 変更をやり直す
repo-next-unpicked = 次の未解決ブロック
repo-search-output = 出力中を検索
repo-confirm-output-link = コンフリクト出力からのこのリンクをブラウザで開きますか？
