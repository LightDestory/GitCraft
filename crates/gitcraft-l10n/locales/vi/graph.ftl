graph-filter-branches-and-tags = Lọc nhánh và thẻ
graph-no-matching-branches-or-tags = Không có nhánh hay thẻ tương ứng.
graph-check-out = Chuyển sang
graph-check-out-detached = Checkout Detached
graph-check-out-2 = Chuyển sang { $name }
graph-preset-name = Tên đặt sẵn
graph-save-graph-preset = Lưu cài đặt biểu đồ
graph-save-preset = Lưu cài đặt sẵn
graph-a-graph-preset-already-uses-that = Một đồ thị đã dùng tên đó.
graph-the-checked-out-commit-is-outside = Commit đã kiểm tra nằm ngoài lịch sử đã tải.
graph-go-to-checked-out-commit = Đi đến bản giao nhận đã kiểm tra

graph-column-width =
    { $column ->
        [refs] Chiều rộng cột Branch / Tag
        [graph] Chiều rộng cột Graph
        [message] Chiều rộng cột Mô tả Commit
        [author] Chiều rộng cột Author
        [date] Chiều rộng cột Ngày / Giờ Commit
        [sha] Chiều rộng cột Sha
       *[changes] Chiều rộng cột Changes
    }

graph-drag-or-use-the-left-and = Kéo, hoặc dùng phím mũi tên trái và phải để thay đổi kích thước. Nhấn đôi hoặc nhấn Delete để đặt lại.
graph-column-branch-tag = NHÁNH / THẺ
graph-go-to-the-pinned-branch = Đi đến nhánh đã gắn
graph-column-commit-message = Thông điệp commit
graph-column-settings = Thiết lập cột
graph-columns = Cột
graph-author = Tác giả
graph-branch-tag = Nhánh / Thẻ
graph-changes = Thay đổi
graph-commit-date-time = Ngày / Giờ Commit
graph-commit-description = Mô tả Commit
graph-graph = Đồ thị
graph-sha = Sha
graph-reset-column-widths = Đặt lại bề rộng cột
graph-reset-columns-to-default-layout = Đặt lại cột theo bố cục mặc định
graph-reset-columns-to-compact-layout = Đặt lại cột về bố cục gọn
graph-customize-this-repository = Tùy chỉnh kho này
graph-smart-branch-visibility-2 = Tính hiển thị của nhánh thông minh
graph-save-current-layout = Lưu bố trí hiện tại…
graph-use-profile-defaults = Dùng hồ sơ mặc định
graph-repository-graph-presets = Đặt mặc định đồ thị kho
graph-lazy-load-commits = Tải lười biếng Commit trong Graph
graph-show-commit-description-in-graph = Hiển thị mô tả commit trong graph
graph-hidden-branches-tags = Nhánh / Tag ẩn
graph-show = Hiển thị { $name }
graph-show-all = Hiện tất cả
graph-column-author = Tác giả
graph-column-commit-date-time = NGÀY / GIỜ COMMIT
graph-column-sha = SHA
graph-column-changes = Thay đổi
graph-clear-filters = Xóa bộ lọc
graph-edit = Chỉnh sửa
graph-committer-dates-through-utc = Ngày thực hiện { $from } đến { $through } UTC
graph-committer-date-from-utc = Ngày thực hiện từ { $from } UTC
graph-committer-date-through-utc = Ngày thực hiện đến { $through } UTC
graph-filtered-history = Lịch sử đã lọc
graph-filtered-history-2 = Lịch sử đã lọc· { $detail }
graph-soloing-branches = Soloing { $count } chi nhánh: { $names }
graph-stop-soloing = Dừng soloing
graph-first-bad-commit = Commit lỗi đầu tiên { $sha }
graph-bisect-in-progress-marked-testing = Biệt phân đang tiến hành · { $count } đã đánh dấu · thử nghiệm { $sha }
graph-reset-bisect = Kết thúc tìm kiếm nhị phân
graph-no-commits-yet-make-the-first = Không có commit — làm commit đầu tiên bên phải.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = Không thể tải lịch sử. Thử lại
graph-load-more-commits = Tải thêm commit
graph-loading-more-commits = Đang tải thêm commit…
graph-browse-branches-and-tags-on-this = Xem nhánh và thẻ trên bản giao nhận này
graph-search-branches-and-tags-on-this = Tìm kiếm nhánh và thẻ trên bản giao nhận này
graph-remote-branch = Nhánh từ xa: { $name }
graph-worktree-uncommitted-changes = { $count } thay đổi chưa commit trong cây làm việc tại { $path }. Nhấp để mở nó.
graph-file-count = { $count } tệp
graph-search-commits-by-message-author-or = Tìm kiếm Commit theo thông điệp, tác giả hoặc sha
graph-previous-shift-enter = Trước (Shift+Enter)
graph-next-enter = Tiếp theo (Enter)
graph-close-esc = Đóng (Esc)
graph-history-filters = Bộ lọc lịch sử

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
               *[other] { $count } kết quả tìm kiếm
            }
       *[all]
            { $count ->
               *[other] { $count } kết quả
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } trong { $count } kết quả khớp
       *[all] { $position } trong { $count } kết quả
    }

graph-searching-older-commits = Tìm kiếm commit cũ hơn…
graph-search-older-commits = Tìm kiếm commit cũ hơn
graph-could-not-load-older-commits = Không thể tải commit cũ hơn

graph-pull-request =
    { "" }
    Yêu cầu kéo #{ $number }

graph-tag = Thẻ
graph-remote-branch-2 = Nhánh từ xa
graph-current-branch = Nhánh hiện tại
graph-local-branch = Nhánh cục bộ
graph-upstream-is-missing-locally-fetch-with = { $upstream } nguồn trên không có cục bộ. Tải về với pruning hoặc đặt một upstream mới.
graph-no-upstream-branch-configured = Không cấu hình nhánh lên.
graph-up-to-date-with-upstream = Cập nhật với tham chiếu cục bộ cho { $upstream }.
graph-ahead-of-upstream = { $count } commit đi trước tham chiếu cục bộ cho { $upstream }.
graph-behind-upstream = { $count } commit đi sau tham chiếu cục bộ cho { $upstream }.
graph-ahead-and-behind-upstream = { $ahead } đi trước và { $behind } đi sau tham chiếu cục bộ cho { $upstream }.
graph-merging-into = Sáp nhập { $incoming } thành { $current }
graph-rebasing-onto = Đổi { $incoming } thành { $current }.
graph-merge-in-progress = Đang hợp nhất
graph-rebase-in-progress = Đang rebase

graph-operation-in-progress =
    { $state ->
        [cherry-picking] Đang cherry-pick
        [reverting] Đang revert
        [applying-mailbox] Đang nhập Patch
       *[other] Đang thực hiện thao tác Git
    }

graph-with-merge-conflicts = { $status } — phát hiện xung đột hợp nhất
graph-abort-merge = Hủy Hợp nhất

graph-abort-operation =
    { $operation ->
        [cherry-pick] Hủy Cherry-pick
        [revert] Hủy Revert
        [am] Hủy Import Patch
       *[other] Hủy Rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] Tiếp tục Cherry-pick
        [revert] Tiếp tục Revert
        [am] Tiếp tục nhập bản vá
       *[other] Tiếp tục Rebase
    }

graph-recovery = Khôi phục
graph-skip-commit = Bỏ qua Commit
graph-git-could-not-verify-the-merge = Git không thể xác nhận việc sáp nhập. Cập nhật kho và thử lại.
graph-git-could-not-verify-the-operation = Git không thể xác nhận thao tác. Cập nhật kho và thử lại.
graph-git-will-try-to-restore-the = Git sẽ cố gắng khôi phục chỉ mục và cây làm việc từ trước khi sáp nhập. Xem lại Các thay đổi làm việc sau đó, đặc biệt nếu sáp nhập bắt đầu với các sửa đổi cục bộ.
graph-git-will-return-the-branch-to = Git sẽ đưa nhánh trở về đầu trước khi rebase. Các chỉnh sửa được thực hiện trong quá trình rebase có thể bị mất. Xem lại Thay đổi đang làm việc sau đó để kiểm tra bất kỳ autostash nào được áp dụng lại.
graph-git-will-stop-this-operation-and = Git sẽ dừng thao tác này và cố gắng khôi phục trạng thái bắt đầu. Các giải pháp xung đột được thực hiện trong quá trình thao tác có thể bị mất.
graph-the-git-operation-changed-review-the = Hoạt động Git đã thay đổi. Xem lại trạng thái hiện tại trước khi hủy bỏ.
