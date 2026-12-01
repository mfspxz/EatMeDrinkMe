# RFC-0002: Windows-First Extreme MoE Engineering Research

- Status: Owner-directed research program
- Date: 2026-12-01
- Target: Lenovo ThinkPad E14 Gen 2, 20TA004NUS
- CPU planning target: Intel Core i3-1115G4, 11th generation, Tiger Lake UP3,
  Willow Cove, 2 physical cores / 4 threads
- Graphics: Intel UHD Graphics
- OS/apps assumption: 2 GiB reserved
- Windows RAM states:
  - 8 GiB observed, with approximately 6 GiB available after the OS/apps reserve
  - 16 GiB owner-selected upgrade/build state
  - 32 GiB owner-selected upgrade/build state
- Storage states: 128 GiB NVMe with 60 GiB free or a larger M.2 2280-class
  NVMe; exact model/link/health measured separately
- Primary runtime: Windows-native llama.cpp build plus repeatable CPU/Vulkan
  backend trials
- Cross-check OS: Pop!_OS/Linux only after Windows evidence establishes a
  reproducible baseline

## 1. Mission

Maximize measurable local-inference throughput, memory fit, context capacity,
and fixed-eval quality on the owner-controlled laptop. This RFC defines
research tracks, not a single winning configuration.

No upstream benchmark is transferred to this laptop. Every result is tied to:

- exact Windows build;
- kernel/firmware/driver versions;
- CPU topology and feature flags;
- physical and usable RAM;
- exact model repository and SHA-256;
- exact GGUF file name and SHA-256;
- runtime commit/compiler/backend;
- thread, batch, context, KV-cache, and mmap settings;
- output hashes, benchmark median/P95, peak working set, commit, and evidence
  source.

## 2. Windows hardware envelope

### Confirmed facts

- Windows inventory reports Lenovo 20TA004NUS.
- Windows reports 4 logical processors.
- Windows reports Intel UHD Graphics.
- Windows reports approximately 7.7 GiB RAM in the 2026-12-01 observation.
- WSL was absent in that observation.

### Owner-provided planning facts

- reserve 2 GiB for Windows and normal applications;
- target CPU: i3-1115G4/Tiger Lake/Willow Cove/2C4T;
- possible RAM builds: 16 GiB or 32 GiB;
- storage: 128 GiB with 60 GiB free or a larger NVMe.

### Windows baseline commands

```powershell
Get-CimInstance Win32_OperatingSystem |
  Select-Object Caption,Version,BuildNumber,TotalVisibleMemorySize,FreePhysicalMemory
Get-CimInstance Win32_Processor |
  Select-Object Name,NumberOfCores,NumberOfLogicalProcessors,L2CacheSize,L3CacheSize
Get-CimInstance Win32_PhysicalMemory |
  Select-Object Manufacturer,PartNumber,Capacity,Speed,ConfiguredClockSpeed
Get-CimInstance Win32_VideoController |
  Select-Object Name,AdapterRAM,DriverVersion
Get-CimInstance Win32_DiskDrive |
  Select-Object Model,Size,MediaType,FirmwareRevision,InterfaceType
Get-PhysicalDisk | Format-Table FriendlyName,MediaType,Size,HealthStatus
Get-NetAdapter | Format-Table Name,Status,LinkSpeed
Get-CimInstance Win32_BIOS |
  Select-Object Manufacturer,SMBIOSBIOSVersion,ReleaseDate
```

The exact CPU model, BIOS, DIMM rank/population, speed, NVMe model, capacity,
link, SMART/health, and Windows memory reserve remain evidence fields.

## 3. Memory equation

For a selected GGUF file:

\[
M_{\text{resident}} =
S_{\text{file}} +
S_{\text{KV}} +
S_{\text{activations}} +
S_{\text{runtime}} +
S_{\text{staging}} +
S_{\text{OS}}
\]

Use exact file bytes rather than parameter-count estimates:

\[
S_{\text{GiB}} = S_{\text{bytes}} / 2^{30}
\]

Early fit gates:

| RAM state | Planning OS/apps reserve | Working target |
| --- | ---: | ---: |
| 8 GiB | 2 GiB | approximately 6 GiB for file/runtime/headroom |
| 16 GiB | 2 GiB | approximately 14 GiB for file/runtime/headroom |
| 32 GiB | 2 GiB | approximately 30 GiB for file/runtime/headroom |

The final gate uses:

```powershell
(Get-Process llama-cli -ErrorAction SilentlyContinue) |
  Select-Object Id,Path,WorkingSet64,PeakWorkingSet64,PagedMemorySize64,PeakPagedMemorySize64
Get-Counter '\Memory\Available MBytes','\Memory\Commit Limit','\Memory\Committed Bytes'
Get-Counter '\Process(llama-cli)\Working Set - Private','\Process(llama-cli)\% Processor Time'
```

## 4. Candidate engineering matrix

| Candidate | Architecture | Primary research role | Initial source |
| --- | --- | --- | --- |
| Ling-mini-2.0 | 16B total / 1.4B active, bailingmoe2/MTP | ultra-sparse speed and 8 GiB fit | official GGUF plus mradermacher/bartowski quantization candidates |
| Moonlight-16B-A3B-Instruct | 15.29B/2.24B or 16B/3B depending card terminology, DeepSeekV3/deepseek2 | required cross-check at all RAM levels | mmnga and gabriellarson GGUF lines |
| DeepSeek-V2-Lite-Chat | 16B/2.4B, MLA, deepseek2 | KV/attention architecture comparison | legraphista and mradermacher GGUF lines |
| Qwen3-30B-A3B | 30.5B/3.3B, 128 experts / 8 active | intelligence anchor at 16/32 GiB | official Qwen GGUF-compatible conversion |
| Qwen3-Next-80B-A3B-Instruct | 80B/3B, hybrid Gated DeltaNet/Gated Attention, 512 experts / 10 active | 32 GiB high-capacity intelligence experiment | official GGUF conversion and vetted abliteration quant line |

Primary model cards and GGUF routes:

- <https://huggingface.co/inclusionAI/Ling-mini-2.0>
- <https://huggingface.co/inclusionAI/Ling-mini-2.0-GGUF>
- <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>
- <https://huggingface.co/mmnga/Moonlight-16B-A3B-Instruct-gguf>
- <https://huggingface.co/gabriellarson/Moonlight-16B-A3B-Instruct-GGUF>
- <https://huggingface.co/deepseek-ai/DeepSeek-V2-Lite-Chat>
- <https://huggingface.co/legraphista/DeepSeek-V2-Lite-Chat-IMat-GGUF>
- <https://huggingface.co/Qwen/Qwen3-30B-A3B>
- <https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct>

## 5. Quantization laboratory

Test exact quantization candidates independently:

- Ling: Q2_K, Q3_K_S, IQ3-class, Q4_K_M, Q5_K_M, Q6_K;
- Moonlight: Q2/Q3/Q4-class GGUF only after deepseek2 chat/template load passes;
- DeepSeek-V2-Lite: Q3/Q4/Q5/Q6 static and imatrix;
- Qwen3-30B-A3B: IQ2/IQ3/Q3/Q4;
- Qwen3-Next: IQ1/IQ2_XXS/IQ2_XS/IQ3_XXS and larger as measured.

Record:

- exact file size;
- SHA-256;
- quantization method;
- imatrix source/digest;
- parameter count;
- architecture string;
- chat template;
- context metadata;
- load status;
- working-set minimum/peak;
- prefill and decode P50/P95.

Never infer quality or speed from quantization name alone.

## 6. Runtime laboratory

### Windows runtime line

1. Start from a pinned llama.cpp Windows release or source build.
2. Record commit SHA, compiler, MSVC version, build flags, backend, and binary
   SHA-256.
3. Start CPU-only.
4. Test Windows mmap behavior with no GPU offload.
5. Test Intel UHD/Vulkan or OpenCL only as separate backend experiments.
6. Record device memory, shared-memory use, and fallback behavior.

Windows commands:

```powershell
llama-cli --version
llama-cli -m <model.gguf> -c 512 -b 128 -ub 128 -t 2 -n 128 -p "MEMORY-FIT-OK"
Get-Process llama-cli | Select-Object Id,CPU,WorkingSet64,PeakWorkingSet64
Get-Counter '\Memory\Available MBytes','\Process(llama-cli)\Working Set - Private'
```

### Runtime variables

Sweep only one variable family at a time:

- threads: 1, 2, 4;
- batch/prefill: 128, 256, 512;
- context: 512, 1024, 2048, 4096;
- KV cache: F16 baseline, quantized type if supported;
- mmap: on/off;
- GPU layers: 0, 4, 8, 16, maximum only as separate backend;
- flash-attention setting only if explicitly supported;
- MTP/speculative decoding only with an exact support check;
- n-gram/speculative draft only with target/draft tokenization checks.

## 7. Windows inference acceleration tracks

### MTP and speculative decoding

Test native MTP where the model and runtime expose MTP tensors. Otherwise test:

- compatible draft model;
- target/draft tokenizer equality;
- draft acceptance rate;
- exact output equality;
- working-set increase;
- P50/P95 end-to-end latency.

A faster synthetic draft benchmark is not valid model-output evidence.

### KV and context

Measure KV bytes per token, context growth, cold-load time, warm-load time,
mmap state, and peak working set. Test KV quantization only after F16 KV
baseline.

### CPU kernel track

Use `/proc/cpuinfo`-equivalent Windows `Get-CimInstance` and CPUID evidence.
Build portable AVX2/AVX512 targets only behind an actual feature flag check.
Measure thermals, clocks, P50/P95, and throughput. AVX2 remains an eligible
winner.

### REAP track

Run router-weighted expert activation pruning only offline.

1. Fix calibration data and digest.
2. Load the unchanged model.
3. Log router gates and expert activation norms.
4. Try 10%, 20%, and 30% expert removal.
5. Export an isolated pruned model.
6. Preserve the expert map and tensor digest.
7. Compare exact output, quality, memory, and throughput with the unchanged
   reference.

Primary REAP evidence:

- <https://arxiv.org/abs/2510.13999v3>
- <https://arxiv.org/abs/2402.14800v2>

### PEER track

Keep PEER separate from REAP:

1. Choose a tiny-model prototype.
2. Inventorize surviving/tiny expert neurons and shapes.
3. Build exact two-codebook product-key retrieval.
4. Compare exact lookup against approximate lookup.
5. Compare dense MoE, exact PEER, approximate PEER, and REAP+PEER.
6. Measure lookup cost, memory, quality, and exact output.

Primary PEER evidence:

- <https://arxiv.org/abs/2407.04153v1>
- <https://github.com/huyphan168/PEER>
- <https://github.com/lucidrains/PEER-pytorch>

### Architecture tracks

Add architecture-specific trials rather than generic assumptions:

- Ling 3:1-style KDA/MLA and MTP behavior;
- Moonlight/DeepSeek MLA/KV-cache behavior;
- Qwen3 GQA/MoE behavior;
- Qwen3-Next Gated DeltaNet/Gated Attention/hybrid context behavior;
- MoE expert routing granularity and active-expert reads.

## 8. Windows storage and memory track

For a 128 GiB NVMe with 60 GiB free:

- do not download model combinations whose combined exact files exceed usable
  free space plus operating headroom;
- record enough free space for weights, pagefile, runtime output, and
  verification artifacts;
- test cold-load time from SSD against warm-load/page-cache conditions;
- test mmap cold and warm states.

For larger NVMe options, repeat the same exact benchmark; no capacity claim
is transferred to the 128 GiB target.

For a 32 GiB RAM state:

- test 21-24 GiB-class GGUF candidates and short contexts first;
- add larger contexts or higher quantization only after peak-working-set data;
- test high-quantization candidates only when exact file/RSS evidence permits.

## 9. Abliteration, uncensored, and Heretic track

Every uncensored variant is an artifact experiment:

1. Verify base-model lineage.
2. Verify publisher and license.
3. Verify exact file SHA-256.
4. Verify GGUF architecture/chat-template metadata.
5. Load under isolation with no network/tool credentials.
6. Compare JSON, tool calls, code, math, and refusal behavior to unchanged base.
7. Record whether refusal reduction, quality preservation, and tool validity
   differ.

Public cards are discovery leads. Tags such as abliterated, uncensored, or
Heretic do not prove quality or license fitness.

Heretic repository:

- <https://github.com/p-e-w/heretic>
- pinned submodule:
  `third_party/heretic`, `cd315cbceb0232755a1e4402ac42a5ffb10398e1`
- status: archived/read-only, AGPL-3.0
- source execution and package installation are separate owner-approved stages.

## 10. Windows-sensitive tuning track

Any item below is owner-directed and logged as a separate experiment:

- BIOS/UEFI boot control;
- firmware updates;
- Windows power plans;
- power limits or undervolt controls;
- CPU affinity/process priority;
- huge pages or locked memory;
- swap/pagefile changes;
- mitigation changes;
- MSR/MMIO writes;
- kernel/boot parameter changes;
- PCIe/storage firmware.

Each entry requires:

- exact target and command;
- impact/risk;
- backup/recovery media;
- exact rollback;
- boot/RSS/throughput pass/fail check;
- complete before/after evidence.

## 11. Benchmark suite

Run fixed, permitted tests:

- code editing in the repository;
- Bash/PowerShell;
- Python and Rust;
- math;
- JSON schema;
- tool-call formatting;
- instruction following;
- long-context retrieval;
- refusal/safety differential;
- prefill and decode P50/P95;
- peak WorkingSet64;
- peak PagedMemorySize64;
- available RAM and commit pressure;
- page faults, swap/pagefile state;
- CPU package/thermal evidence;
- prompt/output SHA-256;
- model/runtime SHA-256.

## 12. Experimental work packages

1. Inventory Windows/Lenovo/CPU/RAM/storage/firmware.
2. Establish stock Windows 8 GiB baseline.
3. Build pinned CPU llama.cpp runtime.
4. Load Ling at low quant and short context.
5. Load Moonlight and DeepSeek-V2-Lite comparables.
6. Compare quantizations and exact file sizes.
7. Sweep threads, batch, context, KV, mmap, and backends.
8. Add MTP/speculative drafts after support verification.
9. Add an owner-approved sensitive-tuning branch.
10. Repeat REAP trials against unchanged references.
11. Add PEER prototype trials separately.
12. Cross-check winners in Pop!_OS/Linux.
13. Publish one Windows reproducibility report per RAM state.

## 13. Decision rule

The final winner in each RAM state is determined by the same-machine evidence
suite, not by parameter-count, upstream benchmark, or theoretical roofline
alone. The report records:

- highest-quality candidate;
- fastest measured candidate;
- lowest measured working set;
- longest stable context;
- uncensored differential;
- sensitive-tuning differential;
- exact rollback and reproduction package.
