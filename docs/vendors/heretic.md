# Heretic upstream provenance and safety

## Canonical identity

- **Canonical repository:** <https://github.com/p-e-w/heretic>
- **Submodule path:** `third_party/heretic`
- **Pinned revision:** `cd315cbceb0232755a1e4402ac42a5ffb10398e1`
- **Pinned commit subject:** `Update README.md (#602)`
- **Commit date:** 2026-11-28
- **License:** GNU Affero General Public License v3.0 (AGPL-3.0)
- **Status:** **archived/read-only by the owner**
- **Archive date:** 2026-11-28
- **API retrieval:** 2026-12-01
- **Git remote:** `https://github.com/p-e-w/heretic.git`

The GitHub API identified `p-e-w/heretic` as public, canonical, fork=false,
archived=true, and licensed AGPL-3.0. The archived README states:
"THIS REPOSITORY HAS BEEN ARCHIVED." It is not treated as maintained or
supported software in this repository.

## What Heretic is

Heretic is a Python/PyTorch project for behavior modification of transformer
models. It uses Optuna-based optimization and modifiers to steer model
behavior. It supports some dense and MoE architectures and on-the-fly 4-bit
bitsandbytes quantization as claimed by upstream documentation. Those claims
are upstream evidence, not success guarantees for this laptop.

Heretic can remove/suppress refusal behavior, slop, humor, sycophancy,
emotional alignment, or response length. It does not prove that a modified
model remains safe, accurate, capable, or policy-compliant.

## Limitations

- Archived: no current upstream fixes or maintenance.
- Hardware: README usage states Python 3.10+, PyTorch 2.6+, and usage examples
  are shown for GPU-like environments. CPU-only and 8/16/32 GiB compatibility
  is not established.
- MoE/hybrid compatibility: README says "supports most dense models" and several
  MoE/hybrid architectures, but candidate-specific support is not guaranteed.
- Quantization: 4-bit bitsandbytes reduces VRAM but can cost accuracy.
- Quality: refusal suppression can trade off instruction, safety, reasoning,
  or calibration quality.
- License: AGPL-3.0 obligations apply to Heretic itself and derivatives where
  AGPL scope applies. Do not infer a model-card license from Heretic's license.
- Reproducibility: upstream says identical behavior may vary with hardware,
  drivers, OS, and software versions.

## Safe handling

This repository intentionally does not execute Heretic, install its Python
environment, or download model weights. It is retained only as source evidence
and for future isolated, separately approved experiments.

Do not run:

- `pip install -U heretic-llm`
- `heretic <model>`
- `heretic --reproduce`
- upload/Hugging Face commands
- package/driver installation

until a separate user-approved, isolated Linux setup defines hardware, storage,
license, and data constraints.
