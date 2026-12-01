# Agent instructions

## Routing

Read this file and `docs/INDEX.md` once. Then open only the specific
hardware/RFC/cookbook/vendor/benchmark document named by the task. Do not
rediscover evidence already indexed.

The user prefers LUNA for orchestration only and Microsoft xAI2 Light for
substantive research/documentation. The platform could not select either model;
do not claim which model performed this work. Keep orchestration distinct from
research, implementation, and verification.

## Mission

Work in EatMeDrinkMe in two explicit modes:

1. **Linux instruction mode:** produce safe, reversible setup checklists.
2. **MoE experiment mode:** implement measurable, reproducible local inference
   experiments.

Never mix measured facts with estimates. Clearly label each source.

## Non-negotiable safety

- Sensitive operations belong to the owner: firmware updates, disk/partition
  operations, MSR writes, boot parameters, CPU frequency/power changes,
  mitigation changes, swap changes, and package removal require explicit
  approval of the exact command and target. Never infer approval from general
  permission or execute a sensitive operation as a hidden default.
- For every sensitive operation, document impact, risk, reversibility, exact
  rollback, required recovery/backup, and pass/fail restoration checks.
- Prefer stock baselines for comparison, but do not turn a stock baseline into
  a ban on owner-directed experimentation.
- Preserve rollback commands and expected checks in the documentation.
- Use no destructive script defaults. Installation scripts require confirmation
  before changes.
- Fetching uncensored or proprietary weights is allowed only when the user
  explicitly directs the source and its license/terms permit that use.
- Never print credentials or commit `.env`, API keys, WSL credentials, SSH
  private keys, or Hugging Face tokens.

## Hardware gates

- Use the inventory in `docs/hardware/inventory.md`.
- Stop model loading if available RAM is below a model manifest's required
  `minimum_ram_gib`.
- Treat `docs/qwen-next-reap-peer-baseline.md` as a proposed 32 GB target
  profile, not as confirmed local hardware.
- Record OS, kernel, CPU, RAM, storage, compiler, runtime, and driver versions
  for every benchmark.

## Rust rules

- Edition 2021 or newer, stable toolchain.
- No unsafe code without explicit approval and a documented invariant.
- No panic-driven control flow in command or library boundaries.
- Prefer explicit `Result<T, E>` and stable, machine-readable JSON output.
- Add unit tests for parsing and calculation logic.
- Add integration tests for file and CLI boundaries.
- Run formatting, clippy, and tests before handoff.

## Required handoff

Report:

- exact files changed;
- what was measured versus proposed;
- verification commands and results;
- any hardware or package prerequisites;
- remaining red-team, rollback, or safety steps.
