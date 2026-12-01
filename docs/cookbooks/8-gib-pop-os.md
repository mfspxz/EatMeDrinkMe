# 8 GiB Pop!_OS MoE Cookbook

> **Status:** actionable triage guide. No candidate is claimed to be fastest or
> to fit until Linux RSS and file-size measurements pass.

## Labels

- **Confirmed fact:** primary source or direct local observation.
- **Upstream claim:** model/runtime/vendor statement.
- **Estimate:** arithmetic under stated assumptions.
- **Hypothesis:** proposed behavior not yet measured.

## Hardware gate

- **Confirmed fact:** Windows observed Lenovo 20TA004NUS, 8,273,383,424 bytes
  (~7.7 GiB), 4 logical processors, Intel UHD; WSL absent. This is dated
  2026-12-01 and is in [inventory](../hardware/inventory.md).
- **Owner planning assumption:** reserve 2 GiB for OS/apps; model-plus-runtime
  working set should remain below approximately 6 GiB until measured headroom
  changes that estimate.
- Stop if Linux reports less usable RAM, swap thrashing starts, or the runtime
  is OOM-killed.

## Candidate matrix

| Candidate | Primary source facts | 8 GiB role | Public uncensored lead |
| --- | --- | --- | --- |
| Ling-mini-2.0 | 16B total / 1.4B active; 128K YaRN claim; MTP mentioned by upstream card | Hypothesis: smallest-activation quality/speed comparison | mradermacher GGUF listed 6.2 GB Q2_K |
| Moonlight-16B-A3B-Instruct | 15.29B/2.24B in its card context; 16B/3B instruct; DeepSeek-V3 architecture | Required candidate in every profile | Safetensors abliteration lead exists; no GGUF size yet sourced |
| DeepSeek-V2-Lite-Chat | 15.29B/2.24B card-level claim | Compatibility and KV/attention reference | Exact-name public result not found on one 2026-12-01 search; broaden before claim |

Moonlight exact upstream card: <https://huggingface.co/moonshotai/Moonlight-16B-A3B-Instruct>

Ling upstream card: <https://huggingface.co/inclusionAI/Ling-mini-2.0>

Ling uncensored GGUF:
<https://huggingface.co/mradermacher/Huihui-Ling-mini-2.0-abliterated-GGUF>

Moonlight uncensored lead:
<https://huggingface.co/rawcell/Moonlight-16B-A3B-Instruct-abliterated>

## Exact quantization/context/runtime plan

Start with a compatible current llama.cpp commit, and verify it from source:

1. Ling uncensored lead: `Huihui-Ling-mini-2.0-abliterated.Q2_K.gguf`
   (advertised 6.2 GB). This is a file-size triage, not resident-RAM proof.
2. Ling native fallback: `Q3_K_S` only if the runtime supports `bailingmoe2`
   and Q2 passes; advertised 7.3 GB file.
3. Moonlight: no GGUF quant is approved until an exact file/architecture check
   proves llama.cpp supports this DeepSeek-V3 variant. Use 512 or 2,048 context
   only after loading succeeds.
4. Runtime: CPU-only llama.cpp or llama-server, `mmap=on`, 2 threads first,
   `-c 512`, `-b 128`, `-ub 128`, no offload, no MTP. MTP is disabled because
   support is candidate/runtime dependent and is not assumed.

The 6.2 GB Ling file alone is not comfortably resident in an 8 GiB desktop:
allow runtime overhead and page-cache growth. Q3/Q4 candidates are not default
for this profile.

Before loading any pre-uncensored or Heretic-derived GGUF, pass the
[mandatory GGUF vetting gate](../vendors/uncensored-model-matrix.md#mandatory-gguf-vetting-gate):
publisher/base lineage, exact SHA-256, architecture metadata, license,
isolated load, unchanged-base differential, and tool-call/safety checks.

## Pop!_OS setup

Official installer requirements: 64-bit x86, 4 GiB minimum, 8 GiB recommended,
20 GiB storage, and Secure Boot disabled:
<https://system76.com/support/install-pop/>

These are installer requirements, not model-fit guarantees.

```bash
uname -a
cat /etc/os-release
sudo dmidecode --type memory
lscpu
free -h
df -h /
grep -E 'avx|avx2|sse4|fma' /proc/cpuinfo | head -n 3
command -v llama-cli || command -v llama-server
git -C third_party/llama.cpp rev-parse HEAD 2>/dev/null || true
```

Do not alter disks, firmware, Secure Boot policy, swap, kernel parameters,
mitigations, CPU power, or MSRs during the stock comparison unless the owner
has approved the exact operation. Sensitive operations belong in a separate,
explicit experiment entry with the exact command and rollback.

## Measurement commands

```bash
/usr/bin/time -v llama-cli -m <verified.gguf> -c 512 -b 128 -ub 128 \
  -t 2 -n 128 -p 'Return exactly: MEMORY-FIT-OK'

free -h
ps -o pid,rss,vsz,stat,comm -C llama-cli
```

Repeat 5 measured generations after 1 warm-up. Save `free`, `/proc/meminfo`,
RSS, prompt, generated output, runtime commit, model SHA-256, and median/P95.

## Acceptance and stop gates

Accept a run only if:

- RSS + peak runtime/OS headroom is below 6 GiB under a 512-token context,
  assuming 2 GiB for OS/apps;
- no OOM kill or sustained swap reclaim;
- fixed code, math, tool-call, and instruction prompts pass;
- the run repeats with less than 20% median variance;
- the exact GGUF architecture and runtime support are verified.

Stop and downgrade context/quant or abandon the candidate if:

- resident set exceeds 6 GiB;
- Linux pressure/stall or editor instability appears;
- quality, JSON, or tool-call validity fails;
- no runtime support exists for the model architecture.

## Safe progression

1. Stock reboot baseline.
2. Try 2 threads, 512 context.
3. Add 1,024 context when RSS/tail measurements justify the trial.
4. Add 2,048 context as a separate measured trial.
5. Test MTP/speculative decode only after native support is proven; any
   unsupported attempt is recorded as a negative compatibility result.
6. Test 4 threads and the owner-selected tuning variants after the 2-thread
   stock baseline; record every power/frequency/firmware change explicitly.

## Undo/rollback

- Stop server/model process.
- Remove only downloaded model files you explicitly created.
- Restore runtime config to stock.
- Reboot and verify `free -h`/`systemctl --failed`.
- No firmware, partition, swap, kernel, or MSR rollback should be needed
  because none is changed in this cookbook.
