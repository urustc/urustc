# index-cpp benchmarks

Compiler checkout: `6a48f5910f0da77a36c26d3ed7281330942deaf7` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.062× | 1.051× |
| Compile CPU | 6.493× | 5.425× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 598,272 | 301,970 | 234,706 |
| gcc | 540,112 | 280,921 | 486,056 |
| clang | 513,720 | 264,561 | 319,058 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.213 | 0.958 | 0.991 | 0.792× | 0.824× | — |
| Base64::Encode | 1.396 | 1.212 | 1.000 | 0.863× | 0.727× | — |
| Binarytrees::Arena | 2.135 | 2.178 | 2.136 | 1.020× | 1.003× | — |
| Binarytrees::Obj | 2.085 | 1.970 | 2.059 | 0.933× | 0.978× | — |
| Brainfuck::Array | 1.558 | 2.143 | 1.589 | 1.353× | 1.087× | gcc, clang |
| Brainfuck::Recursion | 1.177 | 1.176 | 1.149 | 1.004× | 1.001× | — |
| CLBG::Fannkuchredux | 0.932 | 0.972 | 0.897 | 1.043× | 0.984× | — |
| CLBG::Mandelbrot | 1.233 | 1.171 | 1.115 | 0.950× | 0.905× | — |
| CLBG::Nbody | 0.890 | 0.891 | 0.895 | 1.001× | 1.006× | — |
| CLBG::Spectralnorm | 0.892 | 0.926 | 1.577 | 1.038× | 1.765× | — |
| CSV::Parse | 0.876 | 0.823 | 0.903 | 0.940× | 1.031× | — |
| Calculator::Ast | 0.808 | 0.752 | 0.791 | 0.928× | 0.977× | clang |
| Calculator::Interpreter | 1.290 | 1.152 | 1.148 | 0.883× | 0.954× | gcc |
| Compress::ArithDecode | 0.890 | 0.813 | 1.395 | 0.915× | 1.568× | — |
| Compress::ArithEncode | 0.869 | 0.855 | 0.952 | 0.985× | 1.094× | — |
| Compress::BWTDecode | 0.544 | 0.544 | 0.559 | 0.996× | 1.032× | — |
| Compress::BWTEncode | 0.899 | 0.855 | 0.984 | 0.948× | 1.096× | — |
| Compress::HuffDecode | 0.469 | 0.599 | 0.413 | 1.273× | 0.882× | — |
| Compress::HuffEncode | 0.793 | 0.776 | 0.918 | 0.977× | 1.161× | — |
| Compress::LZWDecode | 0.595 | 0.615 | 0.565 | 1.038× | 0.956× | — |
| Compress::LZWEncode | 0.996 | 0.982 | 0.996 | 0.990× | 1.006× | — |
| Distance::Jaro | 1.025 | 1.050 | 0.978 | 1.021× | 0.956× | — |
| Distance::NGram | 1.095 | 1.078 | 1.054 | 0.977× | 0.963× | — |
| Etc::CacheSimulation | 0.888 | 0.883 | 0.889 | 1.001× | 1.003× | — |
| Etc::GameOfLife | 1.281 | 1.203 | 1.043 | 0.941× | 0.960× | gcc |
| Etc::LogParser | 0.548 | 1.701 | 0.522 | 3.114× | 0.959× | gcc |
| Etc::NeuralNet | 0.964 | 0.829 | 0.817 | 0.806× | 0.801× | clang |
| Etc::Sieve | 1.181 | 1.563 | 1.190 | 1.321× | 1.010× | — |
| Etc::TextRaytracer | 0.831 | 0.883 | 1.061 | 1.067× | 1.276× | — |
| Etc::Words | 1.001 | 0.962 | 1.005 | 0.961× | 1.004× | — |
| Graph::AStar | 1.046 | 1.256 | 0.989 | 1.208× | 0.973× | — |
| Graph::BFS | 1.823 | 1.373 | 1.134 | 0.737× | 0.673× | clang |
| Graph::DFS | 1.367 | 1.243 | 1.228 | 0.896× | 0.927× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.383 | 1.171 | 1.178 | 3.047× | 3.069× | — |
| Json::Generate | 0.792 | 0.783 | 0.782 | 0.991× | 0.997× | — |
| Json::ParseDom | 0.926 | 0.921 | 0.893 | 0.994× | 0.961× | — |
| Json::ParseMapping | 0.883 | 0.875 | 0.853 | 0.998× | 0.969× | — |
| Matmul::Single | 1.188 | 1.185 | 1.186 | 0.995× | 1.001× | — |
| Matmul::T16 | 2.314 | 2.330 | 2.303 | 1.006× | 1.002× | — |
| Matmul::T4 | 1.165 | 1.169 | 1.164 | 1.003× | 1.001× | — |
| Matmul::T8 | 1.204 | 1.202 | 1.199 | 1.000× | 1.000× | — |
| Maze::AStar | 1.361 | 1.350 | 1.196 | 0.953× | 1.040× | gcc |
| Maze::BFS | 1.274 | 1.337 | 0.958 | 0.975× | 0.975× | gcc |
| Maze::Generator | 1.337 | 1.377 | 1.263 | 1.008× | 1.005× | clang |
| Sort::Merge | 0.738 | 0.988 | 0.879 | 1.339× | 1.192× | — |
| Sort::Quick | 1.114 | 1.086 | 1.099 | 0.974× | 0.988× | — |
| Sort::Self | 1.083 | 1.041 | 1.058 | 0.961× | 0.976× | — |
| Template::Parse | 1.315 | 1.507 | 0.969 | 1.014× | 1.060× | gcc |
| Template::Regex | 1.179 | 1.345 | 1.140 | 1.056× | 1.121× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.005×.
Compile clang A/A CPU ratio: 1.015×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.9 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50585718305)
