# Historical baseline audit: REAP + PEER + CPU tuning

**Status:** historical/hypothesis document. It is an owner-directed tuning
source, not an instruction that the owner must avoid or reject. Unsupported
numbers remain hypotheses until measured.

## Audit result

The following old values are not confirmed local facts:

- i3-1115G4 CPU, 2 cores/4 threads, 4.1 GHz, AVX-512
- 32 GiB, DDR4-3200, single/dual-rank, slot population
- dual NVMe, PCIe 4.0 storage, memory bandwidth
- 50-100 t/s throughput, 23 GB/s sustained bandwidth
- 50% REAP expert removal, PEER 10x read reduction
- 1G hugepages, MSR/power limits, mitigation removal, CPU isolation, swap-off

Use [hardware inventory](hardware/inventory.md) for confirmed observations and
[baseline hardware gate](hardware/baseline-gate.md) for the evidence required
before model loading.

## What remains a valid experiment

1. Collect expert activation frequencies on a fixed calibration set.
2. Prune small candidate sets in 10%, 20%, and 30% offline trials.
3. Compare exact model outputs, quality, memory, and throughput against
   unchanged references.
4. Measure product-key or singleton retrieval as a separate PEER trial with an
   explicit baseline, so pruning correctness is recorded rather than assumed.
5. Test CPU feature variants only through portable runtime builds.

## Sensitive-operation risk flags

The former proposals below are not stock defaults. If the owner explicitly
approves a specific operation, document the exact command, backup, rollback,
failure mode, and check that proves restoration:

- disable CPU mitigations;
- change kernel boot parameters;
- install 1G hugepages;
- disable swap or isolate CPUs;
- write MSRs or MMIO power limits;
- unlock thermal/power controls;
- set real-time scheduling;
- assume an AVX-512 kernel is faster;
- claim NVMe/PCIe transfer gains from static hardware assumptions.

## Reversible baseline alternatives

- baseline stock kernel, scheduler, swap, mitigations, firmware, and power;
- nice or thread-count changes rather than real-time scheduling;
- 2-thread, 4-thread, batch-size, and context trials;
- portable AVX2/AVX512 runtime builds behind measured `/proc/cpuinfo` gates;
- mmap, KV-cache quantization, and speculative/MTP trials only with verified
  runtime support;
- reversible temporary server parameters, with every result and exact command
  recorded.

## Evidence required

REAP/PEER proposals need primary papers or code, exact tensor shapes,
calibration hashes, model/runtime digests, output-invariance checks, memory
measurements, and repeated same-machine throughput. None of the old
throughput/size/pruning claims is approved as a fact.
