core-git-the-branch-commit-or-push-destination = 리모트를 확인하는 동안 브랜치, 커밋 또는 푸시 대상이 변경되었습니다.
core-git-force-push-requires-a-local-branch = 강제 푸시는 로컬 브랜치가 필요합니다.
core-git-the-current-branch-is-no-longer = 현재 브랜치는 더 이상 사용할 수 없습니다.
core-git-set-a-single-push-destination-for = 강제 푸시 전에 이 브랜치의 단일 푸시 대상을 설정하세요.
core-git-this-push-mapping-requires-an-explicit = 강제 푸시 전에 명시적인 대상이 필요합니다.
core-git-the-push-destination-could-not-be = 푸시 대상을 확인할 수 없습니다.
core-git-force-push-requires-a-branch-destination = 강제 푸시는 브랜치 대상을 필요로 합니다.
core-git-force-push-requires-one-explicitly-reviewed = 강제 푸시는 명시적으로 검토된 푸시 URL 하나를 필요로 합니다.

core-git-enter-a-name =
    { $kind ->
        [branch] 브랜치 이름을 입력합니다.
       *[tag] 태그 이름을 입력합니다.
    }

core-git-unknown-git-reference-type = 알 수 없는 Git 참조 유형.

core-git-enter-a-valid-name-git-reserves =
    { $kind ->
        [branch] 유효한 브랜치 이름을 입력하라. Git은 앞에 있는 대시와 몇몇 문자를 예약한다.
       *[tag] 유효한 태그 이름을 입력하라. Git은 앞의 대시와 일부 문자를 예약한다.
    }

core-git-no-local-changes-to-save = 저장할 로컬 변경 사항이 없습니다
core-git-there-are-no-changes-to-discard = 버릴 변경 사항이 없습니다.
core-git-resolve-the-conflicts-in-working-changes = 작업 변경 사항에서 충돌을 해결합니다. 스태시는 유지됩니다.
core-git-pulled-successfully-but-reapplying-your-local = 성공적으로 풀했지만, 로컬 변경 사항 재적용으로 인해 충돌이 발생했습니다.
core-git-checkout-and-restore-stashed-changes = { $to }로 체크아웃하고 스태시된 변경 사항을 복원합니다.
core-git-undo-checkout = { $to } 체크아웃
core-git-create-branch = 브랜치 만들기 { $name }
core-git-delete-branch = 브랜치 삭제 { $name }
core-git-undo-rename-branch = { $from }에서 { $to }로 이름 바꾸기
core-git-create-tag = 태그 만들기 { $name }
core-git-undo-reset = 초기화
core-git-delete-tag = 태그 { $name } 삭제
core-git-discard-changes = 변경 사항 버리기
core-git-undo-history-exceeds-the-storage-limit = 실행 취소 기록이 저장소 제한을 초과했습니다.
core-git-undo-history-is-not-a-regular-file = 실행 취소 기록은 일반 파일이 아닙니다.
core-git-invalid-undo-storage-path = 유효하지 않은 undo 저장 경로.
core-git-operation-branch = 브랜치
core-git-operation-checkout = 체크아웃
core-git-operation-cherry-pick = 체리픽
core-git-operation-commit = 커밋
core-git-operation-configuration = 환경 설정
core-git-operation-fetch = 가져오기
core-git-operation-git-lfs = Git LFS
core-git-operation-inspect = 검사
core-git-operation-merge = 병합
core-git-operation-other = 기타
core-git-operation-patch = 패치
core-git-operation-pull = 풀
core-git-operation-push = 푸시
core-git-operation-rebase = 리베이스
core-git-operation-remote = 원격
core-git-operation-repository-setup = 저장소 설정
core-git-operation-revert = 리버트
core-git-operation-stage = 스테이징
core-git-operation-stash = 스태시
core-git-operation-submodule = 하위 모듈
core-git-operation-tag = 태그
core-git-operation-undo = 실행 취소
core-git-operation-working-changes = 작업 변경 사항
core-git-operation-worktree = 작업 트리
core-git-save-undo-history = 실행 취소 기록 저장
core-git-cancelled = 취소됨
core-git-finish-or-abort-the-current-merge = 스태시하기 전에 현재 병합, 리베이스 또는 재실행을 완료하거나 중단합니다. 충돌 상태는 유지됩니다.
core-git-choose-how-to-handle-your-uncommitted = 체크아웃 전에 커밋되지 않은 변경 사항을 처리할 방법을 선택합니다.

core-git-could-not-save-local-changes-in =
    스태시에 로컬 변경 사항을 저장할 수 없습니다.

    { $message }

core-git-could-not-verify-the-stash-git = 생성된 스태시의 Git을 확인할 수 없습니다. 전환 전에 스태시를 검토하세요.
core-git-your-local-changes-are-saved-in = 로컬 변경사항은 { $name } stash에 저장됩니다.
core-git-is-no-longer-available-refresh-the = { $ref_name }은 더 이상 사용할 수 없습니다. 저장소를 새로 고쳐 다시 시도하십시오.
core-git-squashed-review-and-commit-the-staged = { $ref_name }을 스쿼시했습니다. 스테이징된 변경 사항을 검토하고 커밋합니다.
core-git-merged = { $ref_name } 병합됨
core-git-the-checkout-target-is-unavailable-refresh = 체크아웃 대상이 사용할 수 없습니다. 저장소를 새로고침하고 다시 시도하세요.
core-git-already-checked-out = 이미 체크아웃 { $target }
core-git-changes-before-checking-out = 체크아웃하기 전에 변경 { $target }
core-git-checked-out = 체크아웃 { $target }

core-git-local-changes-block-this-checkout =
    로컬 변경 사항이 이 체크아웃을 차단합니다.

    { $message }

core-git-that-remote-branch-is-no-longer = 원격 브랜치를 더 이상 사용할 수 없습니다. 저장소를 새로 고쳐 다시 시도하십시오.
core-git-local-branch-does-not-track-create = 로컬 브랜치 '{ $local }' 은 '{ $remote_branch }' 를 추적하지 않습니다. 선택한 원격 커밋에서 다른 이름의 로컬브랜치를 만들거나 체크아웃하기 전에 명시적으로 업스트림을 변경하십시오.
core-git-changes-before-checking-out-2 = 체크아웃하기 전에 변경 { $remote_branch }
core-git-the-local-branch-changed-during-checkout = 체크아웃 중에 로컬 브랜치가 변경되었습니다. 새로 고쳐 다시 시도하십시오.

core-git-the-local-branch-is-checked-out =
    { $error }

    로컬 브랜치 { $local }이 체크아웃되었습니다.

core-git-the-local-branch-changed-during-the = 로컬 브랜치가 빠른 앞으로 이동하는 동안 변경되었습니다. 새로 고침하고 현재 상태를 검토하십시오.
core-git-checked-out-and-fast-forwarded-it = { $local }을 체크아웃하고 { $remote_branch }로 패스트 포워드했습니다.
core-git-fast-forwarded-to = { $local }을 { $remote_branch }로 패스트 포워드했습니다.
core-git-undo-fast-forward = 빠른 앞으로 { $branch }
core-git-checked-out-2 = 체크아웃 { $local }
core-git-is-already-up-to-date-with = { $local }은 이미 { $remote_branch }와 최신입니다.
core-git-is-ahead-of = { $local }은 { $remote_branch }보다 앞서있어요
core-git-has-diverged-from-merge-or-rebase = { $local }은 { $remote_branch }에서 분기되었습니다. 병합하거나 리베이스하여 결합하십시오.
core-git-checked-out-3 = { $local }을 체크아웃했습니다. { $summary }
core-git-changed-during-checkout-so-was-not = { $message } 체크아웃 중 { $remote_branch }이(가) 변경되어 { $local }에 연결되지 않았습니다. 연결하려면 다시 체크아웃하세요.
core-git-could-not-be-linked-to = { $message } { $local } { $remote_branch }에 연결할 수 없습니다.: { $detail }
core-git-linked-to = { $local }을 { $remote_branch }에 연결했습니다. { $message }
core-git-choose-a-parent-of-this-merge = 이 merge 커밋의 부모 커밋을 선택합니다 (1–{ $count }).
core-git-cherry-picked-commit = Cherry가 선택한 커밋
core-git-reverted-commit = 되돌린 커밋
core-git-the-selected-stash-no-longer-exists = 선택한 스태시가 더 이상 존재하지 않습니다. 스태시 목록을 새로고침하고 다시 시도하세요.
core-git-staged = 스테이징됨
core-git-unstaged = 스테이징되지 않음
core-git-staged-all-changes = 모든 변경 사항 스테이징
core-git-unstaged-all-changes = 모든 변경 사항 스테이징 해제
core-git-the-file-has-no-containing-folder = 파일이 포함된 폴더가 없습니다.
core-git-only-regular-files-inside-the-current = 현재 작업 디렉토리 내의 일반 파일만 삭제할 수 있습니다.
core-git-this-file-is-no-longer-in = 이 파일은 더 이상 작업 중인 변경 사항에 없습니다. 삭제하기 전에 새로 고치십시오.
core-git-could-not-delete = { $file } 삭제할 수 없음: { $error }
core-git-deleted-from-the-working-directory = 작업 디렉토리에서 { $file }을 삭제했습니다.
core-git-the-working-changes-no-longer-match = 작업 중인 변경 사항은 더 이상 이 미리보기와 일치하지 않습니다. 버리기 전에 다시 검토하십시오.
core-git-restored-discarded-changes = 버린 변경 사항을 복원했습니다
core-git-resolve-and-stage-every-conflicted-file = 커밋하기 전에 모든 충돌 파일을 해결하고 스테이징하세요. Commit All은 충돌을 자동으로 해결할 수 없습니다.
core-git-type-a-commit-summary-first = 먼저 커밋 요약을 입력하십시오
core-git-amend-commit = 커밋 수정
core-git-undo-commit = 커밋
core-git-amended-previous-commit = 이전 커밋 수정
core-git-committed = 커밋됨
core-git-the-pull-request-has-an-invalid = 풀 리퀘스트의 소스 커밋이 유효하지 않습니다.
core-git-the-pull-request-changed-during-checkout = 체크아웃 중에 풀 리퀘스트가 변경되었습니다. 새로고침하고 다시 시도하세요.
core-git-checked-out-the-pull-requests-source = pull 요청의 소스 커밋을 체크아웃

core-git-created-branch-but-could-not-check =
    브랜치 { $name }을 생성했지만 체크아웃할 수 없습니다.

    { $message }

core-git-created-and-checked-out = { $name }을 생성하고 체크아웃했습니다.
core-git-created-branch = 브랜치 { $name }을 생성했습니다.
core-git-the-local-branch-is-protected-or = 로컬 브랜치가 보호되거나 병합된 커밋과 더 이상 일치하지 않습니다.
core-git-deleted = { $name } 삭제됨
core-git-the-remote-branch-is-no-longer = 원격 브랜치가 더 이상 구성되지 않습니다.
core-git-the-remote-branch-name-is-invalid = 원격 브랜치 이름이 잘못되었습니다.
core-git-deleted-2 = { $remote_branch } 삭제됨
core-git-the-branchs-upstream-changed-refresh-and = 업스트림 브랜치가 변경되었습니다. 새로 고쳐 다시 시도하십시오.
core-git-the-branchs-upstream-configuration-has-several = 브랜치의 업스트림 설정에는 여러 항목이 있습니다. 원격 브랜칭을 삭제하기 전에 이것을 고치십시오.
core-git-the-branchs-upstream-isnt-a-remote = 브랜치의 업스트림은 원격 브랜칭이 아닙니다.
core-git-pushes-to-several-or-no-addresses = { $remote }는 여러 주소 또는 아무 주소에도 푸시하지 않습니다. { $remote_branch }는 별도로 삭제하세요.
core-git-could-not-check-s-default-branch = { $remote }의 기본 브랜치를 확인할 수 없어서 아무것도 삭제되지 않았습니다: { $message }
core-git-doesnt-report-a-default-branch-so = { $remote }은 기본 브랜치를 보고하지 않으므로 아무것도 삭제되지 않았습니다. { $remote_branch }를 별도로 삭제하십시오.
core-git-is-the-remotes-default-branch-delete = { $remote_branch }는 원격 저장소의 기본 브랜치입니다. { $name }만 삭제하거나 호스팅 서비스에서 기본 브랜치를 먼저 변경하세요.
core-git-deleted-locally-could-not-delete = { $name }를 로컬에서 삭제했습니다. { $remote_branch }를 삭제할 수 없습니다.: { $message }
core-git-deleted-and = { $name }과 { $remote_branch }를 삭제했습니다.
core-git-renamed-to = { $old }를 { $new }로 이름 변경
core-git-created-tag = 생성된 태그 { $name }
core-git-deleted-tag = 삭제된 태그 { $name }
core-git-choose-a-valid-tag-name = 유효한 태그 이름을 선택하십시오.
core-git-the-selected-remote-no-longer-exists = 선택한 원격 제어기가 더 이상 존재하지 않습니다.
core-git-local-tag-no-longer-exists = 로컬 태그 { $name }가 더 이상 존재하지 않습니다.

core-git-pushed-tag =
    { $action ->
        [delete] { $remote } 에서 { $name } 태그를 삭제했습니다.
       *[push] 태그 { $name }에서 { $remote }로 밀어 넣음
    }

core-git-fetched-all-remotes = 모든 원격 디렉터리 가져왔습니다
core-git-check-out-a-local-branch-before = 풀하기 전에 로컬 브랜치를 체크아웃하세요.
core-git-set-an-upstream-branch-before-pulling = 풀(pull)하기 전에 업스트림 브랜치를 설정하십시오.
core-git-pulled-fast-forward-only = 끌어당겨짐 (빠른 앞으로 이동 전용)
core-git-pulled-rebase = 풀 (리베이스)
core-git-pulled = 가져옴
core-git-pull-local-branch = pull (로컬 브랜치)
core-git-review-the-branch-and-destination-again = 푸시를 강제하기 전에 브랜치와 대상을 다시 검토하십시오.
core-git-the-branch-commit-push-destination-or = 확인 후 브랜치, 커밋, 푸시 대상 또는 원격 팁이 변경되었습니다. 푸시를 다시 검토하세요.
core-git-pushed-the-reviewed-commit = 검토된 커밋을 푸시했습니다
core-git-push-is-not-available-when-in = 분리된 HEAD 상태에서는 push를 사용할 수 없습니다
core-git-this-repository-has-no-remote-to = 이 저장소에는 푸시할 원격 저장소가 없습니다. 먼저 하나 추가하십시오.
core-git-pushed-2 = { $branch } 푸시
core-git-force-pushed = 힘을 밀어 { $name }
core-git-local-branch-no-longer-exists = 로컬 브랜치 { $branch }가 더 이상 존재하지 않습니다.
core-git-choose-a-server-remote-for-this = 푸시하기 전에 이 브랜치에 대한 서버 리모트를 선택하세요.
core-git-the-branch-upstream-must-point-to = 업스트림 브랜치는 반드시 원격 브랜쳐를 가리켜야 합니다.
core-git-the-branch-no-longer-exists = 이 브랜치는 더 이상 존재하지 않습니다.
core-git-the-branchs-upstream-changed-during-the = 가져오기 중에 브랜치의 업스트림이 변경되었습니다. 다시 시도하세요.
core-git-the-branch-or-its-upstream-no = 브랜치나 업스트림은 더 이상 존재하지 않습니다.
core-git-is-up-to-date-with = { $branch }가 { $ref_name }과 최신 상태입니다.
core-git-stashed-changes = 스태시에 저장한 변경 사항
core-git-finish-or-abort-the-current-git = 한 덩어리(hunk)를 스태시하기 전에 현재 Git 작업을 완료하거나 중단하세요.
core-git-stashed-the-selected-changes = 선택된 변경 사항 스태시
core-git-popped-stash = 스태시 꺼내기
core-git-applied-stash = 스태시 적용
core-git-created-from-stash = 스태시에서 { $name } 생성
core-git-resolve-the-unmerged-files-before-deleting = 스태시를 삭제하기 전에 병합되지 않은 파일들을 해결하세요.
core-git-deleted-stash = 스태시 삭제
core-git-choose-a-soft-mixed-or-hard = 소프트, 혼합 또는 하드 리셋을 선택합니다.
core-git-reset-branch = 브랜치 재설정
core-git-rebase-onto = { $ref_name }으로 리베이스
core-git-rebased-onto = { $ref_name }에 재기반
core-git-the-git-operation-changed-review-the = Git 작업이 변경되었습니다. 중단하기 전에 현재 상태를 검토하십시오.
core-git-merge-aborted = 병합 취소
core-git-unsupported-recovery-command = 지원되지 않는 복구 명령.
core-git-git-operation-updated = Git 작업 업데이트됨
core-git-rebase-aborted = 리베이스 중단됨
core-git-rebase-paused-amend-or-split-the = 커밋을 수정하거나 분할한 다음 Continue Rebase 를 선택합니다.
core-git-undo-rebase = 리베이스
core-git-rebase-continued = 리베이스 계속
core-git-skipped-commit = 커밋 건너뜀
core-git-remote-refs-changed = 원격 참조 변경됨
core-git-reset-the-current-bisect-before-starting = 다른 절단을 시작하기 전에 현재 절단선을 재설정합니다.
core-git-no-bisect-is-in-progress = bisect 작업 중이 아닙니다.
core-git-finish-the-current-git-operation-and = 현재 Git 작업을 완료하고 추적된 변경 사항을 커밋하거나 스태시하세요.
core-git-choose-a-commit-for-this-bisect = 이 절단 단계에 대한 커밋을 선택합니다.
core-git-git-could-not-resolve-the-selected = Git이 선택한 커밋을 확인할 수 없습니다.
core-git-choose-a-known-good-ancestor-of = 잘못된 커밋의 알려진 좋은 조상을 선택합니다.
core-git-the-first-bad-commit-is-known = 첫 번째 잘못된 커밋은 알려져 있습니다. 이 비섹트를 재설정하여 완료하세요.
core-git-unknown-bisect-action = 알 수 없는 이등분 동작.
core-git-bisect-reset = 비섹트 초기화
core-git-bisect-updated = bisect 업데이트됨
core-git-repository-maintenance-completed = 저장소 유지보수 완료
core-git-commit-graph-updated = 커밋 그래프 업데이트됨
core-git-choose-a-supported-maintenance-task = 지원되는 유지 관리 작업을 선택합니다.
core-git-choose-an-existing-remote = 기존 리모컨을 선택합니다.
core-git-this-fetch-option-is-no-longer = 이 fetch 옵션은 선택된 원격에서는 더 이상 사용할 수 없습니다.
core-git-fetched-repository-history = 저장소 기록 가져왔습니다
core-git-fetched = { $remote }번 가져왔습니다: { $changes }번

core-git-fetched-branch-changes =
    { $change ->
        [updated]
            { $count ->
               *[other] { $count }개 브랜치 업데이트됨
            }
        [added]
            { $count ->
               *[other] { $count }개 브랜치 추가됨
            }
       *[deleted]
            { $count ->
               *[other] { $count }개 브랜치 삭제됨
            }
    }

core-git-fetched-remote-branches-already-up-to = { $remote }: 원격 브랜치가 이미 최신 상태입니다.
core-git-fetched-2 = { $remote } 가져오기 완료
core-git-remote-updated = 원격 저장소 업데이트됨
core-git-removed-remote = 제거된 원격 { $name }
core-git-worktree-created-at = { $path }에 작업 트리 생성됨
core-git-worktree-locked = 작업 트리 잠김
core-git-worktree-unlocked = 작업 트리 잠금 해제
core-git-submodule-added = 하위 모듈 추가됨
core-git-submodules-updated = 하위 모듈 업데이트됨
core-git-updated-the-submodule-url = 하위 모듈 URL을 업데이트했습니다
core-git-the-submodule-has-local-work-commit = 서브모듈에 로컬 작업이 있습니다. 제거하기 전에 커밋, 스태시 또는 백업하세요.
core-git-the-submodule-folder-contains-local-files = 하위 모듈 폴더에는 로컬 파일이 들어 있습니다. 제거하기 전에 백업하십시오.
core-git-removed-submodule = 하위 모듈 { $path }을 제거했습니다.
core-git-its-upstream-changed = { $branch } (업스트림 변경)
core-git-deleted-branches = { $count }개의 브랜치를 삭제했습니다
core-git-could-not-delete-2 = 삭제할 수 없음: { $failed }
core-git-opening-in-the-diff-tool = { $file }을 diff 도구에서 열기
core-git-opening-in-the-merge-tool = 병합 도구에서 { $file } 열기
core-git-the-branch-changed-while-recompose-was = Recompose 명령이 열려있을 때 브랜치가 변경되었습니다. 변경 사항을 다시 검토하십시오.
core-git-the-staged-files-changed-while-recompose = Recompose가 열려 있는 동안 스테이징된 파일이 변경되었습니다. 변경 사항을 다시 검토하세요.
core-git-the-proposed-commits-no-longer-cover = 제안된 커밋은 더 이상 재구성할 파일을 포함하지 않습니다.
core-git-partially-composed-commits = 부분적으로 구성된 커밋
core-git-commit-of-completed-commits-remain-and = { $total }개 중 { $number }번째 커밋: { $message }. 완료된 커밋은 남아 있으며 실행 취소할 수 있습니다.
core-git-the-recomposed-tree-differs-from-the = 재구성된 트리와 원본이 다릅니다.
core-git-composed-commits = { $count }개의 컴포지트 커밋
core-git-created-commits = 생성된 { $count }개의 커밋
core-git-stash-the-selected-rename-by-itself = 선택된 이름 변경을 스태시합니다.
core-git-discard-the-selected-rename-by-itself = 선택한 이름을 버립니다.
core-git-stashed-rename-to = 이름 변경을 { $destination }으로 스태시
core-git-stashed-1-file = 1개 파일 스태시됨
core-git-cannot-stash-changes-one-of-the = 변경 사항을 스태시할 수 없습니다. 스태시할 파일 중 하나에 변경 사항이 없습니다.
core-git-stashed-files = { $count }개 파일 스태시됨
core-git-commit-or-unstage-your-staged-changes = 스태시된 파일을 적용하기 전에 스테이징된 변경 사항을 커밋하거나 스테이징 해제하세요.
core-git-stash-or-commit-the-current-changes = 스태시된 버전을 적용하기 전에 { $path }의 현재 변경 사항을 스태시하거나 커밋하세요.
core-git-took-from-the-stash = 스태시에서 { $path } 가져오기
core-git-that-change-could-not-be-found = 해당 변경 사항은 커밋에서 찾을 수 없습니다.
core-git-could-not-revert-the-hunk-has = 허크를 되돌릴 수 없음: { $error } ({ $file }는 그 커밋 이후로 변경되었습니다)
core-git-revert-hunk-in = { $file }의 변경 사항 되돌리기
core-git-reverted-the-change-in-it-is = { $file }의 변경 사항을 되돌렸습니다. 현재 커밋되지 않은 변경 사항입니다.
core-git-the-hunk-could-not-be-reverted = { $file }이 변경되었으므로 해당 hunk을 되돌릴 수 없습니다.: { $error }
core-git-patch-applied = 패치 적용됨
core-git-git-lfs-enabled-for-this-repository = 이 저장소에 Git LFS를 사용함
core-git-lfs-now-tracks = LFS는 이제 { $pattern }을 추적합니다.
core-git-lfs-no-longer-tracks = LFS는 더 이상 추적하지 않습니다 { $pattern }
core-git-lfs-files-downloaded = LFS 파일 다운로드됨
core-git-download-lfs-object = LFS 개체 다운로드
core-git-lfs-object-downloaded-to-the-local = LFS 개체가 로컬 캐시로 다운로드됨
core-git-restore-lfs-file = LFS 파일 복원
core-git-restored-the-lfs-working-file = LFS 작업 파일을 복원했습니다.
core-git-cache-cleanup-requires-a-remote-that = 캐시 정리에는 Git LFS 일괄 검증을 지원하는 원격이 필요합니다.
core-git-the-lfs-cache-changed-preview-cleanup = LFS 캐시가 변경되었습니다. 삭제하기 전에 다시 미리보기를 해 보십시오.
core-git-git-lfs-cache-cleaned-up = Git LFS 캐시 정리
core-git-locked = 잠겨있음 { $path }
core-git-unlocked = { $path } 잠금 해제됨
core-git-added-to-gitignore = .gitignore에 { $pattern } 추가
core-git-sparse-checkout-updated = 희소 체크아웃 업데이트됨
core-git-sparse-checkout-turned-off = 희소 체크아웃 비활성화됨
core-git-gitflow-has-been-initialized = Gitflow가 초기화되었습니다

core-git-started =
    { $kind ->
        [feature] 시작된 기능 '{ $name }'
        [release] 릴리스 시작 '{ $name }'
       *[hotfix] 핫픽스 '{ $name }' 시작됨
    }

core-git-a-branch-or-tag-changed-after = 검토 후 변경된 브랜치나 태그. Gitflow 완료 미리보기를 다시 엽니다.

core-git-finished =
    { $kind ->
        [feature] 기능 '{ $name }' 완료됨
        [release] 릴리스 '{ $name }' 완료됨
       *[hotfix] 핫픽스 '{ $name }' 완료됨
    }

core-git-choose-a-commit-on-the-checked = 수정할 커밋을 체크아웃된 브랜치에서 선택하세요.
core-git-finish-the-current-git-operation-before = fixup 커밋을 만들기 전에 현재 Git 작업을 완료한다.
core-git-fixup-commit = 수정 커밋
core-git-created-fixup-commit-from-staged-changes = 스테이징된 변경 사항에서 fixup 커밋 생성
core-git-the-branch-tip-or-base-changed = 이 계획이 준비된 후 브랜치, 팁 또는 베이스가 변경되었습니다. 플래너를 다시 열고 현재 기록을 검토하세요.
core-git-interactive-rebase = 대화식 리베이스
core-git-rebase-complete = 리베이스 완료
core-git-the-rebase-paused-check-conflicts-or = 리베이스가 일시 중지되었습니다. 충돌 또는 Git 활동 로그를 확인한 후 리베이스를 계속하거나, 건너뛰거나, 중단하세요.
core-git-the-cherry-pick-target-changed-review = 체리픽 대상이 변경되었습니다. 선택한 커밋을 다시 검토하세요.
core-git-interactive-cherry-pick = 대화형 체리 픽
core-git-cherry-pick-complete = 체리 픽 완료
core-git-choose-the-files-to-restore = 복원 할 파일을 선택하십시오.
core-git-none-of-these-files-exist-in = 이 커밋에는 해당 파일이 존재하지 않습니다.
core-git-the-changes-were-kept-in-stashes = 변경 사항이 스태시에 보관되었습니다. 복원 백업을 저장할 수 없습니다.: { $message }
core-git-restored-files-from = { $commit }에서 { $count } 파일을 복원했습니다.
core-git-choose-current-or-incoming-conflict-contents = 현재 또는 들어오는 충돌 내용을 선택하세요.
core-git-is-no-longer-an-unresolved-file = { $path }은 더 이상 해결되지 않은 파일이 아닙니다. 먼저 변경 사항을 새로 고침하십시오.
core-git-could-not-back-up = { $path } 백업할 수 없음: { $error }

core-git-could-not-restore-original-contents-are =
    { $message }
    { $path } 복구 실패: { $error }. 원본 내용은 { $recovery }에 보존됨

core-git-took-current = 현재 가져옴
core-git-took-incoming = 들어오는 것 가져옴
core-git-marked-resolved = 해결됨으로 표시됨
core-git-marked-conflicted = 충돌 표시됨
core-git-conflict-content-cannot-be-decoded = 충돌 내용에 디코딩할 수 없는 바이트가 포함되어 있습니다. 해당 저장소 인코딩을 선택하거나 검토된 출력을 명시적으로 UTF-8로 변환하세요.
core-git-saved-and-resolved = { $file } 저장 및 해결됨
core-git-the-branch-or-target-no-longer = 브랜치나 대상이 더 이상 존재하지 않습니다. 저장소를 새로 고쳐 다시 시도하십시오.
core-git-fast-forwarded-to-2 = { $ref_name }을 { $target }으로 패스트 포워드했습니다.
core-git-open-the-worktree-that-has-checked = 패스트 포워딩하기 전에 { $ref_name }이 체크아웃된 작업 트리를 여세요.
core-git-cannot-be-fast-forwarded-to = { $ref_name }번은 { $target }번으로 빠르게 전달할 수 없다.
core-git-upstream-removed = 업스트림 제거됨
core-git-now-tracks = { $branch }이 { $upstream }를 추적합니다
core-git-stash-message-updated = 스태시 메시지 업데이트됨
core-git-remote-added = 원격 저장소 추가됨

core-git-undo-discard =
    { $what ->
        [lines] { $file }에서 줄을 버리십시오
       *[hunk] { $file }에서 버리십시오
    }

core-git-patch-result =
    { $operation ->
        [stage]
            { $what ->
                [lines] 줄을 스테이징했습니다
               *[hunk] 헝크를 스테이징했습니다
            }
        [unstage]
            { $what ->
                [lines] 줄의 스테이징을 취소했습니다
               *[hunk] 헝크의 스테이징을 취소했습니다
            }
       *[discard]
            { $what ->
                [lines] 줄을 폐기했습니다
               *[hunk] 헝크를 폐기했습니다
            }
    }
core-git-select-commits-to-cherry-pick = 체리픽할 커밋 선택
core-git-this-selection-includes-a-merge-commit = 이 선택에는 병합 커밋이 포함되어 있습니다. 메인라인 부모를 선택하려면 개별적으로 체리픽하세요.
core-git-cherry-picked-commits = Cherry 님이 { $count }개의 커밋을 선택했습니다
core-git-auto-fetch-timed-out-fetch-manually = 자동 가져오기 시간 초과. 다시 시도하려면 수동으로 가져오기.
core-git-auto-fetch-failed-fetch-manually-for = 자동 가져오기 실패. 자세한 정보를 위해 수동으로 가져오기.
core-git-removed-stale-worktree-registration = 오래된 작업 트리 등록 제거됨
core-git-this-worktree-is-no-longer-stale = 이 작업 트리(worktree)는 더 이상 오래되지 않았거나 Git 링크가 변경되었습니다. 제거를 다시 확인하고 새로 고침하세요.
core-git-worktree-removed = 작업 트리 제거됨
core-git-this-worktree-or-its-branch-changed = 이 작업 트리 또는 브랜치가 변경되었습니다. 제거를 다시 확인하고 새로 고침하세요.
core-git-the-branchs-upstream-changed-refresh-and-2 = 브랜치의 업스트림이 변경되었습니다. 새로 고침하고 제거를 다시 검토하십시오.
core-git-could-not-delete-3 = { $message } { $branch } 삭제 실패: { $detail }
core-git-deleted-locally-could-not-delete-the = { $message } { $branch }를 로컬에서 삭제했습니다. 원격 브랜치를 삭제할 수 없습니다.: { $detail }
core-git-deleted-4 = { $message } { $branch } 삭제됨
core-git-unresolved-changes-still-need-attention-in = { $operation }. 해결되지 않은 변경사항은 아직도 Working Changes 에서 주의를 요한다.
core-git-working-tree-is-clean = { $operation }. 작업 트리가 깨끗합니다.
core-git-review-working-changes-staged-and-unstaged = { $operation }. 작업 변경 사항(Working Changes)을 검토하세요. { $staged_count }개의 스테이징된 항목과 { $unstaged_count }개의 스테이징되지 않은 항목이 남아 있습니다.
core-git-refresh-working-changes-to-verify-what = { $operation }. 작업 변경 사항을 새로 고침하여 남은 내용을 확인하세요.
core-git-stash-git-saved-the-local-tracked = 스태시(Stash) · Git이 로컬 추적 변경 사항을 임시로 저장했습니다.
core-git-pull-integration-stopped-on-conflicts = 풀 · 충돌로 인해 통합 중지됨.
core-git-pull-the-command-stopped-see-the = Pull · 명령이 중단되었습니다. 아래 Git 출력을 참조하세요.
core-git-pull-the-branch-tip-stayed-the = 풀 · 브랜치 끝 지점이 동일합니다.
core-git-pull-updated-the-checked-out-branch = Pull · 체크아웃된 브랜치를 업데이트했습니다.
core-git-reapply-git-hit-conflicts-and-kept = · Git은 충돌을 발견하고 Stashes에 복사본을 보관했습니다.
core-git-reapply-git-hit-conflicts-look-in = 다시 적용(Reapply) · Git에서 충돌이 발생했습니다. 보존된 사본은 스태시에서 확인하세요.
core-git-reapply-git-restored-the-local-changes = · Git이 로컬 변경사항을 복원했습니다.
core-git-reapply-git-did-not-report-a = · Git이 완료된 복원을 보고하지 않았습니다.
core-git-pull = 풀· { $branch }
core-git-commit-or-unstage-your-staged-changes-2 = 이 스태시 이름 변경을 복원하기 전에 스테이징된 변경 사항을 커밋하거나 스테이징 해제하세요.
core-git-resolve-the-existing-conflicts-before-restoring = 다른 스태시를 복원하기 전에 기존 충돌을 해결하세요.
core-git-the-stash-list-changed-select-the = 스태시 목록이 변경되었습니다. 복원하기 전에 스태시를 다시 선택하세요.
core-git-git-could-not-restore-the-original = { $success }. Git이 원래의 스테이징 상태를 복원할 수 없습니다.
core-git-cannot-discard-changes-while-is-in = "{ $path }"가 사용 중일 때 변경 사항을 버릴 수 없습니다. 해당 프로그램을 닫은 후 다시 시도하세요.

core-git-git-saved-a-backup-in-stashes =
    Git은 정리가 실패하기 전에 Stashes에 백업을 저장했습니다. 일부 변경사항은 이미 제거되었을 수 있습니다.
    { $message }

core-git-discarded-changes-a-backup-is-available = 버린 변경 사항. 백업은 작업 아래에서 사용할 수 있습니다.
core-git-discarded-changes-the-backup-was-kept = 변경 사항이 버려졌습니다. 백업은 Stash에 보관되었습니다.
core-git-return-to-the-original-branch-and = 저장소가 변경되었습니다. 이 작업을 실행 취소하거나 다시 실행하기 전에 원래 브랜치와 커밋으로 돌아가세요.
core-git-this-branch-or-its-settings-changed = Undo 후 이 브랜치 또는 설정이 변경되었습니다. 삭제를 거부합니다.
core-git-the-deleted-branch-or-its-settings = 삭제된 브랜치 또는 설정이 외부에서 다시 생성되었습니다. 덮어쓰기를 거부합니다.
core-git-the-renamed-branch-moved-or-no = 이름이 바뀐 브랜치가 이동되었거나 더 이상 존재하지 않습니다.
core-git-this-branch-has-changed-since-the = 이 브랜치는 기록된 작업 이후로 변경되었습니다. 새로운 커밋을 삭제하기를 거부합니다.
core-git-return-to-the-created-branch-before = 생성을 실행 취소하기 전에 생성된 브랜치로 돌아갑니다.
core-git-return-to-the-original-checkout-before = 브랜치 생성을 다시 실행하기 전에 원래 체크아웃으로 돌아갑니다.
core-git-return-to-the-branch-and-commit = 재설정을 실행 취소하거나 다시 실행하기 전에 재설정을 수행했던 브랜치와 커밋으로 돌아가세요.
core-git-stash-or-commit-your-changes-before = hard reset을 취소하거나 다시 수행하기 전에 변경 사항을 Stash하거나 커밋하세요.
core-git-the-working-tree-changed-after-undo = Undo 후 작업 트리가 변경되었습니다. 이 작업을 다시 수행하는 대신 의도한 파일을 다시 버리세요.
core-git-check-out-another-branch-before-undoing = 이 빠른 앞으로 움직임을 실행 취소하거나 다시 실행하기 전에 다른 브랜치를 체크아웃하라.
core-git-the-branch-moved-after-this-fast = 이 브랜치는 이 빠른 전진 이후에 이동했고, 실행 취소나 다시 실행을 거부했다.
core-git-the-checkout-stash-is-no-longer = 체크아웃 스태시는 Stash에 더 이상 없습니다.
core-git-could-not-find-the-checkout-stash = 체크아웃 스태시를 찾을 수 없음: { $error }
core-git-the-working-tree-has-changes-or = 작업 트리에 변경 사항이 있거나 체크아웃할 수 없습니다. 스태시는 유지되었습니다.
core-git-could-not-restore-the-checkout-stash = 체크아웃 스태시를 복원할 수 없습니다. 유지되었습니다. { $message }
core-git-restored-the-stashed-changes = 스태시된 변경 사항 복원됨
core-git-restored-the-stashed-changes-review-stashes = 저장된 변경 사항을 복원했습니다. 저장된 사본에 대한 Stashes 검토.
core-git-nothing-to-undo = 취소할 내용 없음
core-git-undo-successful = 실행 취소 성공: { $label }
core-git-undo-failed = 실행 취소 실패: { $message }
core-git-nothing-to-redo = 다시 할 내용 없음
core-git-redo-successful = 다시 하기 성공: { $label }
core-git-redo-failed = 다시 하기 실패: { $message }
core-git-cannot-safely-verify-a-non-utf = Redo를 위해 UTF-8이 아닌 파일 이름을 안전하게 확인할 수 없습니다.
core-git-saved-tag-target-invalid = 저장된 태그 대상이 잘못되었습니다. 태그가 변경되지 않았습니다.
core-git-persistent-undo-unavailable = { $path }: { $error }에서 영구 실행 취소를 불러올 수 없습니다. 기존 파일이 보존됩니다. 저장소를 수정하고 기록을 저장하기 전에 GitCraft를 다시 시작하십시오.
core-git-show-whitespace-changes-to-change-parts = 이 diff의 일부를 stage, discard, stash 또는 revert할 때의 모든 공백 변경 사항을 표시합니다.
core-git-select-paths-first = 적어도 하나의 파일을 선택하십시오.
core-git-resolution-saved-not-staged = { $file }을 작업 트리(working tree)에 저장했지만 GitCraft가 해결을 스테이징(stage)할 수 없습니다. 작업 파일과 인덱스(index)를 검토하세요. { $message }
core-git-keep-one-commit = 브랜치 전체를 다시 작성할 때는 커밋을 하나 이상 남겨 두세요.
core-git-empty-pick = 이 체리픽에는 커밋할 변경 사항이 남아 있지 않습니다. 다음으로 넘어가려면 커밋 건너뛰기를 선택하세요.
core-git-revert-side = { $subject } 되돌리기
core-git-pick-paused = 체리픽이 일시 중지되었습니다. 충돌을 해결하고 계속하거나 이 커밋을 건너뛰세요.
core-git-stash-path-collision = 이 스태시를 복원하기 전에 { $file } 파일을 옮기거나 이름을 바꾸세요. 스태시의 추적되지 않는 파일이 기존 경로를 덮어씁니다.
core-git-discard-needs-history = 변경 사항을 버리기 전에 GitCraft가 파일을 백업하려면 초기 커밋이 필요합니다. 먼저 커밋을 만드세요.
core-git-push-reset-upstreams = 이 브랜치에는 업스트림 브랜치가 여러 개 있습니다. 기존 업스트림 구성을 삭제하고 업스트림 하나를 설정한 후 다시 푸시하세요.
core-git-pull-upstream-gone = 업스트림 브랜치 { $upstream }을(를) 찾을 수 없습니다. 가져오기로 원격 브랜치를 새로 고치거나 업스트림 설정에서 다른 브랜치를 선택하세요.
