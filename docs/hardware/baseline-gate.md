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
