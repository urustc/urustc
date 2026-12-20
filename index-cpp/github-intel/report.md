# index-cpp benchmarks

Compiler checkout: `e73996f7dadecdecf100166fd84e71ae395127d5` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.085× | 1.077× |
| Compile CPU | 6.423× | 5.170× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 598,272 | 301,714 | 234,686 |
| gcc | 540,112 | 280,921 | 485,990 |
| clang | 513,720 | 264,561 | 319,308 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.837 | 0.732 | 0.837 | 0.875× | 0.999× | — |
| Base64::Encode | 0.921 | 1.009 | 0.790 | 1.094× | 0.860× | — |
| Binarytrees::Arena | 1.938 | 1.672 | 1.958 | 0.900× | 0.967× | gcc, clang |
| Binarytrees::Obj | 0.857 | 0.790 | 1.081 | 0.946× | 1.214× | gcc, clang |
| Brainfuck::Array | 1.891 | 1.653 | 1.705 | 0.876× | 0.903× | — |
| Brainfuck::Recursion | 1.129 | 1.198 | 1.421 | 1.061× | 1.258× | — |
| CLBG::Fannkuchredux | 0.854 | 0.985 | 0.835 | 1.141× | 0.976× | — |
| CLBG::Mandelbrot | 0.980 | 0.979 | 0.972 | 0.998× | 0.991× | — |
| CLBG::Nbody | 0.659 | 0.623 | 0.635 | 0.947× | 0.964× | — |
| CLBG::Spectralnorm | 0.900 | 0.938 | 1.317 | 1.043× | 1.463× | — |
| CSV::Parse | 0.808 | 0.780 | 0.922 | 0.968× | 1.140× | — |
| Calculator::Ast | 0.776 | 0.751 | 0.770 | 0.978× | 0.973× | clang |
| Calculator::Interpreter | 1.164 | 1.101 | 1.195 | 0.959× | 1.007× | clang |
| Compress::ArithDecode | 0.935 | 1.012 | 1.491 | 1.083× | 1.595× | — |
| Compress::ArithEncode | 1.014 | 0.997 | 1.075 | 0.984× | 1.060× | — |
| Compress::BWTDecode | 1.308 | 1.309 | 1.311 | 1.002× | 1.002× | — |
| Compress::BWTEncode | 0.780 | 0.784 | 0.924 | 1.003× | 1.185× | — |
| Compress::HuffDecode | 0.481 | 0.726 | 0.389 | 1.507× | 0.808× | — |
| Compress::HuffEncode | 0.776 | 0.917 | 0.831 | 1.182× | 1.068× | — |
| Compress::LZWDecode | 0.565 | 0.576 | 0.556 | 1.015× | 0.980× | — |
| Compress::LZWEncode | 0.961 | 0.947 | 0.956 | 0.984× | 0.994× | — |
| Distance::Jaro | 1.147 | 1.190 | 1.205 | 1.038× | 1.051× | — |
| Distance::NGram | 1.169 | 1.187 | 1.127 | 1.015× | 0.964× | — |
| Etc::CacheSimulation | 0.822 | 0.798 | 0.815 | 0.971× | 0.988× | — |
| Etc::GameOfLife | 1.124 | 1.151 | 1.106 | 1.029× | 0.988× | — |
| Etc::LogParser | 0.465 | 1.210 | 0.439 | 2.574× | 0.946× | gcc |
| Etc::NeuralNet | 0.786 | 0.726 | 0.710 | 0.924× | 0.902× | — |
| Etc::Sieve | 2.467 | 3.147 | 2.441 | 1.279× | 0.995× | — |
| Etc::TextRaytracer | 0.634 | 0.636 | 0.828 | 0.999× | 1.305× | — |
| Etc::Words | 0.923 | 0.902 | 0.905 | 0.981× | 0.981× | — |
| Graph::AStar | 0.799 | 0.937 | 0.849 | 1.242× | 1.006× | gcc, clang |
| Graph::BFS | 0.662 | 0.613 | 0.638 | 0.934× | 0.914× | clang |
| Graph::DFS | 0.849 | 0.799 | 0.895 | 0.974× | 0.937× | gcc, clang |
| Hash::CRC32 | 0.213 | 0.716 | 1.005 | 3.364× | 4.721× | — |
| Hash::SHA256 | 0.361 | 0.914 | 0.779 | 2.533× | 2.157× | — |
| Json::Generate | 0.861 | 0.868 | 0.863 | 1.009× | 1.002× | — |
| Json::ParseDom | 0.994 | 0.981 | 0.978 | 0.985× | 0.983× | — |
| Json::ParseMapping | 0.948 | 0.931 | 0.931 | 0.982× | 0.981× | — |
| Matmul::Single | 0.766 | 0.758 | 0.769 | 1.000× | 1.011× | — |
| Matmul::T16 | 1.651 | 1.654 | 1.635 | 1.004× | 0.990× | gcc |
| Matmul::T4 | 0.786 | 0.780 | 0.780 | 0.994× | 0.993× | — |
| Matmul::T8 | 0.844 | 0.857 | 0.844 | 1.012× | 1.003× | — |
| Maze::AStar | 0.887 | 0.838 | 0.845 | 0.950× | 0.946× | clang |
| Maze::BFS | 0.718 | 0.712 | 0.763 | 0.999× | 1.060× | — |
| Maze::Generator | 0.946 | 0.966 | 1.277 | 1.087× | 1.178× | gcc, clang |
| Sort::Merge | 0.733 | 1.056 | 0.849 | 1.441× | 1.157× | — |
| Sort::Quick | 1.105 | 1.145 | 1.124 | 1.036× | 1.017× | — |
| Sort::Self | 1.160 | 1.083 | 1.101 | 0.934× | 0.949× | — |
| Template::Parse | 1.122 | 1.054 | 1.123 | 0.951× | 1.004× | clang |
| Template::Regex | 0.985 | 0.960 | 1.107 | 0.977× | 1.129× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.014×.
Compile clang A/A CPU ratio: 0.990×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.8 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50567680370)
