graph-filter-branches-and-tags = กรองสาขาและแท็ก
graph-no-matching-branches-or-tags = ไม่พบสาขาหรือแท็กที่ตรงกัน
graph-check-out = เช็กเอาต์
graph-check-out-detached = เช็คเอาท์แบบแยก
graph-check-out-2 = เช็กเอาต์ { $name }
graph-preset-name = ชื่อที่ตั้งไว้ล่วงหน้า
graph-save-graph-preset = บันทึกค่ากราฟที่ตั้งไว้ก่อน
graph-save-preset = บันทึกค่าที่ตั้งไว้ล่วงหน้า
graph-a-graph-preset-already-uses-that = ชื่อของกราฟที่ตั้งไว้ล่วงหน้านั้นใช้อยู่แล้ว
graph-the-checked-out-commit-is-outside = คอมมิตที่เช็คเอาต์อยู่นอกประวัติที่โหลด
graph-go-to-checked-out-commit = ไปยังคอมมิตที่เลือกไว้

graph-column-width =
    { $column ->
        [refs] ความกว้างคอลัมน์ Branch / Tag
        [graph] ความกว้างคอลัมน์กราฟ
        [message] ความกว้างคอลัมน์คำอธิบายคอมมิต
        [author] ความกว้างคอลัมน์ผู้เขียน
        [date] ความกว้างคอลัมน์วันที่/เวลาคอมมิต
        [sha] ความกว้างคอลัมน์ Sha
       *[changes] ความกว้างคอลัมน์การเปลี่ยนแปลง
    }

graph-drag-or-use-the-left-and = ลากหรือใช้ปุ่มลูกศรซ้ายและขวา เพื่อเปลี่ยนขนาด คลิกสองครั้ง หรือกดปุ่ม Delete เพื่อตั้งค่าใหม่
graph-column-branch-tag = สาขา / แท็ก
graph-go-to-the-pinned-branch = ไปยังสาขาที่ปักหมุด
graph-column-commit-message = ข้อความคอมมิต
graph-column-settings = ตั้งค่าคอลัมน์
graph-columns = คอลัมน์
graph-author = ผู้เขียน
graph-branch-tag = สาขา / แท็ก
graph-changes = เปลี่ยนแปลง
graph-commit-date-time = วันที่/ เวลาคอมมิท
graph-commit-description = คำอธิบายคอมมิต
graph-graph = กราฟ
graph-sha = Sha
graph-reset-column-widths = ตั้งค่าความกว้างคอลัมน์ใหม่
graph-reset-columns-to-default-layout = รีเซ็ตคอลัมน์เป็นเลย์เอาต์เริ่มต้น
graph-reset-columns-to-compact-layout = รีเซ็ตคอลัมน์เป็นเลย์เอาต์แบบกะทัดรัด
graph-customize-this-repository = ปรับแต่งคลังโค้ดนี้
graph-smart-branch-visibility-2 = การมองเห็นสาขาอัจฉริยะ
graph-save-current-layout = บันทึกการจัดวางปัจจุบัน…
graph-use-profile-defaults = ใช้โพรไฟล์ปริยาย
graph-repository-graph-presets = ค่าที่ตั้งไว้ล่วงหน้าของกราฟคลังโค้ด
graph-lazy-load-commits = โหลดคอมมิตแบบขี้เกียจในกราฟ
graph-show-commit-description-in-graph = แสดงคำอธิบายคอมมิตในกราฟ
graph-hidden-branches-tags = สาขา/ แท็กที่ซ่อน
graph-show = แสดง { $name }
graph-show-all = แสดงทั้งหมด
graph-column-author = ผู้เขียน
graph-column-commit-date-time = วันที่/ เวลาคอมมิท
graph-column-sha = SHA
graph-column-changes = เปลี่ยนแปลง
graph-clear-filters = ล้างตัวกรอง
graph-edit = แก้ไข
graph-committer-dates-through-utc = วันที่คอมมิต { $from } ถึง { $through } UTC
graph-committer-date-from-utc = เริ่มตั้งแต่วันที่ { $from } UTC
graph-committer-date-through-utc = วันที่คอมมิตผ่าน { $through } UTC
graph-filtered-history = ประวัติที่ถูกกรอง
graph-filtered-history-2 = ประวัติที่ถูกกรอง· { $detail }
graph-soloing-branches = แยก { $count } สาขา: { $names }
graph-stop-soloing = หยุดทำงานคนเดียว
graph-first-bad-commit = คอมมิตที่ไม่ดีครั้งแรก { $sha }
graph-bisect-in-progress-marked-testing = กำลังทำ bisect · { $count } ถูกทำเครื่องหมาย · กำลังทดสอบ { $sha }
graph-reset-bisect = จบการค้นหาแบบทวิภาค
graph-no-commits-yet-make-the-first = ยังไม่มีการคอมมิท - ทำคอมมิตครั้งแรกทางด้านขวา
graph-wip-hint = // WIP
graph-could-not-load-history-retry = ไม่สามารถเรียกประวัติการใช้งานได้ โปรดลองใหม่อีกครั้ง
graph-load-more-commits = โหลดคอมมิทเพิ่มเติม
graph-loading-more-commits = กำลังโหลดคอมมิทเพิ่มเติม…
graph-browse-branches-and-tags-on-this = เรียกดูสาขาและแท็กบนคอมมิตนี้
graph-search-branches-and-tags-on-this = ค้นหาสาขาและแท็กบนคอมมิตนี้
graph-remote-branch = สาขาจากรีโมท: { $name }
graph-worktree-uncommitted-changes = มีการเปลี่ยนแปลงที่ยังไม่ได้ commit { $count } รายการใน worktree ที่ { $path } คลิกเพื่อเปิด
graph-file-count = { $count } ไฟล์
graph-search-commits-by-message-author-or = ค้นหาคอมมิตตามข้อความ ผู้เขียน หรือ sha
graph-previous-shift-enter = ก่อนหน้า (Shift+Enter)
graph-next-enter = ต่อไป (ปุ่ม Enter)
graph-close-esc = ปิด (Esc)
graph-history-filters = ตัวกรองประวัติการใช้งาน

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
               *[other] { $count } การจับคู่ที่โหลด
            }
       *[all]
            { $count ->
               *[other] { $count } การจับคู่
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $position } จาก { $count } รายการที่ตรงกับตัวเลือก
       *[all] { $position } จาก { $count } รายการ
    }

graph-searching-older-commits = ค้นหาคอมมิตเก่า…
graph-search-older-commits = ค้นหาคอมมิตเก่า
graph-could-not-load-older-commits = ไม่สามารถโหลดคอมมิตเก่าได้

graph-pull-request =
    { "" }
    ดึงคำขอ # { $number }

graph-tag = แท็ก
graph-remote-branch-2 = สาขาจากรีโมท
graph-current-branch = สาขาปัจจุบัน
graph-local-branch = สาขาโลคอล
graph-upstream-is-missing-locally-fetch-with = { $upstream } ต้นทางขาดหายไปในเครื่อง ดึงข้อมูลด้วยการตัดออก (pruning) หรือตั้งค่า upstream ใหม่
graph-no-upstream-branch-configured = ไม่ได้ตั้งค่าสาขาต้นทาง
graph-up-to-date-with-upstream = เป็นปัจจุบันกับ ref ท้องถิ่นสำหรับ { $upstream }
graph-ahead-of-upstream = นำหน้า ref ท้องถิ่นสำหรับ { $upstream } { $count } คอมมิต
graph-behind-upstream = ตามหลัง ref ท้องถิ่นสำหรับ { $upstream } { $count } คอมมิต
graph-ahead-and-behind-upstream = { $ahead } นำหน้าและ { $behind } ตาม ref ท้องถิ่นสำหรับ { $upstream }
graph-merging-into = ผสม { $incoming } เข้ากับ { $current }
graph-rebasing-onto = เปลี่ยนจาก { $incoming } เป็น { $current }
graph-merge-in-progress = กำลังรวมโค้ด
graph-rebase-in-progress = กำลัง rebase

graph-operation-in-progress =
    { $state ->
        [cherry-picking] กำลัง cherry-pick
        [reverting] กำลัง revert
        [applying-mailbox] กำลัง import patch
       *[other] กำลังดำเนินการ Git
    }

graph-with-merge-conflicts = { $status } - ตรวจพบความขัดแย้งในการรวมเข้าด้วยกัน
graph-abort-merge = ยกเลิกการรวมโค้ด

graph-abort-operation =
    { $operation ->
        [cherry-pick] ยกเลิกการ cherry-pick
        [revert] ยกเลิกการ revert
        [am] ยกเลิกการ import patch
       *[other] ยกเลิกการ rebase
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] ดำเนินการ cherry-pick ต่อ
        [revert] ดำเนินการ revert ต่อ
        [am] ดำเนินการ import patch ต่อ
       *[other] ดำเนินการ Rebase ต่อ
    }

graph-recovery = การกู้คืน
graph-skip-commit = ข้ามคอมมิต
graph-git-could-not-verify-the-merge = Git ไม่สามารถตรวจสอบการรวมเข้ากันได้ โปรดปรับปรุงแหล่งเก็บและลองใหม่อีกครั้ง
graph-git-could-not-verify-the-operation = Git ไม่สามารถตรวจสอบปฏิบัติการได้ โปรดปรับปรุงแหล่งเก็บข้อมูลและลองใหม่อีกครั้ง
graph-git-will-try-to-restore-the = Git จะพยายามกู้คืน index และ working tree จากก่อนการรวมโค้ด ตรวจสอบ Working Changes หลังจากนั้น โดยเฉพาะอย่างยิ่งหากการรวมโค้ดเริ่มต้นด้วยการแก้ไขในเครื่อง
graph-git-will-return-the-branch-to = Git จะคืนค่าสาขาไปยังปลายทางก่อนการ rebase การแก้ไขที่ทำระหว่างการ rebase อาจสูญหาย ตรวจสอบ Working Changes หลังจากนั้นสำหรับ autostash ที่นำกลับมาใช้ใหม่
graph-git-will-stop-this-operation-and = Git จะหยุดการดำเนินการนี้และพยายามกู้คืนสถานะเริ่มต้น การแก้ไขความขัดแย้งที่ทำระหว่างการดำเนินการอาจสูญหายไป
graph-the-git-operation-changed-review-the = ปฏิบัติการของ Git เปลี่ยนแปลง โปรดตรวจสอบสถานะปัจจุบันก่อนที่จะยกเลิก
