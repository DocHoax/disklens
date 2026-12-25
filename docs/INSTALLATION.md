# DiskLens Installation Guide

DiskLens can be installed either by compiling from source via Cargo or by downloading prebuilt binary releases for your operating system and architecture.

---

## Method A: Install via Cargo (Source / Git Tag)

If you have Rust and Cargo installed (stable toolchain recommended), you can install DiskLens directly from the official repository tag `v0.2.0`.

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) (edition 2024 / stable toolchain).

### Installation Command
```bash
cargo install --git https://github.com/DocHoax/disklens.git --tag v0.2.0
```

### Verifying Installation
Once installed, verify that the `disklens` binary is available in your shell:
```bash
disklens --version
disklens --help
```

### Troubleshooting Cargo Installation
1. **`command not found: disklens`**:
   Cargo installs binaries into `$CARGO_HOME/bin` (typically `~/.cargo/bin`). Ensure this directory is present in your shell's `PATH` environment variable.
   - Add to `~/.bashrc` or `~/.zshrc`:
     ```bash
     export PATH="$HOME/.cargo/bin:$PATH"
     ```
2. **Updating DiskLens**:
   To update to a newer release or reinstall, run:
   ```bash
   cargo install --git https://github.com/DocHoax/disklens.git --tag <tag-name> --force
   ```

---

## Method B: Prebuilt Binaries (Recommended for Quick Setup)

Official prebuilt binaries and SHA-256 checksums are attached to every release on the [DiskLens Releases Page](https://github.com/DocHoax/disklens/releases).

### Supported Release Targets & Assets
| Operating System | Architecture | Archive Name | Checksum File |
| :--- | :--- | :--- | :--- |
| **Linux** | x86_64 (AMD64) | `disklens-linux-amd64.tar.gz` | `disklens-linux-amd64.tar.gz.sha256` |
| **Linux** | ARM64 | `disklens-linux-arm64.tar.gz` | `disklens-linux-arm64.tar.gz.sha256` |
| **macOS** | Intel (x86_64) | `disklens-macos-intel.tar.gz` | `disklens-macos-intel.tar.gz.sha256` |
| **macOS** | Apple Silicon (M1/M2/M3/M4) | `disklens-macos-apple-silicon.tar.gz` | `disklens-macos-apple-silicon.tar.gz.sha256` |
| **Windows** | x86_64 (AMD64) | `disklens-windows-amd64.zip` | `disklens-windows-amd64.zip.sha256` |

---

### Step-by-Step Installation & Verification

#### 1. Download Archive and Checksum
Download both the archive and its corresponding `.sha256` checksum file for your platform from the [releases page](https://github.com/DocHoax/disklens/releases/tag/v0.2.0).

#### 2. Verify SHA-256 Checksum
Before extracting, verify the integrity of the downloaded archive:

- **Linux / macOS (Bash)**:
  ```bash
  sha256sum -c disklens-linux-amd64.tar.gz.sha256
  ```
  *(Expected output: `disklens-linux-amd64.tar.gz: OK`)*

- **Windows (PowerShell)**:
  ```powershell
  $expected = (Get-Content disklens-windows-amd64.zip.sha256).Split(" ")[0]
  $actual = (Get-FileHash disklens-windows-amd64.zip -Algorithm SHA256).Hash.ToLower()
  if ($expected -eq $actual) { Write-Host "Checksum MATCHES!" -ForegroundColor Green } else { Write-Error "Checksum MISMATCH!" }
  ```

#### 3. Extract the Archive
- **Linux / macOS**:
  ```bash
  tar -xzvf disklens-linux-amd64.tar.gz
  ```
- **Windows (PowerShell)**:
  ```powershell
  Expand-Archive -Path disklens-windows-amd64.zip -DestinationPath .
  ```

#### 4. Install into PATH
Move the binary (`disklens` or `disklens.exe`) to a directory included in your system's `PATH`:

- **Linux / macOS**:
  ```bash
  sudo mv disklens /usr/local/bin/disklens
  sudo chmod +x /usr/local/bin/disklens
  ```
  *(Alternatively, for user-only installation without root: `mkdir -p ~/.local/bin && mv disklens ~/.local/bin/ && export PATH="$HOME/.local/bin:$PATH"`)*

- **Windows**:
  Move `disklens.exe` to a dedicated folder (e.g., `C:\Tools\disklens\`) and add that directory to your Windows User or System `PATH` environment variable via System Properties.

#### 5. Verify Installation
```bash
disklens --version
disklens --help
```

---

## Troubleshooting

- **`command not found`**:
  Verify that the directory containing the `disklens` binary is present in your shell's `PATH`. Restart your terminal session after updating environment variables.
- **Incorrect Architecture**:
  Ensure you downloaded the archive matching your CPU architecture (e.g., do not run ARM binaries on Intel chips or vice versa).
- **Permission Denied (Unix)**:
  Ensure execution permissions are granted to the binary:
  ```bash
  chmod +x /path/to/disklens
  ```
- **Windows Executable Access**:
  If Windows SmartScreen or antivirus prompts when running an untrusted binary, ensure you downloaded the official release binary from the verified GitHub repository.
