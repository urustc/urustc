# WASI compiler self-build hosts

Each host retains its last measurement. Compare the CPU model and measured commit.

| Host | CPU | Measured compiler | Report |
|---|---|---|---|
| EPYC (CI) | AMD EPYC 9V74 80-Core Processor | `8d12bb4bf` | [Results](epyc/report.md) |
| Intel (CI) | INTEL(R) XEON(R) PLATINUM 8573C | `5ce413147` | [Results](github-intel/report.md) |
