# 32 GiB Pop!_OS MoE Cookbook

> **Status:** proposed high-RAM profile. The 32 GiB hardware upgrade and runtime
> compatibility are not confirmed until Linux inventory passes.

## Candidate matrix

| Objective | Candidate | Primary source facts | Public uncensored lead |
| --- | --- | --- | --- |
| Intelligence | Qwen3-Next-80B-A3B-Instruct | 80B total / 3B active; 512 experts / 10 active; hybrid Gated DeltaNet/Gated Attention; MTP upstream | i1-GGUF variant exists, IQ2_XXS 21.1 GB; IQ2_XS 23.5 GB; IQ3_XXS 30.9 GB |
| Speed | Ling-mini-2.0 | 16B/1.4B active; upstream 300+ t/s is H20-only | 10.0 GB Q4_K_M advertised for abliteration GGUF |
| Cross-check | Moonlight-16B-A3B-Instruct | 15.29B/2.24B in card context or 16B/3B instruct | Safetensors lead with 36 downloads and trust_remote_code; no GGUF size sourced |

Primary cards:

- <https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct>
- <https://huggingface.co/inclusionAI/Ling-mini-2.0>
- <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>
- <https://huggingface.co/mradermacher/Huihui-Qwen3-Next-80B-A3B-Instruct-abliterated-i1-GGUF>

## Exact fit and quantization plan

This profile is not equivalent to 80B x 3-bit. Whole GGUF file size is the RAM
gate; active-parameter math is not a resident-memory substitute.

- Qwen3-Next:
  - first research trial: i1-IQ2_XXS, 21.1 GB advertised;
  - memory fallback: i1-IQ2_XS, 23.5 GB advertised;
  - after the first 32 GiB memory/quality run proves the model loads:
    i1-IQ3_XXS, 30.9 GB advertised.
  - i1-IQ3_XXS and larger files are not assumed to fit; short 512/2,048 context
    and RSS/mmap behavior decide.
  - 48.5 GB Q4_K_M advertised is too large for a standard 32 GiB profile.
- Ling: start `Q4_K_M` 10.0 GB or `Q3_K_S` 7.3 GB for a 16B/1.4B-active
  speed comparison.
- Moonlight: compatible GGUF only. Verify exact file size and runtime support
  before choosing context/threads.
- Qwen3-Next MTP: disabled until native llama.cpp support is verified.

`resident GiB <= 28 GiB` for first fit, retaining at least 4 GiB for OS,
context, runtime, and desktop. A successful file mmap is not proof of resident
working set; measure peak RSS.

Before loading any pre-uncensored or Heretic-derived GGUF, pass the
[mandatory GGUF vetting gate](../vendors/uncensored-model-matrix.md#mandatory-gguf-vetting-gate).
This includes SHA-256, base-model lineage, architecture/chat-template checks,
isolated loading, unchanged-base output comparison, and license review.

## Pop!_OS upgrade gate

- Official Pop!_OS requirements:
  <https://system76.com/support/install-pop/>
- Confirm real 32 GiB Linux memory and actual DIMM configuration/limits.
- Verify CPU/feature flags and storage.
- **Lenovo PSREF fact:** the E14 Gen 2 Intel platform is listed for one DDR4
  SO-DIMM slot, DDR4-3200, and up to 32 GB, with 2242/2280 M.2 slots. This
  is platform guidance, not a guarantee for every third-party 32 GB module.
- Confirm the exact installed/upgrade module and Lenovo support before purchase;
  rank, voltage, firmware, and factory-SKU compatibility remain model-specific.

Firmware, overclock/power, MSR, and mitigation changes are not stock-baseline
steps. They may be tested only as separately approved, logged experiments.

## Measurement and runtime plan

```bash
uname -a
cat /etc/os-release
lscpu
free -h
sudo dmidecode --type memory
df -h /

/usr/bin/time -v llama-cli -m <exact.gguf> -c 2048 -b 128 -ub 128 \
  -t 4 -n 256 -p '<fixed benchmark prompt>'

ps -o pid,rss,vsz,stat,comm -C llama-cli
free -h
```

Record exact GGUF SHA-256, runtime commit/compiler, CPU flags, threads,
context, KV cache type, mmap/offload, warm-ups, 5-run median/P95, peak RSS,
and fixed quality suite.

## Acceptance and stop gates

Qwen3-Next is an intelligence candidate only after:

- it loads under the exact runtime;
- resident/peak memory is below 28 GiB;
- fixed quality is measured against Qwen3-30B-A3B and Ling;
- MTP and chat/tool-call behavior are separately verified;
- no swap thrashing or desktop instability.

Ling is a speed candidate only after its quality loss is measured against the
fixed suite. Moonlight is a required cross-check, not an assumed winner.

Stop if:

- RSS is above 28 GiB;
- 32 GiB upgrade is unconfirmed or DDR4 spec is unknown;
- no compatible GGUF/runtime exists;
- tool-call or output format is invalid;
- the uncensored variant has no reproducible quality evidence.

## Safe tuning progression

1. Stock baseline.
2. IQ2_XXS or compatible 21 GiB-class file.
3. IQ2_XS 23.5 GiB.
4. IQ3_XXS 30.9 GiB with 512 context if memory evidence permits.
5. Test thread 2/4 variants and batch 128/256.
6. Test MTP only after native support and exact-token equality.
7. REAP/PEER are research-only offline trials; no runtime or throughput claim.

## Undo/rollback

- Stop the server and restore stock runtime args.
- Remove only explicit cache/output files.
- Reboot; verify `free -h`, `systemctl --failed`, and model process absence.
- No firmware, power, MSR, disk, swap, mitigation, or kernel change is made.
