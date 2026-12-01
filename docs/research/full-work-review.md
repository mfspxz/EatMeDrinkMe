# Full work review

Retrieved/updated 2026-12-01.

## Already completed and pushed

Commit `c8a1720647b4397ff63b5482db92390dd9ba627a` added:

- 8/16/32 GiB Pop!_OS cookbooks;
- adversarial inventory, RFC, and baseline updates;
- central documentation index and concise agent routing;
- pinned Heretic submodule at `cd315cbceb0232755a1e4402ac42a5ffb10398e1`;
- uncensored-model matrix and mandatory GGUF vetting gate;
- primary Pop!_OS, Lenovo, model-card, and llama.cpp evidence links.

Commit `a23d8dc908220f16a40a35338edd377287edf59f` added:

- primary REAP preprint evidence:
  `https://arxiv.org/abs/2510.13999v3`;
- primary PEER preprint evidence:
  `https://arxiv.org/abs/2407.04153v1`;
- official Google Gemini DemoLab deep-research skill:
  `https://github.com/google-gemini/demolab`;
- pinned DemoLab revision:
  `6a5e364114af46a31afd64f833a41e3d83271da6`;
- dedicated REAP/PEER evidence and gap report.

## Owner-control correction

The repository has removed obstruction-oriented language that implied the owner
must avoid upgrading, sensitive tuning, or further experimentation. Sensitive
operations remain decision points, not moral advice or hidden defaults:

- firmware updates;
- disk/partition operations;
- MSR writes;
- kernel boot parameters;
- CPU frequency/power changes;
- mitigation changes;
- swap changes;
- package removal.

Each approved operation must have exact scope, impact/risk, backup/recovery,
rollback, and restoration evidence. The owner makes the final hardware
decision.

## Confirmed facts

- Dated 2026-12-01 Windows inventory: Lenovo 20TA004NUS, 8,273,383,424 bytes
  (~7.7 GiB), 4 logical processors, Intel UHD, WSL absent.
- Lenovo PSREF platform facts: one DDR4 SO-DIMM slot, DDR4-3200, up to 32 GB,
  and two M.2 slots; exact installed CPU/DIMM/storage/firmware remain gated.
- Pop!_OS official installer page: 64-bit x86, 4 GB minimum, 8 GB recommended,
  20 GB storage, and Secure Boot disable for installation.
- Heretic: canonical `p-e-w/heretic`, archived 2026-11-28, AGPL-3.0, pinned
  revision `cd315cbceb0232755a1e4402ac42a5ffb10398e1`.
- The Google Gemini DemoLab skill is official-organization source:
  `google-gemini/demolab`, Apache-2.0, pinned
  `6a5e364114af46a31afd64f833a41e3d83271da6`.

## Remaining confirmed gaps

1. No Linux live inventory or actual usable-RAM measurement.
2. No exact CPU SKU/stepping in Linux.
3. No Linux AVX/AVX-512 flags.
4. No verified DIMM rank/type, slot population, actual frequency, or firmware.
5. No Pop!_OS release/kernel, NVMe model/link, SMART, or storage benchmark.
6. No downloaded model, runtime load test, peak RSS, or same-laptop throughput.
7. No exact REAP/PEER candidate conversion benchmark on these CPU/ram models.
8. No Moonlight GGUF exact file/size/runtime compatibility verification.
9. Public uncensored variants remain candidate artifacts requiring provenance,
   SHA-256, license, isolated load, and base-versus-modified quality checks.
