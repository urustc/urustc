# index-cpp benchmarks

Compiler checkout: `3b71d8107985c128f1ca293f179417a0be0dde18` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.070× | 1.065× |
| Compile CPU | 6.398× | 5.795× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,368 |
| gcc | 540,112 | 280,921 | 486,016 |
| clang | 513,720 | 264,561 | 319,346 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.406 | 1.206 | 1.216 | 0.857× | 0.865× | — |
| Base64::Encode | 1.769 | 1.460 | 1.304 | 0.828× | 0.738× | — |
| Binarytrees::Arena | 2.357 | 2.416 | 2.495 | 1.023× | 1.059× | — |
| Binarytrees::Obj | 1.402 | 1.381 | 1.535 | 0.978× | 1.106× | — |
| Brainfuck::Array | 2.563 | 2.808 | 2.843 | 1.091× | 1.099× | clang |
| Brainfuck::Recursion | 1.778 | 1.738 | 1.716 | 0.985× | 0.979× | clang |
| CLBG::Fannkuchredux | 0.997 | 1.138 | 0.983 | 1.133× | 0.982× | — |
| CLBG::Mandelbrot | 1.363 | 1.349 | 1.334 | 0.990× | 0.978× | — |
| CLBG::Nbody | 1.036 | 1.055 | 1.058 | 1.018× | 1.020× | — |
| CLBG::Spectralnorm | 1.093 | 1.139 | 1.733 | 1.043× | 1.585× | — |
| CSV::Parse | 1.184 | 1.075 | 1.128 | 0.911× | 0.952× | — |
| Calculator::Ast | 1.005 | 0.965 | 0.979 | 0.957× | 0.976× | — |
| Calculator::Interpreter | 1.438 | 1.369 | 1.446 | 0.927× | 1.027× | clang |
| Compress::ArithDecode | 0.942 | 0.946 | 1.601 | 1.006× | 1.702× | — |
| Compress::ArithEncode | 1.073 | 0.979 | 1.109 | 0.912× | 1.035× | — |
| Compress::BWTDecode | 0.647 | 0.659 | 0.663 | 1.015× | 1.021× | — |
| Compress::BWTEncode | 1.135 | 1.141 | 1.368 | 1.001× | 1.205× | — |
| Compress::HuffDecode | 0.609 | 0.779 | 0.518 | 1.279× | 0.847× | — |
| Compress::HuffEncode | 0.978 | 1.228 | 1.034 | 1.253× | 1.058× | — |
| Compress::LZWDecode | 0.744 | 0.737 | 0.702 | 0.994× | 0.943× | — |
| Compress::LZWEncode | 1.344 | 1.286 | 1.301 | 0.954× | 0.974× | — |
| Distance::Jaro | 1.207 | 1.170 | 1.146 | 0.969× | 0.949× | — |
| Distance::NGram | 1.357 | 1.317 | 1.284 | 0.972× | 0.947× | — |
| Etc::CacheSimulation | 1.122 | 1.088 | 1.119 | 0.972× | 1.001× | clang |
| Etc::GameOfLife | 1.324 | 1.252 | 1.274 | 0.940× | 0.971× | — |
| Etc::LogParser | 0.520 | 1.983 | 0.655 | 3.793× | 1.259× | — |
| Etc::NeuralNet | 1.247 | 1.107 | 1.083 | 0.886× | 0.864× | gcc, clang |
| Etc::Sieve | 1.558 | 2.005 | 1.571 | 1.287× | 1.003× | — |
| Etc::TextRaytracer | 1.044 | 1.016 | 1.337 | 0.972× | 1.281× | — |
| Etc::Words | 1.320 | 1.282 | 1.325 | 0.964× | 1.013× | — |
| Graph::AStar | 1.159 | 1.322 | 1.071 | 1.144× | 0.923× | — |
| Graph::BFS | 1.537 | 1.260 | 1.176 | 0.812× | 0.770× | — |
| Graph::DFS | 1.383 | 1.183 | 1.250 | 0.856× | 0.901× | — |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.452 | 1.474 | 1.379 | 3.261× | 3.053× | — |
| Json::Generate | 1.146 | 1.145 | 1.123 | 0.998× | 0.977× | — |
| Json::ParseDom | 1.266 | 1.183 | 1.199 | 0.933× | 0.951× | — |
| Json::ParseMapping | 1.203 | 1.123 | 1.142 | 0.935× | 0.953× | — |
| Matmul::Single | 1.380 | 1.385 | 1.382 | 1.004× | 1.001× | — |
| Matmul::T16 | 2.615 | 2.633 | 2.627 | 1.003× | 1.012× | — |
| Matmul::T4 | 1.353 | 1.351 | 1.351 | 0.999× | 0.999× | — |
| Matmul::T8 | 1.371 | 1.370 | 1.372 | 1.001× | 1.001× | — |
| Maze::AStar | 1.421 | 1.298 | 1.460 | 0.916× | 1.033× | — |
| Maze::BFS | 1.486 | 1.671 | 1.689 | 1.127× | 1.169× | — |
| Maze::Generator | 1.250 | 1.329 | 1.270 | 1.056× | 1.026× | clang |
| Sort::Merge | 0.861 | 1.129 | 1.026 | 1.311× | 1.192× | — |
| Sort::Quick | 1.347 | 1.232 | 1.250 | 0.915× | 0.929× | — |
| Sort::Self | 1.258 | 1.206 | 1.228 | 0.958× | 0.975× | — |
| Template::Parse | 1.618 | 1.669 | 1.622 | 1.005× | 1.043× | gcc, clang |
| Template::Regex | 1.503 | 1.591 | 1.728 | 1.050× | 1.180× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.995×.
Compile clang A/A CPU ratio: 1.000×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49231396938)
