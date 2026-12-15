#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
rustc -V | grep -q '^rustc 1\.99\.0 ' || { echo 'Use Rust 1.99.0' >&2; exit 1; }
target=${1:-$(rustc -vV | sed -n 's/^host: //p')}
name=qubic-snap-recovery
flags=("--remap-path-prefix=$PWD=/src" "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo")
case "$target" in
  aarch64-apple-darwin)
    export MACOSX_DEPLOYMENT_TARGET=11.0
    flags+=(-Clink-arg=-Wl,-reproducible,-S,-x)
    file=$name-macos-arm64 ;;
  x86_64-unknown-linux-musl)
    flags+=(-Clinker=rust-lld)
    file=$name-linux-x64 ;;
  x86_64-pc-windows-msvc)
    flags+=(-Clinker=rust-lld -Clink-arg=/Brepro -Clink-arg=/DEBUG:NONE -Ctarget-feature=+crt-static)
    file=$name-windows-x64.exe
    name=$name.exe ;;
  *) echo "Unsupported target: $target" >&2; exit 1 ;;
esac

cargo fetch --locked --target "$target"
mkdir -p target dist
work=$(mktemp -d target/verify.XXXXXXXX)
trap 'rm -rf "$work"' EXIT
export CARGO_ENCODED_RUSTFLAGS
CARGO_ENCODED_RUSTFLAGS=$(IFS=$'\x1f'; echo "${flags[*]}")
for run in 1 2; do
  cargo build --frozen --release --target "$target" --target-dir "$work/$run"
done
cmp "$work/1/$target/release/$name" "$work/2/$target/release/$name"
cp "$work/1/$target/release/$name" "dist/$file"
cd dist
if command -v sha256sum >/dev/null; then
  sha256sum "$file" > "$file.sha256"
else
  shasum -a 256 "$file" > "$file.sha256"
fi
cat "$file.sha256"
