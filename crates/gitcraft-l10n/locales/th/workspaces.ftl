workspaces-failed = ล้มเหลว
workspaces-succeeded = สำเร็จ
workspaces-scan-for-repositories = สแกนคลังโค้ด
workspaces-checked-folders = ตรวจสอบโฟลเดอร์ { $count } แห่ง
workspaces-close = ปิด
workspaces-repositories-found = พบแหล่งจัดเก็บ { $count } แห่ง
workspaces-linked-worktrees-grouped = จัดกลุ่ม worktrees { $count } รายการ
workspaces-folders-could-not-be-read = ไม่สามารถอ่านโฟลเดอร์ { $count } รายการได้
workspaces-filter-discovered-repositories = กรองคลังโค้ดที่ค้นพบ
workspaces-select-visible = เลือกที่เห็นได้
workspaces-clear-visible = ล้างที่แสดง
workspaces-selected-count = { $count } รายการที่เลือก
workspaces-no-git-working-directories-found = ไม่มีไดเรกทอรีทำงานของ Git อยู่
workspaces-no-repositories-match-the-filter = ไม่พบคลังโค้ดที่ตรงกับตัวกรอง
workspaces-already-in-favorites = อยู่ในรายการโปรดอยู่แล้ว
workspaces-review-discovered-repositories = ตรวจสอบคลังโค้ดที่ค้นพบ
workspaces-add-to-favorites = เพิ่มไปยังรายการโปรด
workspaces-added-to-favorites = เพิ่มแหล่งจัดเก็บ { $count } แห่งไปยังรายการโปรด
workspaces-remote-branches-will-be-deleted = คำเตือน: จะลบสาขาระยะไกล { $count } สาขา การดำเนินการนี้ไม่สามารถเลิกทำได้
workspaces-older-than-days = เก่ากว่า (วัน):
workspaces-merge-status = สถานะการรวมเข้าด้วยกัน:
workspaces-any = ทุกรายการ
workspaces-merged = รวมแล้ว
workspaces-not-merged = ยังไม่ได้รวม
workspaces-remote-status = สถานะทางไกล:
workspaces-has-upstream = มี upstream
workspaces-doesnt-have-upstream = ไม่มี upstream
workspaces-upstream-gone = upstream หายไปแล้ว
workspaces-compare-patches-against-the-default-branch = เปรียบเทียบแพตช์กับสาขาเริ่มต้น แพตช์ที่เทียบเท่าอาจมีคอมมิตที่แตกต่างกัน
workspaces-include-squash-and-rebase-merged-changes = รวมการเปลี่ยนแปลงที่เกิดจากการรวมตัว squash และ rebase
workspaces-enter-the-age-in-whole-days = ป้อนอายุเป็นวันเต็ม
workspaces-eligible-branches-shown = { $shown } จาก { $total } สาขาที่เข้าร่วมได้
workspaces-select-all-branches = เลือกทุกสาขา

workspaces-show-excluded =
    { $action ->
        [hide] ซ่อนที่ไม่รวม ({ $count })
       *[show] แสดงที่ไม่รวม ({ $count })
    }

workspaces-default-branch = สาขาเริ่มต้น
workspaces-checked-out-at = เช็คเอาท์ที่ { $worktree }
workspaces-loading = กำลังโหลด…
workspaces-no-branches-match-the-current-filters = ไม่พบสาขาที่ตรงกับตัวกรองปัจจุบัน
workspaces-equivalent-patch = แพตช์ที่เทียบเท่า
workspaces-not-merged-2 = ยังไม่ได้รวม
workspaces-upstream-branch-gone = { $upstream } (หายไป)
workspaces-none = ไม่มี
workspaces-upstream = ต้นทาง
workspaces-delete-remote-option = ระยะไกล
workspaces-also-delete-remote-branch = ลบสาขาระยะไกล { $upstream } ด้วย
workspaces-delete-branches = ลบ { $count } สาขา
workspaces-clean-up-local-branches = จัดการสาขาในเครื่อง
workspaces-sparse-checkout = Sparse Checkout
workspaces-turn-on = เปิดใช้งาน
workspaces-update = ปรับปรุง
workspaces-turn-off = ปิดใช้งาน
workspaces-only-files-matching-these-patterns-stay = แฟ้มที่ตรงกับรูปแบบนี้เท่านั้นที่ยังคงอยู่ในโฟลเดอร์ทำงาน (หนึ่งในแต่ละบรรทัด, รูปแบบ .gitignore) ส่วนที่เหลือจะยังคงอยู่ในแหล่งจัดเก็บ
workspaces-favorites = รายการโปรด
workspaces-open = เปิด
workspaces-recent = ล่าสุด
workspaces-search-repositories = ค้นหาคลังโค้ด
workspaces-scan-folder = สแกนโฟลเดอร์
workspaces-choose-a-folder-to-scan-for = เลือกโฟลเดอร์ที่จะตรวจหาแหล่งเก็บข้อมูล Git
workspaces-read-the-working-copy-and-branch = อ่านสถานะ working copy และสาขาอีกครั้ง
workspaces-refresh-status = ปรับปรุงสถานะ
workspaces-fetch-all = ดึงข้อมูลทั้งหมด
workspaces-fetch-all-repositories = ดึงข้อมูลคลังโค้ดทั้งหมด
workspaces-pull-all = ดึงทั้งหมด
workspaces-pull-all-repositories = พูลคลังโค้ดทั้งหมด
workspaces-location = สถานที่
workspaces-repository = คลังโค้ด
workspaces-resize-column = ปรับขนาดคอลัมน์ { $title }
workspaces-branch = สาขา
workspaces-remove-all = ลบทั้งหมด
workspaces-fetch = ดึงข้อมูล { $count }
workspaces-open-repositories = เปิดแหล่งจัดเก็บ { $count } แห่ง
workspaces-no-results-found = ไม่มีผลลัพธ์
workspaces-none-yet = ยังไม่มี
workspaces-git-operation-running = ปฏิบัติการ Git กำลังทำงานอยู่
workspaces-add-repository-to-favorites = เพิ่มแหล่งจัดเก็บไปยังรายการโปรด
workspaces-remove-repository-from-favorites = ลบแหล่งจัดเก็บจากรายการโปรด
workspaces-worktree-of = worktree ของ { $repository }
workspaces-fetch-repository = ดึงข้อมูลคลังโค้ด
workspaces-open-in-file-manager = เปิดในตัวจัดการแฟ้ม
workspaces-pull-repository = พูลคลังโค้ด
workspaces-remove-repository = ลบแหล่งจัดเก็บ
workspaces-checked = ตรวจสอบแล้ว { $age }
workspaces-checking = กำลังตรวจสอบ…
workspaces-the-repository-is-unavailable = คลังโค้ดไม่พร้อมใช้งาน
workspaces-conflicts = ข้อขัดแย้ง
workspaces-clean = สะอาด
workspaces-change-count = เปลี่ยนแปลง { $count } ครั้ง
workspaces-repository-management = จัดการคลังโค้ด
workspaces-no-repositories-to-fetch = ไม่มีแหล่งเก็บข้อมูลที่จะดึง
workspaces-no-repositories-to-pull = ไม่มีคลังโค้ดให้พูล
workspaces-wait-for-the-repositories-being-pulled = รอให้การดึงข้อมูลหรือ fetch คลังโค้ดเสร็จสิ้น
workspaces-wait-for-the-current-repository-operation = รอให้การดำเนินการคลังโค้ดปัจจุบันเสร็จสิ้นก่อนที่จะ fetch หรือ pull การเลือกนี้

workspaces-bulk-progress =
    { $action ->
        [pull] กำลังดึงคลังโค้ด ({ $done } จาก { $total } เสร็จสมบูรณ์)…
       *[fetch] กำลังดึงข้อมูลคลังโค้ด ({ $done } จาก { $total } เสร็จสมบูรณ์)…
    }

workspaces-skipped-the-folder-no-longer-contains = ข้าม { $path } โฟลเดอร์นี้ไม่มีคลังโค้ดการทำงานอีกต่อไป

workspaces-bulk-done =
    { $failed ->
        [0]
            { $action ->
                [pull]
                    { $total ->
                       *[other] พูล { $done } จาก { $total } คลังโค้ด
                    }
               *[fetch]
                    { $total ->
                       *[other] ดึงข้อมูล { $done } จาก { $total } คลังโค้ด
                    }
            }
       *[other]
            { $action ->
                [pull]
                    { $total ->
                       *[other] ดึง { $done } จาก { $total } คลังโค้ด; { $failed } ล้มเหลว
                    }
               *[fetch]
                    { $total ->
                       *[other] ดึงข้อมูล { $done } จาก { $total } คลังโค้ด; { $failed } ล้มเหลว
                    }
            }
    }

workspaces-all-repositories = ทุกคลังโค้ด
workspaces-all-operations = ปฏิบัติการทั้งหมด
workspaces-any-result = ผลลัพธ์ใดๆ
workspaces-copy-summary = คัดลอกสรุป
workspaces-copy-the-time-operation-and-result = คัดลอกเวลา การดำเนินการ และผลลัพธ์สำหรับแต่ละรายการที่ตรงกัน คำสั่ง เอาต์พุต และพาธคลังโค้ดจะถูกละเว้น
workspaces-entries-shown = { $shown } จาก { $count } รายการ
workspaces-no-activity-matches-these-filters = ไม่มีกิจกรรมที่ตรงกับตัวกรองเหล่านี้
workspaces-no-git-activity-yet = ยังไม่มีกิจกรรม Git
workspaces-command-duration = ระยะเวลาคำสั่ง
workspaces-command-took-at-least-2-seconds = คำสั่งใช้เวลาอย่างน้อย2วินาที
workspaces-open-conflict = เปิดข้อขัดแย้ง
workspaces-review-stash = ตรวจสอบ stash
workspaces-activity-log = ปูมบันทึกกิจกรรม
workspaces-plan-main-window = หน้าต่างหลักและ Git ประจำวัน
workspaces-stage-1 = ขั้นที่ 1
workspaces-tabs-toolbar-panels-commit-graph-stage = แท็บ, แถบเครื่องมือ, แผง, กราฟคอมมิต · Stage, commit, amend, discard · สาขา, แท็ก, stash · Fetch, pull, push · Undo / redo, ค้นหา, บันทึกกิจกรรม
workspaces-plan-deeper-graph-and-diffs = กราฟและ diffs ที่ละเอียดขึ้น
workspaces-hunk-inline-split-diffs-line-staging = diff แบบ Hunk / inline / split, การเตรียมไฟล์แบบบรรทัด, แก้ไขและบันทึก · ประวัติไฟล์และ blame · คอลัมน์กราฟเพิ่มเติม, สาขาเดี่ยว / ซ่อนสาขา · เปรียบเทียบคอมมิต, โหลดประวัติเพิ่มเติม, diff รูปภาพ
workspaces-stage-2 = ขั้นที่ 2
workspaces-interactive-rebase-merge-conflict-tool-reword = interactive rebase · เครื่องมือแก้ไขความขัดแย้งในการรวม · Reword, squash, drop
workspaces-rewriting-history-and-conflicts = เขียนประวัติศาสตร์และความขัดแย้งใหม่
workspaces-stage-3 = ขั้นที่ 3
workspaces-remotes-worktrees-submodules-gitflow-lfs-credent = remotes, worktrees, submodules · Gitflow, LFS · Credential Manager, SSH, GPG · คิวงานพร้อมความคืบหน้า
workspaces-repository-management-and-accounts = การจัดการแหล่งเก็บข้อมูลและบัญชีผู้ใช้
workspaces-stage-4 = ขั้นที่ 4
workspaces-command-palette-built-in-terminal-workspaces = จานสีคำสั่ง · เทอร์มินัลภายใน · พื้นที่ทำงาน, โพรไฟล์, ตัวเลือก · ชุดตกแต่ง
workspaces-productivity = ผลผลิต
workspaces-stage-5 = ขั้นที่ 5
workspaces-online-services-ai-and-shipping = บริการออนไลน์, AI และการขนส่ง
workspaces-pull-requests-issues-launchpad-cloud-patches = คำขอดึงข้อมูล, ปัญหา, Launchpad · แพทช์บนคลาวด์, ทีม · ช่วยเหลือ AI, แสดงเอเจนซี่ · ติดตั้งและปรับปรุง
workspaces-stage-6 = ขั้นที่ 6
workspaces-gitcraft-feature-plan = วางแผนฟีเจอร์ของ GitCraft
workspaces-plan-done = เสร็จแล้ว
workspaces-plan-in-progress = กำลังดำเนินการ
workspaces-plan-planned = วางแผนไว้
workspaces-workspace-heading = พื้นที่ทำงาน
workspaces-repositories-shown = แสดง { $shown } จาก { $total } รายการ
workspaces-workspaces = พื้นที่ทำงาน
workspaces-workspace = พื้นที่ทำงาน
workspaces-deleted-the-workspace = ลบพื้นที่ทำงาน
workspaces-workspaces-heading = พื้นที่ทำงาน
workspaces-new-workspace = พื้นที่ทำงานใหม่
workspaces-import = นำเข้า
workspaces-editor-workspace-file = แฟ้มพื้นที่ทำงานของตัวแก้ไข…
workspaces-gitcraft-workspace-file = แฟ้มพื้นที่ทำงานของ GitCraft…
workspaces-all-workspaces = ← พื้นที่ทำงานทั้งหมด
workspaces-choose-a-code-workspace-file = เลือกไฟล์ .code-workspace
workspaces-editor-workspace = พื้นที่ทำงานของ Editor
workspaces-created-the-workspace = สร้าง workspace { $name }
workspaces-search-workspaces = ค้นหาพื้นที่ทำงาน
workspaces-no-workspaces-yet-create-one-to = ยังไม่มีการสร้างพื้นที่ทำงาน สร้างพื้นที่ทำงานใหม่เพื่อจัดกลุ่มแหล่งจัดเก็บ
workspaces-no-workspaces-match-this-search = ไม่พบ workspace ที่ตรงกับการค้นหานี้
workspaces-repository-count = { $count } สถานที่เก็บข้อมูล
workspaces-repository-count-missing = { $count } repositories · { $missing } หายไป
workspaces-delete-workspace = ลบพื้นที่ทำงาน
workspaces-export-workspace = ส่งออกพื้นที่ทำงาน
workspaces-edit-workspace = แก้ไขพื้นที่ทำงาน
workspaces-edit-the-workspace-name-and = เปลี่ยนชื่อและสีของพื้นที่ทำงาน
workspaces-save-changes = บันทึกการเปลี่ยนแปลง
workspaces-concurrent-edit = โปรไฟล์หรือรายการพื้นที่ทำงานเปลี่ยนไปในหน้าต่างอื่น ตรวจสอบพื้นที่ทำงานปัจจุบันแล้วลองอีกครั้ง
workspaces-updated-the-workspace = อัปเดตพื้นที่ทำงาน { $name }
workspaces-this-workspace = พื้นที่ทำงานนี้
workspaces-delete-the-workspace = ลบพื้นที่ทำงาน { $name } ?
workspaces-its-repositories-stay-on-disk-only = ส่วนเก็บข้อมูลของมันจะยังคงอยู่บนดิสก์ มีเพียงพื้นที่ทำงานเท่านั้นที่ถูกลบออก
workspaces-cancel = ยกเลิก
workspaces-select-a-workspace-to-see-its = เลือกพื้นที่ทำงานเพื่อดูแหล่งจัดเก็บและการกระทำของมัน
workspaces-workspace-name = ชื่อพื้นที่ทำงาน
workspaces-open-or-clone-some-repositories-first = เปิดหรือโคลนแหล่งเก็บข้อมูลบางแห่งก่อน หรือเพิ่มมันจากแผงควบคุมพื้นที่ทำงาน
workspaces-repositories = คลังโค้ด
workspaces-clear = ล้าง
workspaces-select-all = เลือกทั้งหมด
workspaces-create-workspace = สร้างพื้นที่ทำงาน
