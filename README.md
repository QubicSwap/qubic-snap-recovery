# Qubic Snap recovery

A standalone terminal program for owners of Qubic accounts created with the
[Qubic MetaMask Snap](https://github.com/qubic/qubic-mm-snap).
It derives the five accounts shown by QubicSwap from one English 12- or
24-word Secret Recovery Phrase. Each account has its own 55-letter Qubic seed.
It does not search for balances or check whether you have previously used an account.

**Treat this as a last resort.** Your MetaMask phrase can unlock assets on
other networks. If you still have access through the Snap, consider using it
to move funds to a new wallet without exposing the phrase. Never send the
phrase or seeds to another person, a support channel or a website.

## Using the program

1. Verify the executable **before** entering any secrets. Use a trusted
   offline computer and a private local terminal. Disable screen recording,
   terminal logging and clipboard sync. Avoid remote sessions.
2. Run the single file for your platform. Use Terminal on macOS or Linux
   and Windows Terminal on Windows. On Unix you may need to grant the
   downloaded file execute permission with `chmod +x <filename>`.
3. Wait for the hidden input prompt. Type the words in order with spaces
   between them. Pasting one line also works, but clipboard managers can
   keep a copy. Never put the words on the command line.
4. Press Enter to show all five private seeds. Write them down privately.
   Enter or Esc clears the temporary screen and exits. The program does
   not access the network, write wallet files or manage the clipboard.
   Clearing the screen cannot erase terminal logs or guarantee removal of
   every copy from system memory.
5. In QubicSwap Desktop, choose **Use an existing wallet → Use a Qubic seed**
   for the first account you want. For each additional account, choose
   **Add account → Use existing**. Check each public address against your own
   records. A valid checksum does not prove you used the right wallet.
   Save a fresh encrypted backup after adding accounts.

## Verify a download

Compare the full SHA-256 with an independent rebuild of the same revision
and platform. Stop if it differs. A checksum supplied alongside a download
only checks file integrity if the same publisher controls both.

| Platform | Command |
| --- | --- |
| Apple Silicon | `shasum -a 256 qubic-snap-recovery-macos-arm64` |
| Linux x64 | `sha256sum qubic-snap-recovery-linux-x64` |
| Windows x64 (PowerShell) | `Get-FileHash .\qubic-snap-recovery-windows-x64.exe -Algorithm SHA256` |

## Rebuild

Use Rust 1.99.0 and the committed Cargo.lock. See
[the build workflow](.github/workflows/build.yml) for the runner and
toolchain setup. Use Bash, or Git Bash with the x64 Visual Studio build
environment on Windows. Windows requires the MSVC and Windows SDK libraries.
For byte-for-byte comparison, match the compiler, linker and platform SDK
versions used for the build.

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup override set 1.99.0
cargo test --locked
```

Choose one build target.

| Platform | Build command |
| --- | --- |
| Apple Silicon | `./build.sh aarch64-apple-darwin` |
| Linux x64 | `rustup target add x86_64-unknown-linux-musl && ./build.sh x86_64-unknown-linux-musl` |
| Windows x64 | `./build.sh x86_64-pc-windows-msvc` |

The first local builds used Apple Silicon, Xcode 27.1 and macOS SDK 27.0.
The Linux and Windows binaries were cross-compiled with Rust’s bundled linker.
The Windows build used MSVC 14.44 and Windows SDK 10.0.26100. For a cross-build,
install the target with `rustup target add` and set `LIB` for Windows to the
semicolon-separated x64 CRT, SDK UM and UCRT library directories.

The script fetches the locked dependencies and builds twice in fresh
directories with Cargo offline. It compares every byte before copying the
executable and its SHA-256 file into `dist/`. Matching builds establish
reproducibility in that environment. They cannot certify that the source,
toolchain or computer is safe. The executables have no publisher signature.

## Compatibility

[Source](src/main.rs) · [Public test vectors](src/tests.rs) ·
[Snap derivation](https://github.com/qubic/qubic-mm-snap/blob/main/src/privateKey.js)

The program checks the BIP39 word list and checksum, uses an empty BIP39
passphrase and derives `m/44'/83293'/0'/0/i` for indices 0 through 4.
It converts each key to base 26 and left-pads with `z` as the Snap does.
Imported private keys, unrelated hardware wallets and other derivation
paths are outside this recovery method. The tests use public fixtures.
Never put your own phrase in a test, an issue or a pull request.
