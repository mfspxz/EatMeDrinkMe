# Documentation index

## Operating guides

| Document | Purpose |
| --- | --- |
| [Linux install checklist](checklists/linux-install.md) | Safe, reversible Linux setup |
| [Hardware inventory](hardware/inventory.md) | Measured machine facts |
| [Baseline hardware gate](hardware/baseline-gate.md) | Approve only experiments that fit the machine |
| [REAP and PEER architecture](architecture/reap-peer.md) | Proposed pruning and retrieval design |
| [Benchmark protocol](experiments/benchmark-protocol.md) | Repeatable measurement procedure |
| [RFC-0001](rfc/RFC-0001-moe-local-inference.md) | 16 GiB and 32 GiB model-selection proposal |

## Experiment folders

| Path | Purpose |
| --- | --- |
| `profiles/linux/` | Kernel, distro, and package profiles |
| `profiles/models/` | Model memory and runtime manifests |
| `docs/experiments/results/` | Timestamped benchmark evidence |
| `tools/eat-me-cli/` | Hardware inventory and benchmark tooling |

## Implementation sequence

1. Verify actual hardware.
2. Install one Linux environment.
3. Boot Linux and record kernel, CPU, memory, storage, and drivers.
4. Install one smallest supported runtime.
5. Benchmark a small quantized model.
6. Increase model complexity only after repeatable memory and throughput data.
7. Implement REAP pruning.
8. Implement PEER retrieval only after pruning is correct and reproducible.
