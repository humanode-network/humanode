# Substrate update review: `polkadot-v0.9.43` to `polkadot-v1.0.0`

The review of the upstream commits of one upgrade step of `humanode-network/humanode`.
[`METHOD.md`](../METHOD.md) says how the review is done.

## The ranges

- Substrate: [`polkadot-v0.9.43...polkadot-v1.0.0`](https://github.com/paritytech/substrate/compare/polkadot-v0.9.43...paritytech:substrate:polkadot-v1.0.0), 171 commits.
- Frontier: [`b27304a...aff019d`](https://github.com/polkadot-evm/frontier/compare/b27304a9e31af245590a1bde892c2bd7a3186b5e...polkadot-evm:frontier:aff019dab06120d804d3000fb8ee3d7ba920e272), 55 commits.

Three of the Substrate commits are in our current base already, as backports on the
`polkadot-v0.9.43` branch; they are tagged `base` in the index.

## Where to read

1. [`REPORT.md`](REPORT.md): only what matters.
2. [`substrate/INDEX.md`](substrate/INDEX.md), `frontier/INDEX.md`: every commit, one sentence each.
3. `substrate/NNN-NNN.md`, `frontier/NNN-NNN.md`: the notes on the commits that matter.

## Progress

| Range | Reviewed | Of |
| --- | --- | --- |
| Substrate | none; the diffs of all 171 are read, their PRs are not yet | 171 |
| Frontier | none | 55 |

The map of the upstream crates we use at this step is in [`used-crates.md`](used-crates.md), and
the commit lists are in `data/`.
