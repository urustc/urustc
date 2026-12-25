# Working on urustc

Read [spec.md](spec.md), the [change review guide](doc/change-review.md)
and the owning feature's handout before changing the compiler.

- Check the repository root, branch and local edits first. Leave other workers'
  files alone. Keep builds and measurements under `target/`.
- Put language rules in the owning frontend, shared IR and optimizations in
  their existing crates, and process and environment access at the driver
  boundary. Follow [crate dependencies and unsafe boundaries](tools/boundaries.py).
  Reuse existing implementations when their behavior and lifetimes agree.
- Add a [focused regression](validation/README.md#adding-a-regression) in
  `validation/suite/`. Run `make validation FEATURES="<feature>"` for the
  affected features. The default validation suite covers C++ only.
- Before landing, follow the [checks for the affected paths](doc/change-review.md#landing-a-change),
  including the [frozen compile comparison](doc/change-review.md#compile-instruction-budget).
  Report failures, missing evidence and intentional output changes explicitly.
