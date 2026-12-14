# index-cpp benchmarks

Compiler checkout: `8d12bb4bffa0ecdd3acc0da5530e137e13074587` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.069× | 1.058× |
| Compile CPU | 6.545× | 5.411× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,454 |
| gcc | 540,112 | 280,921 | 485,968 |
| clang | 513,720 | 264,561 | 319,454 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.169 | 0.949 | 0.996 | 0.813× | 0.851× | — |
| Base64::Encode | 1.387 | 1.195 | 1.008 | 0.865× | 0.723× | — |
| Binarytrees::Arena | 2.050 | 2.161 | 2.137 | 1.056× | 1.038× | — |
| Binarytrees::Obj | 2.009 | 1.893 | 1.951 | 0.957× | 0.972× | gcc |
| Brainfuck::Array | 1.507 | 2.140 | 1.493 | 1.458× | 1.047× | clang |
| Brainfuck::Recursion | 1.175 | 1.177 | 1.147 | 1.006× | 0.976× | — |
| CLBG::Fannkuchredux | 0.891 | 0.976 | 0.907 | 1.079× | 1.005× | — |
| CLBG::Mandelbrot | 1.228 | 1.170 | 1.115 | 0.954× | 0.908× | — |
| CLBG::Nbody | 0.889 | 0.891 | 0.895 | 1.002× | 1.006× | — |
| CLBG::Spectralnorm | 0.893 | 0.928 | 1.576 | 1.040× | 1.767× | — |
| CSV::Parse | 0.907 | 0.821 | 0.901 | 0.907× | 0.991× | — |
| Calculator::Ast | 0.810 | 0.746 | 0.790 | 0.921× | 0.969× | — |
| Calculator::Interpreter | 1.232 | 1.084 | 1.233 | 0.884× | 1.014× | gcc |
| Compress::ArithDecode | 0.821 | 0.814 | 1.395 | 0.993× | 1.700× | — |
| Compress::ArithEncode | 0.927 | 0.855 | 0.952 | 0.921× | 1.026× | — |
| Compress::BWTDecode | 0.555 | 0.540 | 0.561 | 0.972× | 1.007× | — |
| Compress::BWTEncode | 0.832 | 0.859 | 0.991 | 1.033× | 1.181× | — |
| Compress::HuffDecode | 0.451 | 0.597 | 0.413 | 1.323× | 0.917× | — |
| Compress::HuffEncode | 0.725 | 0.774 | 0.917 | 1.070× | 1.264× | — |
| Compress::LZWDecode | 0.598 | 0.611 | 0.560 | 1.025× | 0.936× | — |
| Compress::LZWEncode | 1.010 | 0.979 | 0.997 | 0.971× | 0.986× | — |
| Distance::Jaro | 1.038 | 1.052 | 0.978 | 1.016× | 0.942× | — |
| Distance::NGram | 1.110 | 1.075 | 1.050 | 0.970× | 0.948× | — |
| Etc::CacheSimulation | 0.905 | 0.877 | 0.889 | 0.968× | 0.986× | — |
| Etc::GameOfLife | 1.199 | 1.071 | 1.171 | 0.932× | 0.967× | gcc, clang |
| Etc::LogParser | 0.414 | 1.753 | 0.520 | 4.212× | 1.263× | — |
| Etc::NeuralNet | 0.974 | 0.831 | 0.817 | 0.803× | 0.840× | gcc, clang |
| Etc::Sieve | 1.184 | 1.565 | 1.196 | 1.322× | 1.011× | — |
| Etc::TextRaytracer | 0.894 | 0.881 | 1.060 | 0.984× | 1.186× | — |
| Etc::Words | 1.003 | 0.972 | 1.003 | 0.968× | 1.002× | — |
| Graph::AStar | 1.103 | 1.236 | 1.024 | 1.122× | 0.925× | — |
| Graph::BFS | 1.599 | 1.312 | 1.243 | 0.829× | 0.768× | — |
| Graph::DFS | 1.411 | 1.216 | 1.256 | 0.859× | 0.885× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.121× | — |
| Hash::SHA256 | 0.384 | 1.171 | 1.178 | 3.057× | 3.068× | — |
| Json::Generate | 0.780 | 0.784 | 0.790 | 1.006× | 1.013× | — |
| Json::ParseDom | 0.957 | 0.911 | 0.897 | 0.957× | 0.935× | — |
| Json::ParseMapping | 0.915 | 0.869 | 0.852 | 0.946× | 0.928× | — |
| Matmul::Single | 1.184 | 1.182 | 1.183 | 0.998× | 1.000× | — |
| Matmul::T16 | 2.314 | 2.303 | 2.324 | 0.988× | 1.006× | — |
| Matmul::T4 | 1.164 | 1.168 | 1.163 | 1.004× | 0.999× | — |
| Matmul::T8 | 1.202 | 1.201 | 1.200 | 1.000× | 0.998× | — |
| Maze::AStar | 1.335 | 1.238 | 1.474 | 0.948× | 1.084× | gcc |
| Maze::BFS | 1.212 | 1.119 | 1.302 | 0.973× | 1.047× | gcc, clang |
| Maze::Generator | 1.293 | 1.279 | 1.333 | 0.995× | 1.018× | — |
| Sort::Merge | 0.746 | 0.986 | 0.879 | 1.323× | 1.178× | — |
| Sort::Quick | 1.137 | 1.086 | 1.100 | 0.955× | 0.968× | — |
| Sort::Self | 1.098 | 1.041 | 1.059 | 0.948× | 0.964× | — |
| Template::Parse | 1.143 | 1.134 | 1.226 | 0.994× | 0.983× | gcc |
| Template::Regex | 1.138 | 1.143 | 1.257 | 1.040× | 1.058× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.002×.
Compile clang A/A CPU ratio: 0.997×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49327233373)
