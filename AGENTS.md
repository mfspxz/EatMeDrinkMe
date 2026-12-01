# Agent instructions

## Mission

Work in EatMeDrinkMe in two explicit modes:

1. **Linux instruction mode:** produce safe, reversible setup checklists.
2. **MoE experiment mode:** implement measurable, reproducible local inference
   experiments.

Never mix measured facts with estimates. Clearly label each source.

## Non-negotiable safety

- Do not run firmware updates, disk formatting, partition changes, MSR writes,
  kernel boot parameter changes, CPU frequency changes, or package removal
  unless the user explicitly approved that specific operation.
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
