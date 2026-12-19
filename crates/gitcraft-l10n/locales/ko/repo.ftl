repo-base-version = 기본 버전
repo-common-ancestor = 공통 조상
repo-copy-base-version = 기본 버전 복사
repo-the-base-file-is-empty = 기본 파일이 비어 있습니다.
repo-review-this-encoding-before-saving = 저장하기 전에 이 인코딩 검토하기
repo-some-original-bytes-could-not-be = 일부 원본 바이트를 디코딩할 수 없습니다. 이를 보존하려면 올바른 저장소 인코딩을 선택하십시오. 이 출력을 UTF-8로 변환하면 표시된 텍스트를 저장하고 디코딩할 수 없는 바이트를 대체할 수 있습니다.
repo-convert-output-to-utf-8 = 출력을 UTF-8로 변환
repo-saved-conflict-markers-remain-to-resolve = { $file } 저장됨; 충돌 표시기가 남아 있어 해결해야 합니다.
repo-save-this-file-as-utf-8 = 이 파일을 UTF-8로 저장하시겠습니까?
repo-the-current-encoding-cannot-preserve-all = 현재 인코딩으로 모든 문자를 보존할 수 없습니다. 원본 파일은 변경되지 않았습니다. 바이트 순서 마크를 사용하여 UTF-8로 변환하시겠습니까?
repo-save-as-utf-8 = UTF-8로 저장
repo-loading-conflict = 충돌 로딩 중…
repo-keep-deletion = 삭제 유지
repo-keep-modified-file = 수정된 파일 유지하기
repo-take-current = 현재 버전 사용 ({ $branch })
repo-take-incoming = 들어오는 버전 사용 ({ $branch })
repo-keep-current = 현재 버전 유지
repo-keep-incoming = 들어오는 버전 유지
repo-previous-conflict = 이전 충돌
repo-next-conflict = 다음 충돌
repo-conflict-of = { $total }개 중 { $current }개 충돌
repo-next-unresolved-file = 다음 해결되지 않은 파일
repo-hide-base = 기본 내용 숨기기
repo-show-base = 기본 내용 표시
repo-inspect-the-common-ancestor-from-gits = Git의 충돌 인덱스에서 공통 조상을 검사
repo-no-base-added-on-both-sides = 베이스 없음 · 양쪽에 추가
repo-no-base-version = 기본 버전 없음
repo-base-preview-unavailable-for-binary-conflicts = 바이너리 충돌에 대한 기본 미리보기를 사용할 수 없습니다
repo-files-left = { $count } 파일 남았습니다
repo-deleted-in-modified-in = { $deleted }에서 삭제됨, { $modified }에서 수정됨.
repo-this-is-a-binary-file-so = 이것은 바이너리 파일이므로 여기서 라인을 병합할 수 없습니다. 어떤 버전을 유지할지를 선택하십시오. Take current 또는 Take incoming.
repo-this-file-has-no-conflict-markers = 이 파일에는 충돌 표시자가 없습니다. 어떤 버전을 유지할지 선택하거나 파일 목록에서 해결되었음을 표시하십시오.
repo-take-all = 모두 가져가기
repo-no-lines-on-this-side = (이쪽에는 줄이 없습니다)
repo-take-this-line = 이 줄 사용
repo-conflict-markers-remain = 충돌 마커 유지
repo-conflicts-left = 남은 충돌 { $count }개
repo-edited-by-hand = 수동으로 편집됨
repo-all-conflicts-decided = 모든 충돌 해결됨
repo-output = 출력
repo-create-conflict-chunks = 충돌 청크 생성
repo-save-output = 출력 저장
repo-type-in-the-output-directly = 출력에 직접 입력
repo-auto-resolve-with-ai = AI로 자동 해결
repo-resolving = 해결 중…
repo-ask-the-ai-preferences-ai-to = AI({ core-ai-settings })에게 양쪽을 병합하라고 요청하십시오. 저장하기 전에 결과를 확인하십시요.

repo-ai-confidence =
    { $confidence ->
        [high] 높은 신뢰도
        [medium] 중간 신뢰도
       *[low] 낮은 신뢰도
    }

repo-the-conflict-or-your-output-changed = 충돌 또는 출력 내용이 변경되었습니다. 오래된 AI 제안이 적용되지 않았습니다. 저장 완료 후 다시 요청하세요.
repo-the-output-was-being-saved-so = 출력이 저장 중이어서 AI 제안이 적용되지 않았습니다. 저장 완료 후 다시 요청하세요.
repo-the-update-is-installing-so-the-ai = GitCraft가 업데이트를 설치하고 있기 때문에 AI 제안이 적용되지 않았습니다.
repo-ai-suggestion-is-in-the-output = AI 제안은 출력에 있습니다 - 검토 한 다음 출력 저장
repo-file-history = 파일 기록
repo-close-esc = 닫기 (Esc)
repo-apply-gits-blame-ignore-lists-including = Git의 blame ignore 목록을 적용한다. .git-blame-ignore-revs 를 포함한다.
repo-ignore-revisions = 리비전 무시하기
repo-blame = 블레임
repo-history = 기록
repo-could-not-load-file-history = 파일 기록을 불러올 수 없음: { $error }
repo-retry = 재시도
repo-loading-history = 기록 불러오기…
repo-no-commits-touch-this-file = 이 파일에 접근할 수 있는 커밋은 없습니다.
repo-working-folder-current = 작업 폴더 (현재)
repo-copied-from = 복사됨
repo-renamed-from = 이름 변경됨
repo-path-then = 경로 후: { $path }
repo-double-click-to-view-on-the = 그래프를 보려면 두 번 클릭

repo-double-click-to-view-on-the-2 =
    { $previous } → { $path }
    그래프를 보려면 두 번 클릭

repo-load-older-history = 이전 기록 불러오기
repo-loading-older-history = 이전 기록 읽어오는 중…
repo-retry-older-history = 이전 기록 다시 시도
repo-view-on-graph = 그래프에 보기
repo-loading-blame = 블레임 로딩 중…
repo-loading-file-history = 파일 기록 읽어오는 중…
repo-select-a-revision-from-this-files = 이 파일의 로드된 기록에서 리비전을 선택하여 blame를 확인합니다.
repo-this-commit-is-outside-the-loaded = 이 커밋은 불러온 그래프나 현재 필터 밖에 있습니다. 파일 기록은 아직 열려 있습니다.
repo-loading = 불러오는 중…
repo-this-file-exceeds-the-preview-limit = 이 파일은 미리 보기 한도를 초과합니다. 외부 편집기에서 열어서 검사하십시오.
repo-binary-file = 바이너리 파일
repo-blame-line-count = { $count }줄
repo-copy-file-text = 파일 텍스트 복사
repo-you = 너
repo-blame-uncommitted = 커밋되지 않음

repo-click-to-view-on-the-graph =
    { $summary }
    { $date }
    그래프를 보려면 클릭하십시오.

repo-not-committed-yet = 아직 커밋되지 않음
repo-blame-revision-actions = Blame 리비전 작업
repo-view-previous-revision = 이전 버전 보기
repo-no-previous-revision = 이전 버전 없음
repo-view-originating-commit = 원본 커밋 보기
repo-copy-commit-sha = SHA 커밋 복사
repo-detached = 분리된 { $sha }
repo-no-remote = 원격 없음
repo-last-fetch-failed = 마지막 가져오기 실패
repo-auto-fetch-off = 자동 가져오기 중지
repo-fetch-pending = 가져오기 대기 중
repo-fetch-overdue = 가져오기 지연
repo-fetched-recently = 최근 가져오기 완료
repo-local-work = 로컬 작업
repo-reviews = 검토
repo-open-a-repository-to-see-its = 저장소를 열어 작업 변경 사항, 작업 트리 및 가져오기 상태를 확인합니다.
repo-open-a-repository = 저장소 열기
repo-filter-repositories-or-branches = 저장소나 브랜치 필터링
repo-no-open-repositories-match-this-filter = 이 필터와 일치하는 열린 저장소가 없습니다.
repo-open-a-git-repository = Git 저장소 열기
repo-merge-in-progress = 병합 진행 중
repo-rebase-in-progress = 리베이스 진행 중
repo-cherry-pick-in-progress = 체리픽 진행 중
repo-revert-in-progress = 리버트 진행 중
repo-git-operation-in-progress = Git 작업 진행 중
repo-repository-unavailable = 저장소를 사용할 수 없음
repo-repository-unavailable-showing-last-known-detail = 저장소를 사용할 수 없습니다. 알려진 마지막 세부사항을 보여줍니다.
repo-working-tree-clean = 작업 트리 정리됨
repo-staged-and-unstaged = 스테이징됨 { $staged } · 스테이징되지 않음 { $unstaged }
repo-linked-worktrees = { $count }개 연결된 작업 트리
repo-last-successful-fetch = 마지막 성공적인 가져오기 { $time }
repo-repository-details-pending = 저장소 세부 정보 미결
repo-open-working-changes = 작업 변경 사항 열기
repo-open-working-changes-for = { $repository }에 대한 열린 작업 변경
repo-there-are-no-commits-to-rebase = 리베이스할 커밋이 없습니다.
repo-some-selected-commits-are-no-longer = 선택한 커밋 중 일부는 더 이상 그래프에 없습니다. 다시 선택하십시오.
repo-cherry-pick-a-merge-commit-individually = 병합 커밋을 개별적으로 체리픽하여 비교할 부모를 선택합니다.
repo-no-commits-to-review = 검토할 커밋이 없음
repo-and-more = 그리고 { $count }명이 더 있어요

repo-merge-commits-excluded =
    병합 커밋은 부모를 선택하기 위해 개별 체리픽이 필요합니다. 선택된 다른 커밋들을 검토하시겠습니까?

    계획에서 제외됨
    { $names }

repo-review-commits = 검토 { $count } 커밋
repo-review-selected-commits = 선택한 커밋 검토

repo-renaming-changes-commit-ids =
    { $newer ->
        [0] 이름을 바꾸면 커밋 ID가 바뀝니다. 저장하기 전에 메시지를 검토하세요. { app-undo } 를 눌러서 실행 취소할 수 있습니다.
       *[other] 메시지를 바꾸면 이 커밋의 ID와 이 커밋보다 나중에 생성된 커밋 { $newer }개의 ID가 변경됩니다. 저장하기 전에 메시지를 검토하세요. ‘{ app-undo }’로 되돌릴 수 있습니다.
    }

repo-commit-message-first-line-is-the = 커밋 메시지 (첫 번째 줄은 요약)
repo-rename-commit = 커밋 이름 바꾸기
repo-drop-commits-confirm = { $count }개의 커밋을 삭제하시겠습니까?
repo-pick-commits-next-to-each-other = 체크아웃한 브랜치에서 서로 인접한 커밋을 선택하여 하나로 합치세요.
repo-pick-commits-next-to-each-other-2 = 인접한 커밋들을 선택하여 스쿼시합니다.
repo-there-is-no-older-commit-to = squash할 오래된 커밋이 없습니다.
repo-pick = 선택
repo-reword = 단어 변경
repo-squash = 스쿼시
repo-fixup = 수정
repo-edit = 편집
repo-drop = 떨어뜨림
repo-interactive-cherry-pick = 대화형 Cherry Pick
repo-interactive-rebase = 대화식 리베이스
repo-cherry-picking-commits-onto = Cherry가 { $onto }에 { $count }개의 커밋을 선택했습니다
repo-rebasing-commits-onto = { $count }개의 커밋을 { $onto }로 리바이스
repo-rebasing-commits-onto-root = { $count }개의 커밋을 히스토리 시작점으로 리베이스 중
repo-cancel-esc = 취소 (Esc)
repo-newest-at-the-top-drag-rows = 최신 항목이 상단에 있습니다. 행을 드래그하거나 Ctrl+↑ ↓를 사용하여 순서를 재정렬합니다. 스쿼시는 메시지를 병합하고, Fixup은 이전 메시지를 유지하며, Edit은 변경 사항을 일시 중지합니다.
repo-skip-checks-that-git-allows-rewording = Git이 재구성을 우회할 수 있도록 허용하는지 체크하는 Skip
repo-move-down-ctrl = 아래로 이동 (Ctrl+↓)
repo-move-up-ctrl = 위로 이동 (Ctrl+↑)
repo-finish-editing-the-message-first = 메시지 편집 먼저 완료
repo-run-after-this-commit = 이 커밋 이후에 실행하기
repo-optional-shell-command = 선택적 셸 명령
repo-run = { $command } 실행
repo-update-message = 메시지 업데이트
repo-cancel = 취소
repo-start-cherry-pick = Cherry Pick 시작
repo-start-rebase = 리베이스 시작
repo-cancel-cherry-pick = Cherry Pick 취소
repo-cancel-rebase = 리베이스 취소
repo-reset = 초기화
repo-autosquash = 자동 스쿼시
repo-commits-kept = { $total }개의 커밋 중 { $kept }개가 보존됨
repo-commits-kept-first-picked = { $total }개 커밋 중 { $kept }개 유지 · 이전 커밋이 없어 첫 번째 커밋이 선택됩니다
repo-failed-at = { $name }이 { $time }에 실패했습니다.
repo-last-succeeded-at = { $name }이 { $time }에 마지막으로 성공했습니다.
repo-fetch = 가져오기 { $remote }
repo-fetch-all = 모두 가져오기
repo-no-matching-fetch-recorded-in-this = 이 GitCraft 세션에서 일치하는 fetch 기록이 없습니다.
repo-create-branch = 브랜치 만들기
repo-rename-branch = 브랜치 이름 바꾸기
repo-delete-branch = 브랜치 삭제
repo-checkout = 체크아웃
repo-set-upstream = 업스트림 설정
repo-fetch-2 = 가져오기
repo-pull = 풀
repo-push = 푸시
repo-merge = 병합
repo-abort-merge = 병합 중단
repo-rebase = 리베이스
repo-commit = 커밋
repo-pop-stash = Stash pop
repo-apply-stash = 스태시 적용
repo-create-branch-from-stash = stash에서 브랜치 만들기
repo-discard-changes = 변경 사항 버리기
repo-delete-file = 파일 삭제
repo-download-lfs-object = LFS 개체 다운로드
repo-restore-lfs-working-file = LFS 작업 파일 복원
repo-update-submodule-url = 하위 모듈 URL 업데이트
repo-git-operation = Git 작업
repo-staging = 스테이징…
repo-staging-all-changes = 모든 변경 사항을 스테이징…
repo-unstaging = 스테이징 해제…
repo-unstaging-all-changes = 모든 변경 사항 스테이징 해제…
repo-updating = 업데이트 중…
repo-fetching = 가져오기…
repo-fetching-history = 히스토리 가져오기 중…
repo-pulling = 풀 중…
repo-pushing = 푸시 중…
repo-pushing-tag = 태그 푸시…
repo-deleting-remote-tag = 원격 태그 삭제…
repo-committing = 커밋 중…
repo-checking-out = 체크아웃 중…
repo-checking-out-remote-branch = 원격 브랜치 체크아웃…
repo-merging = 병합…
repo-rebasing = 리베이스…
repo-downloading-lfs-object = LFS 개체 다운로드 중…
repo-restoring-lfs-working-file = LFS 작업 파일 복원…
repo-stashing = 스태시…
repo-working = 작업 중…
repo-the-repository-read-stopped-unexpectedly = 저장소 읽기가 예기치 않게 중단되었습니다.
repo-gitcraft-stopped-receiving-file-change-events = GitCraft가 시스템에서 파일 변경 이벤트를 받지 않기 때문에, 새로 고칠 때까지 외부에서 수행한 변경 사항이 표시되지 않을 수 있습니다.: { $error }
repo-changes-made-outside-gitcraft-wont-show = GitCraft 외부에서 변경한 내용은 새로 고칠 때까지 표시되지 않습니다.: { $error }
repo-the-repository-is-no-longer-open = 저장소가 더 이상 열려 있지 않습니다.
repo-choose-what-to-do-with-your = { $target } 을 체크아웃하기 전에 커밋되지 않은 변경사항을 어떻게 할지 선택한다.

repo-bring-changes-carry-compatible-edits-over =
    { "" }

    변경사항 가져오기: 호환되는 편집을 이동하고 스테이지된 파일을 스테이징 상태로 유지합니다.

repo-checkout-stash-and-commit =
    { "" }

    스태시: 스테이징된 파일, 스테이징되지 않은 파일 및 추적되지 않은 작업을 이름 있는 스태시에 저장합니다.

    먼저 커밋: 현재 브랜치에 머무르고 커밋 패널을 여세요.

repo-checkout-discard-details =
    { "" }

    버리기: 확인 후 커밋되지 않은 변경 사항을 삭제합니다.

repo-local-changes-block-checkout = 로컬 변경 사항 차단 체크아웃
repo-switch-with-uncommitted-changes = 커밋되지 않은 변경 사항으로 전환하시겠습니까?
repo-bring-changes = 변경 사항 가져오기
repo-stash-and-continue = 스태시 후 계속
repo-stash-and-switch = 스태시 후 전환
repo-commit-first = 먼저 커밋하기
repo-discard-and-switch = 버리고 전환
repo-discard-changes-and-switch = 변경 사항을 버리고 전환하시겠습니까?
repo-staged-unstaged-and-untracked-changes-will = { $target } 체크아웃 전에 스테이지된 변경사항, 스테이징되지 않은 변경 사항, 추적되지 않는 변경은 버려집니다. GitCraft는 복구 백업을 유지합니다.
repo-pull-integrates-changes-from-your-configured = { " " }풀은 구성된 업스트림의 변경 사항을 통합하며, 먼저 로컬 수정을 스태시하라는 메시지가 표시될 수 있습니다.

repo-the-remote-branch-has-commits-you =
    원격 브랜치에 로컬에 없는 커밋이 있습니다. 최신 참조를 확인하려면 { $remote }에서 가져오세요.{ $pull }

    Force Push는 { $branch }를 { $remote }/{ $destination }으로 보내고, 검토된 원격 팁을 대체합니다. 원격이 다시 변경되면 Git은 업데이트를 거부합니다.

repo-push-rejected = 푸시 거부됨
repo-fetch-remote = 원격 가져오기
repo-force-push = 강제 푸시
repo-no-remote-to-push-to = 푸시할 원격 위치가 없습니다
repo-this-repository-has-no-remote-to = 이 저장소에는 푸시할 원격 저장소가 없습니다. 저장소를 추가하시겠습니까? 기존 URL을 연결하거나 연결된 호스팅 계정에서 저장소 만들기.
repo-add-remote = 원격 저장소 추가
repo-update-push-destination = 푸시 대상 업데이트
repo-the-remote-or-push-destination-needs = 원격 또는 푸시 대상에 대한 새로운 검토가 필요합니다. 원격 저장소를 가져오고 대상 및 최신 커밋을 확인한 후, 새 상태를 검토하기 위해 Push를 다시 시도합니다. 통합을 방해하는 로컬 편집이 있는 경우 Pull이 임시로 로컬 편집을 스태시하는 방법을 안내할 수 있습니다.
repo-fetch-remotes = 원격 저장소 가져오기
repo-remote-rejected-the-push = 원격 컴퓨터가 푸시를 거부했습니다

repo-review-the-servers-reason-and-use =
    서버의 이유를 검토하고 다시 시도하기 전에 허용된 대상을 사용하거나 명시된 요구 사항을 해결하십시오.

    { $details }

repo-open-terminal = 터미널 열기
repo-local-changes-block-the-pull = 로컬 변경 사항이 풀을 차단합니다
repo-stash-and-pull = 스태시 후 풀
repo-ssh-found-a-different-key-than = SSH가 이 호스트에 저장된 키와 다른 키를 발견했다. 서버 관리자에게 새 지문을 확인해 달라고 요청한다. 확인이 끝나면 SSH known_hosts 파일에 있는 호스터 항목을 업데이트하고 Git 명령을 다시 실행한다.
repo-ssh-could-not-verify-the-servers = SSH가 서버의 신원을 확인할 수 없습니다. 호스트 또는 서버 관리자에게 예상되는 지문(fingerprint)을 확인하세요. 터미널에서 Git 명령을 다시 시도하고 표시된 지문이 일치하는 경우에만 키를 수락하세요.

repo-fingerprint-reported-by-ssh =
    { $instructions }

    SSH에 의해 보고된 지문: { $fingerprint }

repo-ssh-host-key-changed = SSH 호스트 키 변경됨
repo-ssh-host-key-needs-verification = SSH 호스트 키 확인 필요
repo-working-in-repositories = { $count }개 저장소에서 작업 중…
repo-removed-orig-backup-files = { $count }개의 .orig 백업 파일이 제거되었습니다
repo-squash-merge-into = { $branch }를 { $into }로 스쿼시 병합
repo-all = 모두
repo-changes = 변경 사항
repo-behind = 뒤처짐
repo-missing = 누락됨
repo-workspace = 작업 공간
repo-add-from-hosting-services = 호스팅 서비스에서 추가
repo-close = 닫기
repo-search-repositories = 저장소 검색
repo-clone-with = 복제 방식
repo-for-newly-added-repositories = 새로 추가된 저장소에 대해
repo-no-hosting-account-is-connected-connect = 호스팅 계정이 연결되지 않음. 기본 설정에서 GitHub, GitLab, Bitbucket 또는 Azure DevOps를 연결하여 해당 저장소를 나열합니다.
repo-loading-repositories = 저장소 불러오는 중…
repo-no-repositories = 저장소 없음.
repo-private = 비공개
repo-add-count-repositories = { $count }개 저장소 추가
repo-clone-after-adding = 추가 후 클론
repo-open-integrations = 통합 열기
repo-select-at-least-one-repository = 적어도 하나의 저장소를 선택하십시오
repo-added-repositories-to-workspace = 작업 공간에 { $count }개의 저장소를 추가했습니다
repo-repositories-already-in-the-workspace = { $count }개의 저장소가 이미 작업 공간에 있습니다
repo-choose-where-to-clone-the-new = 새 저장소를 복제할 위치를 선택하세요
repo-this-workspace-no-longer-exists = 이 작업 공간은 더 이상 존재하지 않습니다.
repo-change-workspace-colour = 작업 영역 색상 변경
repo-workspace-colour = 작업 트리 색상
repo-colour = { $number } 색상
repo-export = 내보내기
repo-save-this-workspace-as-a-file = 이 작업 공간을 파일로 저장하여 공유하거나 백업합니다
repo-add-a-folder-a-remote-url = 폴더, 원격 URL 또는 호스팅된 저장소 추가
repo-add-repositories = 저장소 추가

repo-workspace-status-count =
    { $status ->
        [conflicts]
            { $count ->
               *[other] { $count } 갈등
            }
        [changes] 변경 사항이 있는 { $count }
        [behind] { $count } 뒤에
       *[missing] { $count }명 실종
    }

repo-read-branch-and-working-copy-status = 브랜치와 작업 사본 상태 다시 읽기
repo-refresh = 새로 고침
repo-fetch-every-cloned-repository = 클론된 모든 저장소 가져오기
repo-pull-all = 전체 풀
repo-pull-every-cloned-repository = 클론된 모든 저장소 풀
repo-open-all = 모두 열기
repo-open-every-cloned-repository-in-tabs = 복제된 모든 저장소를 탭에서 열기
repo-clone-missing = 누락됨 클론
repo-clone-the-missing-repositories-that-have = 저장된 원격이 있는 누락된 저장소를 복제
repo-this-workspace-has-no-repositories-yet = 이 작업 공간에는 아직 저장소가 없습니다. 폴더나 원격 URL을 추가하십시오.
repo-no-repositories-to-show = 표시할 저장소가 없습니다.
repo-no-repositories-match-this-search-or = 이 검색 또는 필터와 일치하는 저장소가 없습니다
repo-choose-where-to-clone-the-missing = 누락된 저장소를 복제할 위치를 선택하세요
repo-removed-the-repository-from-the-workspace = 작업 공간에서 저장소를 제거했습니다
repo-choose-where-to-clone-the-repository = 저장소를 복제할 위치를 선택하세요
repo-choose-the-repository-folder = 저장소 폴더 선택
repo-export-workspace = 작업 영역 내보내기
repo-gitcraft-workspace = GitCraft 작업 공간
repo-could-not-write-the-workspace = 작업 공간에 쓰기할 수 없습니다: { $error }
repo-exported-the-workspace-to = 작업 공간을 { $file }로 내보냈습니다.
repo-choose-a-gitcraft-workspace-file = GitCraft 작업공간 파일 선택
repo-imported-repositories-into = { $count }개의 저장소를 { $name }로 가져왔습니다.
repo-remote-url = 원격 URL
repo-local-folder = 로컬 폴더
repo-add-a-local-folder-a-remote = 로컬 폴더, 나중에 복제할 원격 URL, 또는 GitCraft에서 이미 열려 있는 저장소를 추가하세요
repo-browse-hosted-repositories = 호스팅된 저장소 찾기…
repo-add = 추가
repo-enter-a-repository-url-or-path = 명령어 옵션 없이 저장소 URL 또는 경로를 입력하세요
repo-is-not-a-git-repository = { $folder }은 Git 저장소가 아닙니다
repo-choose-a-folder-enter-a-remote = 폴더를 선택하거나 원격을 입력하거나 저장소를 선택합니다.
repo-choose-a-repository-to-add = 추가할 저장소 선택
repo-no-missing-repository-has-a-saved = 누락된 저장소에 저장된 원격이 없습니다. 기존 폴더를 연결하려면 Locate…를 사용하세요
repo-every-repository-in-this-workspace-is = 이 작업 공간의 모든 저장소는 이미 이 컴퓨터에 있습니다
repo-cloning-repositories = { $count }개 저장소 복제…
repo-cloned-but-workspace-changed = { $total }개 저장소 중 { $count }개를 복제했지만 작업 공간이 변경되었습니다. 복제본: { $locations }
repo-cloned-of-total = { $total }개 저장소 중 { $count }개 복제됨
repo-cloned-of-total-with-errors = { $total }개 저장소 중 { $count }개를 복제했습니다. { $errors }
repo-has-a-different-origin = { $folder }은 다른 기원을 가지고 있습니다 ({ $remote })
repo-linked = 링크된 { $name }
repo-not-cloned = 클론되지 않음
repo-folder-not-found = 폴더를 찾을 수 없음
repo-checking = 확인 중…

repo-double-click-to-open =
    { $remote }
    { $path }
    두 번 클릭하여 열기

repo-double-click-to-open-2 =
    { $subtitle }
    두 번 클릭하여 열기

repo-open-repository = 저장소 열기
repo-fetch-repository = 저장소 가져오기
repo-pull-repository = 저장소 풀
repo-open-in-file-manager = 파일 관리자에서 열기
repo-remove-from-workspace = 작업 영역에서 제거
repo-clone-this-repository = 이 저장소 클론
repo-clone = 복제
repo-use-a-folder-that-already-has = 이미 이 저장소가 있는 폴더 사용
repo-locate = 찾기…
repo-unavailable = 사용 불가
repo-conflicts = 충돌
repo-clean = 변경 사항 없음
repo-undo-pick = 해결 취소
repo-redo-pick = 해결 다시 하기
repo-next-unpicked = 다음 해결되지 않은 블록
repo-search-output = 출력에서 찾기
repo-confirm-output-link = 충돌 출력에서 이 링크를 브라우저에서 열겠습니까?
