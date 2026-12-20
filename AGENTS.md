# Git branches for Linear issues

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
