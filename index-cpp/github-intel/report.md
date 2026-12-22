# index-cpp benchmarks

Compiler checkout: `9477c250686d63e227c28dac29b68090e76582a0` · CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.085× | 1.060× |
| Compile CPU | 6.243× | 5.288× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,662 |
| gcc | 540,112 | 280,921 | 486,086 |
| clang | 513,720 | 264,561 | 319,466 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.308 | 1.054 | 1.167 | 0.808× | 0.869× | — |
| Base64::Encode | 1.452 | 1.498 | 1.240 | 1.034× | 0.848× | — |
| Binarytrees::Arena | 2.227 | 2.256 | 2.321 | 1.020× | 1.036× | gcc |
| Binarytrees::Obj | 1.622 | 1.554 | 1.747 | 0.971× | 1.073× | — |
| Brainfuck::Array | 1.881 | 2.077 | 1.982 | 1.103× | 1.052× | — |
| Brainfuck::Recursion | 1.490 | 1.594 | 1.361 | 1.070× | 0.912× | — |
| CLBG::Fannkuchredux | 0.926 | 1.079 | 0.948 | 1.165× | 1.024× | — |
| CLBG::Mandelbrot | 1.643 | 1.645 | 1.655 | 1.002× | 1.007× | — |
| CLBG::Nbody | 0.928 | 0.884 | 0.903 | 0.950× | 0.974× | — |
| CLBG::Spectralnorm | 1.278 | 1.378 | 1.804 | 1.076× | 1.415× | — |
| CSV::Parse | 1.074 | 1.003 | 1.095 | 0.935× | 1.015× | — |
| Calculator::Ast | 1.136 | 1.095 | 1.101 | 0.970× | 0.963× | — |
| Calculator::Interpreter | 2.016 | 1.883 | 2.071 | 0.983× | 0.985× | gcc |
| Compress::ArithDecode | 1.063 | 1.136 | 1.644 | 1.070× | 1.544× | — |
| Compress::ArithEncode | 1.214 | 1.191 | 1.253 | 0.982× | 1.033× | — |
| Compress::BWTDecode | 1.417 | 1.425 | 1.517 | 1.018× | 1.067× | — |
| Compress::BWTEncode | 1.135 | 1.066 | 1.192 | 0.936× | 1.046× | gcc |
| Compress::HuffDecode | 0.627 | 0.935 | 0.510 | 1.504× | 0.798× | — |
| Compress::HuffEncode | 1.087 | 1.003 | 1.085 | 0.923× | 0.992× | — |
| Compress::LZWDecode | 0.756 | 0.754 | 0.730 | 1.009× | 0.953× | — |
| Compress::LZWEncode | 1.113 | 1.106 | 1.130 | 0.993× | 1.013× | — |
| Distance::Jaro | 1.302 | 1.288 | 1.291 | 0.986× | 0.993× | — |
| Distance::NGram | 1.420 | 1.411 | 1.367 | 0.992× | 0.963× | — |
| Etc::CacheSimulation | 1.022 | 0.982 | 1.040 | 0.963× | 1.018× | — |
| Etc::GameOfLife | 2.309 | 2.208 | 2.275 | 1.009× | 0.992× | gcc, clang |
| Etc::LogParser | 0.619 | 1.353 | 0.576 | 2.191× | 0.927× | gcc |
| Etc::NeuralNet | 1.179 | 1.040 | 1.047 | 0.874× | 0.883× | — |
| Etc::Sieve | 2.574 | 3.351 | 2.593 | 1.318× | 0.970× | — |
| Etc::TextRaytracer | 0.996 | 0.996 | 1.207 | 1.000× | 1.211× | — |
| Etc::Words | 1.171 | 1.143 | 1.183 | 0.987× | 1.005× | — |
| Graph::AStar | 0.992 | 1.151 | 1.026 | 1.164× | 1.026× | — |
| Graph::BFS | 0.957 | 0.918 | 0.921 | 0.973× | 0.956× | — |
| Graph::DFS | 1.075 | 1.034 | 1.039 | 0.965× | 0.964× | — |
| Hash::CRC32 | 0.245 | 0.865 | 0.958 | 3.523× | 3.900× | — |
| Hash::SHA256 | 0.414 | 1.360 | 1.278 | 3.281× | 3.080× | — |
| Json::Generate | 1.160 | 1.163 | 1.163 | 1.005× | 1.001× | — |
| Json::ParseDom | 1.397 | 1.353 | 1.345 | 0.981× | 0.957× | clang |
| Json::ParseMapping | 1.336 | 1.292 | 1.286 | 0.974× | 0.960× | — |
| Matmul::Single | 1.647 | 1.654 | 1.642 | 1.004× | 0.996× | — |
| Matmul::T16 | 3.323 | 3.334 | 3.355 | 1.006× | 1.013× | — |
| Matmul::T4 | 1.651 | 1.641 | 1.647 | 0.995× | 0.996× | — |
| Matmul::T8 | 1.731 | 1.720 | 1.738 | 1.021× | 1.003× | — |
| Maze::AStar | 1.545 | 1.522 | 1.708 | 0.992× | 1.078× | — |
| Maze::BFS | 1.328 | 1.301 | 1.392 | 0.995× | 1.024× | — |
| Maze::Generator | 1.434 | 1.445 | 1.454 | 1.032× | 0.998× | gcc |
| Sort::Merge | 0.853 | 1.202 | 0.984 | 1.412× | 1.152× | — |
| Sort::Quick | 1.318 | 1.328 | 1.317 | 1.009× | 0.997× | — |
| Sort::Self | 1.362 | 1.296 | 1.288 | 0.952× | 0.945× | — |
| Template::Parse | 2.160 | 2.186 | 2.210 | 1.026× | 1.006× | gcc, clang |
| Template::Regex | 1.675 | 1.604 | 1.798 | 0.964× | 1.073× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.983×.
Compile clang A/A CPU ratio: 0.972×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.7 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50994538316)
