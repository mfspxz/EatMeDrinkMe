# Baseline Blueprint: REAP + PEER + Custom AVX-512 Inference on Lenovo ThinkPad E14 Gen 2 (`i3-1115G4` / 32GB DDR4-3200)

> **Status: historical design proposal.** Hardware facts, model names, memory
> estimates, throughput figures, kernel tuning, and AVX-512 assumptions in this
> document are not all verified. For the current model-selection decision, use
> [RFC-0001](rfc/RFC-0001-moe-local-inference.md) and the
> [baseline hardware gate](hardware/baseline-gate.md).

## 1. Hardware Roofline & System Tuning Baseline

* **Target Platform:** Lenovo ThinkPad E14 Gen 2 (Intel)
* **CPU:** Intel Core `i3-1115G4` (Willow Cove, 2 physical cores / 4 threads, up to 4.1 GHz all-core, 1.25 MB L2/core, 6 MB L3, AVX-512 `VNNI` + `VBMI2` + `BITALG`)
* **Memory:** Single-channel `1x 32GB` DDR4-3200 `2Rx8` dual-rank SO-DIMM (`25.6 GB/s` theoretical peak, `~23.0 GB/s` sustained real-world read throughput)
* **Storage:** Slot 1 M.2 2242 PCIe 3.0 x4 (OS/base) + Slot 2 M.2 2280 PCIe 4.0 x4 (`~3.5-5 GB/s` sequential reads for KV snapshots and cold tables)
* **OS & Kernel Lock:**
  * Minimal headless/lightweight Linux kernel (`mitigations=off`, `isolcpus=0`, `hugepagesz=1G hugepages=24`, `swapoff -a`)
  * Unlock `PKG_POWER_LIMIT` (`PL1 = 28W`, `PL2 = 52W`) via MSR/MMIO to hold 4.1 GHz under sustained AVX-512 loads
  * Pin inference engine strictly to `CPU 0` (`SCHED_FIFO`), leaving `CPU 2/3` isolated for desktop, terminal, and IDE responsiveness

---

## 2. Target SOTA Uncensored MoE Candidates

| Base / Abliterated Model | Total / Active Params | Attention & Expert Structure | Why It Fits This Architecture |
| :--- | :--- | :--- | :--- |
| **`Qwen3-Next-80B-A3B`** (`huihui_ai/qwen3-next-abliterated` / `Multiverse` Thinking-Uncensored) | **80B / 3B active** | 36 Gated DeltaNet + 12 GQA layers; **512 routed experts/layer** + 1 shared (`d_model=2048`, `d_ff=512`) | **Primary Baseline Target.** Hybrid linear attention keeps KV cache tiny; REAP-pruning 50% of experts shrinks footprint to `~18.5-21 GB`, and PEER decomposition cuts active FFN reads by 10x. |
| **`Qwen3.8-Flash-Next-125B-A6B`** (+ `heretic` KL-minimized abliteration) | **125B / 6B active** + 51B n-gram table | Hybrid linear + GQA; **512 routed experts/layer** (`d_ff=640`) + native MTP head | **Frontier Ceiling.** Offload 51B n-gram embedding table to M.2 2280 PCIe 4.0 NVMe (`mmap`) and REAP-prune 50% of experts to `~24 GB`. |
| **`Qwen3.6-35B-A3B-Heretic`** | **35B / 3B active** | **128 experts/layer** (8 active) | Cleanest mid-size MoE (`~13 GB` after 35% REAP pruning) leaving massive RAM headroom. |
| **`inclusionAI/Ling-3.0-tiny`** | **7.9B / 1.3B active** | **3:1 KDA + MLA**; 128 routed + 1 shared (8 active) | Ultra-low RAM (`~3.4 GB` @ `IQ3_XXS`) high-speed baseline (`42-55 t/s` w/ MTP). |

---

## 3. Baseline REAP + PEER Architecture Pipeline

### Step A: REAP (Router-Weighted Expert Activation Pruning)
Score each expert $i$ on a domain calibration set $\mathcal{D}$ (code, bash, structured tool calls) by expected output norm contribution:

$$S_i = \mathbb{E}_{x \sim \mathcal{D}} \left[ g_i(x) \cdot \Vert \mathbf{v}_i \cdot \sigma(\mathbf{u}_i^\top \mathbf{x}) \Vert_2 \right]$$

Drop the bottom 50% cold experts per layer (`512 -> 256` experts/layer on `Qwen3-Next-80B-A3B`), collapsing total model size from `~45 GB` to `~18.5-21.0 GB` at mixed 3-bit/4-bit precision.

### Step B: PEER Neuron-Level Upcycling (10x Active Bus Reduction)
* Unroll surviving `256 experts x 512 neurons = 131,072` SwiGLU singleton triplets `(gate_u, up_u, down_v)` per layer into a `362 x 362` Product-Key Retrieval grid.
* Fit two tiny `362 x (d_k/2)` sub-key codebooks $\mathbf{C}_1, \mathbf{C}_2$ via spherical k-means/SVD + 2,000 steps of router-only KL distillation.
* Route $H = 8$ retrieval heads $\times k = 32\text{ to }64$ singletons (`256-512` active singletons/layer instead of `5,120`), slashing active FFN reads from `~756 MB/token` down to **`38.4 - 76.8 MB/token`**.

### Step C: Baseline Throughput Roofline (`23.0 GB/s` Sustained DDR4-3200)

| Baseline Configuration | RAM Footprint | Active Read / Token | Raw Decode | Effective w/ MTP + Harness Skipping (`~1.65x`) |
| :--- | :--- | :--- | :--- | :--- |
| **`Qwen3-Next-80B-A3B` (REAP 50% + PEER 512 singletons/layer)** | ~21.0 GB | ~577 MB | **~39.8 t/s** | **~65.7 t/s** |
| **`Qwen3-Next-80B-A3B` (REAP 50% + PEER 256 singletons/layer + `IQ3` Attn)** | ~18.5 GB | ~385 MB | **~59.7 t/s** | **~98.6 t/s** |

---

## 4. Baseline Tiger Lake AVX-512 Kernel & Agent Harness Stack

1. **SwiGLU Gate-First Early Exit + Cache-Line Alignment:**
   * Pack each singleton as Block A (`[scale_gate, scale_up, gate_u, up_u]`, 64-byte aligned) and Block B (`[scale_down, down_v]`).
   * Evaluate `silu(gate_u . x) * (up_u . x)` first using AVX-512 `vpdpbusd`; skip fetching Block B whenever activation magnitude falls below threshold $\tau$ (`~35%` additional FFN DRAM read savings).
2. **Zipfian Hot/Cold L3 Residency:**
   * Sort surviving singletons descending by $S_i$; load top hub singletons, shared experts, and Gated DeltaNet states (`~4.5 MB`) with temporal hints (`_MM_HINT_T0`) to stay locked in the 6 MB L3 cache, and stream cold tail singletons with `_MM_HINT_NTA`.
3. **Custom Harness Acceleration:**
   * **NVMe KV Snapshots:** Freeze static system prompt + tool schema KV states onto PCIe 4.0 NVMe (`~120 ms` reload vs 30s prefill).
   * **Grammar-Constrained Token Skipping:** Bypass forward passes for deterministic JSON/syntax tokens (`30-45%` token reduction in structured tool loops).
   * **Rolling Suffix-Tree Speculation:** Match n-grams from local repo/stdout buffers and verify multi-token drafts in a single DRAM sweep.
