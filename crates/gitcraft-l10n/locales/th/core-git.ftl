core-git-the-branch-commit-or-push-destination = เป้าหมายของ branch, commit หรือ push เปลี่ยนไปในขณะที่ตรวจสอบ remote
core-git-force-push-requires-a-local-branch = force push ต้องมี branch ในเครื่อง
core-git-the-current-branch-is-no-longer = สาขาปัจจุบันไม่สามารถใช้ได้อีกต่อไปแล้ว
core-git-set-a-single-push-destination-for = กำหนดเป้าหมาย push เดียวสำหรับ branch นี้ก่อนที่จะ force push
core-git-this-push-mapping-requires-an-explicit = การแมป push นี้ต้องการปลายทางที่ระบุอย่างชัดเจนก่อน force push
core-git-the-push-destination-could-not-be = ไม่สามารถระบุเป้าหมาย push ได้
core-git-force-push-requires-a-branch-destination = force push ต้องการปลายทางของ branch
core-git-force-push-requires-one-explicitly-reviewed = force push ต้องการ URL ของ push ที่ได้รับการตรวจสอบอย่างชัดเจนหนึ่งรายการ

core-git-enter-a-name =
    { $kind ->
        [branch] ป้อนชื่อของสาขา
       *[tag] ป้อนชื่อของป้ายกำกับ
    }

core-git-unknown-git-reference-type = ไม่รู้จักประเภทของ Git ที่อ้างถึง

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] ป้อนชื่อ branch ที่ถูกต้อง Git สงวนเครื่องหมายขีดนำหน้าและอักขระบางตัว
       *[tag] ป้อนชื่อ tag ที่ถูกต้อง Git สงวนเครื่องหมายขีดนำหน้าและอักขระบางตัว
    }

core-git-no-local-changes-to-save = ไม่มีไฟล์ที่เปลี่ยนแปลงในเครื่องให้บันทึก
core-git-there-are-no-changes-to-discard = ไม่มีการเปลี่ยนแปลงที่จะทิ้ง
core-git-resolve-the-conflicts-in-working-changes = แก้ไขความขัดแย้งใน Working Changes Stash ถูกเก็บไว้
core-git-pulled-successfully-but-reapplying-your-local = ดึงข้อมูลสำเร็จ แต่การนำการเปลี่ยนแปลงในเครื่องของคุณมาใช้ทำให้เกิดความขัดแย้ง
core-git-checkout-and-restore-stashed-changes = checkout { $to } และกู้คืนการเปลี่ยนแปลงที่ stash ไว้
core-git-undo-checkout = เช็กเอาต์ { $to }
core-git-create-branch = สร้างสาขา { $name }
core-git-delete-branch = ลบสาขา { $name }
core-git-undo-rename-branch = เปลี่ยนชื่อ { $from } เป็น { $to }
core-git-create-tag = สร้างแท็ก { $name }
core-git-undo-reset = ตั้งค่าใหม่
core-git-delete-tag = ลบแท็ก { $name }
core-git-discard-changes = ทิ้งการเปลี่ยนแปลง
core-git-undo-history-exceeds-the-storage-limit = ประวัติการย้อนกลับเกินขีดจำกัดพื้นที่จัดเก็บ
core-git-undo-history-is-not-a-regular-file = ประวัติการย้อนกลับไม่ใช่ไฟล์ปกติ
core-git-invalid-undo-storage-path = เส้นทางที่เก็บ undo ไม่ถูกต้อง
core-git-operation-branch = สาขา
core-git-operation-checkout = เช็กเอาต์
core-git-operation-cherry-pick = Cherry-pick
core-git-operation-commit = คอมมิต
core-git-operation-configuration = ปรับแต่ง
core-git-operation-fetch = ดึงข้อมูล
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = ตรวจสอบ
core-git-operation-merge = รวม
core-git-operation-other = อื่นๆ
core-git-operation-patch = patch
core-git-operation-pull = พูล
core-git-operation-push = พุช
core-git-operation-rebase = รีเบส
core-git-operation-remote = ระยะไกล
core-git-operation-repository-setup = การตั้งค่าคลังโค้ด
core-git-operation-revert = กลับค่าเดิม
core-git-operation-stage = เตรียม
core-git-operation-stash = เก็บชั่วคราว
core-git-operation-submodule = มอดูลย่อย
core-git-operation-tag = แท็ก
core-git-operation-undo = เลิกทำ
core-git-operation-working-changes = กำลังทำงานการเปลี่ยนแปลง
core-git-operation-worktree = ต้นไม้การทำงาน
core-git-save-undo-history = บันทึกประวัติ undo
core-git-cancelled = ถูกยกเลิก
core-git-finish-or-abort-the-current-merge = เสร็จสิ้นหรือยกเลิกการ merge, rebase หรือ replay ปัจจุบันก่อนที่จะ stash สถานะความขัดแย้งถูกเก็บไว้
core-git-choose-how-to-handle-your-uncommitted = เลือกวิธีการจัดการการเปลี่ยนแปลงที่ยังไม่ได้คอมมิตของคุณก่อน checkout

core-git-could-not-save-local-changes-in =
    ไม่สามารถบันทึกการเปลี่ยนแปลงในเครื่องลงใน stash ได้

    { $message }

core-git-could-not-verify-the-stash-git = ไม่สามารถตรวจสอบ stash ของ Git ที่สร้างขึ้นได้ ตรวจสอบ Stashes ก่อนสลับ
core-git-your-local-changes-are-saved-in = การเปลี่ยนแปลงในเครื่องของคุณถูกบันทึกไว้ใน stash { $name }
core-git-is-no-longer-available-refresh-the = { $ref_name } ไม่มีอยู่อีกแล้ว โปรดปรับปรุงแหล่งเก็บและลองใหม่อีกครั้ง
core-git-squashed-review-and-commit-the-staged = Squashed { $ref_name }; ตรวจสอบและ commit ไฟล์ที่เตรียมแล้ว
core-git-merged = รวม { $ref_name } แล้ว
core-git-the-checkout-target-is-unavailable-refresh = เป้าหมายการ checkout ไม่พร้อมใช้งาน รีเฟรช repository แล้วลองอีกครั้ง
core-git-already-checked-out = เช็คเอาท์แล้ว { $target }
core-git-changes-before-checking-out = เปลี่ยนแปลงก่อนที่จะเช็คเอาท์ { $target }
core-git-checked-out = เช็คเอาท์ { $target }

core-git-local-changes-block-this-checkout =
    การเปลี่ยนแปลงในเครื่องขัดขวางการ checkout นี้

    { $message }

core-git-that-remote-branch-is-no-longer = สาขาที่อยู่ไกลนั้นไม่สามารถใช้ได้อีกต่อไป โปรดปรับปรุงแหล่งเก็บและลองใหม่อีกครั้ง
core-git-local-branch-does-not-track-create = สาขา Local '{ $local }' ไม่ติดตาม '{ $remote_branch }' สร้างสาขา Local ที่มีชื่อต่างกันจากคอมมิตระยะไกลที่เลือก หรือเปลี่ยน upstream อย่างชัดเจนก่อนเช็คเอาท์
core-git-changes-before-checking-out-2 = เปลี่ยนแปลงก่อนที่จะเช็คเอาท์ { $remote_branch }
core-git-the-local-branch-changed-during-checkout = สาขาในเครื่องมีการเปลี่ยนแปลงระหว่างการ checkout รีเฟรชแล้วลองอีกครั้ง

core-git-the-local-branch-is-checked-out =
    { $error }

    สาขา { $local } ในเครื่องถูกเช็คเอาท์

core-git-the-local-branch-changed-during-the = สาขาในเครื่องมีการเปลี่ยนแปลงระหว่างการ fast-forward รีเฟรชและตรวจสอบสถานะปัจจุบัน
core-git-checked-out-and-fast-forwarded-it = เช็คเอาท์ { $local } และทำ fast-forward ไปยัง { $remote_branch }
core-git-fast-forwarded-to = ทำ fast-forward { $local } ไปยัง { $remote_branch }
core-git-undo-fast-forward = เลื่อน { $branch } ไปข้างหน้า
core-git-checked-out-2 = เช็คเอาท์ { $local }
core-git-is-already-up-to-date-with = { $local } กำลังทันสมัยกับ { $remote_branch } อยู่แล้ว
core-git-is-ahead-of = { $local } อยู่ข้างหน้า { $remote_branch }
core-git-has-diverged-from-merge-or-rebase = { $local } แตกต่างจาก { $remote_branch } รวมหรือ rebase เพื่อรวมกัน
core-git-checked-out-3 = เช็คเอาท์ { $local }. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } { $remote_branch } ถูกเปลี่ยนแปลงระหว่างการเช็คเอาท์ ดังนั้น { $local } ไม่ได้ถูกเชื่อมโยงกับมัน ตรวจสอบมันอีกครั้งเพื่อเชื่อมโยก
core-git-could-not-be-linked-to = { $message } { $local } ไม่สามารถเชื่อมโยงกับ { $remote_branch } ได้: { $detail }
core-git-linked-to = เชื่อมโยง { $local } กับ { $remote_branch } { $message }
core-git-choose-a-parent-of-this-merge = เลือกผู้ปกครองของคอมมิตรวมนี้ (1–{ $count })
core-git-cherry-picked-commit = ใช้คอมมิตที่เลือก
core-git-reverted-commit = ยกเลิกคอมมิต
core-git-the-selected-stash-no-longer-exists = stash ที่เลือกไม่มีอยู่แล้ว รีเฟรชรายการ stash แล้วลองอีกครั้ง
core-git-staged = เตรียมแล้ว
core-git-unstaged = ยังไม่ได้เตรียม
core-git-staged-all-changes = เตรียมไฟล์ทั้งหมด
core-git-unstaged-all-changes = นำการเปลี่ยนแปลงทั้งหมดออกจากพื้นที่เตรียมแล้ว
core-git-the-file-has-no-containing-folder = ไฟล์นี้ไม่มีโฟลเดอร์บรรจุ
core-git-only-regular-files-inside-the-current = มีแฟ้มปกติภายในไดเรกทอรีทำงานปัจจุบันเท่านั้นที่สามารถลบได้
core-git-this-file-is-no-longer-in = แฟ้มนี้ไม่ได้อยู่ในแฟ้มที่กำลังทำงานอยู่อีกต่อไป โปรดปรับปรุงก่อนที่จะลบมัน
core-git-could-not-delete = ไม่สามารถลบ { $file } ได้: { $error }
core-git-deleted-from-the-working-directory = ลบ { $file } ออกจาก working directory
core-git-the-working-changes-no-longer-match = การเปลี่ยนแปลงใน working ไม่ตรงกับตัวอย่างนี้ ตรวจสอบอีกครั้งก่อนทิ้ง
core-git-restored-discarded-changes = เรียกคืนการเปลี่ยนแปลงที่ถูกทิ้ง
core-git-resolve-and-stage-every-conflicted-file = แก้ไขและ stage ไฟล์ที่ขัดแย้งทั้งหมดก่อน commit Commit All ไม่สามารถแก้ไขความขัดแย้งได้โดยอัตโนมัติ
core-git-type-a-commit-summary-first = พิมพ์สรุปคอมมิตก่อน
core-git-amend-commit = แก้ไขคอมมิต
core-git-undo-commit = คอมมิต
core-git-amended-previous-commit = แก้ไขการคอมมิทก่อนหน้านี้
core-git-committed = คอมมิต
core-git-the-pull-request-has-an-invalid = การร้องขอ pull มีค่า source commit ที่ไม่ถูกต้อง
core-git-the-pull-request-changed-during-checkout = การร้องขอ pull มีการเปลี่ยนแปลงระหว่างการเช็คเอาท์ โปรดปรับปรุงและลองใหม่อีกครั้ง
core-git-checked-out-the-pull-requests-source = เช็คเอาท์คอมมิตต้นทางของคำขอรวมโค้ด

core-git-created-branch-but-could-not-check =
    สร้างสาขา { $name } แต่ไม่สามารถเช็คมันออกได้

    { $message }

core-git-created-and-checked-out = สร้างและเช็คเอาท์ { $name }
core-git-created-branch = สร้างสาขา { $name }
core-git-the-local-branch-is-protected-or = สาขาในเครื่องถูกป้องกันหรือไม่ตรงกับคอมมิตที่รวมแล้วอีกต่อไป
core-git-deleted = ลบแล้ว { $name }
core-git-the-remote-branch-is-no-longer = สาขาจากระยะไกลไม่ได้ถูกกำหนดค่าอีกต่อไป
core-git-the-remote-branch-name-is-invalid = ชื่อ branch ระยะไกลไม่ถูกต้อง
core-git-deleted-2 = ลบแล้ว { $remote_branch }
core-git-the-branchs-upstream-changed-refresh-and = ต้นทางของสาขาเปลี่ยนไป รีเฟรชและลองอีกครั้ง
core-git-the-branchs-upstream-configuration-has-several = การปรับแต่งต้นกำเนิดของสาขามีรายการหลายรายการ โปรดแก้ไขมันก่อนที่จะลบสาขาที่อยู่ไกล
core-git-the-branchs-upstream-isnt-a-remote = upstream ของสาขานี้ไม่ใช่สาขาระยะไกล
core-git-pushes-to-several-or-no-addresses = { $remote } กดไปยังที่อยู่หลายที่ หรือไม่มี ที่อยู่ ลบ { $remote_branch } ออกเป็นส่วนๆ
core-git-could-not-check-s-default-branch = ไม่สามารถตรวจสอบสาขาปริยายของ { $remote } ได้ ดังนั้นจึงไม่มีอะไรถูกลบออก: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote } ไม่รายงาน branch เริ่มต้น ดังนั้นจึงไม่มีอะไรถูกลบ ลบ { $remote_branch } แยกต่างหาก
core-git-is-the-remotes-default-branch-delete = { $remote_branch } คือสาขาเริ่มต้นของรีโมต ลบเฉพาะ { $name } หรือเปลี่ยนสาขาเริ่มต้นบนบริการโฮสต์ก่อน
core-git-deleted-locally-could-not-delete = ลบ { $name } ในเครื่องแล้ว ไม่สามารถลบ { $remote_branch } ได้: { $message }
core-git-deleted-and = ลบ { $name } และ { $remote_branch }
core-git-renamed-to = เปลี่ยนชื่อจาก { $old } เป็น { $new }
core-git-created-tag = สร้างแท็ก { $name }
core-git-deleted-tag = แท็กที่ลบไป { $name }
core-git-choose-a-valid-tag-name = โปรดเลือกชื่อแท็กที่ถูกต้อง
core-git-the-selected-remote-no-longer-exists = ไม่มีรีโมทที่เลือกไว้อีกแล้ว
core-git-local-tag-no-longer-exists = แท็กท้องถิ่น { $name } ไม่ได้มีอยู่อีกต่อไปแล้ว

core-git-pushed-tag =
    { $action ->
        [delete] ลบ tag { $name } จาก { $remote }
       *[push] พุช tag { $name } ไปยัง { $remote }
    }

core-git-fetched-all-remotes = ดึงข้อมูลจากรีโมททั้งหมด
core-git-check-out-a-local-branch-before = ตรวจสอบสาขาท้องถิ่นก่อนที่จะดึง
core-git-set-an-upstream-branch-before-pulling = ตั้งค่า upstream branch ก่อน pull
core-git-pulled-fast-forward-only = ดึง (fast-forward เท่านั้น)
core-git-pulled-rebase = ดึง (rebase)
core-git-pulled = ดึง
core-git-pull-local-branch = pull (สาขาท้องถิ่น)
core-git-review-the-branch-and-destination-again = ตรวจสอบสาขาและปลายทางอีกครั้งก่อนที่จะ force push
core-git-the-branch-commit-push-destination-or = สาขา คอมมิต ปลายทางการพุช หรือปลายทางระยะไกลเปลี่ยนไปหลังจากยืนยันแล้ว ตรวจสอบการพุชอีกครั้ง
core-git-pushed-the-reviewed-commit = พุชคอมมิตที่ถูกรีวิวแล้ว
core-git-push-is-not-available-when-in = ไม่สามารถใช้ push ได้เมื่ออยู่ในสถานะ detached HEAD
core-git-this-repository-has-no-remote-to = คลังโค้ดนี้ไม่มีระยะไกลให้พุช เพิ่มอันแรกก่อน
core-git-pushed-2 = พุช { $branch }
core-git-force-pushed = พุชแบบบังคับ { $name }
core-git-local-branch-no-longer-exists = สาขา { $branch } ในเครื่องของคุณไม่มีอยู่แล้ว
core-git-choose-a-server-remote-for-this = เลือกเซิร์ฟเวอร์รีโมทสำหรับสาขานี้ก่อนที่จะ push
core-git-the-branch-upstream-must-point-to = สาขาต้นทางต้องชี้ไปยังสาขาของรีโมท
core-git-the-branch-no-longer-exists = branch นั้นไม่มีอยู่แล้ว
core-git-the-branchs-upstream-changed-during-the = ต้นทางของสาขาเปลี่ยนไประหว่างการ fetch ลองอีกครั้ง
core-git-the-branch-or-its-upstream-no = สาขาหรือต้นทางของสาขาไม่มีอยู่แล้ว
core-git-is-up-to-date-with = { $branch } เป็นปัจจุบันกับ { $ref_name }
core-git-stashed-changes = การเปลี่ยนแปลงที่เก็บไว้ชั่วคราว
core-git-finish-or-abort-the-current-git = ทำการเสร็จสิ้นหรือยกเลิกการดำเนินการ Git ปัจจุบันก่อนที่จะ stash hunk
core-git-stashed-the-selected-changes = เก็บชั่วคราวการเปลี่ยนแปลงที่เลือก
core-git-popped-stash = ดึง stash
core-git-applied-stash = ใช้ stash
core-git-created-from-stash = สร้าง { $name } จาก stash
core-git-resolve-the-unmerged-files-before-deleting = แก้ไขไฟล์ที่ยังไม่ได้รวมก่อนลบ stash
core-git-deleted-stash = ลบ stash
core-git-choose-a-soft-mixed-or-hard = เลือก soft, mixed หรือ hard reset
core-git-reset-branch = รีเซ็ตสาขา
core-git-rebase-onto = rebase ไปยัง { $ref_name }
core-git-rebased-onto = rebase ไปยัง { $ref_name }
core-git-the-git-operation-changed-review-the = ปฏิบัติการของ Git เปลี่ยนแปลง โปรดตรวจสอบสถานะปัจจุบันก่อนที่จะยกเลิก
core-git-merge-aborted = รวมถูกยกเลิก
core-git-unsupported-recovery-command = คำสั่งกู้คืนไม่รองรับ
core-git-git-operation-updated = ปรับปรุงปฏิบัติการ Git
core-git-rebase-aborted = rebase ถูกยกเลิก
core-git-rebase-paused-amend-or-split-the = Rebase หยุดชั่วคราว แก้ไขหรือแยกคอมมิต แล้วเลือก Continue Rebase
core-git-undo-rebase = รีเบส
core-git-rebase-continued = rebase ดำเนินการต่อ
core-git-skipped-commit = ข้ามคอมมิต
core-git-remote-refs-changed = remote refs เปลี่ยนแปลง
core-git-reset-the-current-bisect-before-starting = รีเซ็ต bisect ปัจจุบันก่อนเริ่มใหม่
core-git-no-bisect-is-in-progress = ไม่มี bisect กำลังดำเนินการ
core-git-finish-the-current-git-operation-and = ทำการดำเนินการ Git ปัจจุบันให้เสร็จสิ้นและคอมมิตหรือ stash การเปลี่ยนแปลงที่ติดตามก่อน
core-git-choose-a-commit-for-this-bisect = เลือกคอมมิตสำหรับขั้นตอน bisect นี้
core-git-git-could-not-resolve-the-selected = Git ไม่สามารถระบุคอมมิตที่เลือกได้
core-git-choose-a-known-good-ancestor-of = เลือกบรรพบุรุษที่รู้จักดีของการคอมมิทที่ไม่ดี
core-git-the-first-bad-commit-is-known = คอมมิตที่ไม่ดีตัวแรกเป็นที่ทราบแล้ว รีเซ็ต bisect นี้เพื่อเสร็จสิ้น
core-git-unknown-bisect-action = ไม่รู้จักการกระทำของการแบ่งเป็นสองส่วน
core-git-bisect-reset = รีเซ็ต bisect
core-git-bisect-updated = bisect อัปเดตแล้ว
core-git-repository-maintenance-completed = การบำรุงรักษาคลังโค้ดเสร็จสมบูรณ์
core-git-commit-graph-updated = กราฟคอมมิตอัปเดตแล้ว
core-git-choose-a-supported-maintenance-task = เลือกงานดูแลที่รองรับ
core-git-choose-an-existing-remote = เลือกรีโมทที่ใช้อยู่
core-git-this-fetch-option-is-no-longer = ตัวเลือก fetch นี้ไม่พร้อมใช้งานสำหรับรีโมทที่เลือก
core-git-fetched-repository-history = ดึงประวัติการใช้งานของแหล่งจัดเก็บ
core-git-fetched = ดึงข้อมูล { $remote }: { $changes }

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
               *[other] อัปเดต { $count } สาขา
            }
        [added]
            { $count ->
               *[other] เพิ่ม { $count } สาขา
            }
       *[deleted]
            { $count ->
               *[other] ลบ { $count } สาขา
            }
    }

core-git-fetched-remote-branches-already-up-to = ดึง { $remote }: สาขาของรีโมทเป็นปัจจุบันแล้ว
core-git-fetched-2 = ดึง { $remote }
core-git-remote-updated = remote อัปเดตแล้ว
core-git-removed-remote = ลบเครื่องที่อยู่ไกล { $name }
core-git-worktree-created-at = สร้าง worktree ที่ { $path }
core-git-worktree-locked = ล็อก worktree
core-git-worktree-unlocked = ปลดล็อก worktree
core-git-submodule-added = เพิ่ม submodule
core-git-submodules-updated = อัปเดต submodule
core-git-updated-the-submodule-url = ปรับปรุงที่อยู่ URL ของมอดูลย่อย
core-git-the-submodule-has-local-work-commit = submodule มี work ในเครื่อง คอมมิต stash หรือสำรองข้อมูลก่อนลบออก
core-git-the-submodule-folder-contains-local-files = โฟลเดอร์ของโมดูลย่อยนี้มีแฟ้มภายในระบบ โปรดทำการสำรองข้อมูลก่อนที่จะลบมันออก
core-git-removed-submodule = ลบ submodule { $path }
core-git-its-upstream-changed = { $branch } (ผู้สร้างมันเปลี่ยนแปลง)
core-git-deleted-branches = ลบ { $count } สาขา
core-git-could-not-delete-2 = ไม่สามารถลบ: { $failed }
core-git-opening-in-the-diff-tool = เปิด { $file } ในเครื่องมือ diff
core-git-opening-in-the-merge-tool = เปิด { $file } ในเครื่องมือรวมโค้ด
core-git-the-branch-changed-while-recompose-was = สาขาเปลี่ยนไปในขณะที่ Recompose เปิดอยู่ ตรวจสอบการเปลี่ยนแปลงอีกครั้ง
core-git-the-staged-files-changed-while-recompose = ไฟล์ที่เตรียมแล้วมีการเปลี่ยนแปลงขณะที่ Recompose เปิดอยู่ ตรวจสอบการเปลี่ยนแปลงอีกครั้ง
core-git-the-proposed-commits-no-longer-cover = คอมมิตที่เสนอไม่ครอบคลุมไฟล์ที่จะ recompose อีกต่อไป
core-git-partially-composed-commits = คอมมิตที่ยังไม่สมบูรณ์
core-git-commit-of-completed-commits-remain-and = ทำการคอมมิท { $number } จาก { $total }: { $message } งานที่ทำเสร็จแล้วยังคงเหลืออยู่ และสามารถยกเลิกได้
core-git-the-recomposed-tree-differs-from-the = ต้นไม้ที่สร้างใหม่แตกต่างจากต้นฉบับ
core-git-composed-commits = { $count } รายการที่ได้ทำการคอมมิท
core-git-created-commits = สร้างการคอมมิท { $count } ครั้ง
core-git-stash-the-selected-rename-by-itself = เก็บชั่วคราวการเปลี่ยนชื่อที่เลือกไว้
core-git-discard-the-selected-rename-by-itself = ลบการเปลี่ยนชื่อที่เลือกไว้ออกไปเอง
core-git-stashed-rename-to = เก็บชั่วคราวการเปลี่ยนชื่อไปยัง { $destination }
core-git-stashed-1-file = เก็บชั่วคราว 1 ไฟล์
core-git-cannot-stash-changes-one-of-the = ไม่สามารถ stash การเปลี่ยนแปลงได้ - ไฟล์หนึ่งไม่มีการเปลี่ยนแปลงที่จะ stash
core-git-stashed-files = เก็บชั่วคราว { $count } ไฟล์
core-git-commit-or-unstage-your-staged-changes = คอมมิตหรือยกเลิกการเตรียมไฟล์ที่เตรียมแล้วก่อนที่จะนำไฟล์ที่ stash มาใช้
core-git-stash-or-commit-the-current-changes = Stash หรือคอมมิตการเปลี่ยนแปลงปัจจุบันไปยัง { $path } ก่อนที่จะนำเวอร์ชันที่ stash มาใช้
core-git-took-from-the-stash = ดึง { $path } จาก stash
core-git-that-change-could-not-be-found = ไม่พบการเปลี่ยนแปลงนี้ในคอมมิต
core-git-could-not-revert-the-hunk-has = ไม่สามารถเรียกคืนส่วนประกอบ: { $error } ({ $file } ถูกเปลี่ยนแปลงตั้งแต่การคอมมิท)
core-git-revert-hunk-in = ยกเลิก hunk ใน { $file }
core-git-reverted-the-change-in-it-is = ยกเลิกการเปลี่ยนแปลงใน { $file }; ตอนนี้เป็นการเปลี่ยนแปลงที่ยังไม่ได้คอมมิต
core-git-the-hunk-could-not-be-reverted = ไม่สามารถย้อนกลับ hunk ได้เนื่องจาก { $file } ได้เปลี่ยนแปลงไปตั้งแต่: { $error }
core-git-patch-applied = ใช้แพตช์แล้ว
core-git-git-lfs-enabled-for-this-repository = ปล่อยให้ Git LFS ทำงานบนแฟ้มเก็บข้อมูลนี้
core-git-lfs-now-tracks = LFS ตอนนี้ติดตาม { $pattern }
core-git-lfs-no-longer-tracks = LFS ไม่ติดตาม { $pattern } อีกต่อไป
core-git-lfs-files-downloaded = ดาวน์โหลดแฟ้ม LFS เสร็จแล้ว
core-git-download-lfs-object = ดาวน์โหลดวัตถุ LFS
core-git-lfs-object-downloaded-to-the-local = ดาวน์โหลดวัตถุ LFS ไปยังแคชภายใน
core-git-restore-lfs-file = เรียกคืนแฟ้ม LFS
core-git-restored-the-lfs-working-file = ปรับปรุงแฟ้ม LFS ที่ทำงาน
core-git-cache-cleanup-requires-a-remote-that = การทำความสะอาดแคชต้องใช้รีโมทที่รองรับการตรวจสอบแบบกลุ่มของ Git LFS
core-git-the-lfs-cache-changed-preview-cleanup = ข้อมูลแคชของ LFS ถูกเปลี่ยนแปลง โปรดดูภาพตัวอย่างการทำความสะอาดอีกครั้งก่อนที่จะทำการตัดออก
core-git-git-lfs-cache-cleaned-up = ล้างแคช Git LFS
core-git-locked = ล็อก { $path }
core-git-unlocked = ปลดล็อก { $path }
core-git-added-to-gitignore = เพิ่ม { $pattern } ไปยัง .gitignore
core-git-sparse-checkout-updated = อัปเดต sparse checkout
core-git-sparse-checkout-turned-off = ปิด sparse checkout
core-git-gitflow-has-been-initialized = Gitflow ได้รับการเริ่มต้นแล้ว

core-git-started =
    { $kind ->
        [feature] เริ่มต้นฟีเจอร์ '{ $name }'
        [release] เริ่มต้นการปล่อย '{ $name }'
       *[hotfix] เริ่มต้นการแก้ไขด่วน '{ $name }'
    }

core-git-a-branch-or-tag-changed-after = สาขาหรือแท็กมีการเปลี่ยนแปลงหลังการตรวจสอบ เปิดตัวอย่าง Gitflow finish อีกครั้ง

core-git-finished =
    { $kind ->
        [feature] เสร็จสิ้นฟีเจอร์ '{ $name }'
        [release] เสร็จสิ้นการปล่อย '{ $name }'
       *[hotfix] เสร็จสิ้นการแก้ไขด่วน '{ $name }'
    }

core-git-choose-a-commit-on-the-checked = เลือกคอมมิตบนสาขาที่เช็คเอาท์เพื่อแก้ไข
core-git-finish-the-current-git-operation-before = เสร็จสิ้นการปฏิบัติการ Git ก่อนที่จะสร้างการคอมมิชชั่นแก้ไข
core-git-fixup-commit = คอมมิต fixup
core-git-created-fixup-commit-from-staged-changes = สร้าง fixup commit จากไฟล์ที่เตรียมแล้ว
core-git-the-branch-tip-or-base-changed = สาขา, tip หรือ base เปลี่ยนแปลงหลังจากเตรียมแผนนี้แล้ว เปิด planner ใหม่และตรวจสอบประวัติปัจจุบัน
core-git-interactive-rebase = rebase แบบโต้ตอบ
core-git-rebase-complete = ปรับฐานใหม่เสร็จสมบูรณ์
core-git-the-rebase-paused-check-conflicts-or = การปรับฐานใหม่ถูกหยุดชั่วคราว ตรวจสอบความขัดแย้งหรือปูมบันทึกกิจกรรมของ Git แล้วทำต่อไป, ข้าม หรือยกเลิกการปรับฐาน
core-git-the-cherry-pick-target-changed-review = เป้าหมายของ cherry-pick เปลี่ยนไป ตรวจสอบคอมมิตที่เลือกอีกครั้ง
core-git-interactive-cherry-pick = cherry pick แบบโต้ตอบ
core-git-cherry-pick-complete = cherry pick เสร็จสมบูรณ์
core-git-choose-the-files-to-restore = เลือกแฟ้มที่จะปรับปรุงคืน
core-git-none-of-these-files-exist-in = ไฟล์เหล่านี้ไม่มีอยู่ในคอมมิตนั้น
core-git-the-changes-were-kept-in-stashes = การเปลี่ยนแปลงถูกเก็บไว้ใน Stashes ไม่สามารถบันทึกการสำรองข้อมูลเพื่อกู้คืนได้: { $message }
core-git-restored-files-from = คืนค่าแฟ้ม { $count } แฟ้ม จาก { $commit } แฟ้ม
core-git-choose-current-or-incoming-conflict-contents = เลือกเนื้อหาความขัดแย้งปัจจุบันหรือที่กำลังจะมาถึง
core-git-is-no-longer-an-unresolved-file = { $path } ไม่ใช่แฟ้มที่ยังไม่ได้แก้ไขอีกต่อไป โปรดปรับปรุงการเปลี่ยนแปลงของมันก่อน
core-git-could-not-back-up = ไม่สามารถสำรองข้อมูล { $path } ได้: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    ไม่สามารถเรียกคืน { $path }: { $error } ได้ เนื้อหาดั้งเดิมจะถูกเก็บไว้ที่ { $recovery }

core-git-took-current = รับปัจจุบัน
core-git-took-incoming = รับข้อมูลเข้ามา
core-git-marked-resolved = ทำเครื่องหมายว่าแก้ไขแล้ว
core-git-marked-conflicted = ทำเครื่องหมายว่าขัดแย้ง
core-git-conflict-content-cannot-be-decoded = เนื้อหาความขัดแย้งมีไบต์ที่ไม่สามารถถอดรหัสได้ เลือกการเข้ารหัสของคลังโค้ดหรือแปลงผลลัพธ์ที่ตรวจสอบแล้วเป็น UTF-8 อย่างชัดเจน
core-git-saved-and-resolved = บันทึกและแก้ไข { $file }
core-git-the-branch-or-target-no-longer = สาขาหรือเป้าหมายนั้นไม่อยู่อีกต่อไปแล้ว โปรดปรับปรุงแหล่งเก็บและลองใหม่อีกครั้ง
core-git-fast-forwarded-to-2 = ทำ fast-forward { $ref_name } ไปยัง { $target }
core-git-open-the-worktree-that-has-checked = เปิด worktree ที่มี { $ref_name } เช็คเอาท์ไว้ก่อนทำ fast-forward
core-git-cannot-be-fast-forwarded-to = { $ref_name } ไม่ได้เร็วไปยัง { $target }
core-git-upstream-removed = ต้นทางถูกลบ
core-git-now-tracks = { $branch } ตอนนี้ติดตาม { $upstream }
core-git-stash-message-updated = อัปเดตข้อความ stash
core-git-remote-added = เพิ่ม remote

core-git-undo-discard =
    { $what ->
        [lines] ลบบรรทัดใน { $file }
       *[hunk] เอาไพ่ { $file } ออกไป
    }

core-git-select-commits-to-cherry-pick = เลือกคอมมิตเพื่อ cherry-pick
core-git-this-selection-includes-a-merge-commit = การเลือกนี้รวมถึง merge commit cherry-pick แยกกันเพื่อเลือก parent หลัก
core-git-cherry-picked-commits = เชอร์รี่ได้เลือกคอมมิท { $count } ครั้ง
core-git-auto-fetch-timed-out-fetch-manually = Auto-fetch หมดเวลา ดึงข้อมูลด้วยตนเองเพื่อลองอีกครั้ง
core-git-auto-fetch-failed-fetch-manually-for = Auto-fetch ล้มเหลว ดึงข้อมูลด้วยตนเองเพื่อดูข้อมูลเพิ่มเติม
core-git-removed-stale-worktree-registration = ลบการลงทะเบียน worktree ที่เก่า
core-git-this-worktree-is-no-longer-stale = worktree นี้ไม่เก่าหรือลิงก์ Git เปลี่ยนไป รีเฟรชและตรวจสอบการลบอีกครั้ง
core-git-worktree-removed = ลบ worktree
core-git-this-worktree-or-its-branch-changed = worktree นี้หรือสาขาของมันมีการเปลี่ยนแปลง รีเฟรชและตรวจสอบการลบอีกครั้ง
core-git-the-branchs-upstream-changed-refresh-and-2 = สาขาต้นทางของสาขาเปลี่ยนไป รีเฟรชและตรวจสอบการลบอีกครั้ง
core-git-could-not-delete-3 = { $message } ไม่สามารถลบ { $branch } ได้: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } ลบ { $branch } ในเครื่องแล้ว ไม่สามารถลบ branch ระยะไกลได้: { $detail }
core-git-deleted-4 = { $message } ลบ { $branch } แล้ว
core-git-unresolved-changes-still-need-attention-in = { $operation } การเปลี่ยนแปลงที่ยังไม่ได้รับการแก้ไขยังต้องให้ความสนใจใน Working Changes
core-git-working-tree-is-clean = { $operation } ต้นไม้ทำงานสะอาด
core-git-review-working-changes-staged-and-unstaged = { $operation } ตรวจสอบ Working Changes มีรายการที่เตรียมแล้ว { $staged_count } รายการ และที่ยังไม่ได้เตรียม { $unstaged_count } รายการ
core-git-refresh-working-changes-to-verify-what = { $operation } รีเฟรช Working Changes เพื่อตรวจสอบสิ่งที่เหลืออยู่
core-git-stash-git-saved-the-local-tracked = Stash · Git บันทึกการเปลี่ยนแปลงที่ติดตามในเครื่องไว้ชั่วคราว
core-git-pull-integration-stopped-on-conflicts = Pull · การรวมหยุดชะงักเนื่องจากความขัดแย้ง
core-git-pull-the-command-stopped-see-the = Pull · คำสั่งหยุดทำงาน ดูผลลัพธ์ Git ด้านล่าง
core-git-pull-the-branch-tip-stayed-the = Pull · ปลายสาขาคงเดิม
core-git-pull-updated-the-checked-out-branch = Pull · อัปเดตสาขาที่เช็คเอาท์
core-git-reapply-git-hit-conflicts-and-kept = ปรับใช้ใหม่ · Git พบความขัดแย้งและเก็บสำเนาไว้ใน Stashes
core-git-reapply-git-hit-conflicts-look-in = ปรับใช้ใหม่ · Git เจอปัญหาความขัดแย้ง ดูใน Stashes สำหรับสำเนาที่เก็บไว้
core-git-reapply-git-restored-the-local-changes = Reapply · Git ได้กู้คืนการเปลี่ยนแปลงในเครื่อง
core-git-reapply-git-did-not-report-a = ปรับใช้ใหม่ · Git ยังไม่รายงานการปรับปรุงที่เสร็จสมบูรณ์
core-git-pull = พูล· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = commit หรือ unstage การเปลี่ยนแปลงที่เตรียมไว้ของคุณก่อนที่จะกู้คืนการเปลี่ยนชื่อที่ stash นี้
core-git-resolve-the-existing-conflicts-before-restoring = แก้ไข conflict ที่มีอยู่ก่อนกู้คืน stash อื่น
core-git-the-stash-list-changed-select-the = รายการ stash เปลี่ยนไป เลือก stash อีกครั้งก่อนกู้คืน
core-git-git-could-not-restore-the-original = { $success } Git ไม่สามารถกู้คืนสถานะ staging เดิมได้
core-git-cannot-discard-changes-while-is-in = ไม่สามารถลบการเปลี่ยนแปลงที่ทำไว้ได้ ขณะที่ "{ $path }" ยังอยู่ในขั้นตอนการใช้งาน โปรดปิดโปรแกรมที่ใช้มันแล้วลองใหม่อีกครั้ง

core-git-git-saved-a-backup-in-stashes =
    Git บันทึกการสำรองข้อมูลไว้ใน Stashes ก่อนที่การทำความสะอาดจะล้มเหลว บางการเปลี่ยนแปลงอาจจะถูกลบไปแล้ว
    { $message }

core-git-discarded-changes-a-backup-is-available = ยกเลิกการเปลี่ยนแปลง มีไฟล์สำรองอยู่ใน Actions
core-git-discarded-changes-the-backup-was-kept = ยกเลิกการเปลี่ยนแปลง ไฟล์สำรองถูกเก็บไว้ใน Stashes
core-git-return-to-the-original-branch-and = กลับไปที่สาขาเดิมและคอมมิตก่อนยกเลิกหรือทำซ้ำการดำเนินการนี้ คลังโค้ดได้เปลี่ยนแปลงไปแล้ว
core-git-this-branch-or-its-settings-changed = สาขาหรือการตั้งค่าของสาขานี้เปลี่ยนแปลงหลัง Undo ปฏิเสธการลบ
core-git-the-deleted-branch-or-its-settings = สาขาหรือการตั้งค่าที่ถูกลบถูกสร้างขึ้นใหม่ภายนอก ปฏิเสธการเขียนทับ
core-git-the-renamed-branch-moved-or-no = สาขาที่เปลี่ยนชื่อถูกย้ายหรือไม่มีอยู่แล้ว
core-git-this-branch-has-changed-since-the = สาขานี้มีการเปลี่ยนแปลงตั้งแต่การดำเนินการที่บันทึกไว้ ปฏิเสธการลบ commit ใหม่
core-git-return-to-the-created-branch-before = กลับไปที่สาขาที่สร้างขึ้นก่อนยกเลิกการสร้าง
core-git-return-to-the-original-checkout-before = กลับไปยังการเช็คเอาท์ดั้งเดิมก่อนที่จะทำการสร้างสาขาใหม่
core-git-return-to-the-branch-and-commit = กลับไปที่สาขาและคอมมิตที่ทำการรีเซ็ตนี้ก่อนยกเลิกหรือทำซ้ำ
core-git-stash-or-commit-your-changes-before = Stash หรือ commit การเปลี่ยนแปลงของคุณก่อนยกเลิกหรือทำซ้ำ hard reset
core-git-the-working-tree-changed-after-undo = working tree เปลี่ยนแปลงหลัง Undo ยกเลิกไฟล์ที่ตั้งใจไว้อีกครั้งแทนการทำซ้ำการดำเนินการนี้
core-git-check-out-another-branch-before-undoing = เช็คเอาท์สาขาอื่นก่อนยกเลิกหรือทำซ้ำ fast-forward นี้
core-git-the-branch-moved-after-this-fast = สาขาถูกย้ายหลังจากการ fast-forward นี้; ไม่อนุญาตให้ยกเลิกหรือทำซ้ำ
core-git-the-checkout-stash-is-no-longer = stash checkout ไม่พบใน Stashes แล้ว
core-git-could-not-find-the-checkout-stash = ไม่พบ checkout stash: { $error }
core-git-the-working-tree-has-changes-or = ต้นไม้การทำงานมีการเปลี่ยนแปลงหรือตรวจสอบไม่ได้ เก็บ stash ไว้
core-git-could-not-restore-the-checkout-stash = ไม่สามารถกู้คืน stash checkout ได้ เก็บไว้ { $message }
core-git-restored-the-stashed-changes = กู้คืนการเปลี่ยนแปลงที่เก็บชั่วคราว
core-git-restored-the-stashed-changes-review-stashes = กู้คืนการเปลี่ยนแปลงที่เก็บไว้ ตรวจสอบ Stashes สำหรับสำเนาที่บันทึกไว้
core-git-nothing-to-undo = ไม่มีอะไรให้ย้อนกลับ
core-git-undo-successful = ยกเลิกสำเร็จ: { $label }
core-git-undo-failed = ยกเลิกไม่สำเร็จ: { $message }
core-git-nothing-to-redo = ไม่มีอะไรให้ทำซ้ำ
core-git-redo-successful = ทำซ้ำสำเร็จ: { $label }
core-git-redo-failed = ทำซ้ำไม่สำเร็จ: { $message }
core-git-cannot-safely-verify-a-non-utf = ไม่สามารถตรวจสอบชื่อแฟ้มที่ไม่ใช่ UTF-8 อย่างปลอดภัยเพื่อทำซ้ำได้
core-git-saved-tag-target-invalid = แท็กเป้าหมายที่บันทึกไว้ไม่ถูกต้อง แท็กไม่ได้ถูกเปลี่ยนแปลง
core-git-persistent-undo-unavailable = ไม่สามารถเรียกใช้การยกเลิกที่ { $path }: { $error } ได้ แฟ้มที่อยู่แล้วจะถูกเก็บไว้ โปรดแก้ไขพื้นที่เก็บข้อมูลและเริ่มการทำงาน GitCraft ใหม่ก่อนที่จะบันทึกประวัติการทำงาน
core-git-show-whitespace-changes-to-change-parts = แสดงการเปลี่ยนแปลงช่องว่างทั้งหมดเพื่อ stage, ทิ้ง, stash หรือย้อนกลับบางส่วนของ diff นี้
core-git-select-paths-first = เลือกอย่างน้อยแฟ้มหนึ่ง
core-git-resolution-saved-not-staged = บันทึก { $file } ไปยังต้นไม้การทำงาน แต่ GitCraft ไม่สามารถ stage การแก้ไขได้ ตรวจสอบไฟล์ในต้นไม้การทำงานและ index { $message }
core-git-keep-one-commit = เก็บไว้อย่างน้อยหนึ่งคอมมิตเมื่อเขียนประวัติทั้งสาขาใหม่
core-git-empty-pick = การเชอร์รีพิกครั้งนี้ไม่มีการเปลี่ยนแปลงเหลือให้คอมมิต เลือก “ข้ามคอมมิต” เพื่อไปต่อ
core-git-revert-side = ย้อนกลับ { $subject }
core-git-pick-paused = หยุดการเชอร์รีพิกชั่วคราว แก้ไขข้อขัดแย้งแล้วดำเนินการต่อ หรือข้ามคอมมิตนี้
core-git-stash-path-collision = ย้ายหรือเปลี่ยนชื่อ { $file } ก่อนกู้คืนสแตชนี้ เนื่องจากไฟล์ที่ไม่ได้ติดตามในสแตชจะเขียนทับพาธที่มีอยู่
core-git-discard-needs-history = GitCraft ต้องมีคอมมิตแรกเพื่อสำรองไฟล์ก่อนละทิ้งการเปลี่ยนแปลง โปรดสร้างคอมมิตก่อน
core-git-push-reset-upstreams = สาขานี้มีสาขาต้นทางหลายสาขา ลบการตั้งค่าต้นทางเดิม กำหนดสาขาต้นทางเพียงสาขาเดียวแล้วพุชอีกครั้ง
core-git-pull-upstream-gone = ไม่พบสาขาต้นทาง { $upstream } ดึงข้อมูลเพื่ออัปเดตสาขาระยะไกล หรือใช้คำสั่งตั้งค่า Upstream เพื่อเลือกสาขาอื่น
