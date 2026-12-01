# RFC-0001: Local MoE Inference Configurations

- Status: Proposed
- Date: 2026-12-01
- Owner: EatMeDrinkMe
- Target: Lenovo ThinkPad E14 Gen 2
- Target OS: Pop!_OS Linux
- Decision required: 8 GiB, 16 GiB, and 32 GiB configurations
- Supersedes: speculative values in `docs/qwen-next-reap-peer-baseline.md`

## 1. Summary

### 2026-12-01 adversarial audit

- **Confirmed fact:** the repository has one Windows inventory observation:
  Lenovo 20TA004NUS, ~7.7 GiB RAM, 4 logical processors, Intel UHD.
- **Unconfirmed:** CPU SKU, DDR4 capacity/rank/slots/frequency, Linux memory,
  storage, AVX flags, firmware, and Pop!_OS/kernel.
- **Unproven:** Ling 300+ t/s is on H20 upstream hardware, not this laptop.
- **Unproven:** MTP/REAP/PEER speedups, custom kernels, 32 GB throughput, and
  50-100 t/s values.
- **Sensitive but owner-controlled:** MSR/power limits, mitigation changes,
  swap changes, 1G hugepages, isolcpus, kernel boot parameters, and
  overclocking require exact approval, backup, rollback, and restoration checks.
- Moonlight-16B-A3B-Instruct is required as a candidate in all 8/16/32 GiB
  cookbooks. It has not been proven to be the fastest or best.

This RFC proposes the two strongest defensible configurations for each RAM
scenario:

| RAM | Objective | Candidate | Runtime approach |
| --- | --- | --- | --- |
| 8 GiB | Highest demonstrated intelligence | Ling-mini-2.0 | IQ2/IQ3-class GGUF or native-compatible format; 2K context |
| 8 GiB | Highest predicted speed | Ling-mini-2.0 | Native-compatible ultra-sparse MoE runtime with MTP tested |
| 16 GiB | Highest demonstrated intelligence | Qwen3-30B-A3B | IQ3-class quantized llama.cpp, 128 KiB to 4 GiB context based on memory testing |
| 16 GiB | Highest predicted speed | Ling-mini-2.0 | Native llama.cpp GGUF/MoE support if/when available; otherwise a baseline runtime patch |
| 32 GiB | Highest demonstrated intelligence | Qwen3-Next-80B-A3B-Instruct | Native hybrid-attention runtime with 3-bit-class weights and conservative context |
| 32 GiB | Highest predicted speed | Ling-mini-2.0 | Native llama.cpp GGUF/MoE support with MTP disabled or enabled by benchmark |

These are candidate targets, not claimed benchmark winners. Both speed and
intelligence require same-machine measurements. The selected candidate must
also satisfy license, model availability, runtime support, memory headroom,
and quality gates.

## 2. Problem statement

The existing baseline combines verified hardware facts, projected hardware,
academic methods, and unsupported throughput claims. It also proposes unsafe
tuning values without a baseline.

This RFC replaces that ambiguity with:

1. hard memory-fit rules;
2. stock-configuration baselines;
3. model and runtime acceptance gates;
4. measurable speed and quality criteria;
5. a staged REAP and PEER implementation plan;
6. safe Pop!_OS and kernel policy.

## 3. Confirmed and unknown hardware facts

Confirmed:

- the laptop is a Lenovo 20TA004NUS;
- Windows reports 4 logical processors;
- Windows currently reports approximately 8 GiB RAM;
- Intel UHD Graphics is installed;
- WSL is not installed.

Unknown until Linux inventory:

- DDR4 capacity, rank, slot population, and operating frequency;
- real CPU feature flags, especially AVX-512 support;
- Linux-visible memory and cgroup limits;
- NVMe models, capacities, PCIe links, and measured storage speed;
- CPU thermal limits and sustained-clock behavior;
- Pop!_OS kernel and firmware versions.

The actual CPU model should be treated as a capacity gate, not a guarantee of
AVX-512 or sustained 4.1 GHz operation.

## 4. Memory roofline

At \(b\) bits per weight, rough resident weight size is:

\[
W_{\text{GiB}} \approx
\frac{P \times b}{8 \times 2^{30}}
\]

where \(P\) is total parameters. This excludes:

- activation tensors;
- KV cache;
- expert routing state;
- runtime overhead;
- OS and desktop memory;
- mmap page cache;
- quantization metadata;
- offload staging.

Use this rule before loading a model:

\[
W + A + K + R + H \le 0.85M
\]

where \(M\) is Linux-visible usable RAM, \(A\) activations, \(K\) KV cache,
\(R\) runtime, and \(H\) a safety headroom. On 8 GiB, require at least 512 MiB
headroom for the desktop and 1 GiB for stress stability. On 16 GiB, require at
least 1 GiB headroom for the desktop and 2 GiB for stress stability. On 32 GiB,
require at least 2 GiB headroom.

| Candidate | Published total/active parameters | Approximate rough weight size |
| --- | --- | --- |
| Ling-mini-2.0 | 16.26B / 1.43B | 2.0 GiB at 1 bpw to 8.1 GiB at 4 bpw |
| Moonlight-16B-A3B-Instruct | 15.29B / 3B | 1.9 GiB at 1 bpw to 7.6 GiB at 4 bpw |
| DeepSeek-V2-Lite-Chat | 16B / 2.4B | 2.0 GiB at 1 bpw to 8.0 GiB at 4 bpw |
| Qwen3-30B-A3B | 30.5B / 3.3B | 3.8 GiB at 1 bpw to 15.2 GiB at 4 bpw |
| Qwen3-Next-80B-A3B-Instruct | 80B / 3B | 10.0 GiB at 1 bpw to 40.0 GiB at 4 bpw |

The formula is a triage tool, not a GGUF/IQ estimate. Use exact runtime
`n_tokens`, resident memory, and peak RSS measurements.

## 5. Runtime selection

### 5.1 Baseline runtime

Use a source-built llama.cpp or a released binary built from the same commit.
Record:

- commit SHA;
- compiler and flags;
- CPU microarchitecture;
- CPU feature flags;
- BLAS backend;
- thread count;
- batch size;
- context size;
- quantization;
- KV cache type;
- flash-attention setting;
- mmap setting;
- model SHA-256.

Rationale: llama.cpp is MIT licensed, supports CPU-focused GGML kernels,
exposes measurable server/CLI inference, and can generate GGUF artifacts for
local quantization experiments. The llama.cpp repository and build documentation
are authoritative sources for supported formats and flags:

- <https://github.com/ggml-org/llama.cpp>
- <https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md>

### 5.2 Candidate-specific runtime requirements

**Qwen3-30B-A3B**

The model card reports 30.5B total parameters, 3.3B activated, 128 experts,
8 active experts, and support for llama.cpp. It is the 16 GiB intelligence
baseline and a useful 32 GiB comparison baseline.

- Source: <https://huggingface.co/Qwen/Qwen3-30B-A3B>

**Qwen3-Next-80B-A3B-Instruct**

The model card reports 80B total parameters, 3B activated, 512 experts, 10
active experts, hybrid Gated DeltaNet/Gated Attention, and native MTP training.
The MTP architecture is promising but MTP support depends on the runtime.

- Source:
  <https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct>

**Ling-mini-2.0**

The model card reports 16.26B total parameters and 1.43B activated. It is the
primary 16 GiB and 32 GiB speed candidate. Native runtimes may require custom
model support or patches.

- Source: <https://huggingface.co/inclusionAI/Ling-mini-2.0>

## 6. 8 GiB profile

The 8 GiB target is an emergency-fit profile for the machine as currently
observed. It is not a 32 GB-MoE profile with compression. The first objective
is to obtain a useful, stable local model without swap thrashing or process
OOM kills.

### 6.1 Intelligence winner: Ling-mini-2.0

Ling-mini-2.0 is the strongest proposed 8 GiB intelligence candidate because
the published 16.26B/1.43B model is open, highly sparse, and smaller than
GPT-OSS-20B while retaining 1.43B active parameters. It claims strong
sub-10B-class reasoning and 7-8B dense-equivalent performance.

Start with:

- IQ2 or IQ3 GGUF if a compatible trusted conversion is available;
- 512 to 2,048-token context;
- 2 to 4 CPU threads;
- mmap enabled;
- low batch size;
- no GPU offload unless Linux memory and integrated-GPU limits are measured.

Acceptance criteria:

- resident and peak RSS remain below 7 GiB;
- at least 1 GiB remains available for the OS and editor;
- no swap thrashing;
- fixed code, math, instruction, and tool-call tests pass;
- no quality claim is made until a private reference test set is completed.

### 6.2 Speed winner: Ling-mini-2.0

Ling and the other 16B/2-3B-active candidates share similar total-weight
memory. Ling is favored for speed because its 1.43B activation is lower than
Moonlight's 3B and DeepSeek-V2-Lite's 2.4B. This is a prediction from parameter
activation, not a measured laptop result.

Test the following variants in a fixed benchmark:

- IQ2_XS/IQ2_M if available;
- IQ3_XXS/IQ3_S if available;
- 512/2,048/4,096 context;
- native MTP if supported;
- draft/speculative decode if an accepted tiny draft is available.

Reject any variant that is faster only because it omits tool-call formatting or
reduces answer quality.

### 6.3 Candidate deferrals

**Qwen3-30B-A3B:** it is not the first 8 GiB practical-fit trial. A direct
trial is allowed if the exact Linux memory gate and GGUF manifest demonstrate
fit; record full context and headroom.

**GPT-OSS-20B:** native MXFP4 is the important advantage, and the model card
states 16 GiB memory rather than 8 GiB. It is too close to the 8 GiB hard limit
without a 8 GiB swap/release RSS measurement.

**Moonlight-16B-A3B-Instruct:** a strong 16B/3B fallback. It has stronger
published English/code benchmarks than DeepSeek-V2-Lite, but Ling's lower
published activation may make it faster. Test Moonlight if Ling runtime support
fails or its quality is weaker.

**DeepSeek-V2-Lite-Chat:** retain as an MLA/KV-cache architecture comparison.
It is not preferred because it has lower published activation efficiency and
older benchmark strength than Ling or Moonlight.

### 6.4 8 GiB stop condition

Stop escalating model size or context when:

- the process is OOM-killed;
- Linux begins continuous reclaim or swap thrashing;
- the laptop stalls while opening the editor;
- temperatures or clocks are unstable;
- benchmark variance exceeds 20%;
- a smaller model passes the fixed quality suite.

## 7. 16 GiB profile

### 6.1 Intelligence winner: Qwen3-30B-A3B

Start with a compatible instruct quantization in the IQ2/IQ3/Q3 range.
Do not select an exact GGUF level until `ls`, `free`, and runtime page behavior
are measured.

Recommended search:

1. first try a well-known community IQ3 GGUF;
2. if memory is too tight, test IQ2;
3. test Q3_K_M or Q4_K_M only as quality anchors;
4. keep context initially to 2,048 tokens;
5. increase context in fixed 4,096-token steps.

Acceptance criteria:

- resident set plus runtime overhead remains below 14 GiB;
- no swap thrashing during a 10-minute run;
- no process kill;
- median decode speed is recorded;
- quality beats Ling-mini-2.0 on an identical fixed test set;
- tool-call and code-edit tasks pass or are clearly measured.

Expected downside:

- expert weights dominate memory even though activation count is low;
- lower-bit quantization may dominate quality differences;
- 128 experts may increase routing and read granularity less efficiently than
  a model tuned for sparse expert retrieval.

### 6.2 Speed winner: Ling-mini-2.0

Start with an available GGUF-compatible quantization and native 128K context
mode only if resident memory permits. Use 2,048 to 8,192 token baselines first.

Acceptance criteria:

- same memory, context, prompt, and decode test as Qwen3-30B-A3B;
- median decode speed is at least the measured baseline;
- quality is not more than a predefined threshold below the intelligence winner;
- native MTP or speculative draft is no slower after a 10-run median;
- tool calls and structured output remain valid.

Ling-mini-2.0 is more predictable as a speed candidate because only 1.43B
parameters are activated. Its published 300+ tokens/s claim is for H20 GPU
deployment, not this laptop, and must not be extrapolated.

## 8. 32 GiB profile

The 32 GiB scenario assumes a full 32 GiB RAM upgrade and a verified Pop!_OS
Linux environment.

### 7.1 Intelligence winner: Qwen3-Next-80B-A3B-Instruct

This candidate is stronger at 32 GiB than Qwen3-30B-A3B because the model card
shows meaningfully stronger knowledge and coding/agent benchmarks in many
comparisons. It is not yet a proven local-CPU winner.

Start with:

- native instruct weights;
- 3-bit or 3.5-bit GGUF/IQ quantization if exported;
- 2,048-token context;
- Gated DeltaNet-capable runtime;
- no speculative decoding until native support is benchmarked;
- no custom pruning until a reference implementation passes.

Memory and quality gates:

- resident weights and runtime stay below 26 GiB;
- use 4 to 6 GiB for OS, context, activation, and headroom;
- no swap thrashing;
- quality wins over Qwen3-30B-A3B on code, reasoning, tool use, and instruction
  following;
- no more than a documented quality loss relative to the original FP/BF16
  reference on the fixed test set.

This profile is not equivalent to loading 80B FP16. A 3-bit format would
theoretically be near 30 GiB for weights alone, leaving little room for KV and
runtime. A 2-bit or reaped custom format is only suitable if quality is
measured, not as a default recommendation.

### 7.2 Speed winner: Ling-mini-2.0

The 32 GiB profile uses the Ling 16B/1.4B-activation architecture with ample
headroom. Use a better quantization or lower-context configuration than the
16 GiB case, but do not assume more RAM makes a low-activation model slower or
faster.

Recommended search:

1. native MTP enabled;
2. native MTP disabled;
3. suffix/speculative draft enabled;
4. 2,048/8,192/32,768 context;
5. multiple thread and batch combinations.

The fastest valid result wins. It must maintain tool-call validity and quality.

## 9. Pop!_OS baseline and tuning policy

### 8.1 Stock baseline

Measure a stock baseline for controlled comparison. This is not a ban on
owner-directed tuning; log sensitive trials as separate experiments.

Start with:

- LTS kernel or the Pop!_OS HWE/kernel recommended for the laptop;
- stock scheduler;
- stock memory-compaction settings;
- stock swap policy;
- stock BIOS limits;
- stock mitigations;
- stock NUMA policy.

Run at least five warm-ups and five measured generations after reboot or idle
stabilization.

### 8.2 Safe first optimization phase

Allowed after stock baseline:

- pin the server process to four logical CPUs;
- set a process nice value rather than `SCHED_FIFO`;
- reserve and monitor swap or ZRAM;
- use transparent huge pages only as a controlled benchmark;
- set runtime threads to 2, 4, or 4 plus SMT-off variants;
- test batch size and BLAS thread count.

Stock defaults to avoid hidden changes:

- disabling CPU mitigations;
- disabling swap;
- installing undocumented MSR overlays;
- bypassing firmware or undervolt controls;
- locking thermal controls;
- changing PCIe or storage firmware without backup.

### 8.3 CPU feature gates

Build only the CPU target supported by actual Linux:

```bash
lscpu
grep -m1 -o -E 'avx512[^ ]*' /proc/cpuinfo
uname -r
```

Only build AVX-512 kernels if `/proc/cpuinfo` confirms AVX-512 support and
the runtime benchmark proves a gain. AVX-512 on a 2-core/4-thread laptop may
hit power or thermal limits; the highest-performing result may be AVX2 or
native runtime code, not a custom AVX-512 kernel.

## 10. REAP implementation plan

REAP means router-weighted expert pruning. It is not safe to apply percentage
pruning and call the result improved.

### Stage R1: Activation logging

For a fixed calibration set containing code, bash, structured tool calls, math,
and general instruction text:

1. run the unmodified model;
2. log expert routing;
3. score experts by weighted activation norm;
4. save per-layer distributions;
5. verify calibration digest.

### Stage R2: Pruning trial

Try 10%, 20%, and 30% in isolated branches. Do not begin at 50%.

Each trial must report:

- original hash;
- calibration hash;
- expert pruning map;
- exact weight/tensor sizes;
- quality delta;
- tool-call validity;
- memory delta;
- decode throughput.

### Stage R3: Quality gate

Reject a REAP candidate if:

- fixed-eval quality drops beyond a threshold;
- structured output errors increase;
- expert routing becomes unstable;
- the runtime cannot reproduce the same output hashes;
- memory or throughput gains do not justify quality loss.

At present, REAP support is model-format and runtime dependent. It should be
implemented as an offline export trial, not as a hot mutation in the inference
server.

## 11. PEER implementation plan

PEER is a separate high-risk research stage. It should not be conflated with
REAP or claimed to be supported by an existing runtime.

### Stage P1: Neuron inventory

Unroll and hash surviving neurons. Record shapes and block alignment.

### Stage P2: Product-key index

Create a two-codebook spherical-clustering prototype for a small model only.
Benchmark exact nearest-neighbor lookup before an approximation.

### Stage P3: Retrieval trial

Compare:

- exact routed MoE;
- exact singleton lookup;
- approximate singleton lookup;
- REAP plus singleton lookup.

### Stage P4: Quality and memory gate

Reject PEER if:

- quality drops unpredictably;
- lookup overhead exceeds memory savings;
- routing code is incompatible with model license or weight format;
- output is not bitwise or tolerance reproducible.

PEER does not become a safe optimization merely because it lowers theoretical
active reads. The theoretical 10x read claim in the old baseline is
disallowed until it is reproduced on the target CPU.

## 12. MTP and speculative decoding

Native MTP should be tested only if the model/runtime explicitly supports it.
Otherwise:

1. test a compatible small draft model;
2. verify draft and target tokenization;
3. measure acceptance rate;
4. verify generated output against target-only generation;
5. reject drafts that add cache or memory overhead without gain.

No generic suffix n-gram implementation is approved until it passes:

- exact-token equality;
- repeated deterministic prompt comparison;
- structured-output comparison;
- memory and latency measurement.

## 13. Benchmark protocol

Use the repository benchmark protocol and add:

- 10-run median for prefill and decode;
- P95 tail;
- resident and peak RSS;
- CPU and GPU percentages;
- package-energy if supported;
- thermal state;
- context size;
- prompt and answer SHA-256;
- exact model digest;
- exact runtime digest;
- stock and tuned configuration.

For quality, use a fixed private or permitted test set containing:

- Rust, Bash, and Python;
- repository-edit tasks;
- tool calling;
- JSON schema;
- math;
- instruction following;
- long-context retrieval;
- refusal and safety behavior.

Do not include claims of `50-100` tokens/s, KV reload time, or pruning gains
until the target machine reproduces them.

## 14. Implementation sequence

1. Add Linux hardware inventory output.
2. Install Pop!_OS 24.04 LTS or a supported long-term release.
3. Complete stock baseline.
4. Benchmark Ling-mini-2.0, Moonlight-16B-A3B-Instruct, and
   DeepSeek-V2-Lite-Chat at 8 GiB.
5. Benchmark Ling-mini-2.0 and Qwen3-30B-A3B at 16 GiB.
6. Evaluate RAM changes in the owner-selected build sequence; record exact
   hardware and Linux memory evidence for every transition.
7. Benchmark Qwen3-Next-80B-A3B-Instruct and Ling-mini-2.0 at 32 GiB.
8. Implement REAP trials with a complete unchanged reference and recorded
   calibration.
9. Implement PEER as a separate experiment; do not make REAP pass/fail a
   prerequisite for research ownership.
10. Implement CPU-kernel variants only behind feature and benchmark gates.

## 15. Decision

Approve the configuration process, but do not approve future throughput claims.
The recommended starting targets are:

- 8 GiB: Ling-mini-2.0 for both intelligence and speed.
- 16 GiB: Qwen3-30B-A3B for intelligence, Ling-mini-2.0 for speed.
- 32 GiB: Qwen3-Next-80B-A3B-Instruct for intelligence,
  Ling-mini-2.0 for speed.

The final winner is whichever passes the fixed quality suite and repeated
same-machine speed/memory benchmark.

## 16. Sources

- Moonlight-16B-A3B-Instruct model card:
  <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>
- DeepSeek-V2-Lite model card:
  <https://huggingface.co/deepseek-ai/DeepSeek-V2-Lite>
- GPT-OSS-20B model card:
  <https://huggingface.co/openai/gpt-oss-20b>
- Qwen3-30B-A3B model card:
  <https://huggingface.co/Qwen/Qwen3-30B-A3B>
- Qwen3-Next-80B-A3B-Instruct model card:
  <https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct>
- Ling-mini-2.0 model card:
  <https://huggingface.co/inclusionAI/Ling-mini-2.0>
- llama.cpp:
  <https://github.com/ggml-org/llama.cpp>
- llama.cpp build guide:
  <https://github.com/ggml-org/llama.cpp/blob/master/docs/build.md>
