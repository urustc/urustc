#!/usr/bin/env bash
# Hosted urustc measurements and retained evidence.
# Run inside the staged validation tree. Do not build a replacement candidate.
set -euo pipefail

evidence() {
  {
    echo 'files<<FILES'
    while read -r line; do
      if [[ $line == '!'* ]]; then
        echo "!target/validation/${line:1}"
      elif [[ -n $line ]]; then
        echo "target/validation/$line"
      fi
    done
    echo 'FILES'
  } >> "$GITHUB_OUTPUT"
}

# Write a Rust suite's report. A missing publication only omits the comparison with it.
rust_report() {
  local history=()
  if git fetch -q --depth=1 origin benchmark-badges; then
    history=(--history-ref FETCH_HEAD)
  fi
  python3 ../../tools/rust_benchmarks.py report "$1" --summary "$GITHUB_STEP_SUMMARY" "${history[@]}"
}

case "$1" in
  public)
    evidence <<'FILES'
obj/public-benchmarks/results.json
obj/public-benchmarks/details.md
obj/public-benchmarks/work/timing/
obj/public-benchmarks/badges/
obj/public-benchmarks/portable/
FILES
    apt-get install -y --no-install-recommends clang libgmp-dev patch time valgrind
    python3 scripts/public_benchmarks.py fetch --cache obj/public-benchmarks/src
    python3 scripts/portable_public_benchmarks.py --target x86_64-linux-gnu --output obj/public-benchmarks/portable
    cat obj/public-benchmarks/portable/report.md >> "$GITHUB_STEP_SUMMARY"
    python3 scripts/public_benchmarks.py run \
      --cache obj/public-benchmarks/src \
      --work obj/public-benchmarks/work \
      --output obj/public-benchmarks/results.json \
      --jobs "$(nproc)"
    python3 scripts/public_benchmarks.py report obj/public-benchmarks/results.json \
      --summary "$GITHUB_STEP_SUMMARY" \
      --details obj/public-benchmarks/details.md \
      --badges obj/public-benchmarks/badges
    ;;
  internal)
    evidence <<'FILES'
obj/internal-evidence/
FILES
    apt-get install -y --no-install-recommends binutils clang time
    python3 scripts/internal_cpp_benchmarks.py run --output obj/internal --jobs "$(nproc)"
    if [ -f obj/internal/details.md ]; then
      cat obj/internal/details.md >> "$GITHUB_STEP_SUMMARY"
    fi
    python3 scripts/intel_library_benchmarks.py collect obj/internal obj/internal-evidence
    ;;
  boost)
    evidence <<'FILES'
obj/boost-evidence/
FILES
    apt-get install -y --no-install-recommends binutils clang bzip2 gdb
    archive="$RUNNER_TEMP/boost_1_92_0.tar.bz2"
    if [ ! -f "$archive" ]; then
      curl --fail --location --retry 3 \
        https://archives.boost.io/release/1.92.0/source/boost_1_92_0.tar.bz2 \
        --output "$archive.tmp"
      echo "5c1d40cb8e19adbf740a4ec2da35b3e58f3f5804b1dce44deb53df72193cbc6c  $archive.tmp" | sha256sum --check
      mv "$archive.tmp" "$archive"
    fi
    echo "5c1d40cb8e19adbf740a4ec2da35b3e58f3f5804b1dce44deb53df72193cbc6c  $archive" | sha256sum --check
    status=0
    python3 scripts/boost_benchmarks.py run \
      --archive "$RUNNER_TEMP/boost_1_92_0.tar.bz2" \
      --compiler dev/cppgm --output obj/boost --jobs "$(nproc)" || status=$?
    if [ -f obj/boost/summary.md ]; then
      cat obj/boost/summary.md >> "$GITHUB_STEP_SUMMARY"
    fi
    python3 scripts/boost_benchmarks.py collect obj/boost obj/boost-evidence
    exit "$status"
    ;;
  godot)
    evidence <<'FILES'
obj/godot/*.json
obj/godot/*.jsonl
obj/godot/*.md
obj/godot/*.stdout
obj/godot/*.stderr
obj/godot/*.time
obj/godot/*.log
obj/godot/standard/
FILES
    apt-get install -y --no-install-recommends binutils clang pkg-config python3-pip time
    python3 -m pip install --break-system-packages scons==4.10.1
    python3 scripts/godot_ci.py run --output obj/godot
    python3 scripts/godot_results.py obj/godot --output obj/godot/standard \
      --environment 'GitHub hosted; Ubuntu 26.04 container' \
      --run-url "$RUN_URL" --details-url "$RUN_URL" --raw-url "$RUN_URL"
    git fetch -q --depth=1 origin benchmark-badges
    python3 scripts/godot_results.py drift obj/godot --history-ref FETCH_HEAD \
      --output obj/godot/reference-drift.json > obj/godot/reference-drift.md
    if [ -f obj/godot/standard/summary.md ]; then
      cat obj/godot/standard/summary.md >> "$GITHUB_STEP_SUMMARY"
    elif [ -f obj/godot/details.md ]; then
      cat obj/godot/details.md >> "$GITHUB_STEP_SUMMARY"
    fi
    if [ -s obj/godot/reference-drift.md ]; then
      cat obj/godot/reference-drift.md >> "$GITHUB_STEP_SUMMARY"
    fi
    ;;
  index-cpp)
    evidence <<'FILES'
obj/index-cpp/*.json
obj/index-cpp/*.jsonl
obj/index-cpp/*.md
obj/index-cpp/*.stdout
obj/index-cpp/*.stderr
obj/index-cpp/*.time
obj/index-cpp/*.perf
obj/index-cpp/*probe
obj/index-cpp/*.log
obj/index-cpp/runtime/report.json
obj/index-cpp/runtime/observations.jsonl
obj/index-cpp/runtime/*.stdout
obj/index-cpp/runtime/*.stderr
obj/index-cpp/runtime/*.time
obj/index-cpp/runtime/*.perf
FILES
    apt-get install -y --no-install-recommends binutils clang time
    python3 scripts/index_cpp_ci.py run --output obj/index-cpp
    if [ -f obj/index-cpp/details.md ]; then
      cat obj/index-cpp/details.md >> "$GITHUB_STEP_SUMMARY"
    fi
    ;;
  simdjson)
    evidence <<'FILES'
obj/simdjson/*.json
obj/simdjson/*.jsonl
obj/simdjson/*.md
obj/simdjson/*.stdout
obj/simdjson/*.stderr
obj/simdjson/*.time
obj/simdjson/*.perf
obj/simdjson/*probe
obj/simdjson/*.log
obj/simdjson/demo/
FILES
    apt-get install -y --no-install-recommends binutils clang time
    python3 scripts/simdjson_ci.py demo --output obj/simdjson-demo
    python3 scripts/simdjson_ci.py run --source obj/simdjson-demo/source --output obj/simdjson
    mkdir -p obj/simdjson/demo
    find obj/simdjson-demo -maxdepth 1 -type f \( -name '*.md' -o -name '*.json' -o -name '*.log' \) -exec cp {} obj/simdjson/demo/ \;
    for details in obj/simdjson-demo/details.md obj/simdjson/details.md; do
      if [ -f "$details" ]; then
        cat "$details" >> "$GITHUB_STEP_SUMMARY"
      fi
    done
    ;;
  wasm)
    evidence <<'FILES'
obj/wasm/
!obj/wasm/**/runner
FILES
    apt-get install -y --no-install-recommends util-linux xz-utils
    perl scripts/install_wasm_tools.pl --prefix obj/wasm-tools --benchmark-engine
    PATH="$PWD/obj/wasm-tools/bin:$PATH" CPPGM_WASM_C_API="$PWD/obj/wasm-tools/wasmtime-c-api" \
      python3 scripts/tests/test_command_resources.py
    for level in 0 3; do
      perl scripts/wasm_benchmarks.pl --tools obj/wasm-tools \
        --level "$level" --output "obj/wasm/O$level"
    done
    python3 scripts/portable_public_benchmarks.py --target wasm32-wasip1 \
      --clang obj/wasm-tools/wasi-sdk/bin/clang++ --wasmtime "$PWD/obj/wasm-tools/bin/wasmtime" \
      --output obj/wasm/portable
    cat obj/wasm/portable/report.md >> "$GITHUB_STEP_SUMMARY"
    python3 scripts/wasm_benchmark_results.py report obj/wasm/O0 obj/wasm/O3 \
      --output obj/wasm/standard --environment 'GitHub hosted; Ubuntu 26.04 container' --run-url "$RUN_URL"
    if [ -f obj/wasm/standard/summary.md ]; then
      cat obj/wasm/standard/summary.md >> "$GITHUB_STEP_SUMMARY"
    else
      for level in 0 3; do
        if [ -f "obj/wasm/O$level/details.md" ]; then
          cat "obj/wasm/O$level/details.md" >> "$GITHUB_STEP_SUMMARY"
        fi
      done
    fi
    ;;
  wasm-selfbuild)
    evidence <<'FILES'
obj/wasm-selfbuild/*.json
obj/wasm-selfbuild/*.md
obj/wasm-selfbuild/*.log
obj/wasm-selfbuild/package/manifest.json
obj/wasm-selfbuild/package/manifest.sha256
obj/wasm-selfbuild/package/inputs/**/*.log
FILES
    apt-get install -y --no-install-recommends xz-utils nodejs npm
    perl scripts/install_wasm_tools.pl --prefix obj/wasm-tools
    npm ci --ignore-scripts --prefix scripts/experimental
    # Use a native build of the guest sources for byte comparisons.
    make -C pa35 cppgm-self CXX=../dev/cppgm CPPGM_HOST_CXX=g++
    make -C dev -f Makefile ../obj/generated/cppgm_builtin_host_config.h
    python3 scripts/wasm_selfbuild_benchmarks.py --tools obj/wasm-tools \
      --comparison-compiler obj/pa35/bin/selfhost/cppgm-self --output obj/wasm-selfbuild --jobs 2
    if [ -f obj/wasm-selfbuild/summary.md ]; then
      cat obj/wasm-selfbuild/summary.md >> "$GITHUB_STEP_SUMMARY"
    fi
    ;;
  llvm)
    evidence <<'FILES'
obj/llvm/*.json
obj/llvm/*.md
obj/llvm/*.log
FILES
    apt-get install -y --no-install-recommends binutils cmake ninja-build
    python3 scripts/llvm_ci.py run --output obj/llvm
    if [ -f obj/llvm/summary.md ]; then
      cat obj/llvm/summary.md >> "$GITHUB_STEP_SUMMARY"
    fi
    ;;
  arm)
    evidence <<'FILES'
obj/pa39-benchmarks
FILES
    export CPPGM_AARCH64_CLANG=clang-22 CPPGM_AARCH64_LLD=ld.lld-22
    apt-get install -y --no-install-recommends qemu-user \
      clang-22 lld-22 \
      g++-14-aarch64-linux-gnu
    python3 scripts/aarch64_benchmarks.py build obj/pa39-benchmarks
    ;;
  self-build)
    evidence <<'FILES'
obj/self-build-benchmarks/selfhost.json
obj/self-build-benchmarks/details.md
obj/self-build-benchmarks/work/paired-*/*.jsonl
obj/self-build-benchmarks/work/paired-*/*.log
obj/self-build-benchmarks/work/paired-*/*.stderr
obj/self-build-benchmarks/badges/
FILES
    apt-get install -y --no-install-recommends clang libgmp-dev time
    python3 ../../tools/bootstrap_benchmark.py --work obj/self-build-benchmarks/work \
      --output obj/self-build-benchmarks/selfhost.json --jobs "$(nproc)"
    python3 scripts/public_benchmarks.py report-selfhost \
      obj/self-build-benchmarks/selfhost.json \
      --summary "$GITHUB_STEP_SUMMARY" \
      --details obj/self-build-benchmarks/details.md \
      --badges obj/self-build-benchmarks/badges
    ;;
  rust-self-build)
    evidence <<'FILES'
obj/rust-self-build/*.json
obj/rust-self-build/*.jsonl
obj/rust-self-build/*.md
obj/rust-self-build/logs/
FILES
    rustup component add rust-src
    status=0
    python3 ../../tools/rust_benchmarks.py self-build --compiler dev/urustc \
      --output obj/rust-self-build --jobs "$(nproc)" || status=$?
    rust_report obj/rust-self-build
    exit "$status"
    ;;
  rust-codegen)
    evidence <<'FILES'
obj/rust-codegen/*.json
obj/rust-codegen/*.md
obj/rust-codegen/logs/
FILES
    apt-get install -y --no-install-recommends binutils valgrind
    rustup component add rust-src
    status=0
    python3 ../../tools/rust_benchmarks.py codegen --compiler dev/urustc \
      --output obj/rust-codegen || status=$?
    rust_report obj/rust-codegen
    exit "$status"
    ;;
  rust-std|rust-crates|rust-runtime|rust-wasm)
    evidence <<FILES
obj/$1/*.json
obj/$1/*.md
obj/$1/logs/
FILES
    apt-get install -y --no-install-recommends binutils
    rustup component add rust-src
    jobs=(--jobs "$(nproc)")
    if [[ $1 == rust-std ]]; then
      jobs=()
    elif [[ $1 == rust-wasm ]]; then
      apt-get install -y --no-install-recommends xz-utils
      perl scripts/install_wasm_tools.pl --prefix obj/wasm-tools
      export PATH="$PWD/obj/wasm-tools/bin:$PATH" WASI_SDK_PATH="$PWD/obj/wasm-tools/wasi-sdk"
      rustup target add wasm32-wasip1
    fi
    status=0
    python3 ../../tools/rust_benchmarks.py "${1#rust-}" --compiler dev/urustc \
      --output "obj/$1" "${jobs[@]}" || status=$?
    rust_report "obj/$1"
    exit "$status"
    ;;
  rust-arm)
    # The computer that runs the programs needs the result and them alone.
    evidence <<'FILES'
obj/rust-arm
FILES
    apt-get install -y --no-install-recommends binutils gcc-aarch64-linux-gnu libc6-dev-arm64-cross
    rustup component add rust-src
    rustup target add aarch64-unknown-linux-gnu
    python3 ../../tools/rust_benchmarks.py arm --compiler dev/urustc --output obj/rust-arm --jobs "$(nproc)"
    ;;
  pa36)
    evidence <<'FILES'
pa36/obj/check/**/*.txt
pa36/obj/check/**/*.tsv
pa36/obj/check/**/*.log
FILES
    apt-get install -y --no-install-recommends valgrind time
    # Compare code generated for the same C++ compiler. Match dev/Makefile's GCC aliasing flag.
    make -C pa35 cppgm-self CXX=g++ CPPGM_HOST_CXX=g++ INCEPTION_EXTRA_CC_FLAGS=-fno-strict-aliasing
    make -C pa35 cppgm-self CXX=../dev/cppgm CPPGM_HOST_CXX=g++
    perl pa36/scripts/check.pl --seed dev/cppgm --self obj/pa35/bin/selfhost/cppgm-self \
      --codegen-reference obj/pa35/bin/host/cppgm-self
    ;;
  *) exit 2 ;;
esac
