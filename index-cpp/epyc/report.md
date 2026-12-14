# index-cpp benchmarks

Compiler checkout: `5ce4131479d1740964e6999beb97132704a54445` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.061× | 1.043× |
| Compile CPU | 6.533× | 5.092× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,424 |
| gcc | 540,112 | 280,921 | 486,058 |
| clang | 513,720 | 264,561 | 319,108 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.896 | 0.737 | 0.757 | 0.818× | 0.849× | gcc, clang |
| Base64::Encode | 0.993 | 0.944 | 0.720 | 0.947× | 0.732× | gcc |
| Binarytrees::Arena | 1.711 | 1.789 | 1.780 | 1.050× | 1.042× | clang |
| Binarytrees::Obj | 0.728 | 0.688 | 0.808 | 0.955× | 1.091× | clang |
| Brainfuck::Array | 1.184 | 1.515 | 1.328 | 1.254× | 1.138× | — |
| Brainfuck::Recursion | 0.931 | 0.781 | 0.908 | 0.840× | 0.975× | — |
| CLBG::Fannkuchredux | 0.843 | 0.829 | 0.856 | 0.984× | 1.015× | gcc |
| CLBG::Mandelbrot | 0.938 | 0.908 | 0.930 | 0.986× | 0.999× | gcc |
| CLBG::Nbody | 0.677 | 0.683 | 0.681 | 1.026× | 0.991× | gcc |
| CLBG::Spectralnorm | 0.719 | 0.772 | 1.093 | 1.095× | 1.517× | gcc, clang |
| CSV::Parse | 0.700 | 0.655 | 0.688 | 0.940× | 0.986× | gcc, clang |
| Calculator::Ast | 0.647 | 0.655 | 0.631 | 1.003× | 0.988× | — |
| Calculator::Interpreter | 0.893 | 0.867 | 0.903 | 0.919× | 1.039× | gcc, clang |
| Compress::ArithDecode | 0.726 | 0.719 | 1.309 | 0.979× | 1.805× | — |
| Compress::ArithEncode | 0.908 | 0.837 | 0.847 | 0.921× | 0.930× | — |
| Compress::BWTDecode | 0.453 | 0.457 | 0.444 | 1.016× | 0.989× | gcc |
| Compress::BWTEncode | 0.619 | 0.645 | 0.774 | 1.054× | 1.267× | gcc |
| Compress::HuffDecode | 0.300 | 0.409 | 0.279 | 1.368× | 0.935× | gcc, clang |
| Compress::HuffEncode | 0.542 | 0.544 | 0.742 | 0.980× | 1.364× | gcc |
| Compress::LZWDecode | 0.434 | 0.456 | 0.428 | 1.029× | 0.988× | clang |
| Compress::LZWEncode | 0.805 | 0.798 | 0.784 | 0.985× | 0.967× | — |
| Distance::Jaro | 1.003 | 0.977 | 0.968 | 0.995× | 0.976× | — |
| Distance::NGram | 0.980 | 0.952 | 0.925 | 0.957× | 0.945× | gcc |
| Etc::CacheSimulation | 0.689 | 0.665 | 0.681 | 0.964× | 0.990× | — |
| Etc::GameOfLife | 1.309 | 0.917 | 0.712 | 0.704× | 0.584× | gcc, clang |
| Etc::LogParser | 0.274 | 0.924 | 0.306 | 3.431× | 1.083× | clang |
| Etc::NeuralNet | 0.756 | 0.665 | 0.641 | 0.870× | 0.846× | clang |
| Etc::Sieve | 0.985 | 1.377 | 0.923 | 1.404× | 0.948× | — |
| Etc::TextRaytracer | 0.641 | 0.633 | 0.780 | 0.988× | 1.226× | — |
| Etc::Words | 0.788 | 0.754 | 0.801 | 0.958× | 1.022× | — |
| Graph::AStar | 1.044 | 1.155 | 1.000 | 1.115× | 0.961× | — |
| Graph::BFS | 1.266 | 1.454 | 1.227 | 1.133× | 0.946× | gcc |
| Graph::DFS | 1.305 | 1.177 | 1.215 | 0.918× | 0.935× | — |
| Hash::CRC32 | 0.227 | 0.619 | 0.708 | 2.746× | 3.115× | clang |
| Hash::SHA256 | 0.496 | 0.980 | 1.001 | 1.985× | 1.990× | clang |
| Json::Generate | 0.716 | 0.710 | 0.721 | 0.983× | 1.014× | — |
| Json::ParseDom | 0.833 | 0.808 | 0.818 | 0.953× | 0.986× | — |
| Json::ParseMapping | 0.798 | 0.779 | 0.769 | 0.977× | 0.986× | — |
| Matmul::Single | 0.676 | 0.679 | 0.673 | 1.004× | 0.988× | gcc |
| Matmul::T16 | 1.385 | 1.377 | 1.389 | 0.994× | 1.003× | clang |
| Matmul::T4 | 0.684 | 0.682 | 0.674 | 0.988× | 0.984× | — |
| Matmul::T8 | 0.724 | 0.712 | 0.730 | 0.975× | 1.017× | — |
| Maze::AStar | 1.338 | 1.320 | 1.321 | 0.999× | 1.037× | gcc |
| Maze::BFS | 1.164 | 1.208 | 1.098 | 1.024× | 1.082× | gcc, clang |
| Maze::Generator | 1.351 | 1.296 | 1.322 | 0.936× | 0.986× | gcc |
| Sort::Merge | 0.687 | 1.006 | 0.730 | 1.475× | 1.075× | — |
| Sort::Quick | 1.163 | 1.115 | 1.152 | 0.941× | 0.995× | — |
| Sort::Self | 1.139 | 1.073 | 1.038 | 0.932× | 0.918× | — |
| Template::Parse | 1.238 | 1.456 | 0.843 | 1.010× | 0.760× | gcc, clang |
| Template::Regex | 1.050 | 1.209 | 1.020 | 1.063× | 1.095× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.984×.
Compile clang A/A CPU ratio: 1.003×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49243284047)
