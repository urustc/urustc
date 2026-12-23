# index-cpp benchmarks

Compiler checkout: `e0587e98bfd0134f26d4345c32466593186ebf33` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.067× | 1.059× |
| Compile CPU | 6.340× | 5.802× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,322 | 234,596 |
| gcc | 540,112 | 280,921 | 485,982 |
| clang | 513,720 | 264,561 | 319,412 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.429 | 1.193 | 1.202 | 0.835× | 0.841× | — |
| Base64::Encode | 1.744 | 1.435 | 1.281 | 0.826× | 0.730× | — |
| Binarytrees::Arena | 2.429 | 2.409 | 2.479 | 0.990× | 1.025× | — |
| Binarytrees::Obj | 1.447 | 1.421 | 1.688 | 0.994× | 1.159× | gcc, clang |
| Brainfuck::Array | 2.522 | 2.807 | 2.865 | 1.106× | 1.112× | — |
| Brainfuck::Recursion | 1.737 | 1.736 | 1.708 | 1.000× | 0.982× | — |
| CLBG::Fannkuchredux | 0.964 | 1.139 | 0.974 | 1.180× | 1.005× | — |
| CLBG::Mandelbrot | 1.365 | 1.349 | 1.334 | 0.988× | 0.978× | — |
| CLBG::Nbody | 1.036 | 1.055 | 1.055 | 1.017× | 1.016× | — |
| CLBG::Spectralnorm | 1.098 | 1.139 | 1.735 | 1.036× | 1.582× | — |
| CSV::Parse | 1.105 | 1.071 | 1.126 | 0.965× | 1.021× | — |
| Calculator::Ast | 0.986 | 0.959 | 0.986 | 0.977× | 1.001× | — |
| Calculator::Interpreter | 1.365 | 1.288 | 1.385 | 0.946× | 1.010× | gcc |
| Compress::ArithDecode | 0.955 | 0.945 | 1.601 | 0.988× | 1.678× | — |
| Compress::ArithEncode | 1.014 | 0.980 | 1.107 | 0.965× | 1.093× | — |
| Compress::BWTDecode | 0.647 | 0.646 | 0.657 | 1.000× | 1.015× | — |
| Compress::BWTEncode | 1.185 | 1.112 | 1.356 | 0.950× | 1.143× | gcc |
| Compress::HuffDecode | 0.616 | 0.778 | 0.514 | 1.263× | 0.833× | — |
| Compress::HuffEncode | 0.989 | 1.228 | 1.030 | 1.242× | 1.043× | — |
| Compress::LZWDecode | 0.732 | 0.732 | 0.702 | 1.003× | 0.958× | — |
| Compress::LZWEncode | 1.338 | 1.285 | 1.302 | 0.966× | 0.976× | — |
| Distance::Jaro | 1.194 | 1.170 | 1.147 | 0.980× | 0.961× | — |
| Distance::NGram | 1.348 | 1.314 | 1.286 | 0.973× | 0.957× | — |
| Etc::CacheSimulation | 1.107 | 1.095 | 1.121 | 0.991× | 1.011× | gcc |
| Etc::GameOfLife | 1.210 | 1.158 | 1.208 | 0.960× | 0.984× | gcc |
| Etc::LogParser | 0.671 | 1.971 | 0.663 | 2.895× | 1.039× | gcc, clang |
| Etc::NeuralNet | 1.242 | 1.101 | 1.082 | 0.886× | 0.828× | gcc |
| Etc::Sieve | 1.540 | 1.825 | 1.465 | 1.292× | 0.994× | gcc |
| Etc::TextRaytracer | 0.979 | 1.017 | 1.338 | 1.041× | 1.367× | — |
| Etc::Words | 1.329 | 1.283 | 1.335 | 0.970× | 0.995× | — |
| Graph::AStar | 1.090 | 1.310 | 1.063 | 1.199× | 0.977× | — |
| Graph::BFS | 1.531 | 1.227 | 1.156 | 0.796× | 0.746× | gcc |
| Graph::DFS | 1.325 | 1.186 | 1.244 | 0.902× | 0.932× | — |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.746× | 3.121× | — |
| Hash::SHA256 | 0.452 | 1.475 | 1.377 | 3.260× | 3.050× | — |
| Json::Generate | 1.131 | 1.145 | 1.111 | 1.016× | 0.984× | — |
| Json::ParseDom | 1.224 | 1.169 | 1.187 | 0.955× | 0.970× | — |
| Json::ParseMapping | 1.167 | 1.114 | 1.129 | 0.952× | 0.968× | — |
| Matmul::Single | 1.381 | 1.385 | 1.381 | 1.002× | 1.000× | — |
| Matmul::T16 | 2.623 | 2.616 | 2.630 | 0.995× | 1.008× | — |
| Matmul::T4 | 1.353 | 1.352 | 1.351 | 0.999× | 0.999× | — |
| Matmul::T8 | 1.371 | 1.368 | 1.375 | 0.999× | 1.001× | — |
| Maze::AStar | 1.289 | 1.155 | 1.297 | 0.887× | 0.991× | gcc, clang |
| Maze::BFS | 1.345 | 1.410 | 1.448 | 1.044× | 1.030× | gcc, clang |
| Maze::Generator | 1.249 | 1.280 | 1.255 | 1.014× | 1.010× | gcc, clang |
| Sort::Merge | 0.857 | 1.124 | 1.023 | 1.311× | 1.192× | — |
| Sort::Quick | 1.298 | 1.230 | 1.250 | 0.948× | 0.963× | — |
| Sort::Self | 1.272 | 1.205 | 1.227 | 0.947× | 0.964× | — |
| Template::Parse | 1.293 | 1.252 | 1.292 | 0.981× | 0.963× | gcc, clang |
| Template::Regex | 1.370 | 1.316 | 1.531 | 0.983× | 1.132× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.988×.
Compile clang A/A CPU ratio: 1.001×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.9 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51314049146)
