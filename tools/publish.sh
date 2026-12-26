#!/usr/bin/env bash
# Called only in a serialized, trusted publication job, after artifact download.
set -euo pipefail
suite=$1
revision=$2
scripts=validation/suite/scripts
url="$GITHUB_SERVER_URL/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID"
provenance=(--revision "$revision" --run-url "$url")
case "$suite" in
  assignments)
    python3 "$scripts/internal_test_badges.py" publish artifact/internal-tests.json badge-branch --revision "$revision"
    ;;
  public|self-build)
    python3 "$scripts/publish_benchmark_badges.py" artifact badge-branch --component "$suite" --platform github "${provenance[@]}" --legacy-epyc
    if [[ $suite == public ]]; then
      python3 "$scripts/publish_backend_benchmarks.py" artifact/portable x86_64-linux-gnu badge-branch "${provenance[@]}"
    fi
    ;;
  wasm)
    python3 "$scripts/wasm_benchmark_results.py" publish artifact/O0 artifact/O3 --target badge-branch "${provenance[@]}"
    python3 "$scripts/publish_backend_benchmarks.py" artifact/portable wasm32-wasip1 badge-branch "${provenance[@]}"
    ;;
  wasm-selfbuild)
    python3 "$scripts/wasm_benchmark_results.py" publish-selfbuild artifact --target badge-branch "${provenance[@]}"
    ;;
  rust-self-build|rust-codegen|rust-std|rust-crates|rust-runtime|rust-wasm)
    python3 tools/rust_benchmarks.py publish artifact badge-branch --suite "$suite" "${provenance[@]}"
    ;;
  internal|boost|godot|index-cpp|simdjson)
    case "$suite" in
      internal) script=internal_cpp_benchmarks ;;
      boost) script=boost_benchmarks ;;
      index-cpp) script=index_cpp_ci ;;
      *) script=${suite}_ci ;;
    esac
    python3 "$scripts/$script.py" publish artifact badge-branch "${provenance[@]}"
    ;;
  *) exit 2 ;;
esac
if [[ "$suite" != assignments ]]; then
  main=$(gh api "repos/$GITHUB_REPOSITORY/commits/main" --jq .sha)
  python3 "$scripts/benchmark_freshness.py" badge-branch --repo "$GITHUB_REPOSITORY" --revision "$main"
fi
# Rewrite generated links to this fork. Keep links to original workload inputs.
find badge-branch -type f \( -name '*.md' -o -name '*.json' \) -exec sed -i \
  -e "s|github.com/vishvananda/cppgm/blob/benchmark-badges/|github.com/$GITHUB_REPOSITORY/blob/benchmark-badges/|g" \
  -e "s|github.com/vishvananda/cppgm/commit/$revision|github.com/$GITHUB_REPOSITORY/commit/$revision|g" {} +
python3 "$scripts/benchmark_publication.py" prepare badge-branch
cd badge-branch
git add .
if git diff --cached --quiet; then exit 0; fi
git -c user.name='github-actions[bot]' \
  -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
  commit -q -m "Publish $suite results for $revision"
git push origin HEAD:benchmark-badges
