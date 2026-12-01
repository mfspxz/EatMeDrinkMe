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
- Owner-confirmed CPU target: 11th-generation Intel Core i3-1115G4, Tiger Lake
  UP3, Willow Cove, 2 cores/4 threads. The Lenovo PSREF corroborates this model
  and Intel UHD pairing for the ThinkPad E14 Gen 2 platform.
- Owner planning assumption: OS plus normal apps reserve 2 GiB; the first 8 GiB
  triage roofline leaves approximately 6 GiB before measured runtime/headroom.
- Owner-provided RAM possibilities: 16 GiB or 32 GiB upgrades/build paths;
  exact modules/population/frequency remain to be measured.
- Owner-provided storage possibility: 128 GB NVMe with 60 GB free or a larger
  third-generation-class NVMe; exact model/link/health remain unverified.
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

1. Linux live inventory is still needed for exact CPU stepping, usable RAM,
   AVX flags, firmware, kernel, NVMe model/link, and SMART state.
2. Exact DIMM/module/rank/population and actual DDR4 frequency remain gated.
3. Exact Pop!_OS release/kernel and storage benchmark remain to be measured.
4. No downloaded model, runtime load test, peak RSS, or same-laptop throughput.
5. No exact REAP/PEER candidate conversion benchmark on this CPU/RAM platform.
6. Public uncensored variants remain candidate artifacts requiring provenance,
   SHA-256, license, isolated load, and base-versus-modified quality checks;
   this vetting is a process, not a research gap.

## Comparable Moonlight and sparse-MoE artifacts

Confirmed public GGUF routes for direct comparability:

- `mmnga/Moonlight-16B-A3B-Instruct-gguf`: base_model lineage to the instruct
  model, `deepseek2` architecture, MIT license, imatrix; card warns it removed
  a custom chat template and is suitable only for trial use.
- `gabriellarson/Moonlight-16B-A3B-Instruct-GGUF`: base_model lineage and
  GGUF conversion; use exact file SHA and chat-template metadata, not the card
  only.
- `inclusionAI/Ling-mini-2.0-GGUF`: official base organization, 16B architecture,
  MIT license, and a separate bailingmoe2 implementation. This is the strongest
  Ling comparable for 8/16/32 GiB experiments.
- `legraphista/DeepSeek-V2-Lite-Chat-IMat-GGUF` and
  `mradermacher/DeepSeek-V2-Lite-Chat-GGUF`: public comparable 16B-class
  DeepSeek-V2 Lite routes for same-CPU/MoE comparison.

These are upstream discovery leads, not proof of fit or speed. Every exact file
needs SHA-256, architecture/load verification, chat-template test, RSS/peak,
and fixed quality/throughput measurement on the target laptop.
