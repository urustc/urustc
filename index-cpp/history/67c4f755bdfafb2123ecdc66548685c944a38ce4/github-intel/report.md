# index-cpp benchmarks

Compiler checkout: `67c4f755bdfafb2123ecdc66548685c944a38ce4` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.073× | 1.079× |
| Compile CPU | 6.227× | 4.992× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,550 |
| gcc | 540,112 | 280,921 | 486,056 |
| clang | 513,720 | 264,561 | 319,466 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.996 | 0.886 | 0.919 | 0.848× | 0.930× | — |
| Base64::Encode | 1.101 | 1.179 | 0.887 | 1.005× | 0.832× | gcc, clang |
| Binarytrees::Arena | 2.694 | 2.730 | 2.515 | 0.954× | 1.006× | clang |
| Binarytrees::Obj | 1.126 | 1.179 | 1.454 | 1.004× | 1.392× | clang |
| Brainfuck::Array | 1.853 | 2.186 | 1.890 | 1.152× | 1.040× | clang |
| Brainfuck::Recursion | 1.270 | 1.442 | 1.268 | 1.103× | 1.017× | — |
| CLBG::Fannkuchredux | 1.000 | 1.174 | 0.959 | 1.133× | 0.960× | gcc, clang |
| CLBG::Mandelbrot | 1.175 | 1.199 | 1.145 | 0.998× | 0.982× | gcc, clang |
| CLBG::Nbody | 0.758 | 0.746 | 0.730 | 0.943× | 0.969× | gcc, clang |
| CLBG::Spectralnorm | 1.008 | 1.095 | 1.444 | 1.058× | 1.450× | gcc, clang |
| CSV::Parse | 0.983 | 0.966 | 1.022 | 0.982× | 1.088× | — |
| Calculator::Ast | 1.078 | 1.031 | 0.900 | 0.995× | 0.922× | gcc, clang |
| Calculator::Interpreter | 1.270 | 1.331 | 1.177 | 0.786× | 0.980× | gcc, clang |
| Compress::ArithDecode | 1.040 | 1.157 | 1.665 | 1.085× | 1.680× | gcc, clang |
| Compress::ArithEncode | 1.214 | 1.187 | 1.204 | 0.955× | 1.051× | gcc, clang |
| Compress::BWTDecode | 1.442 | 1.533 | 1.421 | 1.002× | 1.011× | gcc, clang |
| Compress::BWTEncode | 1.013 | 0.935 | 1.038 | 0.871× | 1.026× | clang |
| Compress::HuffDecode | 0.536 | 0.863 | 0.444 | 1.567× | 0.825× | gcc, clang |
| Compress::HuffEncode | 1.116 | 1.155 | 0.920 | 1.018× | 0.862× | gcc, clang |
| Compress::LZWDecode | 0.681 | 0.706 | 0.639 | 1.047× | 1.008× | gcc |
| Compress::LZWEncode | 1.112 | 1.091 | 1.062 | 0.948× | 1.020× | gcc, clang |
| Distance::Jaro | 1.413 | 1.398 | 1.495 | 0.983× | 1.107× | — |
| Distance::NGram | 1.376 | 1.368 | 1.285 | 0.998× | 0.971× | — |
| Etc::CacheSimulation | 0.955 | 0.933 | 0.915 | 0.950× | 0.997× | — |
| Etc::GameOfLife | 1.248 | 1.295 | 1.165 | 1.031× | 1.016× | — |
| Etc::LogParser | 0.542 | 1.347 | 0.486 | 2.433× | 0.966× | gcc, clang |
| Etc::NeuralNet | 0.921 | 0.837 | 0.800 | 0.903× | 0.908× | — |
| Etc::Sieve | 2.520 | 3.303 | 2.442 | 1.261× | 0.985× | — |
| Etc::TextRaytracer | 0.756 | 0.740 | 0.940 | 0.971× | 1.299× | clang |
| Etc::Words | 1.070 | 1.050 | 1.012 | 0.945× | 0.985× | gcc |
| Graph::AStar | 1.285 | 1.623 | 1.243 | 1.210× | 1.062× | gcc, clang |
| Graph::BFS | 0.823 | 1.050 | 0.808 | 0.911× | 1.314× | gcc, clang |
| Graph::DFS | 1.338 | 1.317 | 1.231 | 0.903× | 1.062× | gcc, clang |
| Hash::CRC32 | 0.242 | 0.847 | 1.097 | 3.438× | 4.596× | gcc |
| Hash::SHA256 | 0.393 | 1.227 | 0.955 | 3.062× | 2.510× | clang |
| Json::Generate | 1.020 | 1.075 | 0.999 | 1.016× | 0.991× | gcc |
| Json::ParseDom | 1.207 | 1.200 | 1.135 | 0.974× | 0.964× | — |
| Json::ParseMapping | 1.140 | 1.116 | 1.079 | 0.986× | 0.958× | — |
| Matmul::Single | 0.817 | 0.885 | 0.802 | 1.035× | 0.994× | clang |
| Matmul::T16 | 1.713 | 1.812 | 1.655 | 1.010× | 1.015× | clang |
| Matmul::T4 | 0.846 | 0.896 | 0.833 | 1.018× | 0.996× | gcc, clang |
| Matmul::T8 | 0.895 | 0.944 | 0.881 | 1.006× | 0.990× | gcc, clang |
| Maze::AStar | 1.154 | 0.994 | 0.928 | 0.832× | 0.966× | gcc, clang |
| Maze::BFS | 0.772 | 0.805 | 0.764 | 0.973× | 0.987× | gcc, clang |
| Maze::Generator | 1.780 | 2.431 | 1.720 | 1.135× | 1.070× | gcc, clang |
| Sort::Merge | 0.859 | 1.272 | 0.940 | 1.451× | 1.169× | — |
| Sort::Quick | 1.361 | 1.378 | 1.258 | 1.003× | 0.969× | — |
| Sort::Self | 1.376 | 1.311 | 1.265 | 0.913× | 0.970× | clang |
| Template::Parse | 1.491 | 1.423 | 1.251 | 0.916× | 0.997× | gcc, clang |
| Template::Regex | 1.357 | 1.252 | 1.306 | 0.899× | 1.072× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.996×.
Compile clang A/A CPU ratio: 0.986×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.4 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50806026466)
