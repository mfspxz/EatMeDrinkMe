# Baseline hardware gate

No large-MoE implementation is approved until this gate is complete.

## Current gate

The current observed environment exposes approximately 8 GB RAM and has no
installed WSL distribution. The owner planning assumption is that OS/apps
reserve 2 GiB. Thus a first 8 GiB triage roofline leaves approximately 6 GiB
for model/runtime before a measured headroom adjustment. These facts do not
forbid owner-directed experiments; they identify starting evidence and the
measurements required to interpret results.

## Adversarial audit

- 32 GB, DDR4-3200 DIMM rank/slots, Linux CPU stepping, AVX-512, dual NVMe,
  and 23 GB/s sustained memory are **hypotheses** until Linux inventory proves
  them. i3-1115G4/Tiger Lake/2C4T is the owner-confirmed/Lenovo-corroborated
  planning target, not proof of feature flags or runtime.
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
4. Benchmark an ultra-sparse 16B/1.4-3B-active model at 512-2K context when fit
   is within the manifest and measured Linux memory gate.
5. Proceed to 16 GiB and 32 GiB experiments according to the owner-selected
   hardware/build path; record every hardware and software configuration.
6. For 35B+ candidates, test only when exact Linux RAM, model file, runtime,
   and context fit are measured; no upgrade order or economic judgment is
   imposed by the research framework.
