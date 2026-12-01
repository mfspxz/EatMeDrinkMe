# FAQ

## Why is this private repository private?

The repository is private to control access while design documents, machine
details, experiments, and local model metadata are developed.

## Can the laptop run the 80B or 125B targets now?

Not based on the evidence collected. The current Windows environment exposes
roughly 8 GB RAM. Linux must be installed and benchmarked, and RAM/storage
must be verified, before any 35B or larger model is attempted.

## Should I disable swap or hugepages now?

No. Preserve the stock Linux configuration until there is a baseline. Swap,
hugepages, CPU isolation, and power-limit changes must be reversible and
measured one change at a time.

## Is WSL sufficient for kernel tuning?

WSL is useful for tooling and CPU inference experiments, but it does not expose
the same full control as native Linux. Kernel boot parameters and hardware
power controls require native Linux or a controlled VM, with evidence and
rollback.

## Where do benchmark results go?

Use `docs/experiments/results/<timestamp>-<machine-id>.md` and preserve the exact
model digest, runtime version, command, and peak memory.
