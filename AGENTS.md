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
   Post a Linear claim with the agent, branch and a unique run ID (for example,
   a fresh UUID for each Codex session).
4. Reread the status, ownership, comments and linked PRs before changing
   status and again before editing. The earliest valid active claim by Linear
   creation time wins. An explicit handoff supersedes the previous claim.
   If the order or ownership is ambiguous, pause and ask Léon. A losing run
   must stop without editing or changing status, even to **Blocked**.
   Only the winning run sets **In Progress** and proceeds after rechecking.
   Linear comments coordinate work but cannot lock the issue atomically.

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

Stay within the agreed scope. Review the diff against the acceptance criteria
and use the relevant automated and manual checks in
`README.md` and the issue. Report passed, failed and unrun checks separately,
including reasons for omissions. Distinguish simulations from real macOS tests.
Leave unverified criteria unchecked.

Check whitespace at each stage. These checks cannot establish correctness.

1. Run `git diff --check` on unstaged edits.
2. Stage only task changes, inspect the staged diff and run
   `git diff --cached --check` before committing.
3. After committing, refresh `origin/main` with `git fetch origin` and run
   `git diff --check origin/main...HEAD` before pushing.

## Hand off for review

1. Push only the task branch. Update the issue's PR against `main` or open one
   if none exists.
   Link the Linear issue and include the rationale, changes, check results
   and manual steps with expected outcomes.
2. Verify the PR appears on the Linear issue and the status is **In Review**.
   Add the link or set the status if automation missed either, then recheck.
   Leave a concise handoff comment with the PR, results and remaining checks.
3. The reviewer moves the issue to **Ready for Validation** after technical
   review and provides Léon with manual steps. Leave **Done** to Léon after
   validation. Never merge without explicit approval.

## Code review priorities

These levels guide how agents handle review findings. They do not change
Linear ticket priorities or automatically enforce merge rules.

- **P0 (critical)** — Stop affected work, notify Léon and immediately prioritize
  a safe fix. Block merge until resolved.
- **P1 (high)** — Resolve before merge.
- **P2 (medium)** — Resolve before merge unless Léon explicitly agrees to
  defer. Record his decision in the PR.
- **P3 (low)** — A fix is recommended. Deferral does not block merge.
- **P4 (optional)** — Implement only on explicit request.

Work from P0 to P4 within the agreed scope. Report the outcome of every
finding and explain each deferral. If it is unclear whether a finding blocks
merge, ask Léon before proceeding. Never merge without explicit approval.

## Address review feedback

1. On an explicit request to address feedback, reread the Linear issue,
   comments and current PR review threads. Reuse the existing branch and PR.
   Follow the claim and handoff checks above to return to **In Progress**.
2. Address the feedback, rerun relevant checks and follow the commit and
   push steps above. Summarize fixes, verification results and remaining
   items in a Linear comment linking the updated PR.
3. Return the issue to **In Review** for another review. Check Linear after
   pushing, set the status if needed and reread it to confirm. A push alone
   does not guarantee a transition. Do not merge or mark **Done**.

## If blocked

If you own the issue, record the previous status, cause and next action in a Linear
comment and set **Blocked** when possible. Restore the previous status when
resolved. Report missing permissions and any updates you could not make.
