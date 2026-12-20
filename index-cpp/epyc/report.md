# index-cpp benchmarks

Compiler checkout: `d108bbbd621fc5c84179950cbcf1fe19645076b3` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.061× | 1.042× |
| Compile CPU | 6.370× | 5.153× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,194 | 234,616 |
| gcc | 540,112 | 280,921 | 486,004 |
| clang | 513,720 | 264,561 | 319,254 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.883 | 0.691 | 0.724 | 0.802× | 0.833× | gcc |
| Base64::Encode | 0.921 | 0.895 | 0.682 | 0.959× | 0.743× | gcc, clang |
| Binarytrees::Arena | 1.618 | 1.649 | 1.637 | 1.023× | 0.990× | clang |
| Binarytrees::Obj | 0.710 | 0.649 | 0.738 | 0.907× | 1.059× | gcc |
| Brainfuck::Array | 1.020 | 1.402 | 1.249 | 1.371× | 1.228× | clang |
| Brainfuck::Recursion | 0.881 | 0.738 | 0.854 | 0.834× | 0.968× | gcc |
| CLBG::Fannkuchredux | 0.797 | 0.772 | 0.819 | 0.957× | 1.041× | gcc, clang |
| CLBG::Mandelbrot | 0.873 | 0.851 | 0.881 | 0.966× | 1.008× | gcc |
| CLBG::Nbody | 0.649 | 0.637 | 0.641 | 0.988× | 0.977× | gcc |
| CLBG::Spectralnorm | 0.667 | 0.730 | 1.016 | 1.101× | 1.537× | gcc |
| CSV::Parse | 0.619 | 0.603 | 0.649 | 0.964× | 1.070× | clang |
| Calculator::Ast | 0.585 | 0.609 | 0.583 | 1.023× | 0.998× | gcc, clang |
| Calculator::Interpreter | 0.845 | 0.752 | 0.810 | 0.913× | 0.938× | clang |
| Compress::ArithDecode | 0.685 | 0.673 | 1.231 | 0.979× | 1.798× | gcc, clang |
| Compress::ArithEncode | 0.798 | 0.784 | 0.806 | 0.966× | 1.004× | gcc, clang |
| Compress::BWTDecode | 0.428 | 0.420 | 0.417 | 0.980× | 0.974× | gcc |
| Compress::BWTEncode | 0.635 | 0.613 | 0.727 | 0.971× | 1.168× | — |
| Compress::HuffDecode | 0.300 | 0.386 | 0.263 | 1.266× | 0.887× | gcc |
| Compress::HuffEncode | 0.549 | 0.512 | 0.706 | 0.934× | 1.265× | gcc, clang |
| Compress::LZWDecode | 0.411 | 0.423 | 0.403 | 1.033× | 0.980× | clang |
| Compress::LZWEncode | 0.751 | 0.741 | 0.767 | 0.987× | 1.030× | — |
| Distance::Jaro | 0.929 | 0.927 | 0.899 | 0.998× | 0.974× | clang |
| Distance::NGram | 0.901 | 0.894 | 0.873 | 0.993× | 0.967× | clang |
| Etc::CacheSimulation | 0.640 | 0.630 | 0.647 | 0.976× | 1.002× | gcc, clang |
| Etc::GameOfLife | 1.018 | 0.766 | 0.851 | 0.847× | 0.658× | gcc, clang |
| Etc::LogParser | 0.324 | 0.864 | 0.286 | 2.448× | 0.929× | gcc, clang |
| Etc::NeuralNet | 0.736 | 0.606 | 0.598 | 0.820× | 0.842× | gcc, clang |
| Etc::Sieve | 0.948 | 1.274 | 0.867 | 1.340× | 0.913× | — |
| Etc::TextRaytracer | 0.608 | 0.587 | 0.726 | 0.940× | 1.208× | — |
| Etc::Words | 0.746 | 0.703 | 0.769 | 0.958× | 1.013× | gcc |
| Graph::AStar | 0.954 | 1.087 | 0.932 | 1.165× | 0.968× | gcc |
| Graph::BFS | 1.196 | 1.339 | 1.208 | 1.128× | 0.984× | — |
| Graph::DFS | 1.179 | 1.118 | 1.151 | 0.970× | 0.956× | gcc |
| Hash::CRC32 | 0.212 | 0.585 | 0.665 | 2.761× | 3.109× | clang |
| Hash::SHA256 | 0.474 | 0.907 | 0.930 | 1.916× | 1.966× | gcc, clang |
| Json::Generate | 0.687 | 0.669 | 0.673 | 0.968× | 0.984× | gcc |
| Json::ParseDom | 0.781 | 0.754 | 0.754 | 0.963× | 0.969× | — |
| Json::ParseMapping | 0.747 | 0.711 | 0.716 | 0.944× | 0.966× | clang |
| Matmul::Single | 0.633 | 0.630 | 0.631 | 0.999× | 0.990× | — |
| Matmul::T16 | 1.307 | 1.308 | 1.348 | 1.007× | 1.037× | gcc |
| Matmul::T4 | 0.646 | 0.639 | 0.645 | 0.996× | 0.992× | — |
| Matmul::T8 | 0.662 | 0.667 | 0.697 | 1.020× | 1.033× | — |
| Maze::AStar | 1.215 | 1.095 | 1.325 | 1.063× | 1.089× | gcc, clang |
| Maze::BFS | 1.096 | 0.991 | 1.121 | 1.029× | 0.999× | clang |
| Maze::Generator | 1.228 | 1.199 | 1.201 | 0.971× | 0.983× | gcc, clang |
| Sort::Merge | 0.645 | 0.941 | 0.685 | 1.460× | 1.067× | gcc |
| Sort::Quick | 1.106 | 1.043 | 1.078 | 0.946× | 0.973× | gcc |
| Sort::Self | 1.075 | 1.030 | 1.036 | 0.962× | 0.961× | gcc |
| Template::Parse | 0.811 | 0.820 | 1.079 | 1.071× | 0.859× | gcc, clang |
| Template::Regex | 0.865 | 0.982 | 1.051 | 1.308× | 1.023× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.011×.
Compile clang A/A CPU ratio: 0.983×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50647166146)
