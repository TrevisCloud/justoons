# Git Workflow Guide

A practical guide to a clean, linear-history workflow built around a single `main` branch, short-lived feature branches, rebasing onto `origin/main` before review, and squash-merging through GitHub.

The whole point of this workflow is a **readable, linear history on `main`** where every commit maps to one reviewed, shippable change. No merge-commit spaghetti, no half-baked work in shared history.

> **How Justoons applies this guide.** Justoons has a single maintainer, and GitHub does not let an author approve their own pull request, so the "Require approvals" rule below is not turned on. The CI checks are the gate. iOS is not checked in CI: any pull request that touches iOS, the bindings or the core is built and tested on a Mac before it is merged.

---

## The mental model

```mermaid
flowchart LR
    A[main<br/>always shippable] --> B[branch a<br/>vertical slice]
    B --> C[commit freely<br/>messy is fine]
    C --> D[rebase onto<br/>origin/main]
    D --> E[open PR<br/>review]
    E --> F[squash merge<br/>on GitHub]
    F --> A
    style A fill:#1f6feb,color:#fff
    style F fill:#238636,color:#fff
```

`main` is the trunk and is **always deployable**. You never commit to it directly. Work happens on a branch, gets cleaned up via rebase, gets reviewed via a PR, and lands as a **single squashed commit**. Then you start the loop again.

---

## The five rules

1. **`main` is sacred.** No direct commits, no direct pushes. It only moves forward via squash-merged PRs.
2. **One branch = one vertical slice.** A branch should deliver a complete, thin, end-to-end change (model + API + UI + test for one capability), not a horizontal layer you can't ship on its own.
3. **Rebase onto `origin/main`, never merge it in.** Keep your branch a clean stack of commits sitting *on top of* the latest trunk.
4. **The PR is the unit of review**, the squash commit is the unit of history. Your local commits are scratch paper.
5. **Short-lived branches.** Hours to a couple of days. The longer a branch lives, the more painful the rebase and the bigger the review.

---

## What "vertical slice" means

A vertical slice cuts through every layer to deliver one user-visible (or system-visible) capability, however small.

| ❌ Horizontal (avoid) | ✅ Vertical (prefer) |
| --- | --- |
| "Add all database models" | "User can save a draft" (model + endpoint + button + test) |
| "Build the whole API layer" | "Expose `GET /orders/:id`" (route + handler + test) |
| "Style every page" | "Checkout page is responsive" |

Vertical slices are independently shippable, independently reviewable, and keep `main` green. They also keep branches short, which keeps rebases trivial.

---

## Step-by-step

### 0. Start from a fresh `main`

```bash
git checkout main
git pull --ff-only origin main
```

- `--ff-only` guarantees you never accidentally create a merge commit on your local `main`; if it can't fast-forward, something is off and you want to know.

### 1. Branch for the vertical slice (feature/fix)

```bash
git switch -c feat/checkout-flow      # modern syntax
# or: git checkout -b feat/checkout-flow
```

Branch naming — pick a convention and stick to it:

| Type | Prefix | Example |
| --- | --- | --- |
| Feature | `feat/` | `feat/checkout-flow` |
| Bug fix | `fix/` | `fix/null-cart-total` |
| Chore / infra | `chore/` | `chore/bump-deps` |
| Refactor | `refactor/` | `refactor/extract-pricing` |

```mermaid
gitGraph
   commit id: "main"
   commit id: "main +1"
   branch feat/checkout-flow
   checkout feat/checkout-flow
   commit id: "model"
   commit id: "api"
   commit id: "ui + test"
```

### 2. Work and commit freely

```bash
git add -p                 # stage in reviewable chunks
git commit -m "Add order model"
git commit -m "wip"        # totally fine — this gets squashed away later
```

Commit as often as you like with whatever messages help *you*. Because the final merge is squashed, your intermediate history is private scaffolding — it never reaches `main`.

### 3. Meanwhile, `main` moves on

While you were working, teammates merged their own PRs. Your branch is now *behind*:

```mermaid
gitGraph
   commit id: "main"
   commit id: "main +1"
   branch feat/checkout-flow
   checkout feat/checkout-flow
   commit id: "model"
   commit id: "api"
   commit id: "ui + test"
   checkout main
   commit id: "main +2"
   commit id: "main +3"
```

Your branch forked from `main +1`, but trunk is now at `main +3`. You need to catch up — **by rebasing, not merging.**

### 4. When ready, rebase onto `origin/main`

```bash
git fetch origin
git rebase origin/main
```

This *replays* your commits, one by one, on top of the latest `origin/main`. The result is as if you had just branched off the newest trunk:

```mermaid
gitGraph
   commit id: "main"
   commit id: "main +1"
   commit id: "main +2"
   commit id: "main +3"
   branch feat/checkout-flow
   checkout feat/checkout-flow
   commit id: "model'"
   commit id: "api'"
   commit id: "ui + test'"
```

Notice the shape: a straight line of trunk commits, then your slice cleanly stacked on top. No merge commit, no divergence. (The `'` marks denote that the commits have new hashes — rebase rewrites them.)

**If there are conflicts:**

```bash
# git pauses and tells you which files conflict
# 1. edit the files to resolve the <<<<<<< markers
git add path/to/resolved-file
git rebase --continue        # repeat per conflicting commit

# escape hatches:
git rebase --abort           # bail out, branch returns to pre-rebase state
git rebase --skip            # drop the current commit (rare; be careful)
```

> **Tip:** Enable `git config --global rerere.enabled true` once. Git will remember how you resolved a conflict and replay it automatically next time — a lifesaver on repeated rebases.

### 5. Push (force-with-lease after a rebase)

First push of the branch:

```bash
git push -u origin feat/checkout-flow
```

Every push *after a rebase* (because rebasing rewrote your commits):

```bash
git push --force-with-lease
```

Use `--force-with-lease`, **never** plain `--force`. Lease refuses to overwrite the remote if someone else pushed to your branch in the meantime — it protects you from clobbering work you didn't know about. Plain `--force` has no such safety net.

### 6. Open the PR

Open the pull request on GitHub: `feat/checkout-flow` → `main`.

- Title and description matter — **this becomes the squash commit message.** Write it for a future reader of `main`, not for yourself.
- Keep it small enough to review in one sitting. A vertical slice usually is.
- CI runs against your rebased branch, so it's testing the code as it will actually land.

### 7. Squash merge on GitHub

Use the **"Squash and merge"** button. GitHub collapses every commit on your branch into **one commit on `main`**, with the PR title as the subject.

```mermaid
gitGraph
   commit id: "main +1"
   commit id: "main +2"
   commit id: "main +3"
   commit id: "checkout flow" tag: "PR #42"
```

Your three branch commits (`model`, `api`, `ui + test`) become a single tidy commit on the trunk. `main` stays perfectly linear: one commit per shipped feature, each tied to a PR.

> Set the repo default in **Settings → General → Pull Requests**: enable "Allow squash merging," disable "Allow merge commits" and "Allow rebase merging." This makes squash the only path and keeps the team consistent.

### 8. Clean up

```bash
git switch main
git pull --ff-only origin main
git branch -d feat/checkout-flow            # delete local branch
git push origin --delete feat/checkout-flow # if GitHub didn't auto-delete it
```

If `git branch -d` refuses with "not fully merged", that is expected after a squash merge: the squashed commit on `main` is a new commit, so Git cannot see that your branch landed. Once the PR shows as merged on GitHub, use `git branch -D feat/checkout-flow`.

Enable "Automatically delete head branches" in repo settings so the remote branch is deleted for you.

Then loop back to step 0 for the next slice.

---

## Why rebase instead of merging `main` in?

Both get you the latest trunk. The difference is the *shape* of history.

**Merging `main` into your branch** produces a tangle: extra merge commits, criss-crossing lines, and a history where it's hard to see what actually changed for your feature.

**Rebasing** keeps your branch a clean stack on top of trunk, so:

- `git log` on `main` reads as a straight, chronological list of features.
- `git bisect` works cleanly because every commit on `main` is a complete change.
- Reverting a feature = reverting one commit.
- Reviewers see only *your* diff against current trunk, not unrelated merge noise.

The trade-off: rebasing rewrites commit hashes, which is why you need `--force-with-lease`. That's safe **as long as the branch is yours** — which it is in this workflow, since branches are short-lived and single-owner.

---

## Common pitfalls

| Pitfall | Fix |
| --- | --- |
| Rebasing a branch **others are also committing to** | Don't. Rebase only rewrites your own short-lived branch. Shared branches should be coordinated or avoided. |
| Using plain `git push --force` | Always `--force-with-lease`. |
| Branch lives for two weeks → rebase hell | Slice smaller. Merge daily-ish. |
| Committing directly to `main` | Protect the branch (see below). |
| Giant PR ("+4,000 −2,300") | Split into vertical slices, stack PRs if needed. |
| Forgetting to rebase before opening PR | `git fetch && git rebase origin/main` is the pre-PR ritual. |
| Resolving the same conflict every rebase | Turn on `rerere`. |

---

## Lock it in with branch protection

On GitHub, **Settings → Branches → Add rule** for `main`:

- ✅ Require a pull request before merging
- ✅ Require approvals (1+) *(not enabled in Justoons; see the note at the top)*
- ✅ Require status checks to pass (your CI)
- ✅ Require branches to be up to date before merging *(this enforces the rebase)*
- ✅ Require linear history *(this enforces squash/rebase merges — blocks merge commits)*
- 🚫 Do not allow direct pushes to `main`

"Require linear history" is the rule that makes this whole workflow non-negotiable: GitHub will simply refuse anything that would put a merge commit on `main`.

---

## Quick reference

```bash
# Start a slice
git switch main && git pull --ff-only origin main
git switch -c feat/my-slice

# ... work ...
git add -p && git commit -m "wip"

# Catch up to trunk when ready
git fetch origin
git rebase origin/main
#   conflict?  edit -> git add <file> -> git rebase --continue
#   give up?   git rebase --abort

# Publish
git push -u origin feat/my-slice      # first time
git push --force-with-lease           # after any rebase

# -> Open PR on GitHub -> "Squash and merge"

# Clean up
git switch main && git pull --ff-only origin main
git branch -d feat/my-slice
```

**One-time setup:**

```bash
git config --global pull.ff only        # never auto-create merge commits on pull
git config --global rerere.enabled true # remember conflict resolutions
git config --global push.default current
```

---

### The shape you're aiming for

A `main` branch that is one clean line — each dot a reviewed, shippable, squashed feature:

```mermaid
gitGraph
   commit id: "feat: auth" tag: "#40"
   commit id: "fix: cart total" tag: "#41"
   commit id: "feat: checkout" tag: "#42"
   commit id: "feat: receipts" tag: "#43"
```

That's the whole game: branch, rebase, PR, squash, repeat.
