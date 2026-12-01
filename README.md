# EatMeDrinkMe

EatMeDrinkMe is a private, hardware-aware lab for:

1. installing and validating Linux on a Lenovo ThinkPad E14 Gen 2; and
2. building and benchmarking specially tuned mixture-of-experts (MoE) inference.

This repository separates **instructions** from **experiments**. A checklist
must record measured facts. An experiment must include acceptance criteria,
inputs, outputs, and rollback steps.

## Start here

- [Documentation index](docs/INDEX.md)
- [Linux installation checklist](docs/checklists/linux-install.md)
- [Hardware inventory](docs/hardware/inventory.md)
- [Baseline hardware gate](docs/hardware/baseline-gate.md)
- [REAP and PEER architecture](docs/architecture/reap-peer.md)
- [Benchmark protocol](docs/experiments/benchmark-protocol.md)
- [RFC-0001: 16 GiB and 32 GiB MoE targets](docs/rfc/RFC-0001-moe-local-inference.md)
- [Agent instructions](AGENTS.md)

## Hardware profile

| Item | Known fact | Repository impact |
| --- | --- | --- |
| Laptop | Lenovo 20TA004NUS | Target hardware profile |
| CPU | Intel Core i3-1115G4 reported by the baseline | 2 cores / 4 threads; verify actual Linux view |
| RAM | 8 GB visible in the current Windows environment | Do not load large target models |
| Graphics | Intel UHD Graphics; ~2 GB adapter memory reported | CPU-first baseline |
| Linux | WSL is not currently installed | Native Linux or WSL setup is a separate phase |
| Storage | Multiple-NVMe assumptions remain unverified | Add SMART and PCIe measurements |

The baseline document is a design target, not a verified hardware profile.
The 32 GB and NVMe values must be confirmed before estimating model size.

## Workspace

```text
EatMeDrinkMe/
├── docs/
│   ├── architecture/       REAP, PEER, and inference design
│   ├── checklists/         repeatable setup and cleanup procedures
│   ├── experiments/        benchmarks and recorded findings
│   └── hardware/           machine-specific facts and gates
├── profiles/
│   ├── linux/              distro and kernel configuration
│   └── models/             model manifests and pruning profiles
├── tools/                  Rust workspace for measurements and harness work
└── scripts/                non-destructive setup and verification commands
```

## Safety rules

- Do not change firmware, power limits, kernel parameters, or thermal settings
  until the relevant checklist step is complete and a rollback is written.
- Do not replace or format disks without explicit confirmation and a backup.
- Do not disable swap or swap off on a 32 GB target system without
  documenting why and measuring memory pressure.
- Do not treat a theoretical throughput estimate as a benchmark result.
- Keep model and calibration data out of Git unless distribution is licensed.
- Private means access-controlled; it does not make model weights, credentials,
  or downloaded data automatically safe.

## Working rules

- Use `docs/hardware/inventory.md` for observed facts.
- Put proposed values in `docs/architecture/` or profiles, not in checklist text
  as though they were measured.
- Run `cargo test --workspace` after Rust changes.
- Record benchmark output under `docs/experiments/results/` with a machine ID
  and software versions.
