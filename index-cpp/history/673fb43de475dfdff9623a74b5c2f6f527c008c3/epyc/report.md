# index-cpp benchmarks

Compiler checkout: `673fb43de475dfdff9623a74b5c2f6f527c008c3` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.068× | 1.060× |
| Compile CPU | 6.422× | 5.873× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,084 |
| gcc | 540,112 | 280,921 | 486,028 |
| clang | 513,720 | 264,561 | 319,250 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.415 | 1.176 | 1.187 | 0.831× | 0.839× | — |
| Base64::Encode | 1.714 | 1.406 | 1.260 | 0.822× | 0.734× | — |
| Binarytrees::Arena | 2.386 | 2.365 | 2.445 | 0.988× | 1.025× | — |
| Binarytrees::Obj | 1.385 | 1.321 | 1.474 | 0.960× | 1.072× | clang |
| Brainfuck::Array | 2.466 | 2.808 | 2.822 | 1.140× | 1.147× | clang |
| Brainfuck::Recursion | 1.736 | 1.735 | 1.712 | 1.003× | 0.957× | gcc |
| CLBG::Fannkuchredux | 0.994 | 1.157 | 0.980 | 1.164× | 0.987× | — |
| CLBG::Mandelbrot | 1.364 | 1.349 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.034 | 1.057 | 1.058 | 1.020× | 1.022× | — |
| CLBG::Spectralnorm | 1.094 | 1.140 | 1.738 | 1.041× | 1.589× | — |
| CSV::Parse | 1.109 | 1.065 | 1.147 | 0.962× | 1.035× | — |
| Calculator::Ast | 0.986 | 0.972 | 0.984 | 0.982× | 0.996× | — |
| Calculator::Interpreter | 1.294 | 1.236 | 1.333 | 0.957× | 1.025× | — |
| Compress::ArithDecode | 0.950 | 0.944 | 1.600 | 0.993× | 1.684× | — |
| Compress::ArithEncode | 0.994 | 0.979 | 1.110 | 0.985× | 1.117× | — |
| Compress::BWTDecode | 0.636 | 0.645 | 0.653 | 1.014× | 1.029× | — |
| Compress::BWTEncode | 1.178 | 1.126 | 1.353 | 0.961× | 1.154× | — |
| Compress::HuffDecode | 0.611 | 0.774 | 0.512 | 1.268× | 0.843× | — |
| Compress::HuffEncode | 0.948 | 1.230 | 1.031 | 1.299× | 1.089× | clang |
| Compress::LZWDecode | 0.748 | 0.736 | 0.706 | 0.989× | 0.941× | — |
| Compress::LZWEncode | 1.329 | 1.272 | 1.300 | 0.952× | 0.984× | — |
| Distance::Jaro | 1.220 | 1.170 | 1.147 | 0.960× | 0.942× | — |
| Distance::NGram | 1.345 | 1.316 | 1.284 | 0.974× | 0.949× | — |
| Etc::CacheSimulation | 1.103 | 1.093 | 1.109 | 0.986× | 1.005× | — |
| Etc::GameOfLife | 1.105 | 1.086 | 1.152 | 0.977× | 1.046× | — |
| Etc::LogParser | 0.685 | 1.950 | 0.657 | 2.863× | 0.954× | — |
| Etc::NeuralNet | 1.241 | 1.159 | 1.205 | 0.931× | 0.968× | gcc |
| Etc::Sieve | 1.535 | 1.809 | 1.369 | 1.277× | 0.925× | — |
| Etc::TextRaytracer | 0.978 | 1.022 | 1.337 | 1.041× | 1.369× | — |
| Etc::Words | 1.312 | 1.272 | 1.316 | 0.968× | 0.996× | — |
| Graph::AStar | 1.051 | 1.256 | 1.008 | 1.203× | 0.962× | — |
| Graph::BFS | 1.206 | 1.055 | 1.008 | 0.869× | 0.827× | clang |
| Graph::DFS | 1.187 | 1.082 | 1.147 | 0.912× | 0.954× | — |
| Hash::CRC32 | 0.293 | 0.804 | 0.914 | 2.746× | 3.121× | — |
| Hash::SHA256 | 0.451 | 1.473 | 1.378 | 3.260× | 3.054× | — |
| Json::Generate | 1.129 | 1.139 | 1.117 | 1.005× | 0.989× | — |
| Json::ParseDom | 1.249 | 1.184 | 1.175 | 0.949× | 0.940× | — |
| Json::ParseMapping | 1.188 | 1.126 | 1.121 | 0.949× | 0.940× | — |
| Matmul::Single | 1.378 | 1.381 | 1.378 | 1.002× | 1.000× | — |
| Matmul::T16 | 2.630 | 2.627 | 2.617 | 0.998× | 0.999× | — |
| Matmul::T4 | 1.351 | 1.349 | 1.350 | 0.999× | 0.998× | — |
| Matmul::T8 | 1.373 | 1.375 | 1.373 | 0.995× | 1.002× | — |
| Maze::AStar | 1.110 | 0.962 | 1.050 | 0.866× | 0.965× | clang |
| Maze::BFS | 1.106 | 1.081 | 1.076 | 0.977× | 0.956× | gcc |
| Maze::Generator | 1.139 | 1.191 | 1.173 | 1.050× | 1.029× | — |
| Sort::Merge | 0.851 | 1.125 | 1.023 | 1.319× | 1.203× | — |
| Sort::Quick | 1.308 | 1.231 | 1.250 | 0.940× | 0.953× | — |
| Sort::Self | 1.270 | 1.205 | 1.228 | 0.949× | 0.967× | — |
| Template::Parse | 1.177 | 1.129 | 1.144 | 0.957× | 0.972× | gcc, clang |
| Template::Regex | 1.284 | 1.246 | 1.406 | 0.948× | 1.101× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.991×.
Compile clang A/A CPU ratio: 0.991×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.16.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51842999843)
