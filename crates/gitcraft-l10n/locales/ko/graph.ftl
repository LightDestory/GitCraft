graph-filter-branches-and-tags = 브랜치와 태그 필터링
graph-no-matching-branches-or-tags = 일치하는 브랜치나 태그가 없습니다.
graph-check-out = 체크아웃
graph-check-out-detached = 체크 아웃 탈퇴
graph-check-out-2 = 체크아웃 { $name }
graph-preset-name = 미리 설정 이름
graph-save-graph-preset = 그래프 사전설정 저장
graph-save-preset = 미리 설정 저장
graph-a-graph-preset-already-uses-that = 그래프 사전 설정이 이미 해당 이름을 사용하고 있습니다.
graph-the-checked-out-commit-is-outside = 체크아웃된 커밋은 로드된 히스토리 밖에 있습니다.
graph-go-to-checked-out-commit = 체크아웃된 커밋으로 이동

graph-column-width =
    { $column ->
        [refs] 브랜치 / 태그 열 너비
        [graph] 그래프 열 너비
        [message] 커밋 설명 열 너비
        [author] 작성자 열 너비
        [date] 커밋 날짜/시간 열 너비
        [sha] SHA 열 너비
       *[changes] 변경 사항 열 너비
    }

graph-drag-or-use-the-left-and = 드래그하거나 왼쪽 및 오른쪽 화살표 키를 사용하여 크기를 조절합니다. 이중 클릭하거나 delete 키를 눌러 재설정합니다.
graph-column-branch-tag = 브랜치 / 태그
graph-go-to-the-pinned-branch = 핀된 브랜치로 이동
graph-column-commit-message = 커밋 메시지
graph-column-settings = 열 설정
graph-columns = 열
graph-author = 작성자
graph-branch-tag = 브랜치 / 태그
graph-changes = 변경 사항
graph-commit-date-time = 커밋 날짜/ 시간
graph-commit-description = 커밋 설명
graph-graph = 그래프
graph-sha = 샤
graph-reset-column-widths = 열 너비 재설정
graph-reset-columns-to-default-layout = 기본 레이아웃으로 열 재설정
graph-reset-columns-to-compact-layout = 열을 컴팩트 레이아웃으로 재설정
graph-customize-this-repository = 이 저장소 사용자 정의
graph-smart-branch-visibility-2 = 스마트 브랜치 가시성
graph-save-current-layout = 현재 레이아웃 저장…
graph-use-profile-defaults = 기본 프로필 사용
graph-repository-graph-presets = 저장소 그래프 사전 설정
graph-lazy-load-commits = 그래프에서 느린 로드 커밋
graph-show-commit-description-in-graph = 그래프에 커밋 설명 보이기
graph-hidden-branches-tags = 숨겨진 브랜치 / 태그
graph-show = { $name } 표시
graph-show-all = 모두 보기
graph-column-author = 작성자
graph-column-commit-date-time = 커밋 날짜/ 시간
graph-column-sha = 샤
graph-column-changes = 변경 사항
graph-clear-filters = 필터 지우기
graph-edit = 편집
graph-committer-dates-through-utc = 커미터 날짜 { $from }부터 { $through }까지 UTC
graph-committer-date-from-utc = { $from } UTC부터 커밋 날짜
graph-committer-date-through-utc = { $through } UTC까지의 커밋 날짜
graph-filtered-history = 필터링된 기록
graph-filtered-history-2 = 필터링된 기록· { $detail }
graph-soloing-branches = 브랜치 { $count }개만 표시 중: { $names }
graph-stop-soloing = 단독 작업 중지
graph-first-bad-commit = 첫 번째 잘못된 커밋 { $sha }
graph-bisect-in-progress-marked-testing = 진행 중인 절단 · { $count } 표시됨 · 테스트 중 { $sha }
graph-reset-bisect = 이진 탐색 종료
graph-no-commits-yet-make-the-first = 아직 커밋이 없습니다 — 오른쪽에 첫번째를 만들어 보세요.
graph-wip-hint = // WIP
graph-could-not-load-history-retry = 과거 기록을 불러올 수 없습니다. 다시 시도하십시오.
graph-load-more-commits = 더 많은 커밋 읽어오기
graph-loading-more-commits = 더 많은 커밋 로드 중…
graph-browse-branches-and-tags-on-this = 이 커밋의 브랜치와 태그 찾기
graph-search-branches-and-tags-on-this = 이 커밋의 브랜치와 태그 검색
graph-remote-branch = 원격 브랜치: { $name }
graph-worktree-uncommitted-changes = { $path } 작업 트리에서 커밋되지 않은 변경 사항 { $count }개. 클릭하여 엽니다.
graph-file-count = { $count } 개 파일
graph-search-commits-by-message-author-or = 메시지, 작성자 또는 sha로 커밋 검색
graph-previous-shift-enter = 이전 (Shift+Enter)
graph-next-enter = 다음 (Enter)
graph-close-esc = 닫기 (Esc)
graph-history-filters = 히스토리 필터

graph-search-match-count =
    { $scope ->
        [loaded]
            { $count ->
               *[other] { $count }개의 로드된 일치
            }
       *[all]
            { $count ->
               *[other] { $count } 일치
            }
    }

graph-search-match-position =
    { $scope ->
        [loaded] { $count }개의 로드된 일치 항목 중 { $position }개
       *[all] { $count } 일치하는 항목 중 { $position }
    }

graph-searching-older-commits = 이전 커밋 검색…
graph-search-older-commits = 이전 커밋 검색
graph-could-not-load-older-commits = 이전 커밋을 불러올 수 없음

graph-pull-request =
    { "" }
    풀 리퀘스트 #{ $number }

graph-tag = 태그
graph-remote-branch-2 = 원격 브랜치
graph-current-branch = 현재 브랜치
graph-local-branch = 로컬 브랜치
graph-upstream-is-missing-locally-fetch-with = { $upstream }에 대한 로컬이 누락되었습니다. pruning으로 가져오기하거나 새로운 upstream을 설정하십시오.
graph-no-upstream-branch-configured = 업스트림 브랜치가 구성되지 않았습니다.
graph-up-to-date-with-upstream = { $upstream }에 대한 로컬 참조와 최신 상태입니다.
graph-ahead-of-upstream = { $count }개 커밋이 { $upstream }의 로컬 리퍼브보다 앞서 있습니다.
graph-behind-upstream = { $upstream }의 로컬 리퍼 뒤에 { $count }개의 커밋이 있습니다.
graph-ahead-and-behind-upstream = { $upstream }의 로컬 참조보다 { $ahead }개 앞서고 { $behind }개 뒤처져 있습니다.
graph-merging-into = { $incoming } 을 { $current } 로 병합
graph-rebasing-onto = { $incoming }번을 { $current }번으로 리바이스
graph-merge-in-progress = 병합 진행 중
graph-rebase-in-progress = 리베이스 진행 중

graph-operation-in-progress =
    { $state ->
        [cherry-picking] 체리픽 진행 중
        [reverting] 리버트 진행 중
        [applying-mailbox] 패치 가져오기 진행 중
       *[other] Git 작업 진행 중
    }

graph-with-merge-conflicts = { $status } — 병합 충돌 감지됨
graph-abort-merge = 병합 취소

graph-abort-operation =
    { $operation ->
        [cherry-pick] 체리픽 취소
        [revert] 되돌리기 취소
        [am] 패치 가져오기 취소
       *[other] 리베이스 취소
    }

graph-continue-operation =
    { $operation ->
        [cherry-pick] 체리픽 계속
        [revert] 되돌리기 계속
        [am] 패치 가져오기 계속
       *[other] 리베이스 계속
    }

graph-recovery = 복구
graph-skip-commit = 커밋 건너뛰기
graph-git-could-not-verify-the-merge = Git이 병합을 확인할 수 없습니다. 저장소를 새로고침하고 다시 시도하십시오.
graph-git-could-not-verify-the-operation = Git이 작업을 확인할 수 없습니다. 저장소를 새로고침하고 다시 시도하십시오.
graph-git-will-try-to-restore-the = Git이 병합 전의 인덱스와 작업 트리에서 복원하려고 시도합니다. 병합이 로컬 편집으로 시작된 경우 작업 변경 사항을 확인하십시오.
graph-git-will-return-the-branch-to = Git이 브랜치를 리베이스 전 팁으로 되돌립니다. 리베이스 중에 수행된 편집 내용은 손실될 수 있습니다. 다시 적용된 자동 스태시 사항에 대해 작업 변경 사항을 검토하십시오.
graph-git-will-stop-this-operation-and = Git이 이 작업을 중단하고 시작 상태로 복원하려고 시도합니다. 작업 중 수행된 충돌 해결은 손실될 수 있습니다.
graph-the-git-operation-changed-review-the = Git 작업이 변경되었습니다. 중단하기 전에 현재 상태를 검토하십시오.
