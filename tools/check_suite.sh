#!/usr/bin/env bash
# Run from a staged validation tree on Ubuntu 26.04.
set -euo pipefail
export CPPGM_SKIP_DEV_REBUILD=1

case "$1" in
  C-and-i386|AArch64|LowIR)
    apt-get update
    apt-get install -y --no-install-recommends qemu-user
    ;;
esac
case "$1" in
  AArch64|LowIR)
    apt-get install -y --no-install-recommends clang-22 llvm-22 lld-22 \
      g++-14-aarch64-linux-gnu libgcc-14-dev-arm64-cross libstdc++-14-dev-arm64-cross libc6-dev-arm64-cross
    export CPPGM_AARCH64_CLANG=clang-22 CPPGM_AARCH64_LLD=ld.lld-22 CPPGM_AARCH64_AR=llvm-ar-22
    export CPPGM_AARCH64_READOBJ=llvm-readobj-22 CPPGM_AARCH64_OBJDUMP=llvm-objdump-22
    ;;
esac
case "$1" in
  C-and-i386|LowIR)
    perl scripts/install_wasm_tools.pl --prefix "$RUNNER_TEMP/wasm-tools"
    export PATH="$RUNNER_TEMP/wasm-tools/bin:$PATH"
    ;;
esac

case "$1" in
  C-and-i386)
    make -C pa38 test
    make -C pa38 test-native-abi CPPGM_HOST_CC=gcc
    make -C pa40 test CPPGM_I386_RUNNER=qemu-i386
    make -C pa38 test-wasm
    work="$RUNNER_TEMP/c-conformance"
    sysroot="$RUNNER_TEMP/wasm-tools/wasi-sdk/share/wasi-sysroot"
    resource="$(wasm-ref-clang++ -print-resource-dir)"
    make -C dev/runtime/wasm-freestanding BUILD_DIR="$work/bare" RESOURCE_DIR="$resource"
    make -C dev/runtime/wasi-c23 BUILD_DIR="$work/c23" WASI_SYSROOT="$sysroot" RESOURCE_DIR="$resource"
    python3 scripts/c_conformance.py probe --output "$work" --report --wasi-sysroot "$sysroot" \
      --wasi-c23-runtime "$work/c23" --wasi-resource-dir "$resource" --bare-wasm \
      --bare-runtime "$work/bare" | tee -a "$GITHUB_STEP_SUMMARY"
    ;;
  AArch64)
    make -C pa39 test
    python3 ../../tools/arm_cases.py
    python3 ../../tools/check_arm_boundary.py dev
    ;;
  compiler-performance)
    perl pa36/scripts/check.pl --group correctness --seed dev/cppgm
    ;;
  LowIR)
    make test-lowir-library-nobuild
    python3 scripts/tests/test_lowir_library_extensions.py
    python3 scripts/tests/test_lowir_library_records.py
    python3 scripts/tests/test_lowir_library_targets.py --target wasm32-unknown-unknown \
      wasm32-wasip1 wasm32-unknown-emscripten aarch64-linux-gnu arm64-apple-macos11
    ;;
  preprocessing-cli)
    # Run each case in its own process as the student tools do.
    for group in pa1 pa2 pa3 pa4; do
      make -C "$group" test TEST_DEPS= CPPGM_BATCH_TESTS=0
    done
    ;;
  reuse)
    python3 scripts/tests/test_compare_lowir_results.py LowIrComparisonTest ParallelLowIrComparisonTest
    python3 scripts/tests/test_template_assert_reuse.py
    python3 scripts/tests/test_constexpr_call_memo.py
    python3 scripts/tests/test_function_order_reuse.py
    ;;
  *) exit 2 ;;
esac
