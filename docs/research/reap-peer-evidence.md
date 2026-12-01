# REAP and PEER evidence audit

Retrieved 2026-12-01.

## Deep-research source

- Official repository: <https://github.com/google-gemini/demolab>
- Pinned submodule: `third_party/google-gemini-demolab`
- Pinned revision: `6a5e364114af46a31afd64f833a41e3d83271da6`
- Pinned commit: merge `add-deep-research`
- License: Apache-2.0
- Scope: skill text and repository README, not an executed Gemini API run.
- Repository disclaimer: not an officially supported Google product.

The skill describes parallel, primary-source verification and unresolved-gap
reporting. This repository used the workflow manually because the skill was not
loaded as an available runtime skill.

## REAP evidence

### Primary paper

**REAP the Experts: Why Pruning Prevails for One-Shot MoE compression**

- arXiv: <https://arxiv.org/abs/2510.13999v3>
- DOI: <https://doi.org/10.48550/arXiv.2510.13999>
- Submitted: 2025-10-15; current arXiv v3: 2026-05-13
- License: arXiv HTML states CC BY 4.0
- Claim: Router-weighted Expert Activation Pruning (REAP) combines router
  gate-values and expert activation norms to reduce reconstruction error.
- Claimed results: generative benchmark advantage over merging/pruning
  baselines, especially near 50% compression; near-lossless code generation in
  Qwen3-Coder-480B and Kimi-K2 in the reported setup.

### Adversarial reading

- The paper spans 20B to 1T models, but not this laptop or llama.cpp CPU.
- “Near-lossless” is benchmark/setup-specific, not universal quality.
- 50% pruning and code-generation success do not prove preserved tool calls,
  math, multilingual instruction, or refusal behavior.
- Exact target-model, calibration, quantization, runtime, hardware, and memory
  measurements are required before local claims.
- No official implementation repository was verified from the paper page in
  this pass. Independent REAP implementations exist and require license,
  revision, conversion, and quality vetting.

### Independent evidence

- **Not All Experts are Equal** (ACL 2024):
  <https://arxiv.org/abs/2402.14800v2>
- **Experts Exhibit Structured Redundancy**:
  <https://arxiv.org/abs/2610.00367v1>
- **Router Knowledge Distillation**:
  <https://arxiv.org/abs/2603.02217v1>

These are adjacent/independent studies, not proof that the exact REAP
criterion transfers to every model or runtime.

## PEER evidence

### Primary paper

**Mixture of A Million Experts**

- arXiv: <https://arxiv.org/abs/2407.04153v1>
- DOI: <https://doi.org/10.48550/arXiv.2407.04153>
- Author: Xu Owen He
- Abstract: PEER uses product-key sparse retrieval over over a million tiny
  experts and reports improved performance-compute trade-offs on language
  modeling tasks.
- License: CC BY 4.0 on arXiv HTML.

### Adversarial reading

- PEER is a training/architecture replacement, not a drop-in offline pruning
  utility for existing llama.cpp GGUF weights.
- The paper's tiny-expert pool is not the existing 128/512-expert routing
  architecture in Qwen or Ling/Moonlight.
- A product-key implementation does not prove 10x memory or CPU throughput.
- Sparse retrieval and exact nearest-neighbor cost must be measured separately.
- Public PyTorch implementations are third-party research code:
  <https://github.com/huyphan168/PEER>,
  <https://github.com/lucidrains/PEER-pytorch>.
- Neither implementation is verified to support a stock candidate GGUF or CPU
  deployment on this laptop.

## Current repository decision

REAP remains at the calibration/pruning trial stage. PEER remains a separate
research stage and is not approved for implementation or throughput claims.
Minimum evidence for a local trial:

- exact source model and original SHA-256;
- exact calibration set and digest;
- expert-routing exports and score formula;
- retained-expert map and pruned tensor hash;
- runtime commit and architecture support;
- reference versus pruned output equality tests;
- fixed quality suite and 5-run median/P95;
- peak RSS and swap/reclaim measurements;
- explicit rollback and isolated worktree or branch.
