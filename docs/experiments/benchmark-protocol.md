# Benchmark protocol

## Required metadata

```text
machine_id:
operating_system:
kernel:
cpu:
ram_gib:
storage:
runtime:
model_source:
model_digest:
quantization:
offload:
context_tokens:
warmup_runs:
measurement_runs:
```

## Procedure

1. Reboot or stop conflicting workloads.
2. Wait for a stable thermal baseline.
3. Run one warm-up generation.
4. Run at least five measured generations.
5. Record peak RAM and RSS.
6. Record prompt prefill and decode throughput separately.
7. Record output quality on a fixed test set.
8. Run a verification prompt and compare to a reference where applicable.

## Required results

- median and tail decode throughput;
- peak memory;
- prompt loading time;
- context growth behavior;
- thermal or power throttling signal;
- failure mode;
- exact command and environment.

Never publish one-run or theoretical throughput as a measured result.
