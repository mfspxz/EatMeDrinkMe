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

- Firmware updates, disk operations, MSR writes, kernel boot parameters,
  CPU frequency changes, mitigation changes, swap changes, and package removal
  require explicit approval of the exact operation; the user is the final judge.
- Do not describe these operations as universally prohibited. Flag each as a
  risk with impact, reversibility, rollback, failure mode, and required backups.
- A stock baseline and reversible instructions remain defaults; sensitive
  operations are separate, documented decisions, never hidden defaults.

- Preserve rollback commands and expected checks in the documentation.
- Use no destructive script defaults. Installation scripts require confirmation
  before changes.
- Do not fetch or distribute uncensored, proprietary, or licensed model weights
  unless the user explicitly directs that source and it is permitted.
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
