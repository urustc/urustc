# index-cpp benchmarks

Compiler checkout: `866b2b7490585209e7a90994c5bd490d932d2e72` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.087× | 1.071× |
| Compile CPU | 6.176× | 5.067× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,322 | 234,572 |
| gcc | 540,112 | 280,921 | 486,020 |
| clang | 513,720 | 264,561 | 319,134 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.196 | 0.993 | 1.105 | 0.830× | 0.921× | — |
| Base64::Encode | 1.341 | 1.315 | 1.097 | 0.986× | 0.815× | — |
| Binarytrees::Arena | 2.607 | 2.358 | 2.655 | 0.903× | 1.019× | — |
| Binarytrees::Obj | 1.331 | 1.205 | 1.651 | 0.902× | 1.241× | — |
| Brainfuck::Array | 2.119 | 2.391 | 2.228 | 1.127× | 1.051× | — |
| Brainfuck::Recursion | 1.474 | 1.563 | 1.490 | 1.063× | 1.008× | — |
| CLBG::Fannkuchredux | 1.136 | 1.295 | 1.099 | 1.140× | 0.960× | — |
| CLBG::Mandelbrot | 1.355 | 1.356 | 1.340 | 1.001× | 0.990× | — |
| CLBG::Nbody | 0.879 | 0.837 | 0.859 | 0.953× | 0.976× | — |
| CLBG::Spectralnorm | 1.171 | 1.212 | 1.697 | 1.035× | 1.448× | — |
| CSV::Parse | 1.114 | 1.070 | 1.185 | 0.958× | 1.070× | — |
| Calculator::Ast | 1.113 | 1.126 | 1.127 | 1.016× | 1.011× | — |
| Calculator::Interpreter | 1.622 | 1.619 | 1.613 | 1.004× | 0.983× | clang |
| Compress::ArithDecode | 1.175 | 1.312 | 1.938 | 1.118× | 1.651× | — |
| Compress::ArithEncode | 1.362 | 1.309 | 1.407 | 0.962× | 1.032× | — |
| Compress::BWTDecode | 1.663 | 1.659 | 1.667 | 0.998× | 1.002× | — |
| Compress::BWTEncode | 1.039 | 1.018 | 1.196 | 0.980× | 1.152× | — |
| Compress::HuffDecode | 0.613 | 0.942 | 0.500 | 1.515× | 0.819× | — |
| Compress::HuffEncode | 1.254 | 1.289 | 1.069 | 1.030× | 0.846× | — |
| Compress::LZWDecode | 0.770 | 0.782 | 0.759 | 1.020× | 0.985× | — |
| Compress::LZWEncode | 1.248 | 1.236 | 1.238 | 0.990× | 0.991× | — |
| Distance::Jaro | 1.586 | 1.597 | 1.740 | 1.008× | 1.096× | — |
| Distance::NGram | 1.545 | 1.577 | 1.488 | 1.020× | 0.962× | — |
| Etc::CacheSimulation | 1.065 | 1.038 | 1.066 | 0.976× | 1.001× | — |
| Etc::GameOfLife | 1.353 | 1.401 | 1.358 | 1.037× | 1.001× | — |
| Etc::LogParser | 0.649 | 1.517 | 0.619 | 2.335× | 0.961× | gcc |
| Etc::NeuralNet | 1.077 | 0.950 | 0.935 | 0.885× | 0.868× | — |
| Etc::Sieve | 2.881 | 3.671 | 2.752 | 1.282× | 0.956× | gcc |
| Etc::TextRaytracer | 0.846 | 0.848 | 1.099 | 1.002× | 1.300× | — |
| Etc::Words | 1.199 | 1.157 | 1.182 | 0.969× | 0.990× | — |
| Graph::AStar | 1.200 | 1.414 | 1.219 | 1.179× | 1.017× | — |
| Graph::BFS | 1.071 | 1.042 | 1.044 | 0.972× | 0.972× | — |
| Graph::DFS | 1.212 | 1.163 | 1.194 | 0.961× | 0.984× | — |
| Hash::CRC32 | 0.277 | 0.922 | 1.286 | 3.336× | 4.656× | — |
| Hash::SHA256 | 0.445 | 1.333 | 1.113 | 2.998× | 2.495× | — |
| Json::Generate | 1.161 | 1.171 | 1.165 | 1.009× | 1.003× | — |
| Json::ParseDom | 1.364 | 1.327 | 1.313 | 0.973× | 0.964× | clang |
| Json::ParseMapping | 1.297 | 1.260 | 1.253 | 0.971× | 0.965× | — |
| Matmul::Single | 0.938 | 0.952 | 0.940 | 1.013× | 1.001× | — |
| Matmul::T16 | 1.934 | 1.929 | 1.949 | 0.992× | 1.008× | — |
| Matmul::T4 | 0.964 | 0.962 | 0.961 | 0.990× | 0.997× | — |
| Matmul::T8 | 1.010 | 1.009 | 1.011 | 1.000× | 1.000× | — |
| Maze::AStar | 1.716 | 1.857 | 1.909 | 1.079× | 1.100× | — |
| Maze::BFS | 1.302 | 1.330 | 1.387 | 1.012× | 1.052× | clang |
| Maze::Generator | 1.761 | 1.947 | 1.904 | 1.104× | 1.084× | — |
| Sort::Merge | 0.944 | 1.401 | 1.096 | 1.485× | 1.160× | — |
| Sort::Quick | 1.508 | 1.524 | 1.478 | 1.010× | 0.980× | — |
| Sort::Self | 1.577 | 1.430 | 1.458 | 0.908× | 0.923× | — |
| Template::Parse | 1.864 | 1.811 | 1.835 | 0.972× | 1.002× | gcc |
| Template::Regex | 1.612 | 1.535 | 1.756 | 0.985× | 1.061× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.002×.
Compile clang A/A CPU ratio: 0.994×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.8 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51164782021)
