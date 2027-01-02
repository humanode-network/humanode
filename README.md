# Substrate update review

The reviews of the upstream commits of the upgrade steps of `humanode-network/humanode`:
every commit of Substrate and of Frontier between two releases is read, to find what changes
in the systems this project uses. This branch shares no history with `master` and is never
merged.

- [`METHOD.md`](METHOD.md): how a step is reviewed.
- [`workarounds.md`](workarounds.md): the register of the places where our code works around
  upstream, carried from step to step.

## The steps

| Step | Directory | State |
| --- | --- | --- |
| `polkadot-v0.9.43` to `polkadot-v1.0.0` | [`polkadot-v1.0.0/`](polkadot-v1.0.0/README.md) | in progress |
