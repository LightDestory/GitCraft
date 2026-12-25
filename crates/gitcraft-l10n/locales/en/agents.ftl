# Coding agents, worktrees and the terminal.
#
# English is the source text. See docs/TRANSLATING.md before changing a message:
# a changed meaning needs a new id, so translations of the old text are not kept.


## agents.rs

agents-choose-a-coding-agent-in-preferences = Choose a coding agent in Preferences > External Tools.
agents-this-session-has-an-invalid-resume = This session has an invalid resume id.
agents-choose-powershell-in-terminal-preferences-to = Choose PowerShell in Terminal Preferences to use this executable path.
agents-no-saved-sessions = No saved sessions
agents-recent-saved-activity = Recent saved activity
agents-saved-turn-completed = Saved turn completed
agents-older-saved-activity = Older saved activity
agents-agent = Agent
agents-new-branch-name = New branch name
agents-start = Start
agents-start-an-agent-session-in-a = Start an agent session in a new worktree
agents-start-an-agent-session-for-this = Start an agent session for this issue
agents-adding-worktree = Adding worktree…
agents-open-a-repository-to-see-its = Open a repository to see its worktrees and saved coding sessions.
agents-coding-agent = Coding agent
agents-worktrees = Worktrees
agents-filter-worktrees-and-sessions = Filter worktrees and sessions
agents-sort-as-git-lists-them = Sort: as Git lists them
agents-sort-by-branch-name = Sort: by branch name
agents-sort-latest-agent-activity-first = Sort: latest agent activity first
agents-choose-coding-agent = Choose coding agent
agents-agent-preferences = Agent preferences
agents-start-in-this-repositorys-terminal = Start in this repository's terminal
agents-more-agent-options = More agent options
agents-choose-a-coding-agent = Choose a coding agent
agents-start-session = Start { $agent } Session
agents-start-in-a-new-worktree-now = Start in a new worktree now
agents-start-in-new-worktree = Start in new worktree…
agents-finding-saved-sessions = Finding saved sessions…
agents-could-not-read-saved-sessions = Could not read saved sessions.
agents-no-recent-hook-reports = No recent hook reports
agents-enable-the-hook-for-claude-code = Enable the hook for Claude Code or Codex CLI, then restart the agent in its worktree.
agents-agent-preferences-2 = Agent Preferences
agents-no-matching-worktrees-or-sessions = No matching worktrees or sessions.
agents-codex-cli-and-claude-code-session = Codex CLI and Claude Code session history
agents-runs-in-the-terminal = { " " }· { $agent } runs in the terminal.
agents-open-worktree = Open worktree
agents-view-working-changes = View working changes
agents-worktree-actions = Worktree actions
agents-start-here = Start { $agent } here
agents-show-agent-terminal = Show agent terminal
agents-no-terminal-is-running-in-this = No terminal is running in this worktree.
agents-copy-worktree-path = Copy worktree path
agents-view-changes = View Changes
agents-locked = Locked
agents-no-file-changes = No file changes
agents-changes-unavailable = Changes unavailable
agents-loading-changes = Loading changes…
agents-running = Running
agents-waiting-for-you = Waiting for you
agents-asking-permission = Asking permission
agents-done = Done
agents-hook-report = Hook report · { $when }
agents-reported-worktree-working-folder =
    Reported { $recorded }
    Worktree · { $path }
    Working folder · { $cwd }
agents-wants-to-use = Wants to use { $tool }
agents-allow = Allow
agents-deny = Deny
agents-sessions =
    { $count ->
        [one] { $count } session
       *[other] { $count } sessions
    }
agents-session-history-reflects-activity-saved-by = Session history reflects activity saved by the agent.
agents-resume = Resume
agents-copy-resume-command = Copy resume command
agents-copy-session-id = Copy session id
agents-resume-session = Resume session
agents-browse-all-sessions =
    { $count ->
        [one] Browse { $count } session
       *[other] Browse all { $count } sessions
    }
agents-show-recent-sessions = Show recent sessions

## terminal.rs

agents-terminal = Terminal { $number }
agents-new-terminal = New terminal
agents-kill-this-terminal-session = Kill this terminal session
agents-minimize-the-terminal = Minimize the terminal
agents-restore-the-terminal = Restore the terminal
agents-find-in-terminal-ctrl-shift-f = Find in terminal (Ctrl+Shift+F)
agents-hide-the-terminal-ctrl = Hide the terminal (Ctrl+`)
agents-the-terminal-could-not-start = The terminal could not start: { $error }
agents-the-shell-has-exited-open-a = The shell has exited. Open a new terminal with +.
agents-input-not-sent = Input not sent: { $error }
agents-copy = Copy
agents-paste = Paste
agents-clear = Clear
agents-find-in-terminal = Find in terminal
agents-no-match = No match
agents-previous-match-shift-enter = Previous match (Shift+Enter)
agents-next-match-enter = Next match (Enter)
agents-close-terminal-search-esc = Close terminal search (Esc)
agents-detached-head = (detached HEAD)
