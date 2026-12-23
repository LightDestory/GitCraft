core-git-the-branch-commit-or-push-destination = リモートを確認した際に、ブランチ、コミット、またはプッシュ先が変更されました。
core-git-force-push-requires-a-local-branch = 強制プッシュにはローカルブランチが必要です。
core-git-the-current-branch-is-no-longer = 現在のブランチはもはや利用できません。
core-git-set-a-single-push-destination-for = 強制プッシュの前に、このブランチのための単一のプッシュ先を設定します。
core-git-this-push-mapping-requires-an-explicit = このプッシュマッピングは，フォースプッシュの前に明示的な目的地を必要とする。
core-git-the-push-destination-could-not-be = プッシュ先を解決できませんでした。
core-git-force-push-requires-a-branch-destination = フォースプッシュはブランチ先を必要とします。
core-git-force-push-requires-one-explicitly-reviewed = 強制プッシュには、明示的にレビューされたプッシュURLが必要です。

core-git-enter-a-name =
    { $kind ->
        [branch] ブランチ名を入力してください。
       *[tag] タグ名を入力してください。
    }

core-git-unknown-git-reference-type = 未知の Git 参照タイプ。

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] 有効なブランチ名を入力してください。Git は前のダッシュといくつかの文字を保留します。
       *[tag] 有効なタグ名を入力してください。Git は前のダッシュといくつかの文字を保留します。
    }

core-git-no-local-changes-to-save = 保存するローカル変更なし
core-git-there-are-no-changes-to-discard = 削除する変更はありません。
core-git-resolve-the-conflicts-in-working-changes = 作業中の変更のコンフリクトを解決します。スタッシュは保持されています。
core-git-pulled-successfully-but-reapplying-your-local = 引き出しに成功しましたが、ローカルの変更を再適用すると、コンフリクトが発生しました。
core-git-checkout-and-restore-stashed-changes = { $to } にチェックアウトし、スタッシュされた変更を復元します。
core-git-undo-checkout = { $to } をチェックアウト
core-git-create-branch = { $name }ブランチを作る
core-git-delete-branch = ブランチ { $name } を削除
core-git-undo-rename-branch = { $from } を { $to } にリネーム
core-git-create-tag = タグ{ $name }を作成
core-git-undo-reset = リセット
core-git-delete-tag = タグ{ $name }を削除
core-git-discard-changes = 変更を破棄
core-git-undo-history-exceeds-the-storage-limit = Undo履歴がストレージ制限を超えています。
core-git-undo-history-is-not-a-regular-file = Undo履歴が通常のファイルではありません。
core-git-invalid-undo-storage-path = 無効なアンダウストレージパス。
core-git-operation-branch = ブランチ
core-git-operation-checkout = チェックアウト
core-git-operation-cherry-pick = チェリーピック
core-git-operation-commit = コミット
core-git-operation-configuration = 設定
core-git-operation-fetch = フェッチ
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = 検査
core-git-operation-merge = マージ
core-git-operation-other = その他
core-git-operation-patch = パッチ
core-git-operation-pull = プル
core-git-operation-push = プッシュ
core-git-operation-rebase = リベース
core-git-operation-remote = リモート
core-git-operation-repository-setup = リポジトリ設定
core-git-operation-revert = 元に戻す
core-git-operation-stage = ステージ
core-git-operation-stash = スタッシュ
core-git-operation-submodule = サブモジュール
core-git-operation-tag = タグ
core-git-operation-undo = 元に戻す
core-git-operation-working-changes = ワーキング・チェンジ
core-git-operation-worktree = ワークツリー
core-git-save-undo-history = 元に戻す履歴を保存
core-git-cancelled = キャンセル済み
core-git-finish-or-abort-the-current-merge = スタッシュする前に、現在のマージ、リベース、またはリプレイを完了または中止してください。コンフリクト状態は保持されています。
core-git-choose-how-to-handle-your-uncommitted = チェックアウトする前に、未コミットの変更の処理方法を選択してください。

core-git-could-not-save-local-changes-in =
    スタッシュにローカルの変更を保存できませんでした。

    { $message }

core-git-could-not-verify-the-stash-git = 作成された Git のスタッシュを検証できませんでした。切り替える前にスタッシュを確認してください。
core-git-your-local-changes-are-saved-in = ローカルの変更はスタッシュ { $name } に保存されています。
core-git-is-no-longer-available-refresh-the = { $ref_name } はもはや利用できません。リポジトリを更新してもう一度試してください。
core-git-squashed-review-and-commit-the-staged = { $ref_name } をスクワッシュ; ステージ化された変更を検証し、コミット
core-git-merged = { $ref_name } がマージされました
core-git-the-checkout-target-is-unavailable-refresh = チェックアウト先が利用できません。リポジトリを更新して再試行してください。
core-git-already-checked-out = 既にチェックアウト{ $target }
core-git-changes-before-checking-out = チェックアウト前の変更{ $target }
core-git-checked-out = { $target }をチェックアウト

core-git-local-changes-block-this-checkout =
    ローカルの変更がこのチェックアウトをブロックしています。

    { $message }

core-git-that-remote-branch-is-no-longer = リモートのブランチはもはや利用できません。リポジトリを更新してもう一度試してください。
core-git-local-branch-does-not-track-create = ローカルブランチ '{ $local }' は '{ $remote_branch }' を追跡しません。選択したリモートコミットから別の名前のローカルブランクを作成するか、チェックアウトする前に明示的にアップストリームを変更してください。
core-git-changes-before-checking-out-2 = チェックアウト前の変更{ $remote_branch }
core-git-the-local-branch-changed-during-checkout = ローカルのブランチはチェックアウト中に変更されました。更新してやり直してください。

core-git-the-local-branch-is-checked-out =
    { $error }

    ローカルブランチ { $local } がチェックアウトされています。

core-git-the-local-branch-changed-during-the = ローカルのブランチはファストフォワード中に変更されました。更新して現在の状態を確認してください。
core-git-checked-out-and-fast-forwarded-it = { $local }をチェックアウトして { $remote_branch }にファストフォーワード
core-git-fast-forwarded-to = { $local } を { $remote_branch } へファストフォワード
core-git-undo-fast-forward = { $branch } を早送り
core-git-checked-out-2 = { $local }をチェックアウト
core-git-is-already-up-to-date-with = { $local }は既に{ $remote_branch }と最新です。
core-git-is-ahead-of = { $local } が { $remote_branch } より進んでいます。
core-git-has-diverged-from-merge-or-rebase = { $local } は { $remote_branch } から分岐しました。合併またはリベースして統合してください。
core-git-checked-out-3 = { $local } をチェックアウトしました。{ $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } はチェックアウト中に変更され、{ $local } はリンクされていません。リンクするには、チェックアウトを再度行ってください。
core-git-could-not-be-linked-to = { $message } { $local } は { $remote_branch } にリンクできませんでした: { $detail }
core-git-linked-to = { $local } を { $remote_branch } にリンクしました。{ $message }
core-git-choose-a-parent-of-this-merge = このマージコミットの親を選択してください (1–{ $count })。
core-git-cherry-picked-commit = チェリーピックコミット
core-git-reverted-commit = 取り消しコミット
core-git-the-selected-stash-no-longer-exists = 選択したスタッシュは存在しません。スタッシュリストを更新して再試行してください。
core-git-staged = ステージ済み
core-git-unstaged = 未ステージ
core-git-staged-all-changes = すべての変更をステージ
core-git-unstaged-all-changes = すべての変更を未ステージ
core-git-the-file-has-no-containing-folder = ファイルに親フォルダがありません。
core-git-only-regular-files-inside-the-current = 削除できるのは、現在の作業ディレクトリ内の普通のファイルのみです。
core-git-this-file-is-no-longer-in = このファイルはもはや作業中の変更に含まれていません。削除する前に更新してください。
core-git-could-not-delete = { $file }を削除できません: { $error }
core-git-deleted-from-the-working-directory = ワーキングディレクトリから { $file } を削除しました
core-git-the-working-changes-no-longer-match = 作業中の変更はもはやこのプレビューに一致しません。廃棄する前に再度確認してください。
core-git-restored-discarded-changes = 廃棄された変更を復元
core-git-resolve-and-stage-every-conflicted-file = コミットする前にすべての衝突ファイルを解決し、ステージに入れます。 すべてコミットは衝突を自動的に解決できません。
core-git-type-a-commit-summary-first = まずコミットの要約を入力します
core-git-amend-commit = コミットを修正
core-git-undo-commit = コミット
core-git-amended-previous-commit = 前のコミットを修正
core-git-committed = コミット済み
core-git-the-pull-request-has-an-invalid = プルリクエストのソースコミットが無効です。
core-git-the-pull-request-changed-during-checkout = チェックアウト中に pull 要求が変更されました。更新してやり直してください。
core-git-checked-out-the-pull-requests-source = プルリクエストのソースコミットをチェックアウトしました。

core-git-created-branch-but-could-not-check =
    { $name } のブランチを作成しましたが、チェックアウトできませんでした。

    { $message }

core-git-created-and-checked-out = { $name } を作成し、チェックアウトしました。
core-git-created-branch = ブランチ { $name } を作成しました
core-git-the-local-branch-is-protected-or = ローカルブランチは保護されているか、もはやマージされたコミットと一致しない。
core-git-deleted = { $name }を削除しました
core-git-the-remote-branch-is-no-longer = リモートのブランチはもはや設定されていません。
core-git-the-remote-branch-name-is-invalid = リモートのブランチ名が無効です。
core-git-deleted-2 = { $remote_branch } を削除しました
core-git-the-branchs-upstream-changed-refresh-and = アップストリームのブランチが変更されました。更新してやり直してください。
core-git-the-branchs-upstream-configuration-has-several = アップストリームのブランチの設定にはいくつかのエントリがあります。リモートのブランチを削除する前にこれを修正してください。
core-git-the-branchs-upstream-isnt-a-remote = 上流のブランチはリモートのブランチではない。
core-git-pushes-to-several-or-no-addresses = { $remote } が複数のアドレスまたは何もアドレスにプッシュします。{ $remote_branch } は別途削除してください。
core-git-could-not-check-s-default-branch = { $remote } のデフォルトブランチを確認できませんでした。何も削除されませんでした。: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } がデフォルトブランチを報告しないため、何も削除されませんでした。{ $remote_branch } は別途削除してください。
core-git-is-the-remotes-default-branch-delete = { $remote_branch } はリモートのデフォルトのブランチです。{ $name } のみを削除するか、まずホストサービスのデフォートのブランチを変更してください。
core-git-deleted-locally-could-not-delete = { $name } をローカルで削除しました。{ $remote_branch } は削除できませんでした。: { $message }
core-git-deleted-and = { $name }・{ $remote_branch }廃止
core-git-renamed-to = { $old } を { $new } にリネーム
core-git-created-tag = タグ{ $name }作成者
core-git-deleted-tag = 削除されたタグ{ $name }
core-git-choose-a-valid-tag-name = 有効なタグ名を選択してください。
core-git-the-selected-remote-no-longer-exists = 選択したリモートはもはや存在しません。
core-git-local-tag-no-longer-exists = ローカルタグ{ $name }はもはや存在しない。

core-git-pushed-tag =
    { $action ->
        [delete] { $remote } からタグ { $name } を削除しました
       *[push] タグ { $name } を { $remote } にプッシュしました
    }

core-git-fetched-all-remotes = すべてのリモートをフェッチしました
core-git-check-out-a-local-branch-before = プルする前にローカルブランチをチェックアウトしてください。
core-git-set-an-upstream-branch-before-pulling = 引き出す前にアップストリームブランチを設定します。
core-git-pulled-fast-forward-only = 引き出し (ファストフォワードのみ)
core-git-pulled-rebase = プル (リベース)
core-git-pulled = プル
core-git-pull-local-branch = pull (ローカルブランチ)
core-git-review-the-branch-and-destination-again = 強制的にプッシュする前に、ブランチと目的地を再確認してください。
core-git-the-branch-commit-push-destination-or = 確認後、ブランチ、コミット、プッシュ先、またはリモートの先端が変更されました。プッシュを再度確認してください。
core-git-pushed-the-reviewed-commit = レビュー済みのコミットをプッシュしました
core-git-push-is-not-available-when-in = プッシュは分離した HEAD 状態では利用できません
core-git-this-repository-has-no-remote-to = このリポジトリにはプッシュするリモートのリポジトリーがありません。まず一つ追加してください。
core-git-pushed-2 = { $branch } をプッシュしました
core-git-force-pushed = { $name } を強制プッシュしました
core-git-local-branch-no-longer-exists = ローカルブランチ { $branch } は存在しません。
core-git-choose-a-server-remote-for-this = プッシュする前に、このブランチのリモートサーバを選択してください。
core-git-the-branch-upstream-must-point-to = アップストリームブランチがリモートブランチを指していません。
core-git-the-branch-no-longer-exists = ブランチはもはや存在しない。
core-git-the-branchs-upstream-changed-during-the = フェッチ中にブランチのアップストリームが変更されました。もう一度試してください。
core-git-the-branch-or-its-upstream-no = ブランチや上流はもはや存在しない。
core-git-is-up-to-date-with = { $branch } は { $ref_name } と最新の状態です
core-git-stashed-changes = スタッシュした変更
core-git-finish-or-abort-the-current-git = ハングをスタッシュする前に、現在のGit操作を完了または中止してください。
core-git-stashed-the-selected-changes = 選択した変更をスタッシュしました
core-git-popped-stash = スタッシュをポップしました
core-git-applied-stash = スタッシュを適用しました
core-git-created-from-stash = スタッシュから { $name } を作成しました
core-git-resolve-the-unmerged-files-before-deleting = スタッシュを削除する前に、マージされていないファイルを解決してください。
core-git-deleted-stash = スタッシュを削除しました
core-git-choose-a-soft-mixed-or-hard = ソフト、ミックス、ハードリセットを選択します。
core-git-reset-branch = リセットブランチ
core-git-rebase-onto = { $ref_name }にリベース
core-git-rebased-onto = { $ref_name } にリベースしました
core-git-the-git-operation-changed-review-the = Git 操作が変更されました。中止する前に現在の状態を確認してください。
core-git-merge-aborted = マージ中止
core-git-unsupported-recovery-command = サポートされていない復元コマンド。
core-git-git-operation-updated = Git 操作を更新
core-git-rebase-aborted = リベース中止
core-git-rebase-paused-amend-or-split-the = リベースを一時停止しました。コミットを修正または分割し、リベースを続けるを選択してください。
core-git-undo-rebase = リベース
core-git-rebase-continued = リベースを続行
core-git-skipped-commit = スキップされたコミット
core-git-remote-refs-changed = リモートの ref が変更されました
core-git-reset-the-current-bisect-before-starting = 他の二分割を開始する前に現在の二分切れをリセットします。
core-git-no-bisect-is-in-progress = bisect は実行中ではありません。
core-git-finish-the-current-git-operation-and = 現在のGit操作を完了し、追跡中の変更をコミットまたはスタッシュしてから行ってください。
core-git-choose-a-commit-for-this-bisect = この二分割ステップのコミットを選択します。
core-git-git-could-not-resolve-the-selected = Git は選択したコミットを解決できませんでした。
core-git-choose-a-known-good-ancestor-of = 不正なコミットの既知の良い先祖を選択します。
core-git-the-first-bad-commit-is-known = 最初の不正なコミットが知られています。終了するにはこの二分割をリセットしてください。
core-git-unknown-bisect-action = 不明なbisectアクション。
core-git-bisect-reset = ビセクトをリセット
core-git-bisect-updated = Bisect 完了
core-git-repository-maintenance-completed = リポジトリのメンテナンスが完了しました
core-git-commit-graph-updated = コミットグラフを更新
core-git-choose-a-supported-maintenance-task = サポートされているメンテナンスタスクを選択します。
core-git-choose-an-existing-remote = 既存のリモートを選択します。
core-git-this-fetch-option-is-no-longer = このフェッチオプションは選択したリモートに対してはもはや利用できません。
core-git-fetched-repository-history = リポジトリの履歴を取得
core-git-fetched = { $remote } 回検索: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
               *[other] { $count }ブランチ更新
            }
        [added]
            { $count ->
               *[other] { $count }ブランチを新設
            }
       *[deleted]
            { $count ->
               *[other] { $count }のブランチを削除しました
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote } からフェッチされました: リモートブランチはすでに最新です
core-git-fetched-2 = { $remote } をフェッチしました
core-git-remote-updated = リモートが更新されました
core-git-removed-remote = リモート { $name } を削除しました
core-git-worktree-created-at = { $path } にワークツリーを作成しました
core-git-worktree-locked = ワークツリーをロックしました
core-git-worktree-unlocked = ワークツリーのロックを解除しました
core-git-submodule-added = サブモジュールが追加されました
core-git-submodules-updated = サブモジュールが更新されました
core-git-updated-the-submodule-url = サブモジュールの URL を更新しました
core-git-the-submodule-has-local-work-commit = サブモジュールにローカルワークがあります。削除する前に、コミット、スタッシュ、またはバックアップしてください。
core-git-the-submodule-folder-contains-local-files = サブモジュールフォルダにローカルファイルが含まれています。削除する前にバックアップしてください。
core-git-removed-submodule = サブモジュール { $path } を削除しました
core-git-its-upstream-changed = { $branch } (アップストリームが変更されました)
core-git-deleted-branches = { $count }個のブランチが削除されました
core-git-could-not-delete-2 = 削除できませんでした: { $failed }
core-git-opening-in-the-diff-tool = diffツールで{ $file }を開く
core-git-opening-in-the-merge-tool = マージツールで{ $file }を開いています
core-git-the-branch-changed-while-recompose-was = Recompose が開いている間にブランチが変更されました。変更を再確認してください。
core-git-the-staged-files-changed-while-recompose = Recomposeが開いている間にステージ済みのファイルが変更されました。変更を再度確認してください。
core-git-the-proposed-commits-no-longer-cover = 提案されたコミットは、再構成するファイルをもはやカバーしない。
core-git-partially-composed-commits = 部分的に作成されたコミットは
core-git-commit-of-completed-commits-remain-and = コミット { $number }/{ $total }: { $message }。完了したコミットは残り、元に戻すことができます。
core-git-the-recomposed-tree-differs-from-the = 再構成されたツリーがオリジナルと異なります
core-git-composed-commits = { $count } つのコンポジットコミット
core-git-created-commits = { $count } 件のコミットを作成しました
core-git-stash-the-selected-rename-by-itself = 選択したリネームをスタッシュします
core-git-discard-the-selected-rename-by-itself = 選択したリネームを単独で破棄します。
core-git-stashed-rename-to = リネームを{ $destination }にスタッシュ
core-git-stashed-1-file = 1ファイルスタッシュしました
core-git-cannot-stash-changes-one-of-the = 変更をスタッシュできません - スタッシュするファイルの中に変更がないファイルがあります。
core-git-stashed-files = { $count }ファイルスタッシュしました
core-git-commit-or-unstage-your-staged-changes = スタッシュされたファイルを適用する前に、ステージ済みの変更をコミットするか未ステージ化してください。
core-git-stash-or-commit-the-current-changes = スタッシュされたバージョンを適用する前に、現在の変更を{ $path }にスタッシュまたはコミットしてください。
core-git-took-from-the-stash = スタッシュから{ $path }を取得しました
core-git-that-change-could-not-be-found = その変更はコミットに見つかりませんでした。
core-git-could-not-revert-the-hunk-has = ハンクを復元できませんでした: { $error } ({ $file } はそのコミット以来変更されました)
core-git-revert-hunk-in = { $file }のハックをリバート
core-git-reverted-the-change-in-it-is = { $file } の変更を元に戻しました。これは未コミットの変更です
core-git-the-hunk-could-not-be-reverted = { $file } が変更されたため、ハングを元に戻すことができません: { $error }
core-git-patch-applied = パッチが適用されました
core-git-git-lfs-enabled-for-this-repository = このリポジトリに対して Git LFS を有効にしました
core-git-lfs-now-tracks = LFSは{ $pattern }号線を追跡
core-git-lfs-no-longer-tracks = LFS は { $pattern } を追跡していません
core-git-lfs-files-downloaded = ダウンロードした LFS ファイル
core-git-download-lfs-object = LFS オブジェクトをダウンロード
core-git-lfs-object-downloaded-to-the-local = ローカルキャッシュにダウンロードされた LFS オブジェクトName
core-git-restore-lfs-file = LFS ファイルを復元
core-git-restored-the-lfs-working-file = LFSの作業ファイルを復元しました
core-git-cache-cleanup-requires-a-remote-that = キャッシュクリーニングには、Git LFS バッチ検証をサポートするリモートが必要です。
core-git-the-lfs-cache-changed-preview-cleanup = LFS キャッシュが変更されました。削除する前に再びプレビューしてください。
core-git-git-lfs-cache-cleaned-up = Git LFS キャッシュをクリーンアップ
core-git-locked = ロックド{ $path }
core-git-unlocked = { $path } のロックを解除しました
core-git-added-to-gitignore = .gitignore に { $pattern } を追加しました
core-git-sparse-checkout-updated = 稀なチェックアウトを更新しました
core-git-sparse-checkout-turned-off = スパースチェックアウトをオフにしました
core-git-gitflow-has-been-initialized = Gitflow が初期化されました

core-git-started =
    { $kind ->
        [feature] 機能 '{ $name }' を開始しました
        [release] リリース '{ $name }' を開始しました
       *[hotfix] ホットフィックス '{ $name }' を開始しました
    }

core-git-a-branch-or-tag-changed-after = レビュー後にブランチまたはタグが変更されました。Gitflowの最終プレビューを再度開いてください。

core-git-finished =
    { $kind ->
        [feature] 機能 '{ $name }' を完了しました
        [release] リリース '{ $name }' を完了しました
       *[hotfix] ホットフィックス '{ $name }' を完了しました
    }

core-git-choose-a-commit-on-the-checked = 修正するためにチェックアウトしたブランチ上のコミットを選択してください。
core-git-finish-the-current-git-operation-before = 修正コミットを作成する前に、現在の Git 操作を終了します。
core-git-fixup-commit = fixupコミット
core-git-created-fixup-commit-from-staged-changes = ステージ済み変更からフィクスアップコミットを作成しました。
core-git-the-branch-tip-or-base-changed = このプラン作成後にブランチ、先端、またはベースが変更されました。プランナーを再開し、現在の履歴を確認してください。
core-git-interactive-rebase = インタラクティブリベース
core-git-rebase-complete = リベースが完了しました
core-git-the-rebase-paused-check-conflicts-or = リベースが一時停止しました。 コンフリクトや Git アクティビティログを確認し、続行、スキップ、またはリベースを中止します。
core-git-the-cherry-pick-target-changed-review = チェリーピックの対象が変更されました。選択したコミットを再度確認してください。
core-git-interactive-cherry-pick = インタラクティブなチェリーピック
core-git-cherry-pick-complete = チェリーピックが完了しました
core-git-choose-the-files-to-restore = 復元するファイルを選択します。
core-git-none-of-these-files-exist-in = これらのファイルは、そのコミットには存在しません。
core-git-the-changes-were-kept-in-stashes = 変更はスタッシュに保存されました。復元バックアップを保存できませんでした。: { $message }
core-git-restored-files-from = { $commit }から{ $count }ファイルを復元
core-git-choose-current-or-incoming-conflict-contents = 現在または取り込み中のコンフリクト内容を選択してください。
core-git-is-no-longer-an-unresolved-file = { $path } はもはや未解決ファイルではありません。変更を更新してください。
core-git-could-not-back-up = バックアップできませんでした { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    { $path } の復元中にエラーが発生しました: { $error }。元の内容は { $recovery } に保持されています

core-git-took-current = 現在のものを採用
core-git-took-incoming = 受信したものを採用
core-git-marked-resolved = 解決済みとしてマーク
core-git-marked-conflicted = コンフリクトをマークしました
core-git-conflict-content-cannot-be-decoded = コンフリクト内容にデコード不可能なバイトが含まれています。リポジトリのエンコーディングを選択するか、レビューされた出力を明示的にUTF-8に変換してください。
core-git-saved-and-resolved = { $file } を保存し、解決しました
core-git-the-branch-or-target-no-longer = ブランチまたはターゲットはもはや存在しません。リポジトリを更新してもう一度試してください。
core-git-fast-forwarded-to-2 = { $ref_name } を { $target } へファストフォワード
core-git-open-the-worktree-that-has-checked = ファストフォワードする前に、{ $ref_name }がチェックアウトされているワークツリーを開いてください。
core-git-cannot-be-fast-forwarded-to = { $ref_name }から{ $target }へは ファストフォーカスできません
core-git-upstream-removed = アップストリームを削除
core-git-now-tracks = { $branch }は{ $upstream }を追跡
core-git-stash-message-updated = スタッシュメッセージを更新しました
core-git-remote-added = リモートを追加しました

core-git-undo-discard =
    { $what ->
        [lines] { $file } の行を破棄
       *[hunk] { $file } のハングを破棄
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] 行をステージしました
               *[hunk] ハンクをステージしました
            }
        [unstage]
            { $what ->
                [lines] 行のステージを解除しました
               *[hunk] ハンクのステージを解除しました
            }
       *[discard]
            { $what ->
                [lines] 行を破棄しました
               *[hunk] ハンクを破棄しました
            }
    }
core-git-select-commits-to-cherry-pick = チェリーピックするコミットを選択してください
core-git-this-selection-includes-a-merge-commit = この選択にはマージコミットが含まれています。メインラインの親を選択するために個別にチェリーピックしてください。
core-git-cherry-picked-commits = Cherry が { $count } 件のコミットを選択しました
core-git-auto-fetch-timed-out-fetch-manually = 自動フェッチがタイムアウトしました。再試行するために手動でフェッチしてください。
core-git-auto-fetch-failed-fetch-manually-for = 自動フェッチが失敗しました。詳細については手動でフェッチしてください。
core-git-removed-stale-worktree-registration = 古いワークツリー登録を削除しました
core-git-this-worktree-is-no-longer-stale = このワークツリーは古くなっているか、Gitリンクが変更されました。削除を再度確認してください。
core-git-worktree-removed = ワークツリーを削除しました
core-git-this-worktree-or-its-branch-changed = このワークツリーまたはブランチが変更されました。削除を再度確認してください。
core-git-the-branchs-upstream-changed-refresh-and-2 = ブランチのアップストリームが変更されました。更新し、削除を再度確認してください。
core-git-could-not-delete-3 = { $message } { $branch }を削除できませんでした: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch } をローカルに削除しました。リモートのブランチを削除できませんでした。: { $detail }
core-git-deleted-4 = { $message } { $branch }を削除。
core-git-unresolved-changes-still-need-attention-in = { $operation }。未解決の変更はWorking Changesで対応が必要です。
core-git-working-tree-is-clean = { $operation }. 作業木は清潔です。
core-git-review-working-changes-staged-and-unstaged = { $operation }。作業中の変更を確認してください。{ $staged_count }件のステージ済みと{ $unstaged_count }件の未ステージの項目が残っています。
core-git-refresh-working-changes-to-verify-what = { $operation }。Working Changesを更新して残っている内容を確認してください。
core-git-stash-git-saved-the-local-tracked = スタッシュ · Gitがローカルの追跡変更を一時的に保存しました。
core-git-pull-integration-stopped-on-conflicts = プル · コンフリクトで統合が停止しました。
core-git-pull-the-command-stopped-see-the = プル · コマンドが停止しました。以下のGit出力を確認してください。
core-git-pull-the-branch-tip-stayed-the = プル · ブランチの先端は同じままです。
core-git-pull-updated-the-checked-out-branch = プル · チェックアウトされたブランチが更新されました。
core-git-reapply-git-hit-conflicts-and-kept = 再適用 · Gitでコンフリクトが発生し、Stashにコピーを保持しました。
core-git-reapply-git-hit-conflicts-look-in = 再適用 · Gitでコンフリクトが発生しました。保持されたコピーをStashで確認してください。
core-git-reapply-git-restored-the-local-changes = 再適用 · Gitがローカルの変更を復元しました。
core-git-reapply-git-did-not-report-a = 再適用 · Gitは復元の完了を報告しませんでした。
core-git-pull = プル· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = このスタッシュの変更を復元する前に、ステージ済みの変更をコミットまたは未ステージ化してください。
core-git-resolve-the-existing-conflicts-before-restoring = 別のスタッシュを復元する前に、既存のコンフリクトを解決してください。
core-git-the-stash-list-changed-select-the = スタッシュリストが変更されました。復元する前に再度スタッシュを選択してください。
core-git-git-could-not-restore-the-original = { $success }。Gitは元のステージング状態を復元できませんでした。
core-git-cannot-discard-changes-while-is-in = “{ $path }” が使われている間は変更を無視できません。これを使ってプログラムを終了し、やり直してください。

core-git-git-saved-a-backup-in-stashes =
    Git はクリーンアップに失敗する前に Stashes にバックアップを保存しました。いくつかの変更は既に削除されている可能性があります。
    { $message }

core-git-discarded-changes-a-backup-is-available = 変更を破棄しました。バックアップは アクション で利用できます。
core-git-discarded-changes-the-backup-was-kept = 変更を破棄しました。バックアップは Stashes に保存されました。
core-git-return-to-the-original-branch-and = この操作を取り消すかやり直す前に、元のブランチとコミットに戻ってください。リポジトリが変更されています。
core-git-this-branch-or-its-settings-changed = Undo後、このブランチまたはその設定が変更されました。削除を拒否します。
core-git-the-deleted-branch-or-its-settings = 削除されたブランチまたはその設定が外部で再作成されました。上書きを拒否します。
core-git-the-renamed-branch-moved-or-no = 名前を変更したブランチは移動されたか、もはや存在しません。
core-git-this-branch-has-changed-since-the = これは、このブランチが記録されたアクション以来変更され、新しいコミットを削除することを拒否しているためです。
core-git-return-to-the-created-branch-before = 作成前のブランチに戻ります。
core-git-return-to-the-original-checkout-before = ブランチ作成を再行する前に元のチェックアウトに戻ります。
core-git-return-to-the-branch-and-commit = このリセットを元に戻す、またはやり直す前に、リセットを実行したブランチとコミットに戻ってください。
core-git-stash-or-commit-your-changes-before = ハードリセットを元に戻す、またはやり直す前に、変更をスタッシュまたはコミットしてください。
core-git-the-working-tree-changed-after-undo = Undo後、ワークツリーが変更されました。この操作をやり直す代わりに、意図したファイルを再度破棄してください。
core-git-check-out-another-branch-before-undoing = これを 取り消すか やり直す前に 別のブランチをチェックアウトしてください。
core-git-the-branch-moved-after-this-fast = このファストフォワード後にブランチが移動しました。元に戻す、またはやり直すことはできません。
core-git-the-checkout-stash-is-no-longer = チェックアウトスタッシュはStashesにはありません。
core-git-could-not-find-the-checkout-stash = チェックアウトスタッシュが見つかりません: { $error }
core-git-the-working-tree-has-changes-or = ワーキングツリーに変更があるか、チェックアウトできませんでした。スタッシュは保持されました。
core-git-could-not-restore-the-checkout-stash = チェックアウトスタッシュを復元できませんでした。保持されました。{ $message }
core-git-restored-the-stashed-changes = スタッシュされた変更を復元しました
core-git-restored-the-stashed-changes-review-stashes = スタッシュされた変更を復元しました。保存されたコピーはStashesで確認してください。
core-git-nothing-to-undo = 取り消す操作がありません
core-git-undo-successful = Undo 成功: { $label }
core-git-undo-failed = Undo 失敗: { $message }
core-git-nothing-to-redo = 変更なし
core-git-redo-successful = Redo 成功: { $label }
core-git-redo-failed = Redo 失敗: { $message }
core-git-cannot-safely-verify-a-non-utf = Redoの非UTF-8ファイル名を確認できません。
core-git-saved-tag-target-invalid = 保存されたタグターゲットは無効です。タグは変更されていません。
core-git-persistent-undo-unavailable = { $path }:{ $error } で永続的な Undo を読み込めませんでした。既存のファイルは保存されます。ストレージを修正し、履歴を保存する前に GitCraft を再起動してください。
core-git-show-whitespace-changes-to-change-parts = この差分の一部をステージ、破棄、スタッシュ、またはリバートするために、すべての空白文字の変更を表示します。
core-git-select-paths-first = 少なくとも一つのファイルを選択してください。
core-git-resolution-saved-not-staged = ワーキングツリーに { $file } を保存しましたが、GitCraft は解決をステージできませんでした。ワーキングファイルとインデックスを確認してください。 { $message }
core-git-keep-one-commit = ブランチ全体を書き換える場合は、少なくとも 1 つのコミットを残してください。
core-git-empty-pick = このチェリーピックにはコミットする変更が残っていません。「コミットをスキップ」を選んで次に進んでください。
core-git-revert-side = { $subject } の取り消し
core-git-pick-paused = チェリーピックを一時停止しました。競合を解決して続行するか、このコミットをスキップしてください。
core-git-stash-path-collision = このスタッシュを復元する前に、{ $file } を移動するか名前を変更してください。スタッシュ内の未追跡ファイルが既存のパスを上書きしてしまいます。
core-git-discard-needs-history = 変更を破棄する前に GitCraft がファイルをバックアップできるよう、まず初回のコミットを作成してください。
core-git-push-reset-upstreams = このブランチには上流ブランチが複数あります。既存の上流設定を削除し、上流ブランチを 1 つ設定してからもう一度プッシュしてください。
core-git-pull-upstream-gone = 上流ブランチ { $upstream } が見つかりません。フェッチしてリモートブランチを更新するか、「アップストリームを設定」で別のブランチを選んでください。
