# Method

How a step of the Substrate update is reviewed here. It is written down so that every step is done
the same way, by anyone.

## What the review is for

An upgrade step is a review of every upstream commit between two releases, for Substrate and
for Frontier. Making our code compile against the new release is the smaller part, and it is
done separately, in the PR that bumps the dependencies.

The review looks for the important changes to the underlying systems that this project uses:

1. **Behaviour changes in the systems we run**: consensus, block execution, state and storage,
   the transaction pool, networking, the executor, and the pallets we use.
2. **Silent changes**: an API we call keeps its signature and changes its meaning, so our code
   compiles and gets different results.
3. **Fixes that retire a workaround of ours**: something upstream was broken, we built around
   it, and it is fixed now.
4. **New capabilities that fit what we do**, kept short.

Everything else is noise: CI, documentation, the pallets we do not use, and the cosmetic
changes, including the ones in the pallets we do use. An API change that only breaks the build
is not a finding: the bump PR finds it. It is mentioned in the index and no more.

The unit of the review is the commit: every commit of a range is covered. When a commit
comes from a PR, the PR is what is looked at. The diff says what changed; the PR says why,
what was argued about, what the reviewers doubted, what was left for later and what it was
followed by. All of it is read: the description, the discussion, the reviews and the inline
review comments, and what the PR links to. A commit with no PR is reviewed from its diff and
its message, and that it has no PR is recorded.

A commit that GitHub made and signed when the PR was merged is the PR as it was reviewed. A
commit that is not signed by GitHub was put there another way, a rebase or a push by hand, and
can differ from what the PR shows. Such a commit gets an extra check: its diff is compared
with the diff of the PR, and any difference is reviewed as a change of its own.

Upstream is reviewed, not trusted. A commit is read as its PR would be reviewed: a bug, a
weakened check, a migration that can misbehave on our state. A commit that upstream fixed or
reverted later was flawed as it landed, and the note says so.

## The much discussed PRs

A long discussion says that something in the PR was not trivial, whatever its diff looks like
and whether or not it touches what we use. A PR with 30 or more comments and inline review
comments together is much discussed. It gets a note in any case, also when its commit is
noise for us: what the argument was about, what was settled and how, and what was left open.
For a PR in a crate we do not use, the note can be two sentences. The report lists the much
discussed PRs of the range in a section of their own, a line each.

## The three layers

| Layer | File | Holds |
| --- | --- | --- |
| Report | `<step>/REPORT.md` | only the changes that matter, a paragraph each |
| Index | `<step>/substrate/INDEX.md`, `<step>/frontier/INDEX.md` | every commit, one sentence each |
| Notes | `<step>/substrate/NNN-NNN.md`, `<step>/frontier/NNN-NNN.md` | the analysis of the commits that matter |

A commit that is noise gets its line in the index and nothing else.

## Numbering

The commits of a range are numbered in the upstream order: `S001`... for Substrate, `F001`...
for Frontier. The number is the same in the checklist, in the index and in the notes.

## The files

Everything that belongs to one upgrade step is in a directory named after the release the step
goes to, for example `polkadot-v1.0.0/`. What is shared by the steps is at the root: this file
and the register of our workarounds.

- **The notes** are in batches, by size and not by a fixed count: a batch file stays under
  about 40 KB. A commit gets a file of its own (`substrate/037.md`) only when its note is
  long; the batch file then has a line that points to it.
- **`<step>/topics/`** holds the reasoning that several commits share, once, when they are parts of
  one change. The notes link to it.
- **`<step>/used-crates.md`** is the map of the upstream crates that are in our dependency
  tree, with their upstream directories. A commit that only touches the directories outside
  of it is noise by construction.
- **`workarounds.md`**, at the root, is the register of the places where our code works around
  upstream. Every commit is checked against it, so that a fix does not go unnoticed. It is
  carried from step to step.
- **`<step>/data/`** holds the generated data: the commit list with what each commit touches.

## A note

Each note has the same parts:

1. **What it changes**, from the diff and not from the PR title.
   **What the PR says**: what the discussion and the reviews add to the diff, when they add
   anything: a doubt that was raised and not settled, a known limit, a follow-up that was
   promised.
2. **Where it meets our code**, as a file and a line; or why it does not.
3. **Why it matters**: which of the four kinds it is.
4. **The review of the change itself.**
5. **What to verify**, when the answer needs a test or a run.

Each part says whether it is verified by reading the code or is reasoning.

## The checklist

Every commit has a row in `<step>/substrate/CHECKLIST.md` or `<step>/frontier/CHECKLIST.md`.
A commit is reviewed when every cell of its row is filled, and not before. The checklists are
where the progress of a step is tracked. A commit that is noise gets the whole row as
well: what makes a change matter is often in its discussion and not in its diff.

| Column | What is done |
| --- | --- |
| Origin | where the commit comes from: the number of its PR, or `direct` when it has none |
| Signed | whether the commit is made and signed by GitHub: `github`, or who committed it |
| Same | for a commit that is not signed by GitHub: its diff is compared with the diff of the PR; `-` for the ones GitHub signed |
| Diff | the diff of the commit is read in full |
| Description | the description of the PR is read |
| Discussion | every comment of the PR is read; the cell holds their number |
| Reviews | every review and every inline review comment is read; the cell holds their numbers |
| Links | what the PR refers to is followed: the issues it closes, the PRs it continues, the PRs that continue, fix or revert it |
| Used | what it touches is checked against the map of the crates we use |
| Workarounds | it is checked against the register of our workarounds |
| Ours | our code is searched for what the change affects |
| After | a later fix or revert is looked for, in the range and in what the discussion points to |

The numbers in the Discussion and the Reviews cells are the ones the PR has, so that a row
shows the PR was opened and how much there was to read. A cell that does not apply holds
`-`, with the reason in the note when it is not plain. Several PRs in one commit get a row
each.

## The index

One table row per commit: the number, the short hash, the upstream PR, a tag, and one sentence.

| Tag | Meaning |
| --- | --- |
| `behaviour` | changes how a system we run behaves |
| `silent` | changes the meaning of an API we use without breaking the build |
| `fix` | fixes something we depend on or work around |
| `new` | a new capability that fits what we do |
| `api` | breaks the build or changes an API we use, with no change in behaviour |
| `noise` | CI, docs, unused crates, cosmetic |
| `base` | already in our current base as a backport |

The first four go to the report.

## What is not published

A review can find a weakness in what we run today. Such a finding is not written into the
files of this branch, the tracking issue or a PR, as they are public. It goes into the `local/`
directory of the checkout of this branch, which git ignores, and is raised with the
maintainers directly. The published notes say only what the upstream change does.

## Where things live

- The analysis is on an orphan branch of this repository, `substrate-update-review`, with a directory
  per step. It shares no history with `master` and is never merged. It gets a commit per batch.
- The tracking issue of a step is short: the two ranges and the links to the branch. It does
  not list the commits; the checklists do.
- The issues and the PRs that the team prepared before are left as they are; this work gets
  new ones.

## The procedure

1. Fix the two ranges: the upstream compare links for Substrate and for Frontier.
2. List the commits of each range and number them (`<step>/data/`).
3. Build `<step>/used-crates.md` from the lockfile, and mark what each commit touches.
4. Refresh `workarounds.md` from our code.
5. For every commit, find its PR and whether GitHub made and signed it. Fetch every PR of the
   range: the description, the comments, the reviews and the inline review comments. Compare
   the diff of every commit that GitHub did not sign with the diff of its PR.
6. Read the commits and their PRs in order, a batch at a time: the row of the checklist and
   the index line for each, a note for the ones that matter.
7. Update `<step>/REPORT.md` after each batch.
8. Open the tracking issue of the step, with the ranges and the links to the branch.

The steps go one release at a time.
