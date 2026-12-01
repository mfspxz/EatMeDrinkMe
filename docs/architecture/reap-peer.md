# REAP and PEER architecture

This is a proposed implementation design. It is not evidence that the target
models, pruning ratios, throughput figures, or kernel changes are valid.

Primary evidence audit:
[REAP and PEER evidence](../research/reap-peer-evidence.md).

The exact REAP preprint is arXiv 2510.13999v3. The exact PEER paper is
arXiv 2407.04153v1. PEER is a new sparse-retrieval architecture; it is not a
drop-in conversion of existing model expert tensors. Neither source authorizes
the old 50%/10x/throughput claims on this laptop.

## Components

### 1. Model manifest

Store source model, license, digest, format, parameter count, active parameter
count, expert count, model size, quantization, and required RAM.

### 2. Calibration runner

Run only permitted local calibration text or datasets and output:

- expert activation frequencies;
- routed activation weights;
- per-layer activation norms;
- dropped-expert counts;
- calibration subset identity and digest.

### 3. REAP pruner

For every MoE layer:

1. calculate router-weighted expert scores;
2. rank and prune by configured ratio;
3. remap expert identifiers;
4. verify tensor shapes;
5. run reference and pruned-model invariants;
6. record quality deltas.

Do not claim REAP removal preserves behavior until quality tests pass.

### 4. PEER product-key index

Build a separate product-key index as an independent PEER trial; use an
unchanged model or validated pruned model as the explicit reference:

1. unroll retained singleton neurons;
2. create product-key sub-codebooks;
3. train retrieval codebooks;
4. export a memory-mapped index;
5. compare token outputs and quality against the dense baseline;
6. benchmark active singleton reads.

### 5. Kernel

The initial implementation should be portable. AVX-512 and MSR-specific code
belongs behind explicit feature and platform gates. The first target is
correctness, then memory, then throughput.
