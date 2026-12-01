# 16 GiB Pop!_OS MoE Cookbook

> **Status:** candidate guide. Intelligence and speed rankings require
> same-machine, repeated measurements.

## Candidate matrix

| Objective | Candidate | Primary facts | Upstream uncensored lead |
| --- | --- | --- | --- |
| Intelligence | Qwen3-30B-A3B | 30.5B total / 3.3B active; 128 experts / 8 active; 32K native | mlabonne variant is WIP and explicitly not recommended |
| Speed | Ling-mini-2.0 | 16B total / 1.4B active; MTP and 128K context claimed upstream | GGUF mradermacher lead |
| Cross-check | Moonlight-16B-A3B-Instruct | 15.29B/2.24B / 16B/3B variants; required in all profiles | Safetensors lead only; GGUF not yet sourced |

Primary cards:

- <https://huggingface.co/Qwen/Qwen3-30B-A3B>
- <https://huggingface.co/inclusionAI/Ling-mini-2.0>
- <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>
- <https://huggingface.co/mlabonne/Qwen3-30B-A3B-abliterated>

## Exact quantization/context/runtime plan

Start with stock llama.cpp CPU:

- Qwen3-30B-A3B: exact GGUF `Q3_K_M` or verified `IQ3_XXS`, 2,048 context,
  mmap on, 4 threads only after 2-thread baseline.
- Ling-mini-2.0: exact compatible GGUF `Q4_K_M` (10.0 GB advertised for the
  abliteration repo) or `Q3_K_S` if measurement fails; 2,048 context.
- Moonlight: no exact quant name until llama.cpp support and GGUF file bytes
  are verified. First compatible 512/2,048 trial only.
- KV cache: use runtime default first; only test a smaller cache type after
  baseline. Record cache overhead.
- MTP/speculative decode: disabled by default.

Memory formula:

`estimated resident GiB = file_bytes/2^30 + KV_cache + activations + runtime + 1.0 GiB`

The candidate should meet `resident + 1.5 GiB OS/headroom <= 16 GiB`.

Before loading any pre-uncensored or Heretic-derived GGUF, pass the
[mandatory GGUF vetting gate](../vendors/uncensored-model-matrix.md#mandatory-gguf-vetting-gate).
No public tag or download count removes the provenance, license, load, and
unchanged-base quality requirements.

## Pop!_OS baseline

Use the official requirements as context only:
<https://system76.com/support/install-pop/>

Run the following stock inventory commands:

```bash
cat /etc/os-release
uname -r
lscpu
free -h
df -h /
sudo dmidecode --type memory
grep -E 'avx|avx2|sse4|fma' /proc/cpuinfo | head -n 3
```

No firmware, disk, kernel, MSR, mitigation, swap, or power changes are
included in the stock baseline. Add them only as separately approved
owner-directed experiments with exact commands and rollback checks.

## Benchmarks

```bash
/usr/bin/time -v llama-cli -m <exact-model.gguf> -c 2048 -b 128 -ub 128 \
  -t 2 -n 256 -p '<fixed benchmark prompt>'

ps -o pid,rss,vsz,stat,comm -C llama-cli
free -h
```

Collect median/P95 for 5 runs, peak RSS, model SHA-256, runtime commit,
thread count, context, KV, prompt/output SHA-256, CPU flags, and OS/kernel.

## Acceptance and stop gates

Intelligence wins only if it passes a fixed quality suite and has stable memory.
The suite must include code editing, Rust, Bash, Python, math, tool calls,
structured JSON, instruction following, and refusal/safety behavior.

Stop if:

- resident set plus OS headroom exceeds 16 GiB;
- swap thrashing or OOM occurs;
- benchmark variance exceeds 20%;
- architecture or chat template mismatches;
- WIP Qwen variant is used as a quality claim.

## Safe tuning progression

1. Stock baseline at 2 threads.
2. Test 4 threads.
3. Test SMT-off only if safely available in OS, without BIOS/firmware changes.
4. Increase context from 512 to 2,048 to 4,096 in separate trials.
5. Test KV quantization only after F16 KV baseline.
6. Test MTP/speculative only with runtime support and exact token-equality test.

## Undo/rollback

- Stop the process and restore runtime flags.
- Delete only explicitly downloaded cache/model files.
- Reboot and verify stock process state.
- No OS or firmware undo step is needed because no destructive action is taken.
