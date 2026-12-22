# index-cpp benchmarks

Compiler checkout: `789542cbbe959ac1a83c9a3ae189fbc13360f4cd` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.084× | 1.074× |
| Compile CPU | 6.164× | 5.117× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,666 |
| gcc | 540,112 | 280,921 | 486,106 |
| clang | 513,720 | 264,561 | 319,238 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.116 | 0.940 | 1.039 | 0.840× | 0.932× | — |
| Base64::Encode | 1.226 | 1.229 | 1.010 | 0.998× | 0.820× | clang |
| Binarytrees::Arena | 2.479 | 2.232 | 2.506 | 0.898× | 1.003× | gcc |
| Binarytrees::Obj | 1.139 | 1.110 | 1.497 | 0.955× | 1.289× | gcc, clang |
| Brainfuck::Array | 2.053 | 2.308 | 2.145 | 1.123× | 1.043× | — |
| Brainfuck::Recursion | 1.423 | 1.510 | 1.446 | 1.064× | 1.015× | — |
| CLBG::Fannkuchredux | 1.102 | 1.258 | 1.067 | 1.142× | 0.968× | — |
| CLBG::Mandelbrot | 1.301 | 1.315 | 1.300 | 1.010× | 0.999× | — |
| CLBG::Nbody | 0.852 | 0.810 | 0.832 | 0.952× | 0.973× | — |
| CLBG::Spectralnorm | 1.135 | 1.175 | 1.645 | 1.035× | 1.445× | — |
| CSV::Parse | 1.075 | 1.038 | 1.141 | 0.962× | 1.063× | — |
| Calculator::Ast | 1.059 | 1.050 | 1.042 | 0.990× | 1.002× | gcc, clang |
| Calculator::Interpreter | 1.346 | 1.310 | 1.350 | 0.967× | 1.010× | gcc |
| Compress::ArithDecode | 1.139 | 1.273 | 1.879 | 1.122× | 1.653× | — |
| Compress::ArithEncode | 1.320 | 1.269 | 1.367 | 0.957× | 1.035× | — |
| Compress::BWTDecode | 1.606 | 1.605 | 1.615 | 0.998× | 1.006× | — |
| Compress::BWTEncode | 1.127 | 0.986 | 1.163 | 0.876× | 1.033× | — |
| Compress::HuffDecode | 0.595 | 0.915 | 0.486 | 1.525× | 0.818× | — |
| Compress::HuffEncode | 1.222 | 1.254 | 1.038 | 1.003× | 0.848× | — |
| Compress::LZWDecode | 0.749 | 0.757 | 0.730 | 1.019× | 0.974× | — |
| Compress::LZWEncode | 1.210 | 1.198 | 1.198 | 0.990× | 0.990× | — |
| Distance::Jaro | 1.535 | 1.548 | 1.687 | 1.006× | 1.097× | — |
| Distance::NGram | 1.502 | 1.526 | 1.442 | 1.015× | 0.965× | clang |
| Etc::CacheSimulation | 1.031 | 1.008 | 1.039 | 0.981× | 1.007× | — |
| Etc::GameOfLife | 1.270 | 1.324 | 1.274 | 1.031× | 1.000× | — |
| Etc::LogParser | 0.631 | 1.478 | 0.607 | 2.377× | 0.968× | gcc |
| Etc::NeuralNet | 0.996 | 0.920 | 0.907 | 0.924× | 0.910× | — |
| Etc::Sieve | 2.671 | 3.556 | 2.665 | 1.318× | 0.989× | — |
| Etc::TextRaytracer | 0.820 | 0.821 | 1.066 | 1.002× | 1.299× | — |
| Etc::Words | 1.151 | 1.115 | 1.144 | 0.967× | 0.998× | — |
| Graph::AStar | 1.141 | 1.342 | 1.146 | 1.170× | 1.021× | gcc, clang |
| Graph::BFS | 0.958 | 0.921 | 0.910 | 0.938× | 1.004× | gcc, clang |
| Graph::DFS | 1.161 | 1.115 | 1.143 | 0.959× | 1.004× | gcc |
| Hash::CRC32 | 0.268 | 0.893 | 1.245 | 3.334× | 4.647× | — |
| Hash::SHA256 | 0.432 | 1.292 | 1.081 | 2.997× | 2.502× | — |
| Json::Generate | 1.127 | 1.132 | 1.129 | 1.003× | 1.004× | gcc |
| Json::ParseDom | 1.317 | 1.284 | 1.269 | 0.965× | 0.962× | — |
| Json::ParseMapping | 1.253 | 1.220 | 1.211 | 0.968× | 0.973× | — |
| Matmul::Single | 0.908 | 0.923 | 0.909 | 1.016× | 1.002× | — |
| Matmul::T16 | 1.856 | 1.873 | 1.861 | 1.010× | 1.007× | — |
| Matmul::T4 | 0.931 | 0.930 | 0.931 | 0.998× | 0.999× | — |
| Matmul::T8 | 0.975 | 0.974 | 0.974 | 1.002× | 0.998× | — |
| Maze::AStar | 1.188 | 1.188 | 1.194 | 0.994× | 1.068× | gcc |
| Maze::BFS | 0.881 | 0.901 | 0.897 | 1.017× | 1.050× | gcc, clang |
| Maze::Generator | 1.531 | 1.764 | 1.711 | 1.163× | 1.126× | gcc, clang |
| Sort::Merge | 0.913 | 1.352 | 1.061 | 1.482× | 1.162× | — |
| Sort::Quick | 1.459 | 1.474 | 1.433 | 1.011× | 0.983× | — |
| Sort::Self | 1.498 | 1.383 | 1.411 | 0.925× | 0.941× | — |
| Template::Parse | 1.377 | 1.343 | 1.373 | 0.954× | 1.024× | gcc, clang |
| Template::Regex | 1.335 | 1.245 | 1.397 | 0.936× | 1.054× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.015×.
Compile clang A/A CPU ratio: 1.000×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.6 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50959888631)
