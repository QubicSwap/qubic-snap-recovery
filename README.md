# Qubic Snap Recovery

Recover the first **5 accounts** from the [Qubic MetaMask Snap](https://github.com/qubic/qubic-mm-snap) offline.

**12 or 24 English words → 5 private Qubic seeds** · 55 letters each

> [!WARNING]
> **Last resort only.** If the Snap still works, use it to move funds to a new wallet.
>
> Your phrase can unlock assets on other networks. Never share it or your seeds, even with support. Never enter them on a website.

## Recovery

1. **[Download](https://github.com/QubicSwap/qubic-snap-recovery/actions/workflows/build.yml) and [verify](#verify-your-download)** the file for Apple Silicon, Linux x64 or Windows x64.
2. **Disconnect from the internet.** Use a trusted computer with screen recording, terminal logging and clipboard sync off.
3. **Run the file in a local terminal.** Type the words in order, separated by spaces, only at the hidden prompt. Pasting can leave a clipboard copy.
4. **Press Enter** to reveal all five seeds. Write them down privately. Press **Enter** or **Esc** to clear and exit.

## QubicSwap Desktop

| Import | Choose |
| --- | --- |
| First account | **Use an existing wallet → Use a Qubic seed** |
| More accounts | **Add account → Use existing** |

A valid phrase can open the wrong wallet. **Check each address against your records**, then save a new encrypted backup.

## Verify your download

<details>
<summary><strong>Get the executable and check its SHA-256</strong></summary>

Sign in to GitHub and open a successful [build](https://github.com/QubicSwap/qubic-snap-recovery/actions/workflows/build.yml). Under **Artifacts**, download and unzip your platform’s file. Run the command below in that folder.

| Platform | Command |
| --- | --- |
| Apple Silicon | `shasum -a 256 qubic-snap-recovery-macos-arm64` |
| Linux x64 | `sha256sum qubic-snap-recovery-linux-x64` |
| Windows PowerShell | `Get-FileHash .\qubic-snap-recovery-windows-x64.exe -Algorithm SHA256` |

Compare the full hash with an independent rebuild of the same commit and platform. **Stop if they differ.** The bundled checksum checks integrity only. There’s no publisher signature.

On macOS or Linux, use `chmod +x <filename>` if needed.

</details>

<details>
<summary><strong>Reproduce a build</strong></summary>

Match the [workflow](.github/workflows/build.yml) compiler, linker and SDK. Use Bash, or Git Bash with x64 Visual Studio tools and the Windows SDK.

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
- The tool makes no network requests, writes no wallet files and leaves the clipboard alone. Clearing the screen cannot erase logs or guarantee every copy is gone from memory.

</details>

[Source](src/main.rs) · [Public test vectors](src/tests.rs) · [Snap derivation](https://github.com/qubic/qubic-mm-snap/blob/main/src/privateKey.js)
