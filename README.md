# Qubic Snap Recovery

Recover the first **5 accounts** from the [Qubic MetaMask Snap](https://github.com/qubic/qubic-mm-snap) offline.

**12 or 24 English words → 5 private Qubic seeds** · 55 letters each

## Download

- **[Download for Mac](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-macos-arm64.zip)** · Apple Silicon (M-series)
- **[Download for Windows](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-windows-x64.zip)** · x64
- **[Download for Linux](https://github.com/QubicSwap/qubic-snap-recovery/releases/download/v0.1.0/qubic-snap-recovery-linux-x64.zip)** · x64

## Recovery

1. **Unzip your download** and [verify the app](#verify-your-download). The `.sha256` file is for verification only.
2. **Disconnect from the internet.** Use a trusted computer.
3. **Run the app in a local terminal.** Type the words in order, separated by spaces, only at the hidden prompt. Pasting can leave a clipboard copy.
4. **Press Enter** to reveal all five seeds. Write them down offline and keep them private. Press **Enter** or **Esc** to clear and exit.
5. **Import each seed** into QubicSwap Wallet or another trusted Qubic wallet. Never paste it anywhere else. Anyone with that seed can move funds from that account.

## Verify your download

<details>
<summary><strong>Check the app’s SHA-256</strong></summary>

Open a terminal in the unzipped folder and run the command for your computer.

| Platform | Command |
| --- | --- |
| Apple Silicon | `shasum -a 256 qubic-snap-recovery-macos-arm64` |
| Linux x64 | `sha256sum qubic-snap-recovery-linux-x64` |
| Windows PowerShell | `Get-FileHash .\qubic-snap-recovery-windows-x64.exe -Algorithm SHA256` |

Compare the full hash with the one for your computer in the [v0.1.0 release notes](https://github.com/QubicSwap/qubic-snap-recovery/releases/tag/v0.1.0). **Stop if they differ.** The bundled `.sha256` file checks integrity only. There’s no publisher signature.

On macOS or Linux, use `chmod +x <filename>` if needed.

</details>

<details>
<summary><strong>Reproduce a build</strong></summary>

Check out `v0.1.0` and match the [workflow](.github/workflows/build.yml) compiler, linker and SDK. Use Bash, or Git Bash with x64 Visual Studio tools and the Windows SDK. Compare the rebuilt executable’s SHA-256 with your download.

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup override set 1.99.0
cargo test --locked
```

| Target | Command |
| --- | --- |
| Apple Silicon | `./build.sh aarch64-apple-darwin` |
| Linux x64 | `rustup target add x86_64-unknown-linux-musl && ./build.sh x86_64-unknown-linux-musl` |
| Windows x64 | `./build.sh x86_64-pc-windows-msvc` |

The [script](build.sh) fetches locked dependencies, builds twice offline in fresh directories and compares every byte before writing the executable and SHA-256 to `dist/`. Matching builds alone cannot prove the software is safe.

Initial local builds used Apple Silicon, Xcode 27.1 and macOS SDK 27.0. Linux and Windows used Rust’s bundled linker. For Windows cross-builds, install the target with `rustup target add` and set `LIB` to the semicolon-separated x64 CRT, SDK UM and UCRT library directories (MSVC 14.44, SDK 10.0.26100).

</details>

<details>
<summary><strong>Compatibility and privacy</strong></summary>

- Checks the English BIP39 word list and checksum. Uses an empty passphrase and `m/44'/83293'/0'/0/i` for indices 0–4. Converts each key to base 26 and left-pads with `z`.
- Excludes imported keys, unrelated hardware wallets and other derivation paths. No balance or activity lookup.
- Your MetaMask phrase can also unlock assets on other networks. Keep it and your seeds off websites and out of support chats.
- The tool makes no network requests, writes no wallet files and leaves the clipboard alone. Clearing the screen cannot erase logs or guarantee every copy is gone from memory.

</details>

[Source](src/main.rs) · [Public test vectors](src/tests.rs) · [Snap derivation](https://github.com/qubic/qubic-mm-snap/blob/main/src/privateKey.js)
