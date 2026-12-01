# Documentation index

## Start once

1. Read `AGENTS.md`.
2. Read this index.
3. Open only the one hardware, RFC, cookbook, vendor, or benchmark document
   for the active task.
4. Never duplicate hardware facts outside
   [hardware inventory](hardware/inventory.md).

## Operating guides

| Document | Purpose |
| --- | --- |
| [Linux install checklist](checklists/linux-install.md) | Safe, reversible Linux setup |
| [Hardware inventory](hardware/inventory.md) | Measured machine facts |
| [Baseline hardware gate](hardware/baseline-gate.md) | Approve only experiments that fit the machine |
| [REAP and PEER architecture](architecture/reap-peer.md) | Proposed pruning and retrieval design |
| [Benchmark protocol](experiments/benchmark-protocol.md) | Repeatable measurement procedure |
| [RFC-0001](rfc/RFC-0001-moe-local-inference.md) | 16 GiB and 32 GiB model-selection proposal |
| [RFC-0002](rfc/RFC-0002-windows-extreme-moe-engineering.md) | Windows-first extreme MoE research program |
| [Evidence sources](evidence-sources.md) | Retrieval date and primary-source index |
| [Heretic provenance](vendors/heretic.md) | Archived upstream, license, revision, and safety handling |
| [Uncensored matrix](vendors/uncensored-model-matrix.md) | Verified discovery leads and quality/license caveats |
| [8 GiB cookbook](cookbooks/8-gib-pop-os.md) | 8 GiB Pop!_OS exact fit and benchmark plan |
| [16 GiB cookbook](cookbooks/16-gib-pop-os.md) | 16 GiB Pop!_OS exact fit and benchmark plan |
| [32 GiB cookbook](cookbooks/32-gib-pop-os.md) | 32 GiB Pop!_OS exact fit and benchmark plan |
| [REAP/PEER evidence](research/reap-peer-evidence.md) | Primary REAP/PEER papers, gaps, and DemoLab provenance |
| [Full work review](research/full-work-review.md) | Completed commits, owner-control correction, and remaining gaps |

## Experiment folders

| Path | Purpose |
| --- | --- |
| `profiles/linux/` | Kernel, distro, and package profiles |
| `profiles/models/` | Model memory and runtime manifests |
| `docs/experiments/results/` | Timestamped benchmark evidence |
| `tools/eat-me-cli/` | Hardware inventory and benchmark tooling |

## Owner-selected implementation sequence

1. Verify actual hardware.
2. Install or select a Linux environment.
3. Boot Linux and record kernel, CPU, memory, storage, firmware, and drivers.
4. Install the runtime(s) selected for the experiment.
5. Benchmark the selected quantized model and preserve stock and tuned evidence.
6. Increase context, quantization, hardware, or model complexity at the
   owner's selected pace and according to measured manifest/RAM gates.
7. Implement REAP pruning trials with calibration and quality provenance.
8. Implement PEER retrieval trials separately from REAP and record every gap.
