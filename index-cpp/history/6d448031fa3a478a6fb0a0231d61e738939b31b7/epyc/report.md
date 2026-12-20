# index-cpp benchmarks

Compiler checkout: `6d448031fa3a478a6fb0a0231d61e738939b31b7` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.060× | 1.058× |
| Compile CPU | 6.628× | 5.100× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 598,272 | 301,906 | 234,618 |
| gcc | 540,112 | 280,921 | 486,092 |
| clang | 513,720 | 264,561 | 319,466 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.843 | 0.667 | 0.700 | 0.792× | 0.831× | — |
| Base64::Encode | 0.907 | 0.855 | 0.667 | 0.940× | 0.736× | — |
| Binarytrees::Arena | 1.584 | 1.614 | 1.615 | 1.015× | 1.020× | — |
| Binarytrees::Obj | 0.691 | 0.655 | 0.756 | 0.951× | 1.111× | — |
| Brainfuck::Array | 1.016 | 1.389 | 1.256 | 1.356× | 1.247× | clang |
| Brainfuck::Recursion | 0.862 | 0.734 | 0.845 | 0.849× | 0.978× | — |
| CLBG::Fannkuchredux | 0.784 | 0.764 | 0.796 | 0.990× | 1.017× | clang |
| CLBG::Mandelbrot | 0.860 | 0.843 | 0.867 | 0.980× | 1.003× | clang |
| CLBG::Nbody | 0.623 | 0.627 | 0.630 | 1.006× | 1.002× | clang |
| CLBG::Spectralnorm | 0.659 | 0.710 | 1.008 | 1.077× | 1.509× | — |
| CSV::Parse | 0.597 | 0.599 | 0.637 | 1.003× | 1.049× | — |
| Calculator::Ast | 0.578 | 0.597 | 0.573 | 1.033× | 0.985× | clang |
| Calculator::Interpreter | 0.736 | 0.711 | 0.794 | 0.980× | 1.050× | — |
| Compress::ArithDecode | 0.656 | 0.663 | 1.205 | 1.009× | 1.844× | clang |
| Compress::ArithEncode | 0.780 | 0.780 | 0.784 | 0.996× | 0.997× | — |
| Compress::BWTDecode | 0.415 | 0.407 | 0.411 | 0.982× | 0.988× | — |
| Compress::BWTEncode | 0.633 | 0.605 | 0.722 | 0.962× | 1.131× | — |
| Compress::HuffDecode | 0.288 | 0.378 | 0.260 | 1.314× | 0.903× | — |
| Compress::HuffEncode | 0.493 | 0.508 | 0.685 | 1.031× | 1.381× | — |
| Compress::LZWDecode | 0.409 | 0.414 | 0.393 | 1.005× | 0.960× | clang |
| Compress::LZWEncode | 0.740 | 0.723 | 0.726 | 0.980× | 0.978× | clang |
| Distance::Jaro | 0.919 | 0.899 | 0.889 | 0.976× | 0.967× | clang |
| Distance::NGram | 0.891 | 0.873 | 0.863 | 0.975× | 0.969× | — |
| Etc::CacheSimulation | 0.629 | 0.611 | 0.631 | 0.970× | 1.005× | — |
| Etc::GameOfLife | 0.816 | 0.597 | 0.632 | 0.734× | 0.777× | gcc |
| Etc::LogParser | 0.314 | 0.911 | 0.286 | 2.937× | 0.857× | gcc, clang |
| Etc::NeuralNet | 0.683 | 0.604 | 0.592 | 0.888× | 0.867× | gcc |
| Etc::Sieve | 0.909 | 1.253 | 0.849 | 1.377× | 0.943× | — |
| Etc::TextRaytracer | 0.595 | 0.579 | 0.723 | 0.973× | 1.208× | — |
| Etc::Words | 0.724 | 0.695 | 0.742 | 0.965× | 1.025× | gcc |
| Graph::AStar | 0.928 | 1.054 | 0.918 | 1.138× | 0.988× | — |
| Graph::BFS | 1.137 | 1.214 | 1.099 | 1.051× | 0.949× | clang |
| Graph::DFS | 1.124 | 1.037 | 1.113 | 0.926× | 0.981× | gcc |
| Hash::CRC32 | 0.210 | 0.576 | 0.654 | 2.743× | 3.078× | — |
| Hash::SHA256 | 0.463 | 0.901 | 0.922 | 1.995× | 1.987× | — |
| Json::Generate | 0.659 | 0.651 | 0.663 | 0.991× | 1.010× | — |
| Json::ParseDom | 0.764 | 0.739 | 0.751 | 0.970× | 0.979× | gcc |
| Json::ParseMapping | 0.728 | 0.704 | 0.713 | 0.964× | 0.981× | — |
| Matmul::Single | 0.626 | 0.621 | 0.623 | 0.993× | 0.993× | — |
| Matmul::T16 | 1.291 | 1.281 | 1.313 | 1.003× | 1.014× | — |
| Matmul::T4 | 0.626 | 0.623 | 0.624 | 0.996× | 0.996× | clang |
| Matmul::T8 | 0.652 | 0.651 | 0.677 | 0.994× | 1.033× | — |
| Maze::AStar | 0.926 | 0.891 | 0.937 | 0.975× | 1.024× | gcc, clang |
| Maze::BFS | 0.819 | 0.773 | 0.839 | 0.961× | 1.057× | gcc |
| Maze::Generator | 1.163 | 1.141 | 1.175 | 1.002× | 1.006× | — |
| Sort::Merge | 0.631 | 0.927 | 0.681 | 1.462× | 1.082× | — |
| Sort::Quick | 1.073 | 1.040 | 1.071 | 0.975× | 0.982× | — |
| Sort::Self | 1.058 | 1.018 | 1.022 | 0.957× | 0.946× | clang |
| Template::Parse | 0.595 | 0.597 | 0.629 | 1.006× | 1.051× | gcc, clang |
| Template::Regex | 0.685 | 0.701 | 0.800 | 1.036× | 1.207× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.020×.
Compile clang A/A CPU ratio: 1.014×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50595318597)
