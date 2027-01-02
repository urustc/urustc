# index-cpp benchmarks

Compiler checkout: `0348852301b82bcf248203ae0fa399e240973fb2` · CPU: Intel(R) Xeon(R) 6973P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.094× | 1.089× |
| Compile CPU | 6.247× | 5.042× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 300,498 | 234,996 |
| gcc | 540,112 | 280,921 | 486,156 |
| clang | 513,720 | 264,561 | 319,184 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.788 | 0.750 | 0.830 | 0.939× | 0.961× | gcc, clang |
| Base64::Encode | 0.873 | 0.952 | 0.790 | 1.102× | 0.870× | gcc, clang |
| Binarytrees::Arena | 2.242 | 2.216 | 2.300 | 0.988× | 1.001× | gcc |
| Binarytrees::Obj | 0.958 | 0.941 | 1.274 | 1.033× | 1.305× | gcc |
| Brainfuck::Array | 1.469 | 1.564 | 1.621 | 1.064× | 1.094× | gcc, clang |
| Brainfuck::Recursion | 1.085 | 1.118 | 1.332 | 1.021× | 1.220× | gcc |
| CLBG::Fannkuchredux | 0.847 | 0.899 | 0.803 | 1.091× | 0.975× | — |
| CLBG::Mandelbrot | 0.897 | 0.925 | 0.904 | 1.015× | 1.009× | gcc |
| CLBG::Nbody | 0.612 | 0.582 | 0.594 | 0.949× | 0.960× | — |
| CLBG::Spectralnorm | 0.854 | 0.899 | 1.258 | 1.061× | 1.516× | gcc, clang |
| CSV::Parse | 0.786 | 0.732 | 0.869 | 0.921× | 1.090× | clang |
| Calculator::Ast | 0.882 | 0.776 | 0.825 | 0.911× | 0.921× | gcc, clang |
| Calculator::Interpreter | 1.265 | 1.111 | 1.310 | 0.957× | 0.958× | — |
| Compress::ArithDecode | 0.877 | 0.959 | 1.413 | 1.036× | 1.603× | gcc |
| Compress::ArithEncode | 0.991 | 0.930 | 1.018 | 0.897× | 1.033× | — |
| Compress::BWTDecode | 1.230 | 1.230 | 1.224 | 0.999× | 0.994× | gcc, clang |
| Compress::BWTEncode | 0.764 | 0.747 | 0.863 | 0.954× | 1.125× | gcc, clang |
| Compress::HuffDecode | 0.373 | 0.679 | 0.362 | 1.822× | 0.969× | gcc |
| Compress::HuffEncode | 0.724 | 0.899 | 0.781 | 1.240× | 1.079× | gcc, clang |
| Compress::LZWDecode | 0.546 | 0.534 | 0.518 | 1.007× | 0.945× | gcc, clang |
| Compress::LZWEncode | 0.890 | 0.883 | 0.954 | 0.988× | 1.075× | gcc |
| Distance::Jaro | 1.082 | 1.109 | 1.148 | 1.020× | 1.049× | clang |
| Distance::NGram | 1.091 | 1.122 | 1.127 | 1.034× | 0.995× | — |
| Etc::CacheSimulation | 0.751 | 0.735 | 0.758 | 0.947× | 1.005× | gcc, clang |
| Etc::GameOfLife | 1.101 | 1.109 | 1.094 | 1.012× | 0.992× | — |
| Etc::LogParser | 0.408 | 1.167 | 0.409 | 2.843× | 0.994× | gcc |
| Etc::NeuralNet | 0.736 | 0.675 | 0.659 | 0.914× | 0.900× | gcc, clang |
| Etc::Sieve | 2.346 | 3.009 | 2.317 | 1.286× | 0.978× | clang |
| Etc::TextRaytracer | 0.593 | 0.589 | 0.770 | 1.006× | 1.300× | — |
| Etc::Words | 0.871 | 0.843 | 0.852 | 0.965× | 0.975× | gcc, clang |
| Graph::AStar | 0.998 | 1.200 | 1.068 | 1.200× | 1.068× | — |
| Graph::BFS | 0.950 | 0.816 | 0.944 | 0.949× | 0.953× | gcc, clang |
| Graph::DFS | 1.038 | 0.986 | 1.027 | 0.902× | 0.988× | gcc, clang |
| Hash::CRC32 | 0.202 | 0.665 | 0.966 | 3.350× | 4.743× | clang |
| Hash::SHA256 | 0.334 | 0.850 | 0.731 | 2.514× | 2.165× | gcc, clang |
| Json::Generate | 0.800 | 0.831 | 0.796 | 1.040× | 0.980× | — |
| Json::ParseDom | 0.937 | 0.935 | 0.907 | 0.991× | 0.975× | gcc |
| Json::ParseMapping | 0.875 | 0.885 | 0.871 | 1.005× | 0.990× | gcc, clang |
| Matmul::Single | 0.696 | 0.694 | 0.712 | 0.993× | 1.038× | gcc, clang |
| Matmul::T16 | 1.520 | 1.510 | 1.512 | 0.994× | 1.013× | — |
| Matmul::T4 | 0.727 | 0.718 | 0.754 | 0.986× | 1.003× | gcc, clang |
| Matmul::T8 | 0.776 | 0.792 | 0.779 | 1.037× | 0.968× | gcc |
| Maze::AStar | 1.636 | 1.221 | 1.510 | 0.917× | 0.927× | gcc, clang |
| Maze::BFS | 0.714 | 0.682 | 0.774 | 1.010× | 1.052× | clang |
| Maze::Generator | 1.537 | 1.631 | 1.929 | 1.205× | 1.249× | gcc, clang |
| Sort::Merge | 0.690 | 0.984 | 0.798 | 1.340× | 1.147× | gcc |
| Sort::Quick | 1.038 | 1.087 | 1.056 | 1.087× | 1.069× | gcc |
| Sort::Self | 1.106 | 1.047 | 1.029 | 0.927× | 0.945× | gcc, clang |
| Template::Parse | 1.445 | 1.328 | 1.380 | 0.921× | 0.949× | clang |
| Template::Regex | 0.885 | 0.974 | 1.059 | 1.078× | 1.168× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.991×.
Compile clang A/A CPU ratio: 0.991×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53267618561)
