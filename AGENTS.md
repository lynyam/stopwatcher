# Implementing FLL issues

When asked to `Implement FLL-<number>`, follow the
[FLL development guide](https://linear.app/leon-lab/document/fll-development-workflow-and-issue-template-e4d409e78f25)
through review handoff. Keep `CLAUDE.md` importing `@AGENTS.md` so Codex and
Claude share these rules.

## Check the repository and claim the issue

1. Verify the repository root and that `origin` points to `lynyam/stopwatcher`.
   Check the current branch, working tree (including untracked files) and
   worktrees. Run `git fetch origin` and compare the checkout with `origin/main`.
   Preserve unrelated work. For a stale checkout, use a clean worktree from
   `origin/main` or fast-forward a clean `main` with `git merge --ff-only origin/main`.
   Never reset, force push or discard work.
2. In Linear, verify Leon Lab and team FLL. Read the full issue, comments,
   linked guidance and linked PRs. Claim only the requested, unclaimed
   **Ready for Development** issue. Resume existing work only on explicit
   handoff. Check the assignee, delegate and claim comments. If ownership
   or scope is unclear, stop and clarify.
3. Select the branch below, starting new work from current `origin/main`.
   Comment on the issue with the agent and branch, then set **In Progress**.
   Before editing, reread the status, ownership, comments and linked PRs.
   If another agent has claimed the work, stop and resolve the conflict.

## Git branches for Linear issues

Use one branch per FLL ticket. Before creating a branch, check local and remote
branches and open pull requests for that issue ID. On handoff, reuse the existing
branch even if the title changed. Never rename an existing branch automatically.

For new branches, prepend one type and a slash to Linear's lowercase
`identifier-title` suggestion. Use short kebab-case titles, without usernames or
agent names. Example: `docs/fll-1-standardize-branch-names`.

Choose the prefix by the primary purpose of the change:

- `feat/`: new functionality
- `fix/`: bug fixes
- `refactor/`: restructure code without changing behavior
- `test/`: tests only
- `docs/`: documentation or agent instructions
- `chore/`: maintenance or dependencies

Include the uppercase issue ID in the PR title, e.g. `FLL-1: Standardize branch names`.

## Implement and verify

Stay within the agreed scope. Review the diff against the acceptance criteria,
run `git diff --check` and use the relevant automated and manual checks in
`README.md` and the issue. Report passed, failed and unrun checks separately,
including reasons for omissions. Distinguish simulations from real macOS tests.
Leave unverified criteria unchecked.

## Hand off for review

1. Stage only task changes, inspect the staged diff and commit. Push only the
   task branch. Update the issue's PR against `main` or open one if none exists.
   Link the Linear issue and include the rationale, changes, check results
   and manual steps with expected outcomes.
2. Verify the PR appears on the Linear issue and the status is **In Review**.
   Add the link or set the status if automation missed either, then recheck.
   Leave a concise handoff comment with the PR, results and remaining checks.
3. The reviewer moves the issue to **Ready for Validation** after technical
   review and provides Léon with manual steps. Leave **Done** to Léon after
   validation. Never merge without explicit approval.

## If blocked

At any stage, record the previous status, cause and next action in a Linear
comment and set **Blocked** when possible. Restore the previous status when
resolved. Report missing permissions and any updates you could not make.
