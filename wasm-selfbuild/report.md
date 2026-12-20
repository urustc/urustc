# WASI compiler self-build hosts

Each host retains its last measurement. Compare the CPU model and measured commit.

| Host | CPU | Measured compiler | Report |
|---|---|---|---|
| EPYC (CI) | AMD EPYC 9V74 80-Core Processor | `6d448031f` | [Results](epyc/report.md) |
| Intel (CI) | INTEL(R) XEON(R) PLATINUM 8573C | `d108bbbd6` | [Results](github-intel/report.md) |
