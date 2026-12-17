# Tasks

One Markdown file per piece of work, kept current by the agents doing it (D77). The format, the fields and the tool are in [specs/14-task-board.md](../specs/14-task-board.md); the rule is in [AGENTS.md](../AGENTS.md). The app that shows this folder is `kit/apps/tasks`.

Always change these files through `tools/task`, which writes to the main checkout's `tasks/` folder from any worktree. The three most used commands:

```
tools/task start T012                          # you begin: status in-progress, a log line
tools/task log T012 "what happened"            # each real step: a dated log line
tools/task block T012 "waiting for the owner"  # you wait on someone; `unblock` when you can go on
```

Others: `new`, `check`, `done --by orchestrator`, `list`, `show`, `path`, `validate`; `tools/task --help` lists them. The tool's tests: `python3 tools/task_test.py`.
