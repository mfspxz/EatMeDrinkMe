# Linux installation checklist

Purpose: choose and install a Linux environment on this Lenovo laptop without
blindly reformatting Windows or losing data.

## Status legend

- `[ ]` pending
- `[x]` complete
- `[!]` blocked

## Phase 0: protect the host

- [ ] Create a complete Windows backup.
- [ ] Record Windows BitLocker recovery key in a secure location.
- [ ] Export browser credentials and critical application configuration.
- [ ] Confirm free disk space and disk health.
- [ ] Record the Linux distribution and version selected for this phase.
- [ ] Make a recovery USB.
- [ ] Confirm this laptop BIOS/UEFI supports the planned mode.

## Phase 1: inventory

Run from Windows PowerShell:

```powershell
systeminfo
Get-CimInstance Win32_ComputerSystem | Format-List Manufacturer,Model,TotalPhysicalMemory
Get-CimInstance Win32_VideoController | Format-List Name,AdapterRAM,DriverVersion
Get-PhysicalDisk | Format-Table FriendlyName,MediaType,BusType,HealthStatus,Size
Get-Disk | Format-Table Number,FriendlyName,PartitionStyle,Size
Get-Volume | Format-Table DriveLetter,FileSystem,SizeRemaining,Size
```

- [ ] Save output to `docs/hardware/inventory.md`.
- [ ] Verify RAM capacity; do not use BIOS or Windows estimates for model sizing.
- [ ] Verify NVMe model and PCIe/NVMe configuration.
- [ ] Verify Secure Boot and BitLocker state.
- [ ] Confirm virtualization support if WSL is selected.

## Phase 2: choose an environment

Options:

| Option | Use when | Risk |
| --- | --- | --- |
| WSL 2 | Fastest route to Linux tools while keeping Windows | Less direct hardware control |
| Ubuntu virtual machine | Stable test environment | VM memory/storage overhead |
| Native dual boot | Maximum disk and device control | Partitioning and boot risk |
| Native replacement | Linux-only use is approved | Removes the existing Windows setup |

- [ ] Record selected option and reason.
- [ ] For WSL: enable the feature and install Ubuntu 24.04 LTS.
- [ ] For native or dual boot: create a separate unallocated partition only
      after backup and explicit approval.
- [ ] For native or dual boot: verify the installer boots in the intended firmware mode.

## Phase 3: WSL baseline

PowerShell commands:

```powershell
wsl --install -d Ubuntu-24.04
wsl --status
wsl --version
```

After reboot:

```powershell
wsl -d Ubuntu-24.04
uname -a
lscpu
free -h
lsblk
df -h
```

- [ ] Record Linux kernel and distro versions.
- [ ] Record CPU cores and memory visible inside WSL.
- [ ] Record storage mount locations.
- [ ] Keep Windows and WSL data on the intended side of the boundary.
- [ ] Install Build Essentials and Rust through the Linux shell.

## Phase 4: Linux performance baseline

- [ ] Use stock kernel settings first.
- [ ] Record baseline `sysbench` or `stress-ng` result.
- [ ] Record cold and warm memory benchmark result.
- [ ] Record NVMe sequential and random-I/O result.
- [ ] Verify temperature and battery behavior.
- [ ] Do not apply kernel parameters until a baseline exists.

## Phase 5: reversible tuning

After stock baseline measurements (for comparison and rollback):

- [ ] Create a separate boot entry or WSL profile.
- [ ] Record the exact kernel command line before each change.
- [ ] Change one group of settings at a time.
- [ ] Keep a rollback command or recovery entry.
- [ ] Test reboot recovery after each boot change.
- [ ] Record any boot, storage, cooling, or stability regression and the exact
  rollback/recovery action. Continue only when the owner decides from evidence.

## Phase 6: minimum model runtime gate

- [ ] Verify the actual Linux memory limit.
- [ ] Install one CPU-only quantized runtime.
- [ ] Download a tiny model selected for this experiment.
- [ ] Verify SHA-256 or provider digest.
- [ ] Run a smoke prompt.
- [ ] Record tokens per second and peak memory.
- [ ] Select the next model/context/quantization directly from the measured
  evidence and owner-directed build plan.
