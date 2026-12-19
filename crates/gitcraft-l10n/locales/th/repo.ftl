repo-base-version = เวอร์ชันพื้นฐาน
repo-common-ancestor = บรรพบุรุษที่เหมือนกัน
repo-copy-base-version = คัดลอกเวอร์ชันพื้นฐาน
repo-the-base-file-is-empty = ไฟล์พื้นฐานว่างเปล่า
repo-review-this-encoding-before-saving = ตรวจสอบการเข้ารหัสนี้ก่อนบันทึก
repo-some-original-bytes-could-not-be = ไม่สามารถถอดรหัสไบต์ต้นฉบับบางส่วนได้ เลือกการเข้ารหัสคลังโค้ดที่ถูกต้องเพื่อเก็บรักษาไว้ การแปลงเอาต์พุตนี้เป็น UTF-8 จะบันทึกข้อความที่แสดงและสามารถแทนที่ไบต์ที่ถอดรหัสไม่ได้
repo-convert-output-to-utf-8 = แปลงผลลัพธ์เป็น UTF-8
repo-saved-conflict-markers-remain-to-resolve = บันทึก { $file }; เครื่องหมายความขัดแย้งยังคงอยู่เพื่อแก้ไข
repo-save-this-file-as-utf-8 = บันทึกไฟล์นี้เป็น UTF-8?
repo-the-current-encoding-cannot-preserve-all = การเข้ารหัสปัจจุบันไม่สามารถเก็บรักษาอักขระทั้งหมดได้ ไฟล์ต้นฉบับไม่เปลี่ยนแปลง แปลงเป็น UTF-8 พร้อมเครื่องหมายลำดับไบต์หรือไม่?
repo-save-as-utf-8 = บันทึกเป็น UTF-8
repo-loading-conflict = กำลังโหลดข้อขัดแย้ง…
repo-keep-deletion = เก็บการลบไว้
repo-keep-modified-file = เก็บแฟ้มที่แก้ไขแล้วไว้
repo-take-current = ใช้เวอร์ชันปัจจุบัน ({ $branch })
repo-take-incoming = ใช้เวอร์ชันขาเข้า ({ $branch })
repo-keep-current = เก็บเวอร์ชันปัจจุบัน
repo-keep-incoming = เก็บเวอร์ชันขาเข้า
repo-previous-conflict = ความขัดแย้งก่อนหน้า
repo-next-conflict = ความขัดแย้งถัดไป
repo-conflict-of = ความขัดแย้ง { $current } จาก { $total }
repo-next-unresolved-file = แฟ้มที่ยังไม่ได้แก้ไขถัดไป
repo-hide-base = ซ่อนฐาน
repo-show-base = แสดงฐาน
repo-inspect-the-common-ancestor-from-gits = ตรวจสอบบรรพบุรุษที่เหมือนกันจากดัชนีความขัดแย้งของ Git
repo-no-base-added-on-both-sides = ไม่มีฐาน · เพิ่มทั้งสองด้าน
repo-no-base-version = ไม่มีรุ่นพื้นฐาน
repo-base-preview-unavailable-for-binary-conflicts = ไม่สามารถดูตัวอย่างพื้นฐานได้สำหรับความขัดแย้งแบบไบนารี
repo-files-left = เหลือแฟ้ม { $count } แฟ้ม
repo-deleted-in-modified-in = ถูกลบใน { $deleted }, แก้ไขใน { $modified }
repo-this-is-a-binary-file-so = นี่เป็นแฟ้มไบนารี ดังนั้น บรรทัดของมันจะไม่สามารถรวมเข้ากับแฟ้มนี้ได้ เลือกรุ่นที่ต้องการเก็บไว้ ด้วยการเลือก เก็บปัจจุบัน หรือ เก็บที่เข้า
repo-this-file-has-no-conflict-markers = แฟ้มนี้ไม่มีเครื่องหมายการปะทะ เลือกรุ่นที่ต้องการเก็บไว้ หรือทำการทำเครื่องหมายว่าแก้ไขแล้ว จากรายการแฟ้ม
repo-take-all = เลือกทั้งหมด
repo-no-lines-on-this-side = (ไม่มีบรรทัดทางนี้)
repo-take-this-line = เลือกบรรทัดนี้
repo-conflict-markers-remain = เครื่องหมายความขัดแย้งยังคงอยู่
repo-conflicts-left = เหลือการขัดแย้ง { $count } รายการ
repo-edited-by-hand = แก้ไขด้วยตนเอง
repo-all-conflicts-decided = ตัดสินใจความขัดแย้งทั้งหมดแล้ว
repo-output = ผลลัพธ์
repo-create-conflict-chunks = สร้างส่วนความขัดแย้ง
repo-save-output = บันทึกผลลัพธ์
repo-type-in-the-output-directly = พิมพ์ผลลัพธ์โดยตรง
repo-auto-resolve-with-ai = แก้ไขอัตโนมัติด้วย AI
repo-resolving = กำลังแก้ไข…
repo-ask-the-ai-preferences-ai-to = ให้ AI ({ core-ai-settings }) รวมทั้งสองฝั่ง; ตรวจสอบผลลัพธ์ก่อนบันทึก

repo-ai-confidence =
    { $confidence ->
        [high] ความมั่นใจสูง
        [medium] ความมั่นใจปานกลาง
       *[low] ความมั่นใจต่ำ
    }

repo-the-conflict-or-your-output-changed = ข้อขัดแย้งหรือผลลัพธ์ของคุณเปลี่ยนแปลงไป คำแนะนำของ AI ที่ล้าสมัยจะไม่ถูกนำไปใช้
repo-the-output-was-being-saved-so = กำลังบันทึกเอาต์พุต ดังนั้นคำแนะนำของ AI จึงไม่ได้ถูกนำไปใช้ ขออีกครั้งเมื่อการบันทึกเสร็จสิ้น
repo-the-update-is-installing-so-the-ai = GitCraft กำลังติดตั้งการปรับปรุง ดังนั้นคำแนะนำของ AI จึงไม่ได้ถูกนำไปใช้
repo-ai-suggestion-is-in-the-output = คำแนะนำของ AI อยู่ใน Output - ตรวจสอบ จากนั้นบันทึกเอาต์พุต
repo-file-history = ประวัติแฟ้ม
repo-close-esc = ปิด (Esc)
repo-apply-gits-blame-ignore-lists-including = ใช้รายการละเลยข้อกล่าวหาของ Git รวมถึง .git-blame-ignore-revs เมื่อมีอยู่
repo-ignore-revisions = ละเว้นการแก้ไข
repo-blame = บลาเม
repo-history = ประวัติ
repo-could-not-load-file-history = ไม่สามารถเรียกประวัติแฟ้มได้: { $error }
repo-retry = ลองอีกครั้ง
repo-loading-history = กำลังโหลดประวัติการใช้งาน…
repo-no-commits-touch-this-file = ไม่มีคอมมิตใดเกี่ยวข้องกับไฟล์นี้
repo-working-folder-current = โฟลเดอร์ที่ใช้ทำงาน (ปัจจุบัน)
repo-copied-from = คัดลอกมาจาก
repo-renamed-from = เปลี่ยนชื่อจาก
repo-path-then = พาธแล้ว: { $path }
repo-double-click-to-view-on-the = คลิกสองครั้งเพื่อดูกราฟ

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    คลิกสองครั้งเพื่อดูกราฟ

repo-load-older-history = โหลดประวัติการใช้งานเก่า
repo-loading-older-history = กำลังโหลดประวัติการใช้งานเก่า…
repo-retry-older-history = ลองอีกครั้งกับประวัติเก่า
repo-view-on-graph = แสดงบนกราฟ
repo-loading-blame = กำลังโหลด blame…
repo-loading-file-history = กำลังโหลดประวัติของแฟ้ม…
repo-select-a-revision-from-this-files = เลือก revision จากประวัติที่โหลดของไฟล์นี้เพื่อดู blame
repo-this-commit-is-outside-the-loaded = คอมมิตนี้อยู่นอกกราฟที่โหลดหรือตัวกรองปัจจุบัน ประวัติไฟล์ยังเปิดอยู่
repo-loading = กำลังโหลด…
repo-this-file-exceeds-the-preview-limit = แฟ้มนี้เกินขอบเขตการแสดงตัวอย่าง โปรดเปิดมันในเครื่องมือแก้ไขภายนอกเพื่อตรวจสอบ
repo-binary-file = ไฟล์ไบนารี
repo-blame-line-count = { $count } บรรทัด
repo-copy-file-text = คัดลอกข้อความของแฟ้ม
repo-you = นาย
repo-blame-uncommitted = ยังไม่ได้คอมมิต

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    คลิกเพื่อดูบนกราฟ

repo-not-committed-yet = ยังไม่ได้คอมมิต
repo-blame-revision-actions = การดำเนินการของ revision blame
repo-view-previous-revision = ดูการแก้ไขก่อนหน้า
repo-no-previous-revision = ไม่มีการปรับปรุงครั้งก่อน
repo-view-originating-commit = แสดงการคอมมิทที่เริ่มต้น
repo-copy-commit-sha = คัดลอก commit SHA
repo-detached = { $sha } ที่แยกตัว
repo-no-remote = ไม่มีรีโมท
repo-last-fetch-failed = การดึงข้อมูลครั้งสุดท้ายล้มเหลว
repo-auto-fetch-off = ปิดการดึงข้อมูลอัตโนมัติ
repo-fetch-pending = ดึงข้อมูลที่ค้างอยู่
repo-fetch-overdue = ดึงข้อมูลที่ล่าช้า
repo-fetched-recently = ดึงข้อมูลล่าสุด
repo-local-work = ต้นไม้การทำงานในเครื่อง
repo-reviews = รีวิว
repo-open-a-repository-to-see-its = เปิด repository เพื่อดูการเปลี่ยนแปลงที่กำลังทำงาน worktrees และสถานะ fetch
repo-open-a-repository = เปิดคลังโค้ด
repo-filter-repositories-or-branches = กรองคลังโค้ดหรือสาขา
repo-no-open-repositories-match-this-filter = ไม่มีแหล่งจัดเก็บที่เปิดอยู่ที่ตรงกับตัวกรองนี้
repo-open-a-git-repository = เปิดแฟ้มเก็บข้อมูลของ Git
repo-merge-in-progress = กำลังรวมโค้ด
repo-rebase-in-progress = กำลัง rebase
repo-cherry-pick-in-progress = กำลัง cherry-pick
repo-revert-in-progress = กำลัง revert
repo-git-operation-in-progress = ปฏิบัติการ Git กำลังดำเนินการอยู่
repo-repository-unavailable = คลังโค้ดไม่พร้อมใช้งาน
repo-repository-unavailable-showing-last-known-detail = ไม่สามารถเข้าถึงคลังโค้ด แสดงรายละเอียดล่าสุดที่ทราบ
repo-working-tree-clean = ทำความสะอาดต้นไม้ที่ทำงานอยู่
repo-staged-and-unstaged = เตรียมแล้ว { $staged } · ยังไม่ได้เตรียม { $unstaged }
repo-linked-worktrees = { $count } worktrees ที่เชื่อมโยง
repo-last-successful-fetch = ดึงข้อมูลครั้งล่าสุดสำเร็จ { $time }
repo-repository-details-pending = รายละเอียดคลังโค้ดกำลังรอ
repo-open-working-changes = เปิดการเปลี่ยนแปลงที่กำลังทำ
repo-open-working-changes-for = เปิดการเปลี่ยนแปลงที่กำลังทำงานสำหรับ { $repository }
repo-there-are-no-commits-to-rebase = ไม่มีการคอมมิทที่จะทำการปรับฐานใหม่
repo-some-selected-commits-are-no-longer = คอมมิตที่เลือกบางรายการไม่อยู่ในกราฟแล้ว เลือกอีกครั้ง
repo-cherry-pick-a-merge-commit-individually = cherry-pick คอมมิตการรวมแบบเดี่ยวเพื่อเลือก parent สำหรับเปรียบเทียบ
repo-no-commits-to-review = ไม่มี commit ให้ตรวจสอบ
repo-and-more = และอีก { $count } รายการ

repo-merge-commits-excluded =
    คอมมิตการรวมจำเป็นต้อง cherry-pick เป็นรายตัวเพื่อเลือก parent ตรวจสอบคอมมิตที่เลือกอื่น ๆ หรือไม่?

    ถูกยกเว้นจากแผน
    { $names }

repo-review-commits = ตรวจสอบ { $count } Commits
repo-review-selected-commits = ตรวจสอบ commit ที่เลือก

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] การเปลี่ยนชื่อเปลี่ยนแปลง ID ของคอมมิตนี้ ตรวจสอบข้อความก่อนบันทึก คุณสามารถยกเลิกได้ด้วย { app-undo }
       *[other] การเปลี่ยนชื่อเปลี่ยนแปลง ID ของคอมมิตนี้ และ ID ของคอมมิตใหม่กว่า { $newer } รายการ ตรวจสอบข้อความก่อนบันทึก คุณสามารถยกเลิกได้ด้วย { app-undo }
    }

repo-commit-message-first-line-is-the = ข้อความคอมมิต (บรรทัดแรกคือสรุป)
repo-rename-commit = เปลี่ยนชื่อคอมมิต
repo-drop-commits-confirm = คุณแน่ใจหรือว่าต้องการลบการคอมมิท { $count } รายการ?
repo-pick-commits-next-to-each-other = เลือกคอมมิตที่อยู่ติดกันบนสาขาที่เช็คเอาท์เพื่อรวมเข้าด้วยกัน
repo-pick-commits-next-to-each-other-2 = เลือกคอมมิตที่อยู่ติดกันเพื่อรวมเข้าด้วยกัน
repo-there-is-no-older-commit-to = ไม่มีคอมมิทเก่าๆที่จะใช้ squash เข้าไป
repo-pick = เลือก
repo-reword = ปรับคำ
repo-squash = สควอช
repo-fixup = รวมกับคอมมิตก่อนหน้า (Fixup)
repo-edit = หยุดเพื่อแก้ไข (Edit)
repo-drop = ทิ้ง
repo-interactive-cherry-pick = เลือกคอมมิตแบบโต้ตอบ
repo-interactive-rebase = Rebase แบบโต้ตอบ
repo-cherry-picking-commits-onto = Cherry picking { $count } commits ไปยัง { $onto }
repo-rebasing-commits-onto = ปรับแต่งใหม่ { $count } คอมมิท ไปยัง { $onto }
repo-rebasing-commits-onto-root = รีเบส { $count } คอมมิตไปยังจุดเริ่มต้นของประวัติ
repo-cancel-esc = ยกเลิก (Esc)
repo-newest-at-the-top-drag-rows = ใหม่ที่สุดอยู่ด้านบน ลากแถวหรือใช้ Ctrl+↑ ↓ เพื่อจัดลำดับใหม่ Squash จะรวมจดหมายเข้าด้วยกัน Fixup จะเก็บจดหมายที่แก้ไขแล้วไว้ และ Edit จะหยุดชั่วคราวเพื่อทำการเปลี่ยนแปลง
repo-skip-checks-that-git-allows-rewording = ข้ามการตรวจสอบว่า Git อนุญาตให้ใช้การเปลี่ยนคำให้เป็นคำอื่นเพื่อข้าม
repo-move-down-ctrl = ย้ายลง (Ctrl+↓)
repo-move-up-ctrl = ย้ายขึ้น (Ctrl+↑)
repo-finish-editing-the-message-first = แก้ไขจดหมายให้เสร็จก่อน
repo-run-after-this-commit = ประมวลผลหลังจากการคอมมิทนี้
repo-optional-shell-command = คำสั่งเชลล์ที่เลือกได้
repo-run = วิ่ง { $command }
repo-update-message = ปรับปรุงจดหมาย
repo-cancel = ยกเลิก
repo-start-cherry-pick = เริ่ม Cherry Pick
repo-start-rebase = เริ่ม Rebase
repo-cancel-cherry-pick = ยกเลิก Cherry Pick
repo-cancel-rebase = ยกเลิก Rebase
repo-reset = ตั้งค่าใหม่
repo-autosquash = Autosquash
repo-commits-kept = เก็บไว้ { $kept } จาก { $total } commits
repo-commits-kept-first-picked = เก็บไว้ { $kept } จาก { $total } คอมมิต คอมมิตแรกจะถูกเลือกเนื่องจากไม่มีคอมมิตก่อนหน้าที่จะรวมด้วย
repo-failed-at = { $name } ล้มเหลวที่ { $time }
repo-last-succeeded-at = { $name } ครั้งสุดท้ายที่ประสบความสำเร็จที่ { $time }
repo-fetch = ดึงข้อมูล { $remote }
repo-fetch-all = ดึงข้อมูลทั้งหมด
repo-no-matching-fetch-recorded-in-this = ไม่พบ fetch ที่ตรงกันในเซสชัน GitCraft นี้
repo-create-branch = สร้างสาขา
repo-rename-branch = เปลี่ยนชื่อสาขา
repo-delete-branch = ลบ branch
repo-checkout = เช็กเอาต์
repo-set-upstream = ตั้งค่า upstream
repo-fetch-2 = ดึงข้อมูล
repo-pull = พูล
repo-push = พุช
repo-merge = รวม
repo-abort-merge = ยกเลิกการรวม
repo-rebase = รีเบส
repo-commit = คอมมิต
repo-pop-stash = Stash pop
repo-apply-stash = ใช้ stash
repo-create-branch-from-stash = สร้างสาขาจาก stash
repo-discard-changes = ทิ้งการเปลี่ยนแปลง
repo-delete-file = ลบไฟล์
repo-download-lfs-object = ดาวน์โหลดวัตถุ LFS
repo-restore-lfs-working-file = เรียกคืนแฟ้มทำงาน LFS
repo-update-submodule-url = ปรับปรุงที่อยู่ URL ของมอดูลย่อย
repo-git-operation = ปฏิบัติการ Git
repo-staging = การเตรียมไฟล์…
repo-staging-all-changes = เตรียมการเปลี่ยนแปลงทั้งหมด…
repo-unstaging = ยกเลิกการเตรียม…
repo-unstaging-all-changes = ยกเลิกการเตรียมการเปลี่ยนแปลงทั้งหมด…
repo-updating = กำลังปรับปรุง…
repo-fetching = กำลังดึงข้อมูล…
repo-fetching-history = กำลังดึงประวัติการใช้งาน…
repo-pulling = ดึงข้อมูล…
repo-pushing = กำลังดัน…
repo-pushing-tag = กำลังผลักแท็ก…
repo-deleting-remote-tag = ลบแท็กระยะไกล…
repo-committing = คอมมิต…
repo-checking-out = กำลังเช็คเอาท์…
repo-checking-out-remote-branch = กำลังเช็คเอาต์สาขาระยะไกล…
repo-merging = การรวม…
repo-rebasing = การรีเบส…
repo-downloading-lfs-object = กำลังดาวน์โหลดวัตถุ LFS…
repo-restoring-lfs-working-file = กำลังฟื้นฟูแฟ้มทำงาน LFS…
repo-stashing = เก็บชั่วคราว…
repo-working = กำลังทำงาน…
repo-the-repository-read-stopped-unexpectedly = การอ่านคลังโค้ดหยุดทำงานโดยไม่คาดคิด
repo-gitcraft-stopped-receiving-file-change-events = GitCraft หยุดรับเหตุการณ์การเปลี่ยนแปลงแฟ้มจากระบบ ดังนั้น การเปลี่ยนแป้นที่ทำภายนอกระบบอาจจะไม่ปรากฏจนกว่าคุณจะปรับปรุงใหม่: { $error }
repo-changes-made-outside-gitcraft-wont-show = การเปลี่ยนแปลงที่ทำภายนอก GitCraft จะไม่ปรากฏจนกว่าคุณจะปรับปรุงใหม่: { $error }
repo-the-repository-is-no-longer-open = พื้นที่เก็บข้อมูลไม่ได้เปิดอยู่อีกต่อไปแล้ว
repo-choose-what-to-do-with-your = เลือกสิ่งที่จะทำกับการเปลี่ยนแปลงที่ยังไม่ได้ทำการคอมมิชชั่นก่อนที่จะเช็คเอาท์ { $target }

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    นำการเปลี่ยนแปลง: นำการแก้ไขที่เข้ากันได้มาใช้และเก็บไฟล์ที่เตรียมแล้วไว้ในสถานะเตรียมไว้

repo-checkout-stash-and-commit =
    { "" }

    stash: บันทึกงานที่เตรียมแล้ว ไฟล์ที่ยังไม่ได้เตรียม และไฟล์ที่ไม่ได้ติดตามไว้ใน stash ที่ตั้งชื่อ

    คอมมิตแรก: อยู่บนสาขาปัจจุบันและเปิดแผงคอมมิต

repo-checkout-discard-details =
    { "" }

    ทิ้ง: ลบการเปลี่ยนแปลงที่ยังไม่ได้ทำการยืนยัน หลังจากยืนยันทันแล้ว

repo-local-changes-block-checkout = การเปลี่ยนแปลงในเครื่องบล็อกการเช็คเอาต์
repo-switch-with-uncommitted-changes = เปลี่ยนกับการเปลี่ยนแปลงที่ยังไม่ได้ทำการยืนยัน?
repo-bring-changes = นำการเปลี่ยนแปลงมา
repo-stash-and-continue = เก็บชั่วคราวและดำเนินการต่อ
repo-stash-and-switch = เก็บชั่วคราวและสลับ
repo-commit-first = ทำการคอมมิทก่อน
repo-discard-and-switch = ทิ้งและสลับ
repo-discard-changes-and-switch = ทิ้งการเปลี่ยนแปลงและเปลี่ยนไปใช้ที่อื่นหรือไม่?
repo-staged-unstaged-and-untracked-changes-will = การเปลี่ยนแปลงที่เตรียมแล้ว ไฟล์ที่ยังไม่ได้เตรียม และไฟล์ที่ไม่ได้ติดตามจะถูกทิ้งก่อนเช็คเอาท์ { $target } GitCraft เก็บสำรองเพื่อกู้คืน
repo-pull-integrates-changes-from-your-configured = { " " }pull รวมการเปลี่ยนแปลงจาก upstream ที่กำหนดค่าไว้ของคุณ และอาจขอให้คุณ stash การแก้ไขในเครื่องก่อน

repo-the-remote-branch-has-commits-you =
    สาขาจากระยะไกลมีคอมมิตที่คุณไม่มี ดึงข้อมูล { $remote } เพื่อตรวจสอบการอ้างอิงล่าสุด { $pull }

    force push ส่ง { $branch } ไปยัง { $remote }/{ $destination } แทนที่ tip ของ remote ที่ถูกตรวจสอบ Git จะปฏิเสธการอัปเดตหาก remote มีการเปลี่ยนแปลงอีกครั้ง

repo-push-rejected = พุชถูกปฏิเสธ
repo-fetch-remote = ดึงข้อมูลระยะไกล
repo-force-push = บังคับพุช
repo-no-remote-to-push-to = ไม่มีระยะไกลให้พุช
repo-this-repository-has-no-remote-to = คลังโค้ดนี้ไม่มี remote สำหรับ push คุณต้องการเพิ่มหรือไม่? เชื่อมต่อ URL ที่มีอยู่หรือสร้างคลังโค้ดบนบัญชีโฮสติ้งที่เชื่อมต่อ
repo-add-remote = เพิ่มคลังโค้ดระยะไกล
repo-update-push-destination = อัปเดตปลายทางพุช
repo-the-remote-or-push-destination-needs = ปลายทางรีโมทหรือ push ต้องการการตรวจสอบใหม่ ดึงข้อมูลรีโมท ตรวจสอบปลายทางและคอมมิตล่าสุด จากนั้นลอง Push เพื่อตรวจสอบสถานะใหม่ การ pull สามารถแนะนำให้คุณเก็บการแก้ไขในเครื่องไว้ชั่วคราวหากขัดขวางการรวมโค้ด
repo-fetch-remotes = ดึงข้อมูลระยะไกล
repo-remote-rejected-the-push = ระยะไกลปฏิเสธการพุช

repo-review-the-servers-reason-and-use =
    ตรวจสอบเหตุผลของเซิร์ฟเวอร์ และใช้จุดหมายที่อนุญาต หรือแก้ไขข้อกำหนดที่ระบุไว้ก่อนที่จะพยายามอีกครั้ง

    { $details }

repo-open-terminal = เปิดเทอร์มินัล
repo-local-changes-block-the-pull = การเปลี่ยนแปลงในเครื่องบล็อกการพูล
repo-stash-and-pull = เก็บชั่วคราวและพูล
repo-ssh-found-a-different-key-than = SSH พบกุญแจที่แตกต่างจากกุญแจที่บันทึกไว้สำหรับเครื่องนี้ โปรดสอบถามผู้ดูแลระบบเซิร์ฟเวอร์เพื่อยืนยันลายนิ้วมือใหม่ เมื่อตรวจสอบแล้ว ให้ปรับปรุงรายการของเครื่องในแฟ้ม known_hosts ของ SSH และลองใช้คำสั่ง Git อีกครั้ง
repo-ssh-could-not-verify-the-servers = SSH ไม่สามารถตรวจสอบตัวตนของเซิร์ฟเวอร์ได้ ตรวจสอบ fingerprint ที่คาดหวังกับโฮสต์หรือผู้ดูแลระบบเซิร์ฟเวอร์ ลองใช้คำสั่ง Git ในเทอร์มินัลและยอมรับคีย์ก็ต่อเมื่อ fingerprint ที่แสดงตรงกันเท่านั้น

repo-fingerprint-reported-by-ssh =
    { $instructions }

    ลายนิ้วมือที่ SSH รายงาน: { $fingerprint }

repo-ssh-host-key-changed = กุญแจของเครื่อง SSH ถูกเปลี่ยนแปลง
repo-ssh-host-key-needs-verification = กุญแจโฮสต์ SSH ต้องการการยืนยัน
repo-working-in-repositories = กำลังทำงานใน { $count } คลังโค้ด…
repo-removed-orig-backup-files = ลบไฟล์สำรอง .orig จำนวน { $count } ไฟล์
repo-squash-merge-into = รวม { $branch } เข้าสู่ { $into }
repo-all = ทั้งหมด
repo-changes = เปลี่ยนแปลง
repo-behind = ล้าหลัง
repo-missing = ขาดหาย
repo-workspace = พื้นที่ทำงาน
repo-add-from-hosting-services = เพิ่มจากบริการโฮสต์
repo-close = ปิด
repo-search-repositories = ค้นหาคลังโค้ด
repo-clone-with = โคลนด้วย
repo-for-newly-added-repositories = สำหรับแหล่งจัดเก็บที่เพิ่มใหม่
repo-no-hosting-account-is-connected-connect = ไม่ได้เชื่อมต่อบัญชีโฮสติ้ง เชื่อมต่อ GitHub, GitLab, Bitbucket หรือ Azure DevOps ใน Preferences เพื่อแสดงคลังโค้ด
repo-loading-repositories = กำลังโหลดแหล่งจัดเก็บ…
repo-no-repositories = ไม่มีคลังโค้ด
repo-private = ส่วนตัว
repo-add-count-repositories = เพิ่มแหล่งจัดเก็บ { $count } แห่ง
repo-clone-after-adding = โคลนหลังเพิ่ม
repo-open-integrations = เปิดการเชื่อมต่อ
repo-select-at-least-one-repository = เลือกอย่างน้อยหนึ่งแหล่งเก็บข้อมูล
repo-added-repositories-to-workspace = เพิ่มคลังโค้ด { $count } รายการใน workspace
repo-repositories-already-in-the-workspace = มีคลังโค้ด { $count } รายการอยู่ในพื้นที่ทำงานแล้ว
repo-choose-where-to-clone-the-new = เลือกที่ที่ต้องการโคลนแหล่งเก็บข้อมูลใหม่
repo-this-workspace-no-longer-exists = พื้นที่ทำงานนี้ไม่มีอยู่แล้ว
repo-change-workspace-colour = เปลี่ยนสีพื้นที่ทำงาน
repo-workspace-colour = สีพื้นที่ทำงาน
repo-colour = สี { $number }
repo-export = ส่งออก
repo-save-this-workspace-as-a-file = บันทึก workspace นี้เป็นไฟล์เพื่อแชร์หรือสำรองข้อมูล
repo-add-a-folder-a-remote-url = เพิ่มโฟลเดอร์, ที่อยู่ URL ระยะไกล หรือแหล่งจัดเก็บที่ถูกโฮสต์ไว้
repo-add-repositories = เพิ่มแหล่งจัดเก็บ

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
               *[other] { $count } ความขัดแย้ง
            }
        [changes] { $count } กับการเปลี่ยนแปลง
        [behind] { $count } ข้างหลัง
       *[missing] หายไป { $count } คน
    }

repo-read-branch-and-working-copy-status = อ่านสถานะ branch และ working-copy อีกครั้ง
repo-refresh = รีเฟรช
repo-fetch-every-cloned-repository = ดึงข้อมูลทุกคลังโค้ดที่โคลน
repo-pull-all = ดึงทั้งหมด
repo-pull-every-cloned-repository = พูลทุกคลังโค้ดที่โคลน
repo-open-all = เปิดทั้งหมด
repo-open-every-cloned-repository-in-tabs = เปิดทุกคลังโค้ดที่โคลนไว้ในแท็บ
repo-clone-missing = โคลนไม่พบ
repo-clone-the-missing-repositories-that-have = โคลนคลังโค้ดที่ขาดหายไปซึ่งมี remote ที่บันทึกไว้
repo-this-workspace-has-no-repositories-yet = workspace นี้ยังไม่มีคลังโค้ด เพิ่มโฟลเดอร์หรือ remote URL
repo-no-repositories-to-show = ไม่มีแหล่งเก็บข้อมูลที่จะแสดง
repo-no-repositories-match-this-search-or = ไม่มีแหล่งเก็บข้อมูลที่ตรงกับการค้นหาหรือตัวกรองนี้
repo-choose-where-to-clone-the-missing = เลือกที่ที่ต้องการโคลนแหล่งเก็บที่หายไป
repo-removed-the-repository-from-the-workspace = ลบคลังโค้ดออกจาก workspace
repo-choose-where-to-clone-the-repository = เลือกตำแหน่งสำหรับโคลนคลังโค้ด
repo-choose-the-repository-folder = เลือกโฟลเดอร์ของแหล่งจัดเก็บ
repo-export-workspace = ส่งออกพื้นที่ทำงาน
repo-gitcraft-workspace = พื้นที่ทำงาน GitCraft
repo-could-not-write-the-workspace = ไม่สามารถเขียนพื้นที่ทำงานได้: { $error }
repo-exported-the-workspace-to = ส่งออกพื้นที่ทำงานไปยัง { $file }
repo-choose-a-gitcraft-workspace-file = เลือกแฟ้มพื้นที่ทำงานของ GitCraft
repo-imported-repositories-into = นำเข้า { $count } คลังโค้ดไปยัง { $name }
repo-remote-url = ที่อยู่ URL ระยะไกล
repo-local-folder = โฟลเดอร์ท้องถิ่น
repo-add-a-local-folder-a-remote = เพิ่มโฟลเดอร์ในเครื่อง, URL รีโมทสำหรับโคลนภายหลัง, หรือคลังโค้ดที่เปิดอยู่แล้วใน GitCraft
repo-browse-hosted-repositories = แสดงแหล่งจัดเก็บที่ถูกโฮสต์ไว้…
repo-add = เพิ่ม
repo-enter-a-repository-url-or-path = ป้อนที่อยู่ URL หรือพาธของแหล่งเก็บข้อมูล โดยไม่ต้องใช้ตัวเลือกคำสั่ง
repo-is-not-a-git-repository = { $folder } ไม่ใช่แหล่งเก็บข้อมูลของ Git
repo-choose-a-folder-enter-a-remote = เลือกโฟลเดอร์, ป้อนรีโมท, หรือเลือกคลังโค้ด
repo-choose-a-repository-to-add = เลือกแหล่งจัดเก็บที่จะเพิ่ม
repo-no-missing-repository-has-a-saved = ไม่มีคลังโค้ดที่ขาดรีโมทที่บันทึกไว้ ใช้ Locate… เพื่อเชื่อมโยงโฟลเดอร์ที่มีอยู่
repo-every-repository-in-this-workspace-is = คลังโค้ดทุกอันในพื้นที่ทำงานนี้อยู่บนเครื่องนี้แล้ว
repo-cloning-repositories = โคลน { $count } คลังโค้ด…
repo-cloned-but-workspace-changed = โคลน { $count } จาก { $total } คลังโค้ด แต่พื้นที่ทำงานมีการเปลี่ยนแปลงระหว่างนั้น โคลน: { $locations }
repo-cloned-of-total = โคลน { $count } จาก { $total } คลังโค้ด
repo-cloned-of-total-with-errors = โคลน { $count } จาก { $total } คลังโค้ด { $errors }
repo-has-a-different-origin = { $folder } มีต้นกำเนิดที่แตกต่างกัน ({ $remote })
repo-linked = เชื่อมโยง { $name }
repo-not-cloned = ยังไม่ได้คลอน
repo-folder-not-found = ไม่พบโฟลเดอร์
repo-checking = กำลังตรวจสอบ…

repo-double-click-to-open =
    { $remote }
    { $path }
    คลิกสองครั้งเพื่อเปิด

repo-double-click-to-open-2 =
    { $subtitle }
    คลิกสองครั้งเพื่อเปิด

repo-open-repository = เปิดคลังโค้ด
repo-fetch-repository = ดึงข้อมูลคลังโค้ด
repo-pull-repository = พูลคลังโค้ด
repo-open-in-file-manager = เปิดในตัวจัดการแฟ้ม
repo-remove-from-workspace = ลบออกจากพื้นที่ทำงาน
repo-clone-this-repository = โคลนคลังโค้ดนี้
repo-clone = โคลน
repo-use-a-folder-that-already-has = ใช้โฟลเดอร์ที่มีแหล่งจัดเก็บนี้อยู่แล้ว
repo-locate = ค้นหา…
repo-unavailable = ไม่พร้อมใช้งาน
repo-conflicts = ข้อขัดแย้ง
repo-clean = สะอาด
repo-undo-pick = ยกเลิกการแก้ไข
repo-redo-pick = ทำการแก้ไขใหม่
repo-next-unpicked = บล็อกที่ยังไม่ได้แก้ไขถัดไป
repo-search-output = ค้นหาในผลลัพธ์
repo-confirm-output-link = เปิดลิงก์นี้จากผลลัพธ์ conflict ในเบราว์เซอร์ของคุณ?
