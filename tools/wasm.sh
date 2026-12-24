#!/bin/sh
# Build the compiler itself as a WASI Preview 1 command.
set -eu
: "${WASI_SDK_PATH:?set WASI_SDK_PATH to the WASI SDK 34 installation}"
sdk=$(cd "$WASI_SDK_PATH" && pwd)
lib="$sdk/share/wasi-sysroot/lib/wasm32-wasip1"
builtins=$("$sdk/bin/clang" --target=wasm32-wasip1 --print-libgcc-file-name)
test -f "$builtins" && test -f "$lib/libc-printscan-long-double.a" || {
    echo 'Missing WASI SDK compiler builtins or long double support' >&2
    exit 1
}
# Link the SDK's matching startup, libc and binary128 conversion routines.
# Do not mix its long double archive with rustc's bundled libc.
export CARGO_TARGET_WASM32_WASIP1_RUSTFLAGS="-Lnative=$lib"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=8 CARGO_PROFILE_RELEASE_OPT_LEVEL=2
# Without arguments the C and C++ compiler alone, else the tools that are named.
tools=${*:-urc}
if [ "$tools" = --all-tools ]; then
    tools="urc urustc pptoken posttoken ppexpr preproc abimangle lowir lowiropt lowir2native"
fi
for tool in $tools; do
    features= stack=16777216
    if [ "$tool" = urustc ]; then
        features=rust stack=67108864
    fi
    cargo rustc --target wasm32-wasip1 --release --locked -p urc-c-api --no-default-features \
        --features "$features" --bin "$tool" -- \
        -C link-self-contained=no -C link-arg="$lib/crt1-command.o" \
        -C link-arg="$builtins" -C link-arg=-z -C link-arg=stack-size=$stack
done
