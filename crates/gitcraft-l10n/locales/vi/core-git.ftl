core-git-the-branch-commit-or-push-destination = Nơi đích của nhánh, commit hoặc push đã thay đổi khi kiểm tra remote.
core-git-force-push-requires-a-local-branch = Force push yêu cầu một nhánh cục bộ.
core-git-the-current-branch-is-no-longer = Nhánh hiện tại không còn sẵn sàng.
core-git-set-a-single-push-destination-for = Thiết lập một nơi đích push duy nhất cho nhánh này trước khi force push.
core-git-this-push-mapping-requires-an-explicit = Bản đồ push này yêu cầu một đích đến rõ ràng trước khi force push.
core-git-the-push-destination-could-not-be = Không thể xác định được nơi đích push.
core-git-force-push-requires-a-branch-destination = Force push yêu cầu một mục tiêu nhánh.
core-git-force-push-requires-one-explicitly-reviewed = Force push yêu cầu một URL push được xem xét rõ ràng.

core-git-enter-a-name =
    { $kind ->
        [branch] Nhập tên nhánh.
       *[tag] Nhập tên tag.
    }

core-git-unknown-git-reference-type = Kiểu tham chiếu Git không rõ.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] Nhập tên nhánh hợp lệ. Git giữ dấu gạch ngang đầu và một số ký tự.
       *[tag] Nhập một tên thẻ hợp lệ. Git giữ dấu gạch ngang đầu và một số ký tự.
    }

core-git-no-local-changes-to-save = Không có thay đổi cục bộ cần lưu
core-git-there-are-no-changes-to-discard = Không có thay đổi nào để loại bỏ.
core-git-resolve-the-conflicts-in-working-changes = Giải quyết xung đột trong Thay đổi đang làm việc. Stash đã được giữ lại.
core-git-pulled-successfully-but-reapplying-your-local = Pull thành công, nhưng áp dụng lại các thay đổi cục bộ của bạn đã gây ra xung đột.
core-git-checkout-and-restore-stashed-changes = checkout { $to } và khôi phục các thay đổi đã cất tạm
core-git-undo-checkout = Chuyển sang { $to }
core-git-create-branch = tạo nhánh { $name }
core-git-delete-branch = xóa nhánh { $name }
core-git-undo-rename-branch = đổi tên { $from } thành { $to }
core-git-create-tag = tạo thẻ { $name }
core-git-undo-reset = reset
core-git-delete-tag = xóa thẻ { $name }
core-git-discard-changes = bỏ qua các thay đổi
core-git-undo-history-exceeds-the-storage-limit = Lịch sử Undo vượt quá giới hạn lưu trữ.
core-git-undo-history-is-not-a-regular-file = Lịch sử Undo không phải là tệp thông thường.
core-git-invalid-undo-storage-path = Đường dẫn lưu undo không hợp lệ.
core-git-operation-branch = Nhánh
core-git-operation-checkout = Chuyển sang
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = Commit
core-git-operation-configuration = Cấu hình
core-git-operation-fetch = Tải về
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = Kiểm tra
core-git-operation-merge = Hợp nhất
core-git-operation-other = Khác
core-git-operation-patch = Patch
core-git-operation-pull = Kéo
core-git-operation-push = Đẩy
core-git-operation-rebase = Rebase
core-git-operation-remote = Từ xa
core-git-operation-repository-setup = Thiết lập Kho mã
core-git-operation-revert = Revert
core-git-operation-stage = Chọn để commit
core-git-operation-stash = Cất tạm
core-git-operation-submodule = Mô- đun con
core-git-operation-tag = Thẻ
core-git-operation-undo = Hoàn tác
core-git-operation-working-changes = Thay đổi đang làm việc
core-git-operation-worktree = Cây làm việc
core-git-save-undo-history = Lưu lịch sử undo
core-git-cancelled = Đã hủy
core-git-finish-or-abort-the-current-merge = Hoàn thành hoặc hủy bỏ thao tác merge, rebase hoặc replay hiện tại trước khi cất tạm. Trạng thái xung đột của nó đã được giữ lại.
core-git-choose-how-to-handle-your-uncommitted = Chọn cách xử lý các thay đổi chưa commit của bạn trước khi checkout.

core-git-could-not-save-local-changes-in =
    Không thể lưu các thay đổi cục bộ vào stash.

    { $message }

core-git-could-not-verify-the-stash-git = Không thể xác minh Git đã tạo stash. Xem lại Stashes trước khi chuyển đổi.
core-git-your-local-changes-are-saved-in = Các thay đổi cục bộ của bạn đã được lưu trong stash { $name }.
core-git-is-no-longer-available-refresh-the = { $ref_name } không còn sẵn sàng. Cập nhật kho và thử lại.
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; xem xét và commit các tệp đã chọn để commit
core-git-merged = Đã hợp nhất { $ref_name }
core-git-the-checkout-target-is-unavailable-refresh = Mục tiêu checkout không khả dụng. Làm mới kho mã và thử lại.
core-git-already-checked-out = Đã ở { $target }
core-git-changes-before-checking-out = Thay đổi trước khi checkout { $target }
core-git-checked-out = Đã chuyển sang { $target }

core-git-local-changes-block-this-checkout =
    Thay đổi cục bộ chặn checkout này.

    { $message }

core-git-that-remote-branch-is-no-longer = Nhánh từ xa đó không còn sẵn sàng. Cập nhật kho và thử lại.
core-git-local-branch-does-not-track-create = Nhánh cục bộ '{ $local }' không theo dõi '{ $remote_branch }'. Tạo một nhánh cục bộ có tên khác từ commit từ xa đã chọn, hoặc thay đổi upstream của nó một cách rõ ràng trước khi checkout.
core-git-changes-before-checking-out-2 = Thay đổi trước khi checkout { $remote_branch }
core-git-the-local-branch-changed-during-checkout = Nhánh cục bộ đã thay đổi trong quá trình checkout. Làm mới và thử lại.

core-git-the-local-branch-is-checked-out =
    { $error }

    Nhánh cục bộ { $local } đã được checkout.

core-git-the-local-branch-changed-during-the = Nhánh cục bộ đã thay đổi trong quá trình tiến nhanh. Cập nhật và xem lại trạng thái hiện tại của nó.
core-git-checked-out-and-fast-forwarded-it = Đã checkout { $local } và fast-forward đến { $remote_branch }
core-git-fast-forwarded-to = Fast-forward { $local } đến { $remote_branch }
core-git-undo-fast-forward = Tua tiến { $branch }
core-git-checked-out-2 = Đã chuyển sang { $local }
core-git-is-already-up-to-date-with = { $local } đã được cập nhật với { $remote_branch }.
core-git-is-ahead-of = { $local } đi trước { $remote_branch }.
core-git-has-diverged-from-merge-or-rebase = { $local } đã phân kỳ so với { $remote_branch }. Merge hoặc rebase để kết hợp chúng.
core-git-checked-out-3 = Đã chuyển sang { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } đã thay đổi trong quá trình checkout, vì vậy { $local } chưa được liên kết với nó. Hãy checkout lại để liên kết.
core-git-could-not-be-linked-to = { $message } { $local } không thể liên kết với { $remote_branch }: { $detail }
core-git-linked-to = Liên kết { $local } với { $remote_branch }. { $message }
core-git-choose-a-parent-of-this-merge = Chọn một phụ của commit sáp nhập này (1–{ $count }).
core-git-cherry-picked-commit = Áp dụng commit cherry
core-git-reverted-commit = Hoàn tác commit
core-git-the-selected-stash-no-longer-exists = Stash đã chọn không còn tồn tại. Làm mới danh sách stash và thử lại.
core-git-staged = Đã chọn để commit
core-git-unstaged = Chưa chọn để commit
core-git-staged-all-changes = Đưa tất cả thay đổi vào staging
core-git-unstaged-all-changes = Đưa tất cả thay đổi ra khỏi khu vực staging
core-git-the-file-has-no-containing-folder = Tệp không có thư mục chứa.
core-git-only-regular-files-inside-the-current = Chỉ tập tin thông thường trong thư mục làm việc hiện tại mới có thể bị xóa.
core-git-this-file-is-no-longer-in = Tập tin này không còn trong các thay đổi đang làm. Cập nhật lại trước khi xoá nó.
core-git-could-not-delete = Không thể xóa { $file }: { $error }
core-git-deleted-from-the-working-directory = Đã xóa { $file } khỏi thư mục làm việc
core-git-the-working-changes-no-longer-match = Những thay đổi đang làm không còn phù hợp với bản xem trước này nữa. Xem lại chúng trước khi bỏ đi.
core-git-restored-discarded-changes = Khôi phục các thay đổi bị loại bỏ
core-git-resolve-and-stage-every-conflicted-file = Giải quyết và stage mọi tệp xung đột trước khi commit. Commit All không thể tự động giải quyết xung đột.
core-git-type-a-commit-summary-first = Nhập tóm tắt commit trước
core-git-amend-commit = Sửa commit
core-git-undo-commit = commit
core-git-amended-previous-commit = Commit trước đã được sửa đổi
core-git-committed = Đã commit
core-git-the-pull-request-has-an-invalid = Yêu cầu hợp nhất có commit nguồn không hợp lệ.
core-git-the-pull-request-changed-during-checkout = Yêu cầu hợp nhất đã thay đổi trong quá trình checkout. Làm mới nó và thử lại.
core-git-checked-out-the-pull-requests-source = Đã chuyển đến commit nguồn của yêu cầu hợp nhất

core-git-created-branch-but-could-not-check =
    Đã tạo nhánh { $name } nhưng không thể chuyển sang nhánh đó.

    { $message }

core-git-created-and-checked-out = Tạo và chuyển đến { $name }
core-git-created-branch = Tạo nhánh { $name }
core-git-the-local-branch-is-protected-or = Nhánh cục bộ bị bảo vệ hoặc không còn tương ứng với commit sáp nhập.
core-git-deleted = Đã xóa { $name }
core-git-the-remote-branch-is-no-longer = Nhánh từ xa không còn được cấu hình nữa.
core-git-the-remote-branch-name-is-invalid = Tên nhánh từ xa không hợp lệ.
core-git-deleted-2 = Xóa { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = Upstream của nhánh đã thay đổi. Làm mới và thử lại.
core-git-the-branchs-upstream-configuration-has-several = Cấu hình upstream của nhánh có nhiều mục. Sửa nó trước khi xóa nhánh từ xa.
core-git-the-branchs-upstream-isnt-a-remote = Upstream của nhánh không phải là một nhánh từ xa.
core-git-pushes-to-several-or-no-addresses = { $remote } đẩy lên nhiều hoặc không có địa chỉ. Xóa { $remote_branch } riêng biệt.
core-git-could-not-check-s-default-branch = Không thể kiểm tra nhánh mặc định của { $remote }, vì vậy không có gì bị xoá: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } không báo cáo một nhánh mặc định, vì vậy không có gì bị xóa. Xóa { $remote_branch } riêng biệt.
core-git-is-the-remotes-default-branch-delete = { $remote_branch } là nhánh mặc định của máy từ xa. Chỉ xóa { $name }, hoặc thay đổi nhánh mở trên dịch vụ máy trước.
core-git-deleted-locally-could-not-delete = Đã xóa { $name } cục bộ. Không thể xóa { $remote_branch }: { $message }
core-git-deleted-and = Xóa { $name } và { $remote_branch }
core-git-renamed-to = Đổi tên từ { $old } thành { $new }
core-git-created-tag = Đã tạo thẻ { $name }
core-git-deleted-tag = Đã xóa thẻ { $name }
core-git-choose-a-valid-tag-name = Hãy chọn một tên thẻ hợp lệ.
core-git-the-selected-remote-no-longer-exists = Remote đã chọn không còn tồn tại.
core-git-local-tag-no-longer-exists = Tag cục bộ { $name } không còn tồn tại.

core-git-pushed-tag =
    { $action ->
        [delete] Xóa tag { $name } từ { $remote }
       *[push] Đẩy tag { $name } lên { $remote }
    }

core-git-fetched-all-remotes = Đã lấy tất cả các từ xa
core-git-check-out-a-local-branch-before = Hãy chuyển sang một nhánh cục bộ trước khi kéo.
core-git-set-an-upstream-branch-before-pulling = Thiết lập nhánh upstream trước khi pull.
core-git-pulled-fast-forward-only = Kéo (chỉ fast-forward)
core-git-pulled-rebase = Kéo (rebase)
core-git-pulled = Kéo
core-git-pull-local-branch = pull (nhánh cục bộ)
core-git-review-the-branch-and-destination-again = Xem lại nhánh và đích đến trước khi buộc đẩy.
core-git-the-branch-commit-push-destination-or = Nhánh, commit, đích đẩy hoặc đầu xa đã thay đổi sau khi xác nhận. Xem lại thao tác đẩy.
core-git-pushed-the-reviewed-commit = Đẩy commit đã được xem xét
core-git-push-is-not-available-when-in = Push không khả dụng khi ở trạng thái HEAD tách rời
core-git-this-repository-has-no-remote-to = Kho mã này không có remote để đẩy tới. Thêm một cái trước.
core-git-pushed-2 = Đẩy { $branch }
core-git-force-pushed = Force push { $name }
core-git-local-branch-no-longer-exists = Chi nhánh địa phương { $branch } không còn tồn tại.
core-git-choose-a-server-remote-for-this = Chọn máy chủ từ xa cho nhánh này trước khi tải lên.
core-git-the-branch-upstream-must-point-to = Nhánh upstream phải chỉ đến một nhánh từ xa.
core-git-the-branch-no-longer-exists = Chi nhánh này không còn tồn tại.
core-git-the-branchs-upstream-changed-during-the = Upstream của nhánh đã thay đổi trong quá trình fetch. Thử lại.
core-git-the-branch-or-its-upstream-no = Chi nhánh hoặc dòng chảy của nó không còn tồn tại.
core-git-is-up-to-date-with = { $branch } đã được cập nhật với { $ref_name }
core-git-stashed-changes = Thay đổi đã cất tạm
core-git-finish-or-abort-the-current-git = Hoàn thành hoặc hủy bỏ thao tác Git hiện tại trước khi stash một hunk.
core-git-stashed-the-selected-changes = Cất tạm các tệp đã chọn
core-git-popped-stash = Lấy tạm stash
core-git-applied-stash = Áp dụng stash
core-git-created-from-stash = Tạo { $name } từ stash
core-git-resolve-the-unmerged-files-before-deleting = Giải quyết các tệp chưa hợp nhất trước khi xóa stash.
core-git-deleted-stash = Xóa stash
core-git-choose-a-soft-mixed-or-hard = Chọn reset mềm, hỗn hợp hoặc cứng.
core-git-reset-branch = Đặt lại nhánh
core-git-rebase-onto = rebase lên { $ref_name }
core-git-rebased-onto = Rebase lên { $ref_name }
core-git-the-git-operation-changed-review-the = Hoạt động Git đã thay đổi. Xem lại trạng thái hiện tại trước khi hủy bỏ.
core-git-merge-aborted = Hợp nhất bị hủy
core-git-unsupported-recovery-command = Lệnh khôi phục không được hỗ trợ.
core-git-git-operation-updated = Cập nhật thao tác Git
core-git-rebase-aborted = Rebase bị hủy
core-git-rebase-paused-amend-or-split-the = Rebase tạm dừng. Sửa đổi hoặc tách commit, sau đó chọn Tiếp tục Rebase.
core-git-undo-rebase = Rebase
core-git-rebase-continued = Tiếp tục rebase
core-git-skipped-commit = Bỏ qua commit
core-git-remote-refs-changed = Đã thay đổi tham chiếu từ xa
core-git-reset-the-current-bisect-before-starting = Đặt lại đoạn chia đôi hiện tại trước khi bắt đầu một đoạn khác.
core-git-no-bisect-is-in-progress = Không có bisect nào đang diễn ra.
core-git-finish-the-current-git-operation-and = Hoàn thành thao tác Git hiện tại và commit hoặc stash các thay đổi được theo dõi trước.
core-git-choose-a-commit-for-this-bisect = Chọn commit cho bước bisect này.
core-git-git-could-not-resolve-the-selected = Git không thể giải quyết việc giao nhận đã chọn.
core-git-choose-a-known-good-ancestor-of = Chọn một tổ tiên tốt của commit lỗi.
core-git-the-first-bad-commit-is-known = Commit lỗi đầu tiên đã biết. Đặt lại bisect này để hoàn tất.
core-git-unknown-bisect-action = Hành động bisection chưa biết.
core-git-bisect-reset = Reset bisect
core-git-bisect-updated = Bisect đã cập nhật
core-git-repository-maintenance-completed = Bảo trì kho đã hoàn tất
core-git-commit-graph-updated = Biểu đồ commit đã được cập nhật
core-git-choose-a-supported-maintenance-task = Chọn một nhiệm vụ bảo trì được hỗ trợ.
core-git-choose-an-existing-remote = Chọn một thiết bị từ xa hiện có.
core-git-this-fetch-option-is-no-longer = Tùy chọn fetch này không còn khả dụng cho remote đã chọn.
core-git-fetched-repository-history = Lịch sử kho đã lấy
core-git-fetched = Đã lấy { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
               *[other] Cập nhật { $count } nhánh
            }
        [added]
            { $count ->
               *[other] { $count } nhánh được thêm vào
            }
       *[deleted]
            { $count ->
               *[other] { $count } nhánh đã bị xoá
            }
    }

core-git-fetched-remote-branches-already-up-to = Đã fetch { $remote }: các nhánh từ xa đã được cập nhật
core-git-fetched-2 = Đã tải về { $remote }
core-git-remote-updated = Remote đã được cập nhật
core-git-removed-remote = Xóa remote { $name }
core-git-worktree-created-at = Tạo worktree tại { $path }
core-git-worktree-locked = Worktree bị khóa
core-git-worktree-unlocked = Mở khóa worktree
core-git-submodule-added = Thêm Submodule
core-git-submodules-updated = Cập nhật Submodule
core-git-updated-the-submodule-url = Cập nhật địa chỉ URL của mô- đun con
core-git-the-submodule-has-local-work-commit = Submodule có cây làm việc cục bộ. Commit, stash, hoặc sao lưu nó trước khi xóa.
core-git-the-submodule-folder-contains-local-files = Thư mục môđun con chứa các tập tin cục bộ. Hãy sao lưu chúng trước khi gỡ bỏ nó.
core-git-removed-submodule = Xóa submodule { $path }
core-git-its-upstream-changed = { $branch } (được thay đổi)
core-git-deleted-branches = Xóa { $count } nhánh
core-git-could-not-delete-2 = Không thể xóa: { $failed }
core-git-opening-in-the-diff-tool = Mở { $file } trong công cụ diff
core-git-opening-in-the-merge-tool = Mở { $file } trong công cụ hợp nhất
core-git-the-branch-changed-while-recompose-was = Nhánh đã thay đổi khi Recompose đang mở. Xem lại những thay đổi.
core-git-the-staged-files-changed-while-recompose = Các tệp đã chọn để commit đã thay đổi khi Recompose đang mở. Xem lại các thay đổi.
core-git-the-proposed-commits-no-longer-cover = Các commit được đề xuất không còn bao gồm các tập tin để tái cấu trúc.
core-git-partially-composed-commits = Các commit được cấu thành một phần
core-git-commit-of-completed-commits-remain-and = Commit { $number } trên { $total }: { $message }. Các commit đã hoàn thành vẫn còn và có thể được hoàn tác.
core-git-the-recomposed-tree-differs-from-the = Cây làm việc được tái tạo khác với bản gốc
core-git-composed-commits = { $count } commit được cấu thành
core-git-created-commits = Tạo { $count } commit
core-git-stash-the-selected-rename-by-itself = Cất tạm rename đã chọn.
core-git-discard-the-selected-rename-by-itself = Bỏ bỏ tên đã chọn.
core-git-stashed-rename-to = Cất tạm rename đến { $destination }
core-git-stashed-1-file = Cất tạm 1 tệp
core-git-cannot-stash-changes-one-of-the = không thể stash thay đổi - một trong các tệp không có thay đổi để stash.
core-git-stashed-files = Đã cất tạm { $count } tệp
core-git-commit-or-unstage-your-staged-changes = Commit hoặc bỏ chọn các tệp đã chọn để commit trước khi áp dụng tệp đã stash.
core-git-stash-or-commit-the-current-changes = Stash hoặc commit các thay đổi hiện tại vào { $path } trước khi áp dụng phiên bản đã stash của nó.
core-git-took-from-the-stash = Lấy { $path } từ stash
core-git-that-change-could-not-be-found = Thay đổi đó không được tìm thấy trong Commit.
core-git-could-not-revert-the-hunk-has = Không thể hoàn tác hunk: { $error } ({ $file } đã thay đổi kể từ commit đó)
core-git-revert-hunk-in = Hoàn tác hunk trong { $file }
core-git-reverted-the-change-in-it-is = Đã hủy bỏ thay đổi vào năm { $file }; bây giờ nó là một thay đổi chưa được thực hiện
core-git-the-hunk-could-not-be-reverted = Tên này không thể được hủy bỏ vì { $file } đã thay đổi từ đó.: { $error }
core-git-patch-applied = Áp dụng patch
core-git-git-lfs-enabled-for-this-repository = Git LFS được bật cho kho mã này
core-git-lfs-now-tracks = LFS đang theo dõi { $pattern }.
core-git-lfs-no-longer-tracks = LFS không còn theo dõi { $pattern }
core-git-lfs-files-downloaded = Tập tin LFS đã tải về
core-git-download-lfs-object = Tải về đối tượng LFS
core-git-lfs-object-downloaded-to-the-local = Mục LFS đã tải về bộ nhớ tạm cục bộName
core-git-restore-lfs-file = Phục hồi tập tin LFS
core-git-restored-the-lfs-working-file = Tái tạo tập tin làm việc LFS
core-git-cache-cleanup-requires-a-remote-that = Dọn dẹp cache yêu cầu một máy từ xa hỗ trợ xác thực batch Git LFS.
core-git-the-lfs-cache-changed-preview-cleanup = Bộ nhớ tạm LFS đã thay đổi. Xem trước khi dọn dẹp lại.
core-git-git-lfs-cache-cleaned-up = Dọn dẹp bộ nhớ cache Git LFS
core-git-locked = Đã khóa { $path }
core-git-unlocked = Mở khóa { $path }
core-git-added-to-gitignore = Thêm { $pattern } vào .gitignore
core-git-sparse-checkout-updated = Sparse checkout đã được cập nhật
core-git-sparse-checkout-turned-off = Tắt sparse checkout
core-git-gitflow-has-been-initialized = Gitflow đã được khởi tạo

core-git-started =
    { $kind ->
        [feature] Bắt đầu tính năng '{ $name }'
        [release] Bắt đầu phát hành '{ $name }'
       *[hotfix] Bắt đầu hotfix '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = Nhánh hoặc tag đã thay đổi sau khi xem xét. Mở lại bản xem trước Gitflow finish.

core-git-finished =
    { $kind ->
        [feature] Hoàn thành tính năng '{ $name }'
        [release] Hoàn thành phát hành '{ $name }'
       *[hotfix] Hoàn thành hotfix '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = Chọn một Commit trên nhánh đang làm việc để sửa.
core-git-finish-the-current-git-operation-before = Kết thúc thao tác Git hiện tại trước khi tạo một giao dịch sửa chữa.
core-git-fixup-commit = Commit fixup
core-git-created-fixup-commit-from-staged-changes = Tạo commit fixup từ các tệp đã chọn để commit.
core-git-the-branch-tip-or-base-changed = Nhánh, tip hoặc base đã thay đổi sau khi kế hoạch này được chuẩn bị. Mở lại trình lập kế hoạch và xem lại lịch sử hiện tại.
core-git-interactive-rebase = rebase tương tác
core-git-rebase-complete = Rebase hoàn tất
core-git-the-rebase-paused-check-conflicts-or = Rebase đã tạm dừng. Kiểm tra xung đột hoặc nhật ký hoạt động Git, sau đó tiếp tục, bỏ qua hoặc hủy bỏ rebase.
core-git-the-cherry-pick-target-changed-review = Mục tiêu cherry-pick đã thay đổi. Xem lại các commit đã chọn.
core-git-interactive-cherry-pick = cherry pick tương tác
core-git-cherry-pick-complete = Cherry pick hoàn tất
core-git-choose-the-files-to-restore = Chọn tập tin cần khôi phục.
core-git-none-of-these-files-exist-in = Không có tập tin nào trong số này tồn tại trong commit đó.
core-git-the-changes-were-kept-in-stashes = Các thay đổi đã được giữ trong Stashes. Không thể lưu bản sao lưu khôi phục.: { $message }
core-git-restored-files-from = Phục hồi { $count } tập tin từ { $commit }
core-git-choose-current-or-incoming-conflict-contents = Chọn nội dung xung đột hiện tại hoặc đang đến.
core-git-is-no-longer-an-unresolved-file = { $path } không còn là tập tin chưa giải quyết. Cập nhật các thay đổi trước.
core-git-could-not-back-up = Không thể sao lưu { $path }: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    Không thể khôi phục { $path }: { $error }. Nội dung ban đầu được giữ lại ở { $recovery }

core-git-took-current = Đã lấy hiện tại
core-git-took-incoming = Đã lấy đầu vào
core-git-marked-resolved = Đã đánh dấu đã giải quyết
core-git-marked-conflicted = Đánh dấu xung đột
core-git-conflict-content-cannot-be-decoded = Nội dung xung đột chứa các byte không giải mã được. Chọn mã hóa kho mã của nó hoặc chuyển đổi rõ ràng đầu ra đã xem xét sang UTF-8.
core-git-saved-and-resolved = Đã lưu và giải quyết { $file }
core-git-the-branch-or-target-no-longer = Nhánh hay mục tiêu không còn tồn tại. Cập nhật kho và thử lại.
core-git-fast-forwarded-to-2 = Fast-forward { $ref_name } đến { $target }
core-git-open-the-worktree-that-has-checked = Mở cây làm việc đã checkout { $ref_name } trước khi fast-forward nó.
core-git-cannot-be-fast-forwarded-to = { $ref_name } không thể được chuyển tiếp nhanh đến { $target }.
core-git-upstream-removed = Đã xóa upstream
core-git-now-tracks = { $branch } giờ đang theo { $upstream }.
core-git-stash-message-updated = Cập nhật thông báo stash
core-git-remote-added = Thêm remote

core-git-undo-discard =
    { $what ->
        [lines] Loại bỏ dòng trong { $file }
       *[hunk] Loại bỏ hunk trong { $file }
    }

core-git-select-commits-to-cherry-pick = Chọn các commit để cherry-pick.
core-git-this-selection-includes-a-merge-commit = Lựa chọn này bao gồm một commit merge. Cherry-pick nó riêng lẻ để chọn parent mainline của nó.
core-git-cherry-picked-commits = Cherry đã chọn { $count } commits
core-git-auto-fetch-timed-out-fetch-manually = Tự động tải về hết thời gian chờ. Tải về thủ công để thử lại.
core-git-auto-fetch-failed-fetch-manually-for = Tải về tự động thất bại. Tải về thủ công để biết thêm thông tin.
core-git-removed-stale-worktree-registration = Xóa đăng ký worktree cũ.
core-git-this-worktree-is-no-longer-stale = Cây làm việc này không còn lỗi thời hoặc liên kết Git đã thay đổi. Làm mới và xem xét lại việc xóa.
core-git-worktree-removed = Xóa worktree.
core-git-this-worktree-or-its-branch-changed = Cây làm việc này hoặc nhánh của nó đã thay đổi. Làm mới và xem xét lại việc xóa.
core-git-the-branchs-upstream-changed-refresh-and-2 = Upstream của nhánh đã thay đổi. Làm mới và xem lại việc loại bỏ một lần nữa.
core-git-could-not-delete-3 = { $message } Không thể xóa { $branch }: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } Đã xóa { $branch } cục bộ. Không thể xóa nhánh từ xa: { $detail }
core-git-deleted-4 = { $message } Đã xóa { $branch }.
core-git-unresolved-changes-still-need-attention-in = { $operation }. Các thay đổi chưa được giải quyết vẫn cần chú ý trong Working Changes.
core-git-working-tree-is-clean = { $operation }. cây làm việc sạch.
core-git-review-working-changes-staged-and-unstaged = { $operation }. Xem xét Thay đổi đang làm việc. Còn { $staged_count } mục đã chọn để commit và { $unstaged_count } mục chưa chọn để commit.
core-git-refresh-working-changes-to-verify-what = { $operation }. Làm mới Thay đổi Cây làm việc để xác minh những gì còn lại.
core-git-stash-git-saved-the-local-tracked = Stash · Git đã lưu tạm thời các thay đổi được theo dõi cục bộ.
core-git-pull-integration-stopped-on-conflicts = Pull · Tích hợp dừng do xung đột.
core-git-pull-the-command-stopped-see-the = Pull · Lệnh đã dừng. Xem đầu ra Git bên dưới.
core-git-pull-the-branch-tip-stayed-the = Pull · Đỉnh nhánh vẫn giữ nguyên.
core-git-pull-updated-the-checked-out-branch = Pull · Cập nhật nhánh đã kiểm tra.
core-git-reapply-git-hit-conflicts-and-kept = Áp dụng lại · Git gặp xung đột và giữ lại bản sao trong Stashes.
core-git-reapply-git-hit-conflicts-look-in = Áp dụng lại · Git gặp xung đột. Xem trong Stashes để tìm bản sao được giữ lại.
core-git-reapply-git-restored-the-local-changes = Reapply · Git khôi phục các thay đổi cục bộ.
core-git-reapply-git-did-not-report-a = Apply Again · Git đã không báo cáo một sự khôi phục hoàn thành.
core-git-pull = Kéo· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = Commit hoặc bỏ chọn các thay đổi đã chọn để commit trước khi khôi phục tên lại đã cất tạm này.
core-git-resolve-the-existing-conflicts-before-restoring = Giải quyết các xung đột hiện có trước khi khôi phục stash khác.
core-git-the-stash-list-changed-select-the = Danh sách stash đã thay đổi. Chọn lại stash trước khi khôi phục nó.
core-git-git-could-not-restore-the-original = { $success }. Git không thể khôi phục trạng thái staging ban đầu.
core-git-cannot-discard-changes-while-is-in = Không thể loại bỏ thay đổi khi "{ $path }" đang được sử dụng. Đóng chương trình đang sử dụng nó, sau đó thử lại.

core-git-git-saved-a-backup-in-stashes =
    Git đã lưu một bản sao lưu trong Stashes trước khi dọn dẹp thất bại. Một số thay đổi có thể đã bị gỡ bỏ.
    { $message }

core-git-discarded-changes-a-backup-is-available = Thay đổi đã bị loại bỏ. Có bản sao lưu trong Actions.
core-git-discarded-changes-the-backup-was-kept = Thay đổi đã bị loại bỏ. Bản sao lưu đã được giữ trong Stashes.
core-git-return-to-the-original-branch-and = Quay lại nhánh gốc và commit trước khi hoàn tác hoặc thực hiện lại hành động này; kho mã đã thay đổi.
core-git-this-branch-or-its-settings-changed = Nhánh này hoặc cài đặt của nó đã thay đổi sau Undo; từ chối xóa nó.
core-git-the-deleted-branch-or-its-settings = Nhánh hoặc cài đặt đã bị xóa đã được tạo lại bên ngoài. Từ chối ghi đè chúng.
core-git-the-renamed-branch-moved-or-no = Nhánh đổi tên đã được chuyển hoặc không còn tồn tại.
core-git-this-branch-has-changed-since-the = Nhánh này đã thay đổi kể từ khi hành động được ghi lại; từ chối xóa các giao nhận mới của nó.
core-git-return-to-the-created-branch-before = Quay lại nhánh đã tạo trước khi hủy bỏ việc tạo ra nó.
core-git-return-to-the-original-checkout-before = Quay lại checkout ban đầu trước khi tạo lại nhánh.
core-git-return-to-the-branch-and-commit = Quay lại nhánh và commit nơi việc đặt lại này được thực hiện trước khi hoàn tác hoặc thực hiện lại.
core-git-stash-or-commit-your-changes-before = Stash hoặc commit các thay đổi của bạn trước khi hoàn tác hoặc thực hiện lại hard reset.
core-git-the-working-tree-changed-after-undo = Cây làm việc đã thay đổi sau Undo. Loại bỏ lại các tệp dự định thay vì thực hiện lại hành động này.
core-git-check-out-another-branch-before-undoing = Kiểm tra một nhánh khác trước khi hủy hoặc làm lại quá trình tiến tới nhanh này.
core-git-the-branch-moved-after-this-fast = Nhánh chuyển sau khi tiến nhanh này; từ chối hủy bỏ hoặc làm lại nó.
core-git-the-checkout-stash-is-no-longer = Stash checkout không còn trong Stashes nữa.
core-git-could-not-find-the-checkout-stash = Không tìm thấy stash checkout: { $error }
core-git-the-working-tree-has-changes-or = Cây làm việc có thay đổi hoặc không thể được kiểm tra. Stash đã được giữ lại.
core-git-could-not-restore-the-checkout-stash = Không thể khôi phục stash checkout. Nó đã được giữ lại. { $message }
core-git-restored-the-stashed-changes = Khôi phục các thay đổi đã cất tạm.
core-git-restored-the-stashed-changes-review-stashes = Đã khôi phục các thay đổi đã stash. Xem Stashes để xem bản sao đã lưu.
core-git-nothing-to-undo = Không có gì để hủy bỏ
core-git-undo-successful = Hủy thành công: { $label }
core-git-undo-failed = Undo Thất bại: { $message }
core-git-nothing-to-redo = Không có gì để làm lại
core-git-redo-successful = Thực hiện lại Thành công: { $label }
core-git-redo-failed = Thực hiện lại Thất bại: { $message }
core-git-cannot-safely-verify-a-non-utf = Không thể xác minh an toàn tên tệp không phải UTF-8 cho Redo.
core-git-saved-tag-target-invalid = Địa chỉ thẻ đã lưu là không hợp lệ. Thẻ chưa được thay đổi.
core-git-persistent-undo-unavailable = Không thể tải Undo bền vững tại { $path }: { $error }. Các tệp hiện có được giữ nguyên. Khắc phục sự cố lưu trữ và khởi động lại GitCraft trước khi lưu lịch sử.
core-git-show-whitespace-changes-to-change-parts = Hiển thị tất cả các thay đổi khoảng trắng để stage, loại bỏ, stash hoặc hoàn tác một phần của diff này.
core-git-select-paths-first = Hãy chọn ít nhất một tập tin.
core-git-resolution-saved-not-staged = Đã lưu { $file } vào cây làm việc, nhưng GitCraft không thể stage giải pháp. Xem tệp làm việc và index. { $message }
core-git-keep-one-commit = Giữ lại ít nhất một commit khi viết lại toàn bộ nhánh.
core-git-empty-pick = Thao tác cherry-pick này không còn thay đổi nào để commit. Chọn Bỏ qua Commit để đi tiếp.
core-git-revert-side = Hoàn tác { $subject }
core-git-pick-paused = Cherry-pick đã tạm dừng. Hãy giải quyết xung đột rồi tiếp tục hoặc bỏ qua commit này.
core-git-stash-path-collision = Di chuyển hoặc đổi tên { $file } trước khi khôi phục stash này. Một tệp chưa được theo dõi trong stash sẽ ghi đè lên đường dẫn hiện có.
core-git-discard-needs-history = GitCraft cần một commit ban đầu để sao lưu tệp trước khi loại bỏ thay đổi. Hãy tạo một commit trước.
core-git-push-reset-upstreams = Nhánh này có nhiều nhánh upstream. Hãy xóa cấu hình upstream hiện tại, đặt một nhánh upstream duy nhất rồi đẩy lại.
core-git-pull-upstream-gone = Không tìm thấy nhánh upstream { $upstream }. Dùng Tải về để cập nhật các nhánh từ xa hoặc dùng Thiết lập Upstream để chọn nhánh khác.
