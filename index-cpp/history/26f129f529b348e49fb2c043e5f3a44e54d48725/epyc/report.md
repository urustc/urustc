# index-cpp benchmarks

Compiler checkout: `26f129f529b348e49fb2c043e5f3a44e54d48725` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.073× | 1.062× |
| Compile CPU | 6.518× | 5.423× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,340 |
| gcc | 540,112 | 280,921 | 486,056 |
| clang | 513,720 | 264,561 | 319,174 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.502 | 1.220 | 1.282 | 0.812× | 0.854× | — |
| Base64::Encode | 1.771 | 1.526 | 1.282 | 0.862× | 0.723× | — |
| Binarytrees::Arena | 2.556 | 2.694 | 2.652 | 1.056× | 1.039× | — |
| Binarytrees::Obj | 2.373 | 2.244 | 2.383 | 0.966× | 1.000× | gcc |
| Brainfuck::Array | 1.985 | 2.751 | 1.938 | 1.413× | 1.013× | gcc, clang |
| Brainfuck::Recursion | 1.518 | 1.518 | 1.480 | 0.998× | 0.972× | — |
| CLBG::Fannkuchredux | 1.164 | 1.256 | 1.168 | 1.092× | 1.006× | — |
| CLBG::Mandelbrot | 1.583 | 1.509 | 1.438 | 0.954× | 0.909× | — |
| CLBG::Nbody | 1.146 | 1.149 | 1.153 | 1.003× | 1.007× | — |
| CLBG::Spectralnorm | 1.148 | 1.175 | 1.991 | 1.027× | 1.744× | — |
| CSV::Parse | 1.162 | 1.056 | 1.157 | 0.909× | 0.994× | gcc |
| Calculator::Ast | 1.032 | 0.955 | 1.004 | 0.925× | 0.971× | — |
| Calculator::Interpreter | 1.542 | 1.440 | 1.564 | 0.921× | 1.014× | gcc |
| Compress::ArithDecode | 1.060 | 1.049 | 1.799 | 0.991× | 1.692× | — |
| Compress::ArithEncode | 1.197 | 1.102 | 1.228 | 0.921× | 1.025× | — |
| Compress::BWTDecode | 0.714 | 0.695 | 0.722 | 0.974× | 1.010× | — |
| Compress::BWTEncode | 1.082 | 1.107 | 1.281 | 1.021× | 1.182× | — |
| Compress::HuffDecode | 0.580 | 0.772 | 0.532 | 1.325× | 0.919× | — |
| Compress::HuffEncode | 0.935 | 1.002 | 1.184 | 1.071× | 1.262× | — |
| Compress::LZWDecode | 0.746 | 0.753 | 0.707 | 1.015× | 0.945× | — |
| Compress::LZWEncode | 1.296 | 1.261 | 1.282 | 0.973× | 0.996× | — |
| Distance::Jaro | 1.340 | 1.356 | 1.261 | 1.013× | 0.940× | — |
| Distance::NGram | 1.430 | 1.384 | 1.355 | 0.966× | 0.948× | — |
| Etc::CacheSimulation | 1.167 | 1.139 | 1.151 | 0.975× | 0.988× | — |
| Etc::GameOfLife | 1.450 | 1.355 | 1.370 | 0.880× | 0.985× | gcc, clang |
| Etc::LogParser | 0.536 | 2.274 | 0.651 | 4.211× | 1.222× | — |
| Etc::NeuralNet | 1.250 | 1.077 | 1.060 | 0.858× | 0.902× | clang |
| Etc::Sieve | 1.530 | 2.025 | 1.544 | 1.323× | 1.008× | — |
| Etc::TextRaytracer | 1.139 | 1.133 | 1.337 | 0.991× | 1.168× | — |
| Etc::Words | 1.306 | 1.260 | 1.334 | 0.964× | 1.018× | — |
| Graph::AStar | 1.294 | 1.473 | 1.201 | 1.134× | 0.930× | — |
| Graph::BFS | 1.720 | 1.458 | 1.338 | 0.856× | 0.780× | gcc |
| Graph::DFS | 1.615 | 1.415 | 1.458 | 0.871× | 0.900× | — |
| Hash::CRC32 | 0.331 | 0.910 | 1.034 | 2.749× | 3.124× | — |
| Hash::SHA256 | 0.494 | 1.510 | 1.518 | 3.052× | 3.075× | — |
| Json::Generate | 1.007 | 1.003 | 0.998 | 0.995× | 0.991× | — |
| Json::ParseDom | 1.245 | 1.176 | 1.168 | 0.942× | 0.929× | — |
| Json::ParseMapping | 1.192 | 1.122 | 1.114 | 0.948× | 0.934× | — |
| Matmul::Single | 1.516 | 1.514 | 1.516 | 0.999× | 1.001× | — |
| Matmul::T16 | 2.943 | 2.946 | 2.966 | 1.003× | 1.006× | — |
| Matmul::T4 | 1.497 | 1.503 | 1.496 | 1.003× | 1.000× | — |
| Matmul::T8 | 1.542 | 1.543 | 1.540 | 0.999× | 1.002× | — |
| Maze::AStar | 1.429 | 1.370 | 1.538 | 0.943× | 1.085× | gcc |
| Maze::BFS | 1.213 | 1.288 | 1.300 | 1.036× | 1.079× | gcc |
| Maze::Generator | 1.362 | 1.390 | 1.405 | 1.028× | 1.036× | — |
| Sort::Merge | 0.961 | 1.272 | 1.132 | 1.325× | 1.178× | — |
| Sort::Quick | 1.466 | 1.399 | 1.417 | 0.956× | 0.967× | — |
| Sort::Self | 1.415 | 1.342 | 1.364 | 0.949× | 0.963× | — |
| Template::Parse | 1.394 | 1.432 | 1.436 | 1.000× | 1.003× | gcc |
| Template::Regex | 1.413 | 1.502 | 1.587 | 1.102× | 1.111× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.997×.
Compile clang A/A CPU ratio: 0.997×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: cppgm 0.13.10 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49204635767)
