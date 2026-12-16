# Qubic Snap Recovery

Recover your first **5 Qubic Snap accounts** offline with your MetaMask recovery phrase.

## Download

**[Mac (Apple Silicon)](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-macos-arm64.zip)** · **[Windows x64](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-windows-x64.zip)** · **[Linux x64](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-linux-x64.zip)**

## Recovery

1. Unzip and [verify the app](#verify-your-download) on a trusted computer.
2. **Disconnect from the internet.** Run the app in a terminal.
3. Type your **12 or 24 English words** in order, separated by spaces. Input stays hidden.
4. Press **Enter** to reveal five 55-letter seeds. Write them down, then press **Esc** to clear and exit.
5. Import each seed into **QubicSwap Wallet** or another trusted Qubic wallet. Verify each address.

**Never share your phrase or seeds.** Anyone with a seed can move that account’s funds.

## Verify your download

<details>
<summary>Check and run the app</summary>

In the unzipped folder, run the first command for your system. Compare the full SHA-256 with the [release notes](https://github.com/QubicSwap/qubic-snap-recovery/releases/tag/v0.1.0). **Only run the second command if they match and you’re offline.**

| System | 1. Verify → 2. Run offline |
| --- | --- |
| Mac | `shasum -a 256 qubic-snap-recovery-macos-arm64`<br>`./qubic-snap-recovery-macos-arm64` |
| Windows (PowerShell) | `Get-FileHash .\qubic-snap-recovery-windows-x64.exe -Algorithm SHA256`<br>`.\qubic-snap-recovery-windows-x64.exe` |
| Linux | `sha256sum qubic-snap-recovery-linux-x64`<br>`./qubic-snap-recovery-linux-x64` |

On Mac or Linux, use `chmod +x <filename>` if needed. The included `.sha256` file checks integrity only. There’s no publisher signature.

</details>

<details>
<summary>Compatibility and privacy</summary>

- English BIP39 with no passphrase. [Qubic Snap](https://github.com/qubic/qubic-mm-snap/blob/main/src/privateKey.js) path `m/44'/83293'/0'/0/i`, indices 0–4. Imported keys and other paths are excluded.
- No network requests, balance checks or wallet files. Your phrase can unlock other networks’ assets. Clipboard history and terminal logs can retain secrets after exit.

</details>

<details>
<summary>Reproduce the build</summary>

Use `v0.1.0` and the [release toolchain](https://github.com/QubicSwap/qubic-snap-recovery/actions/runs/49615175467). Windows requires Git Bash, x64 Visual Studio tools and the Windows SDK.

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup override set 1.99.0
cargo test --locked
```

| System | Build |
| --- | --- |
| Mac | `./build.sh aarch64-apple-darwin` |
| Windows | `./build.sh x86_64-pc-windows-msvc` |
| Linux | `rustup target add x86_64-unknown-linux-musl && ./build.sh x86_64-unknown-linux-musl` |

[build.sh](build.sh) builds twice offline and checks for identical executables. Compare the SHA-256 in `dist/` with your download.

</details>

[Source](src/main.rs) · [Test vectors](src/tests.rs) · [Build workflow](.github/workflows/build.yml)
