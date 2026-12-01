# Hardware inventory

## Verified on 2026-12-01

| Field | Observed |
| --- | --- |
| Manufacturer | Lenovo |
| Model | 20TA004NUS |
| Windows-visible RAM | 8,273,383,424 bytes (~7.7 GiB) |
| Logical processors | 4 |
| GPU | Intel UHD Graphics |
| Adapter RAM report | ~2 GiB |
| WSL | Not installed |

These are **confirmed Windows-observed facts**, not Linux hardware facts.
The RAM value can include Windows-visible reserved/reporting differences and
does not prove the current DIMM configuration or usable Linux memory.

## Unverified

- CPU topology visible in Linux
- Exact DDR4 capacity and rank
- DDR4 operating speed
- Single or dual DIMM configuration
- NVMe models and capacities
- PCIe link widths
- BIOS/UEFI mode
- Battery health and thermal constraints
- Available ZRAM or swap
- Linux-visible usable RAM
- CPU model, topology, and feature flags
- DDR4/DIMM capacity, rank, slots, and speed
- NVMe/SSD model, capacity, link speed
- BIOS/UEFI firmware and secure-boot state
- Pop!_OS release and kernel

## Lenovo PSREF facts

The March 8, 2023 Lenovo PSREF for ThinkPad E14 Gen 2 (Intel) states:

- one DDR4 SO-DIMM slot;
- DDR4-3200;
- up to 32 GB based on tested Lenovo memory offerings;
- two M.2 slots: 2242 PCIe 3.0 x4 and 2280 PCIe 3.0 x4;
- the exact model/SKU, installed DIMM rank/type, and third-party 32 GB module
  compatibility are not proven by this document alone.

Source:
<https://psref.lenovo.com/syspool/Sys/PDF/ThinkPad/ThinkPad_E14_Gen_2_Intel/ThinkPad_E14_Gen_2_Intel_Spec.pdf>

## Owner-confirmed planning assumptions

- CPU family/architecture: Intel 11th-generation i3-1115G4, Tiger Lake UP3,
  Willow Cove cores, 2 physical cores / 4 logical processors.
- OS plus normal applications: reserve 2 GiB for the planning roofline.
- RAM possibilities supplied by the owner: 16 GiB or 32 GiB configurations;
  exact DIMM/module/rank/population and Linux-visible usable RAM remain to be
  measured. The Lenovo PSREF lists one DDR4 SO-DIMM slot, so don't state
  dual-SO-DIMM support without verifying the exact installed SKU.
- Storage possibility supplied by the owner: NVMe may be 128 GB with 60 GB
  remaining, or a larger M.2 2280/third-generation-class NVMe. Exact model,
  capacity, free space, SMART health, link width, and PCIe generation remain
  unverified until Linux inventory.

## Evidence labels

- **Confirmed fact:** directly observed or documented by a primary source.
- **Upstream claim:** stated by a vendor, model, runtime, or third party.
- **Estimate:** arithmetic or capacity model under stated assumptions.
- **Hypothesis:** proposed and untested explanation or tuning idea.

## Update process

Do not replace this file with inferred values. Append Linux and BIOS observations
with date, OS, kernel, command, and raw result.
