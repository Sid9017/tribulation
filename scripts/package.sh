#!/bin/sh
# Cross-build and package the Gizlet OS demo. Run from any directory.
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
target=aarch64-unknown-linux-gnu
: "${GIZLET_RAYLIB_LIB:?set GIZLET_RAYLIB_LIB to the directory containing the libraylib.so from Gizlet runtime 1}"
GIZLET_RAYLIB_LIB=$(CDPATH='' cd -- "$GIZLET_RAYLIB_LIB" && pwd)
export GIZLET_RAYLIB_LIB
[ -f "$GIZLET_RAYLIB_LIB/libraylib.so" ] || { echo "libraylib.so missing from $GIZLET_RAYLIB_LIB" >&2; exit 1; }
zig_lib=$(zig env | sed -n -e 's/.*\.lib_dir = "\([^"]*\)".*/\1/p' -e 's/.*"lib_dir": "\([^"]*\)".*/\1/p')
headers="$zig_lib/libc/include"
[ -d "$headers/generic-glibc" ] || { echo "Zig's glibc headers could not be located" >&2; exit 1; }
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$root/scripts/zig-cc"
export CC_aarch64_unknown_linux_gnu="$root/scripts/zig-cc"
export BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem \"$headers/aarch64-linux-gnu\" -isystem \"$headers/generic-glibc\" -isystem \"$headers/any-linux-any\""
cargo build --release --locked --target "$target" --features gizlet-os
stage=$(mktemp -d "$root/dist-stage.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
mkdir -p "$stage/tribulation/bin" "$stage/tribulation/licenses" dist
cp "${CARGO_TARGET_DIR:-target}/$target/release/tribulation" "$stage/tribulation/bin/"
cp LICENSE "$stage/tribulation/licenses/tribulation-MIT.txt"
package=$(python3 scripts/pack.py "$stage/tribulation" "$target")
mv "$package" dist/
printf '%s/dist/%s\n' "$root" "$(basename -- "$package")"
