repo-base-version = Phiên bản cơ sở
repo-common-ancestor = Tổ tiên chung
repo-copy-base-version = Sao chép phiên bản cơ sở
repo-the-base-file-is-empty = Tệp cơ sở trống.
repo-review-this-encoding-before-saving = Xem lại mã hóa này trước khi lưu
repo-some-original-bytes-could-not-be = Một số byte gốc không thể giải mã. Chọn mã hóa kho mã chính xác để bảo toàn chúng. Chuyển đổi đầu ra này sang UTF-8 sẽ lưu văn bản hiển thị và có thể thay thế các byte không giải mã được.
repo-convert-output-to-utf-8 = Chuyển đổi đầu ra sang UTF-8
repo-saved-conflict-markers-remain-to-resolve = Đã lưu { $file }. Vẫn còn dấu xung đột cần xử lý.
repo-save-this-file-as-utf-8 = Lưu tệp này dưới dạng UTF-8?
repo-the-current-encoding-cannot-preserve-all = Mã hóa hiện tại không thể bảo toàn tất cả các ký tự. Tệp gốc không thay đổi. Chuyển đổi nó sang UTF-8 với dấu thứ tự byte?
repo-save-as-utf-8 = Lưu dưới dạng UTF-8
repo-loading-conflict = Xung đột khi tải…
repo-keep-deletion = Giữ lại việc xóa
repo-keep-modified-file = Giữ tập tin đã sửa đổi
repo-take-current = Dùng phiên bản hiện tại ({ $branch })
repo-take-incoming = Dùng phiên bản đến ({ $branch })
repo-keep-current = Giữ phiên bản hiện tại
repo-keep-incoming = Giữ phiên bản đến
repo-previous-conflict = Xung đột trước
repo-next-conflict = Xung đột tiếp theo
repo-conflict-of = Xung đột { $current } trên { $total }
repo-next-unresolved-file = Tập tin chưa giải quyết tiếp theo
repo-hide-base = Ẩn cơ sở
repo-show-base = Hiện cơ sở
repo-inspect-the-common-ancestor-from-gits = Kiểm tra tổ tiên chung từ chỉ mục xung đột của Git
repo-no-base-added-on-both-sides = Không có nền · Thêm cả hai bên
repo-no-base-version = Không có phiên bản cơ sở
repo-base-preview-unavailable-for-binary-conflicts = Xem trước cơ sở không khả dụng cho xung đột nhị phân
repo-files-left = Còn { $count } tập tin
repo-deleted-in-modified-in = Đã xóa trong { $deleted }, đã sửa đổi trong { $modified }.
repo-this-is-a-binary-file-so = Đây là tập tin nhị phân, vì vậy không thể ghép các dòng của nó vào đây. Chọn phiên bản nào để giữ với chọn Lấy hiện tại hay Lấy nhập.
repo-this-file-has-no-conflict-markers = Tệp này không có dấu hiệu xung đột. Chọn phiên bản nào để giữ, hoặc đánh dấu là đã giải quyết từ danh sách tệp.
repo-take-all = Cầm hết đi.
repo-no-lines-on-this-side = (không có dòng ở phía này)
repo-take-this-line = Lấy dòng này
repo-conflict-markers-remain = Các ký hiệu xung đột vẫn còn
repo-conflicts-left = Còn { $count } xung đột
repo-edited-by-hand = Chỉnh sửa thủ công
repo-all-conflicts-decided = Tất cả xung đột đã được giải quyết
repo-output = Đầu ra
repo-create-conflict-chunks = Tạo các khối xung đột
repo-save-output = Lưu kết xuất
repo-type-in-the-output-directly = Nhập trực tiếp vào đầu ra
repo-auto-resolve-with-ai = Tự động giải quyết bằng AI
repo-resolving = Đang giải quyết…
repo-ask-the-ai-preferences-ai-to = Hỏi AI ({ core-ai-settings }) để ghép hai mặt; kiểm tra kết quả trước khi lưu

repo-ai-confidence =
    { $confidence ->
        [high] Độ tin cậy cao
        [medium] Độ tin cậy trung bình
       *[low] Độ tin cậy thấp
    }

repo-the-conflict-or-your-output-changed = Xung đột hoặc đầu ra của bạn đã thay đổi. Đề xuất AI lỗi thời đã không được áp dụng.
repo-the-output-was-being-saved-so = Đầu ra đang được lưu, vì vậy đề xuất AI đã không được áp dụng. Hỏi lại sau khi lưu hoàn tất.
repo-the-update-is-installing-so-the-ai = GitCraft đang cài đặt một bản cập nhật, vì vậy gợi ý AI không được áp dụng.
repo-ai-suggestion-is-in-the-output = Gợi ý AI trong kết quả - xem lại, sau đó Lưu kết quả
repo-file-history = Lịch sử tập tin
repo-close-esc = Đóng (Esc)
repo-apply-gits-blame-ignore-lists-including = Ứng dụng danh sách bỏ qua lỗi của Git, bao gồm .git-blame-ignore-revs khi có
repo-ignore-revisions = Bỏ qua các bản sửa đổi
repo-blame = Blame
repo-history = Lịch sử
repo-could-not-load-file-history = Không thể tải lịch sử tập tin: { $error }
repo-retry = Thử lại
repo-loading-history = Đang tải lịch sử…
repo-no-commits-touch-this-file = Không có commit nào ảnh hưởng đến tệp này.
repo-working-folder-current = Thư mục làm việc (hiện tại)
repo-copied-from = Sao chép từ
repo-renamed-from = Đổi tên từ
repo-path-then = Đường dẫn rồi: { $path }
repo-double-click-to-view-on-the = Nhấn đôi để xem trên biểu đồ

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    Nhấn đôi để xem trên biểu đồ

repo-load-older-history = Tải lịch sử cũ hơn
repo-loading-older-history = Đang tải lịch sử cũ…
repo-retry-older-history = Thử lại lịch sử cũ hơn
repo-view-on-graph = Xem trên đồ thị
repo-loading-blame = Đang tải blame…
repo-loading-file-history = Đang tải lịch sử tập tin…
repo-select-a-revision-from-this-files = Chọn một revision từ lịch sử đã tải của tệp này để xem blame của nó.
repo-this-commit-is-outside-the-loaded = Commit này nằm ngoài đồ thị đã tải hoặc các bộ lọc hiện tại của nó. Lịch sử tệp vẫn đang mở.
repo-loading = Đang tải…
repo-this-file-exceeds-the-preview-limit = Tập tin này vượt quá giới hạn xem trước. Mở nó trong trình biên tập bên ngoài để kiểm tra.
repo-binary-file = Tập tin nhị phân
repo-blame-line-count = { $count } dòng
repo-copy-file-text = Sao chép văn bản tập tin
repo-you = Bạn
repo-blame-uncommitted = Chưa commit

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    Nhấn để xem trên biểu đồ

repo-not-committed-yet = Chưa commit
repo-blame-revision-actions = Hành động revision blame
repo-view-previous-revision = Xem phiên bản trước
repo-no-previous-revision = Không có bản sửa đổi trước
repo-view-originating-commit = Xem commit gốc
repo-copy-commit-sha = Sao chép SHA commit
repo-detached = Đã tách rời { $sha }
repo-no-remote = Không có từ xa
repo-last-fetch-failed = Lần fetch cuối thất bại
repo-auto-fetch-off = Tự động fetch tắt
repo-fetch-pending = Đang chờ fetch
repo-fetch-overdue = Fetch quá hạn
repo-fetched-recently = Đã fetch gần đây
repo-local-work = Cây làm việc cục bộ
repo-reviews = Đánh giá
repo-open-a-repository-to-see-its = Mở một kho mã để xem các thay đổi đang làm việc, worktrees và trạng thái fetch.
repo-open-a-repository = Mở kho
repo-filter-repositories-or-branches = Lọc kho mã hoặc nhánh
repo-no-open-repositories-match-this-filter = Không có kho mở nào phù hợp với bộ lọc này.
repo-open-a-git-repository = Mở kho Git
repo-merge-in-progress = Đang hợp nhất
repo-rebase-in-progress = Đang rebase
repo-cherry-pick-in-progress = Đang cherry-pick
repo-revert-in-progress = Đang revert
repo-git-operation-in-progress = Phép động Git đang tiến hành
repo-repository-unavailable = Không truy cập được Kho mã
repo-repository-unavailable-showing-last-known-detail = Không truy cập được Kho mã. Hiển thị chi tiết đã biết gần nhất.
repo-working-tree-clean = Cây làm việc sạch
repo-staged-and-unstaged = Đã chọn để commit { $staged } · Chưa chọn để commit { $unstaged }
repo-linked-worktrees = { $count } cây làm việc liên kết
repo-last-successful-fetch = Lần fetch thành công cuối cùng { $time }
repo-repository-details-pending = Chi tiết kho đang chờ
repo-open-working-changes = Mở thay đổi làm việc
repo-open-working-changes-for = Mở thay đổi làm việc cho { $repository }
repo-there-are-no-commits-to-rebase = Không có commit để rebase.
repo-some-selected-commits-are-no-longer = Một số Commit đã chọn không còn trong lịch sử. Chọn lại chúng.
repo-cherry-pick-a-merge-commit-individually = Cherry-pick một commit merge riêng lẻ để chọn parent để so sánh. Xem xét các commit đã chọn khác?
repo-no-commits-to-review = Không có commit nào để xem
repo-and-more = Và { $count } mục khác.

repo-merge-commits-excluded =
    Các commit merge cần cherry-pick riêng lẻ để chọn parent. Xem xét các commit đã chọn khác?

    Bị loại khỏi kế hoạch
    { $names }

repo-review-commits = Xem { $count } Commit
repo-review-selected-commits = Xem các Commit đã chọn

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] Đổi tên thay đổi ID của Commit này. Xem lại thông báo trước khi lưu. Bạn có thể hoàn tác bằng { app-undo }.
       *[other] Đổi tên thay đổi ID của Commit này và ID của { $newer } Commit mới hơn. Xem lại thông báo trước khi lưu. Bạn có thể hoàn tác bằng { app-undo }.
    }

repo-commit-message-first-line-is-the = Thông báo Commit (dòng đầu là tóm tắt)
repo-rename-commit = Đổi tên commit
repo-drop-commits-confirm = Bạn có chắc muốn bỏ { $count } commit không?
repo-pick-commits-next-to-each-other = Pick commits bên cạnh nhau trên nhánh checked-out để squash chúng.
repo-pick-commits-next-to-each-other-2 = Chọn các commit liền kề để squash chúng.
repo-there-is-no-older-commit-to = Không có commit cũ để squash vào.
repo-pick = Chọn
repo-reword = Viết lại
repo-squash = Nén (Squash)
repo-fixup = Sửa lỗi
repo-edit = Chỉnh sửa
repo-drop = Xóa
repo-interactive-cherry-pick = Cherry Pick tương tácName
repo-interactive-rebase = Rebase tương tác
repo-cherry-picking-commits-onto = Cherry chọn { $count } commit vào { $onto }
repo-rebasing-commits-onto = Đang chuyển { $count } commit sang { $onto }
repo-rebasing-commits-onto-root = Rebase { $count } Commit lên đầu lịch sử
repo-cancel-esc = Hủy (Esc)
repo-newest-at-the-top-drag-rows = Mới nhất ở trên cùng. Kéo các hàng hoặc sử dụng Ctrl+↑ ↓ để sắp xếp lại. Squash kết hợp các thông báo, Fixup giữ lại thông báo trước đó, và Edit tạm dừng để chỉnh sửa.
repo-skip-checks-that-git-allows-rewording = Bỏ qua các bước kiểm tra mà Git cho phép bỏ qua khi sửa thông điệp commit
repo-move-down-ctrl = Di chuyển xuống (Ctrl+↓)
repo-move-up-ctrl = Di chuyển lên (Ctrl+↑)
repo-finish-editing-the-message-first = Hoàn tất chỉnh sửa thông báo trước
repo-run-after-this-commit = Chạy sau Commit này
repo-optional-shell-command = Lệnh shell tùy chọn
repo-run = Chạy { $command }.
repo-update-message = Cập nhật thông điệp
repo-cancel = Hủy
repo-start-cherry-pick = Bắt đầu Cherry Pick
repo-start-rebase = Bắt đầu tái cơ sở
repo-cancel-cherry-pick = Hủy Cherry Pick
repo-cancel-rebase = Hủy Rebase
repo-reset = Reset
repo-autosquash = Autosquash
repo-commits-kept = { $kept } trong { $total } Commit được giữ lại
repo-commits-kept-first-picked = { $kept } trên { $total } Commit được giữ lại · Commit đầu tiên sẽ được chọn vì nó không có Commit trước để kết hợp
repo-failed-at = { $name } thất bại ở { $time }.
repo-last-succeeded-at = { $name } lần cuối cùng thành công vào năm { $time }.
repo-fetch = Tải về { $remote }
repo-fetch-all = Tải về tất cả
repo-no-matching-fetch-recorded-in-this = Không có fetch khớp nào được ghi nhận trong phiên GitCraft này.
repo-create-branch = Tạo nhánh
repo-rename-branch = Đổi tên nhánh
repo-delete-branch = Xoá nhánh
repo-checkout = Chuyển sang
repo-set-upstream = Đặt upstream
repo-fetch-2 = Tải về
repo-pull = Kéo
repo-push = Đẩy
repo-merge = Hợp nhất
repo-abort-merge = Hủy merge
repo-rebase = Rebase
repo-commit = Commit
repo-pop-stash = Stash pop
repo-apply-stash = Áp dụng stash
repo-create-branch-from-stash = Tạo nhánh từ stash
repo-discard-changes = Bỏ bỏ thay đổi
repo-delete-file = Xóa tệp
repo-download-lfs-object = Tải về đối tượng LFS
repo-restore-lfs-working-file = Phục hồi tập tin làm việc LFS
repo-update-submodule-url = Cập nhật URL mô- đun con
repo-git-operation = Hoạt động Git
repo-staging = Staging…
repo-staging-all-changes = Staging tất cả thay đổi…
repo-unstaging = Unstaging…
repo-unstaging-all-changes = Unstaging tất cả thay đổi…
repo-updating = Đang cập nhật…
repo-fetching = Đang Tải về…
repo-fetching-history = Đang lấy lịch sử…
repo-pulling = Đang Pull…
repo-pushing = Đang Push…
repo-pushing-tag = Push tag…
repo-deleting-remote-tag = Xóa tag remote…
repo-committing = Commit…
repo-checking-out = Đang chuyển đổi…
repo-checking-out-remote-branch = Đang kiểm tra nhánh từ xa…
repo-merging = Đang sáp nhập…
repo-rebasing = Rebase…
repo-downloading-lfs-object = Đang tải về đối tượng LFS…
repo-restoring-lfs-working-file = Đang khôi phục tập tin làm việc LFS…
repo-stashing = Stash…
repo-working = Làm việc…
repo-the-repository-read-stopped-unexpectedly = Việc đọc Kho mã đã dừng đột ngột.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft ngừng nhận sự kiện thay đổi tập tin từ hệ thống, vì vậy những thay đổi được thực hiện bên ngoài nó có thể không hiển thị cho đến khi bạn cập nhật: { $error }
repo-changes-made-outside-gitcraft-wont-show = Sửa đổi được thực hiện bên ngoài GitCraft sẽ không hiển thị cho đến khi bạn cập nhật lại: { $error }
repo-the-repository-is-no-longer-open = Kho mã không còn mở nữa.
repo-choose-what-to-do-with-your = Chọn hành động với các thay đổi chưa commit của bạn trước khi chuyển sang { $target }.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    Đưa thay đổi: chuyển các chỉnh sửa tương thích và giữ các tệp đã chọn để commit ở trạng thái đã chọn.

repo-checkout-stash-and-commit =
    { "" }

    Stash: lưu các thay đổi đã chọn để commit, chưa chọn để commit và chưa được theo dõi vào một stash có tên.

    Commit trước: ở lại nhánh hiện tại và mở bảng commit.

repo-checkout-discard-details =
    { "" }

    Discard: xóa các thay đổi chưa commit sau khi xác nhận.

repo-local-changes-block-checkout = Thay đổi cục bộ chặn checkout
repo-switch-with-uncommitted-changes = Chuyển đổi với thay đổi chưa commit?
repo-bring-changes = Mang thay đổi
repo-stash-and-continue = Stash và tiếp tục
repo-stash-and-switch = Stash và chuyển đổi
repo-commit-first = Commit trước
repo-discard-and-switch = Bỏ đi và chuyển đổi
repo-discard-changes-and-switch = Bỏ qua thay đổi và chuyển đổi?
repo-staged-unstaged-and-untracked-changes-will = Các thay đổi đã chọn để commit, chưa chọn để commit và chưa được theo dõi sẽ bị loại bỏ trước khi checkout { $target }. GitCraft giữ bản sao lưu khôi phục.
repo-pull-integrates-changes-from-your-configured = { " " }Pull tích hợp các thay đổi từ upstream đã cấu hình của bạn và có thể yêu cầu bạn cất tạm các chỉnh sửa cục bộ trước.

repo-the-remote-branch-has-commits-you =
    Nhánh từ xa có các Commit bạn chưa có. Fetch { $remote } để xem các tham chiếu mới nhất.{ $pull }

    Force Push gửi { $branch } đến { $remote }/{ $destination }, thay thế tip remote đã được xem xét. Git từ chối cập nhật nếu remote thay đổi lần nữa.

repo-push-rejected = Push bị từ chối
repo-fetch-remote = Tải về Remote
repo-force-push = Buộc đẩy
repo-no-remote-to-push-to = Không có remote để đẩy
repo-this-repository-has-no-remote-to = Không có kho từ xa nào để thúc đẩy. Bạn có muốn thêm một kho không? Kết nối một URL hiện có hoặc tạo một kho trên một tài khoản máy tính kết nối.
repo-add-remote = Thêm kho từ xa
repo-update-push-destination = Cập nhật mục tiêu thúc đẩy
repo-the-remote-or-push-destination-needs = Remote hoặc đích push cần được xem xét lại. Fetch các remote, kiểm tra đích và các commit mới nhất của nó, sau đó thử lại Push để xem xét trạng thái mới. Pull có thể hướng dẫn bạn cất tạm các chỉnh sửa cục bộ nếu chúng cản trở việc hợp nhất.
repo-fetch-remotes = Tải về các Remote
repo-remote-rejected-the-push = Remote từ chối push

repo-review-the-servers-reason-and-use =
    Xem lý do của máy chủ và sử dụng đích được phép hoặc giải quyết yêu cầu đã nêu trước khi thử lại.

    { $details }

repo-open-terminal = Mở Terminal
repo-local-changes-block-the-pull = Thay đổi cục bộ chặn pull
repo-stash-and-pull = Stash và Pull
repo-ssh-found-a-different-key-than = SSH tìm thấy khóa khác với khóa đã lưu cho máy chủ này. Yêu cầu quản trị viên máy chủ xác nhận dấu vân tay mới. Sau khi xác minh, cập nhật mục nhập máy chủ trong tệp known_hosts SSH của bạn và thử lại lệnh Git.
repo-ssh-could-not-verify-the-servers = SSH không thể xác thực danh tính của máy phục vụ. Kiểm tra dấu vân tay mong đợi với người quản trị máy hoặc máy phục vụ của bạn. Thử lại lệnh Git trong một đầu cuối và chỉ chấp nhận chìa khóa nếu dấu ván tay hiển thị của nó trùng khớp.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    Dấu vân tay được báo cáo bởi SSH: { $fingerprint }

repo-ssh-host-key-changed = Chìa khóa máy SSH đã thay đổi
repo-ssh-host-key-needs-verification = Chìa khóa máy SSH cần xác thực
repo-working-in-repositories = Đang làm việc trong { $count } kho mã…
repo-removed-orig-backup-files = Gỡ bỏ { $count } tập tin sao lưu .orig
repo-squash-merge-into = Squash merge { $branch } vào { $into }
repo-all = Tất cả
repo-changes = Thay đổi
repo-behind = Đằng sau
repo-missing = Thiếu
repo-workspace = Không gian làm việc
repo-add-from-hosting-services = Thêm từ dịch vụ máy chủ
repo-close = Đóng
repo-search-repositories = Tìm kho mã
repo-clone-with = Clone bằng
repo-for-newly-added-repositories = đối với các kho mã mới thêm
repo-no-hosting-account-is-connected-connect = Không có tài khoản máy chủ được kết nối. Kết nối GitHub, GitLab, Bitbucket hoặc Azure DevOps trong Tùy chọn để liệt kê các kho của nó.
repo-loading-repositories = Đang tải kho…
repo-no-repositories = Không có kho mã.
repo-private = Riêng tư
repo-add-count-repositories = Thêm { $count } kho
repo-clone-after-adding = Clone sau khi thêm
repo-open-integrations = Mở Tích hợp
repo-select-at-least-one-repository = Chọn ít nhất một kho
repo-added-repositories-to-workspace = Thêm { $count } kho vào không gian làm việc
repo-repositories-already-in-the-workspace = { $count } kho mã đã có trong không gian làm việc
repo-choose-where-to-clone-the-new = Chọn nơi để clone các kho mã mới
repo-this-workspace-no-longer-exists = Không gian làm việc này không còn tồn tại.
repo-change-workspace-colour = Thay đổi màu không gian làm việc
repo-workspace-colour = Màu Cây làm việc
repo-colour = Màu { $number }
repo-export = Xuất
repo-save-this-workspace-as-a-file = Lưu không gian làm việc này dưới dạng tệp để chia sẻ hoặc sao lưu
repo-add-a-folder-a-remote-url = Thêm thư mục, URL từ xa hoặc kho lưu trữ được lưu
repo-add-repositories = Thêm kho

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
               *[other] { $count } xung đột
            }
        [changes] { $count } thay đổi
        [behind] { $count } bị tụt lại
       *[missing] { $count } bị thiếu
    }

repo-read-branch-and-working-copy-status = Đọc lại trạng thái nhánh và bản sao làm việc
repo-refresh = Làm mới
repo-fetch-every-cloned-repository = Tải về mọi kho được clone
repo-pull-all = Kéo hết đi.
repo-pull-every-cloned-repository = Pull mọi kho được clone
repo-open-all = Mở tất cả
repo-open-every-cloned-repository-in-tabs = Mở mỗi kho được nhân bản trong thẻ
repo-clone-missing = Clone bị thiếu
repo-clone-the-missing-repositories-that-have = Clone các kho mã bị thiếu có remote đã lưu
repo-this-workspace-has-no-repositories-yet = Vẫn chưa có kho trong không gian làm việc này. Thêm một thư mục hoặc địa chỉ URL từ xa.
repo-no-repositories-to-show = Không có kho để hiển thị.
repo-no-repositories-match-this-search-or = Không có kho đáp ứng với tìm kiếm hay bộ lọc này.
repo-choose-where-to-clone-the-missing = Chọn nơi để clone các kho mã bị thiếu
repo-removed-the-repository-from-the-workspace = Xóa kho mã khỏi không gian làm việc
repo-choose-where-to-clone-the-repository = Chọn nơi để clone kho mã
repo-choose-the-repository-folder = Chọn thư mục kho
repo-export-workspace = Xuất không gian làm việc
repo-gitcraft-workspace = Không gian làm việc GitCraft
repo-could-not-write-the-workspace = Không thể ghi vào không gian làm việc: { $error }
repo-exported-the-workspace-to = Xuất không gian làm việc ra { $file }
repo-choose-a-gitcraft-workspace-file = Chọn tập tin không gian làm việc GitCraft
repo-imported-repositories-into = Đã nhập { $count } kho mã vào { $name }
repo-remote-url = URL từ xa
repo-local-folder = Thư mục cục bộ
repo-add-a-local-folder-a-remote = Thêm một thư mục cục bộ, một URL remote để clone sau này, hoặc các kho mã đã mở trong GitCraft.
repo-browse-hosted-repositories = Duyệt Kho mã lưu trữ…
repo-add = Thêm
repo-enter-a-repository-url-or-path = Nhập URL hoặc đường dẫn kho mã, không có tùy chọn lệnh
repo-is-not-a-git-repository = { $folder } không phải là kho Git
repo-choose-a-folder-enter-a-remote = Chọn thư mục, nhập địa chỉ từ xa, hoặc chọn kho
repo-choose-a-repository-to-add = Chọn kho để thêm
repo-no-missing-repository-has-a-saved = Không có kho thiếu có thư mục từ xa đã lưu. Dùng Tìm... để liên kết thư mục có sẵn.
repo-every-repository-in-this-workspace-is = Mọi kho mã trong không gian làm việc này đã có trên máy này
repo-cloning-repositories = Đang sao chép { $count } kho…
repo-cloned-but-workspace-changed = Đã clone { $count } trong số { $total } kho mã, nhưng không gian làm việc đã thay đổi trong khi đó. Các bản clone: { $locations }
repo-cloned-of-total = Đã nhân bản { $count } trong số { $total } kho lưu trữ
repo-cloned-of-total-with-errors = Sao chép { $count } trong { $total } kho. { $errors }
repo-has-a-different-origin = { $folder } có nguồn gốc khác ({ $remote })
repo-linked = { $name } được liên kết
repo-not-cloned = Chưa được clone
repo-folder-not-found = Không tìm thấy thư mục
repo-checking = Đang kiểm tra…

repo-double-click-to-open =
    { $remote }
    { $path }
    Nhấn đôi để mở

repo-double-click-to-open-2 =
    { $subtitle }
    Nhấn đôi để mở

repo-open-repository = Mở kho mã
repo-fetch-repository = Tải về kho
repo-pull-repository = Pull kho
repo-open-in-file-manager = Mở trong trình quản lý tập tin
repo-remove-from-workspace = Xoá khỏi không gian làm việc
repo-clone-this-repository = Clone kho mã này
repo-clone = Nhân bản
repo-use-a-folder-that-already-has = Dùng thư mục đã có kho này
repo-locate = Định vị…
repo-unavailable = Không khả dụng
repo-conflicts = Xung đột
repo-clean = Sạch sẽ
repo-undo-pick = Hoàn tác Giải quyết
repo-redo-pick = Làm lại Giải quyết
repo-next-unpicked = Khối chưa giải quyết tiếp theo
repo-search-output = Tìm trong kết xuất
repo-confirm-output-link = Mở liên kết này từ đầu ra xung đột trong trình duyệt?
