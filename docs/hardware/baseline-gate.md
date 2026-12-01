# Baseline hardware gate

No large-MoE implementation is approved until this gate is complete.

## Current gate

The current observed environment exposes approximately 8 GB RAM and has no
installed WSL distribution. The following classes are prohibited until memory
and runtime limits are measured inside Linux:

- loading unreviewed 16B-plus model weights;
- PRUNING and rebuilding candidates from 35B-plus source weights;
- calibration datasets that exceed available memory;
- claims of 32 GB/DDR4-3200/AVX-512 performance.

## Adversarial audit

- 32 GB, DDR4-3200, DIMM rank/slots, i3-1115G4, AVX-512, dual NVMe,
  and 23 GB/s sustained memory are **hypotheses**, not confirmed facts.
- 1G hugepages, isolcpus, mitigation changes, MSR/power limits, CPU pinning,
  and swapping changes are not stock defaults. They are flagged for impact,
  reversibility, rollback, failure mode, and explicit owner approval rather than
  hidden in setup instructions.
- A Lenovo machine type is not enough to prove CPU, RAM, or storage options;
  verify Linux and firmware inventory.

## Sensitive-operation risk flags

| Operation | Primary risk | Reversal/guard |
| --- | --- | --- |
| Firmware update | brick, boot failure, data loss, warranty/rollback constraints | exact checksum, recovery media/rollback documentation, no update unless explicitly approved |
| Disk format/partition | irreversible data loss, encryption/key loss | full backup and restore test, exact partition list, no package script defaults |
| MSR writes | instability, thermal/power harm, boot integrity risk | BIOS reset/boot restoration; no unsupported writes in defaults |
| Kernel boot parameters | boot failure or security mitigation changes | preserve original `/etc/default/grub` and exact revert command |
| CPU frequency/power | heat, battery, crash, warranty, data corruption | stock reset and thermal/RSS baseline before/after |
| Mitigation changes | increased vulnerability exposure | preserve stock setting and exact rollback |
| Swap changes | OOM/stall/data exposure or desktop loss | keep at least a measured reserve; exact restore command |
| Package removal | broken dependencies, boot/desktop repair | snapshot/package list and explicit package scope |

## Required evidence

- [ ] Linux or WSL version
- [ ] Kernel version
- [ ] CPU model and topology
- [ ] AVX and AVX-512 feature flags
- [ ] Memory capacity and current pressure
- [ ] NVMe models and read/write values
- [ ] Storage model footprint
- [ ] Model runtime version
- [ ] Quantization and offload configuration
- [ ] Repeated benchmark median and peak memory

## Minimum progression

1. Sub-1B CPU smoke test.
2. 1-3B CPU smoke test only if memory gate passes.
3. Calibrate a measurement harness with no model loading.
4. Benchmark a permitted ultra-sparse 16B/1.4-3B-active model at 512-2K context.
5. Only upgrade to 16 GB after repeated 8 GB benchmarks are stable.
6. Consider 35B+ only on a verified 32 GB or larger host with model-fit evidence.
