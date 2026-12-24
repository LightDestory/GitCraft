dialogs-cancel = キャンセル
dialogs-close = 閉じる
dialogs-the-file-dialog-couldnt-be-shown = ファイルダイアログを表示できませんでした。{ $reason }
dialogs-is-not-a-git-repository = { $path }は Git リポジトリではありません
dialogs-open-a-git-repository = Git リポジトリを開く
dialogs-where-to-clone-to = クローン先
dialogs-url = Url
dialogs-folder-name = フォルダ名
dialogs-suggested-from-the-repository-url = リポジトリ URL から提案
dialogs-destination = 目的地
dialogs-initialize-submodules = サブモジュールを初期化
dialogs-shallow-clone = シャロークローン
dialogs-commit-depth = コミットの深さ
dialogs-limit-history-by = 履歴を限定する
dialogs-since-date = 日付以来
dialogs-depth = 深さ
dialogs-how-many-commits-to-clone-from = ターゲットブランチからクローンするコミットの数。
dialogs-commits-older-than-this-date-will = この日付より古いコミットはクローンされません。
dialogs-branch-to-clone = クローンするブランチ
dialogs-default-branch = デフォルトのブランチ
dialogs-the-default-branch-is-usually-main = デフォルトブランチは通常 main または master ですが、別のブランチを指定できます。
dialogs-any-additional-flags-for-git-clone = git clone の追加フラグは、コマンドラインで入力した通りに入力してください。
dialogs-custom-flags = カスタムフラグ
dialogs-blobless-clone = Bloblessクローン
dialogs-fetch-file-contents-as-git-needs = Gitが必要とするファイル内容をフェッチ
dialogs-sparse-checkout = スパースチェックアウト
dialogs-one-path-per-line-only-these = 1行につき1パス。これらのパスのみがチェックアウトされます。これらがなければ、最上位フォルダのファイルのみがチェックアウトされます。
dialogs-paths-to-include = 含めるパス

dialogs-sparse-paths-example =
    例
    src/
    docs/
    README.md

dialogs-clone-with-url = URL をクローン
dialogs-clone-a-repo = リポジトリをクローン
dialogs-clone-a-repository = リポジトリをクローン
dialogs-enter-a-single-folder-name-inside = 選択したディレクトリ内に単一のフォルダ名を入力
dialogs-enter-a-valid-date-in-yyyy = 'YYYY-MM-DD'形式の有効な日付を入力
dialogs-date-cannot-be-in-the-future = 日付は未来にはならない
dialogs-enter-a-commit-depth-of-at = コミットの深さを少なくとも 1 に設定してください。
dialogs-clone-repository = リポジトリをクローン
dialogs-cloning = クローニング…
dialogs-clone-finished = クローン完了

dialogs-ssh-host-key-changed-verify-the =
    SSH ホストキーが変更されました。SSH known_hosts ファイルを更新する前に、新しいフィンガープリントをサーバ管理者に確認してください。
    { "" }

dialogs-ssh-could-not-verify-the-host =
    SSHホストの検証に失敗しました。ターミナルで再試行し、サーバー管理者にフィンガープリントを確認した後にのみキーを承認してください。
    { "" }

dialogs-select = 選択…
dialogs-name = ネーム
dialogs-initialize-in = 初期化先
dialogs-full-path = フルパス
dialogs-default-branch-name = デフォルトのブランチ名
dialogs-gitignore-template-optional = .gitignoreテンプレート（オプション）
dialogs-license-optional = ライセンス (オプション)
dialogs-initialize-with-lfs = LFSで初期化
dialogs-add-a-readme = README を追加
dialogs-local-only = ローカルのみ
dialogs-initialize-a-repo = リポジトリを初期化
dialogs-initialize-a-repository = リポジトリを初期化
dialogs-create-repository = リポジトリを作成
dialogs-creating = 作成中…
dialogs-remote-name = リモート名
dialogs-remote-url = リモート URL
dialogs-existing-url = 既存の URL
dialogs-add-a-remote = リモートを追加
dialogs-choose-a-remote-name-that-is = このリポジトリで使用されていないリモート名を選択
dialogs-check-out-a-local-branch-before = 公開する前にローカルブランチをチェックアウト
dialogs-attach-remote = リモートの追加

dialogs-branch-initial-push-will-be-available =
    ブランチ { $reference }
    初回プッシュは最初のコミット後に利用可能になります。

dialogs-local-branch-commit-destination-branch =
    ローカルブランチ { $reference }
    コミット { $commit }
    宛先ブランチ { $reference }

dialogs-service-destination-repository-visibility-local =
    サービス { $service }
    宛先 { $destination }
    リポジトリ { $name }
    可視性 { $visibility }
    ローカルリモート名 { $remote }

    { $branch }

dialogs-create-and-attach = 作成してアタッチ
dialogs-create-and-push = 作成とプッシュ
dialogs-review-hosted-publishing = レビューホスト出版
dialogs-back = バック
dialogs-connecting-remote = リモコンを接続中…
dialogs-creating-repository = リポジトリを作成中…
dialogs-retry-connection-and-push = 接続を再試み、プッシュ
dialogs-repository-created-and-branch-pushed = リポジトリを作成し、ブランチをプッシュしました
dialogs-repository-created-and-remote-attached = リポジトリが作成され、リモートがアタッチされました
dialogs-review-publishing = レビュー・パブリッシング
dialogs-repository-created = リポジトリを作成しました
dialogs-loading-destinations = ローディングデスティネーション…
dialogs-connect-your-account-to-create-a = { $service } アカウントを接続してリポジトリを作成します。
dialogs-no-destinations-are-available-for-this = この接続に対して目的地がありません。
dialogs-connect-account = アカウントを接続
dialogs-manage-connection = 接続を管理
dialogs-retry = 再試行
dialogs-no-matching-entries = 一致するエントリがありません。
dialogs-attach-an-existing-repository = 既存のリポジトリを追加
dialogs-repository-name = リポジトリ名
dialogs-create-a-hosted-repository = ホストリポジトリを作成
dialogs-workspace = ワークスペース
dialogs-project = プロジェクト
dialogs-owner = 所有者
dialogs-select-2 = 選択…
dialogs-visibility = 視認性
dialogs-description-optional = 説明 (オプション)
dialogs-browse = ブラウズ
dialogs-checking-destination = 目的地をチェック中…
dialogs-choose-a-parent-folder = 親フォルダを選択
dialogs-could-not-save-the-patch = パッチを保存できませんでした: { $error }
dialogs-patch = パッチ
dialogs-save-patch = パッチを保存
dialogs-patch-saved-to = { $file } にパッチを保存
dialogs-save-file-patch = ファイルパッチを保存
dialogs-choose-a-patch-to-preview = プレビューするパッチを選択
dialogs-private-github-repository = プライベートGitHubリポジトリ
dialogs-destination-branch = 目的地ブランチ
dialogs-patch-filename = パッチファイル名
dialogs-choose-a-private-repository-that-you = あなたが所有または管理しているプライベートリポジトリを選択します。パッチは選択したブランチの gitcraft-patches に追加されます。
dialogs-share-a-private-patch = プライベートパッチを共有
dialogs-review-patch = レビューパッチ
dialogs-checking-the-destination-and-preparing-the = 目的地をチェックし、パッチを準備…

dialogs-private-patch-summary =
    GitHubアカウント { $account }
    プライベートリポジトリ { $repository }
    ブランチ             { $branch } ({ $commit }…)
    新規ファイル           gitcraft-patches/{ $file }

    このリポジトリへのアクセス権を持つユーザーはパッチを読み取ることができます。アップロードは宛先ブランチにコミットを作成します。

    { $paths ->
       *[other] { $paths }件の変更されたパス
    } · { $bytes ->
       *[other] { $bytes }バイト
    }

dialogs-patch-preview =
    { "" }
    パッチのプレビュー

    { "" }

dialogs-invalid-utf-8-bytes-are-shown =
    { "" }

    無効な UTF-8 バイトは置換文字として表示されます。

dialogs-preview-ends-here-local-patch-export =
    { "" }

    プレビューはここで終了します。ローカルパッチエクスポートにはすべての変更が含まれます。

dialogs-review-private-patch-upload = プライベートパッチのアップロードを確認
dialogs-upload-patch = パッチをアップロード
dialogs-uploading-the-reviewed-patch = レビュードパッチのアップロード…
dialogs-patch-uploaded-to = パッチアップロード{ $link }
dialogs-patch-uploaded = パッチがアップロードされました
dialogs-copy-link = リンクをコピー
dialogs-open-on-github = GitHub で開く
dialogs-preview-patch = プレビューパッチ
dialogs-reading-the-patch-and-checking-its = パッチを読み取り、変更を確認する…
dialogs-could-not-preview-patch = パッチのプレビューができませんでした
dialogs-apply-patch = パッチを適用
dialogs-import-commits = コミットをインポート
dialogs-mailbox-patch-git-checks-each-commit = メールボックスパッチ。Git はシリーズをインポートする際に順番にコミットをチェックします。
dialogs-some-changes-do-not-apply-directly = 直接適用されない変更もある。
dialogs-git-can-try-a-three-way = Gitは3ウェイマージを試行でき、コンフリクトは解決のために残る場合があります。
dialogs-the-direct-apply-check-passed = 直接適用チェックが通過しました。
dialogs-git-checks-again-when-you-apply = これは、Git がパッチを適用するときに再度チェックする。
dialogs-affected-files = 影響を受けたファイル
dialogs-patch-contents = パッチの内容
dialogs-patch-excerpt-first-24-kib = パッチエクストラクト · 最初の 24 KiB
dialogs-recheck = 再チェック
dialogs-ssh-verify-host = SSH ホスト鍵を確認
dialogs-git-username = Git ユーザ名
dialogs-git-password = Git パスワードまたはアクセストークン
dialogs-ssh-server-response = SSHサーバ認証
dialogs-ssh-remote-answer = あなたの回答はSSHサーバーに送信されます。ここで秘密鍵のパスフレーズを入力しないでください。
dialogs-ssh-check-fingerprint = このホストキーを保存する前に、フィンガープリントを信頼できるソースと比較してください。
dialogs-check-request = あなたがこの操作を開始し 目的地を認識した場合のみ応答します。
dialogs-ssh-trust = ホストを信頼
dialogs-send-response = 続行
