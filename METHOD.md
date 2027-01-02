# Method

How an upstream upgrade step is reviewed here. It is written down so that every step is done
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

Upstream is reviewed, not trusted. A commit is read as its PR would be reviewed: a bug, a
weakened check, a migration that can misbehave on our state. A commit that upstream fixed or
reverted later was flawed as it landed, and the note says so.

## The three layers

| Layer | File | Holds |
| --- | --- | --- |
| Report | `<step>/REPORT.md` | only the changes that matter, a paragraph each |
| Index | `<step>/substrate/INDEX.md`, `<step>/frontier/INDEX.md` | every commit, one sentence each |
| Notes | `<step>/substrate/NNN-NNN.md`, `<step>/frontier/NNN-NNN.md` | the analysis of the commits that matter |

A commit that is noise gets its line in the index and nothing else.

## Numbering

The commits of a range are numbered in the upstream order: `S001`... for Substrate, `F001`...
for Frontier. The number is the same in the tracking issue, in the index and in the notes.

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
2. **Where it meets our code**, as a file and a line; or why it does not.
3. **Why it matters**: which of the four kinds it is.
4. **The review of the change itself.**
5. **What to verify**, when the answer needs a test or a run.

Each part says whether it is verified by reading the code or is reasoning.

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

## Where things live

- The analysis is on an orphan branch of this repository, `upstream-review`, with a directory
  per step. It shares no history with `master` and is never merged. It gets a commit per batch.
- The tracking issue lists the commits only, as a flat list of checkboxes with the numbers and
  the links to the upstream commits, and links to the branch.
- The issues and the PRs that the team prepared before are left as they are; this work gets
  new ones.

## The procedure

1. Fix the two ranges: the upstream compare links for Substrate and for Frontier.
2. List the commits of each range and number them (`<step>/data/`).
3. Build `<step>/used-crates.md` from the lockfile, and mark what each commit touches.
4. Refresh `workarounds.md` from our code.
5. Read the commits in order, a batch at a time: the index line for each, a note for the ones
   that matter.
6. Update `<step>/REPORT.md` after each batch.
7. Open the tracking issue with the list of the commits.

The steps go one release at a time.
