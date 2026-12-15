# index-cpp benchmarks

Compiler checkout: `069122bb3d491f470a833522feeac5bc5af0d313` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.078× | 1.057× |
| Compile CPU | 6.614× | 5.420× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,484 |
| gcc | 540,112 | 280,921 | 486,044 |
| clang | 513,720 | 264,561 | 319,352 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.253 | 1.038 | 1.040 | 0.817× | 0.866× | gcc |
| Base64::Encode | 1.471 | 1.321 | 1.040 | 0.879× | 0.729× | gcc |
| Binarytrees::Arena | 2.227 | 2.393 | 2.240 | 1.069× | 1.026× | gcc, clang |
| Binarytrees::Obj | 2.159 | 2.106 | 2.117 | 0.966× | 0.980× | gcc |
| Brainfuck::Array | 1.625 | 2.359 | 1.615 | 1.425× | 0.994× | gcc, clang |
| Brainfuck::Recursion | 1.264 | 1.300 | 1.177 | 1.043× | 0.943× | gcc |
| CLBG::Fannkuchredux | 0.978 | 1.095 | 0.936 | 1.089× | 0.970× | — |
| CLBG::Mandelbrot | 1.323 | 1.296 | 1.166 | 0.958× | 0.885× | — |
| CLBG::Nbody | 0.952 | 1.003 | 0.948 | 1.014× | 1.006× | — |
| CLBG::Spectralnorm | 0.966 | 1.010 | 1.607 | 1.053× | 1.688× | — |
| CSV::Parse | 0.974 | 0.911 | 0.958 | 0.918× | 1.033× | — |
| Calculator::Ast | 0.891 | 0.829 | 0.843 | 0.904× | 0.991× | — |
| Calculator::Interpreter | 1.228 | 1.141 | 1.240 | 0.917× | 1.044× | gcc |
| Compress::ArithDecode | 0.886 | 0.899 | 1.448 | 0.988× | 1.683× | — |
| Compress::ArithEncode | 1.010 | 0.935 | 0.979 | 0.906× | 0.997× | gcc |
| Compress::BWTDecode | 0.607 | 0.598 | 0.587 | 0.976× | 0.971× | gcc |
| Compress::BWTEncode | 0.916 | 0.954 | 1.024 | 1.016× | 1.117× | — |
| Compress::HuffDecode | 0.488 | 0.651 | 0.429 | 1.353× | 0.892× | — |
| Compress::HuffEncode | 0.790 | 0.861 | 0.954 | 1.089× | 1.229× | clang |
| Compress::LZWDecode | 0.660 | 0.718 | 0.607 | 1.071× | 0.936× | gcc |
| Compress::LZWEncode | 1.089 | 1.066 | 1.062 | 0.972× | 0.989× | — |
| Distance::Jaro | 1.122 | 1.153 | 1.030 | 1.026× | 0.947× | gcc |
| Distance::NGram | 1.195 | 1.190 | 1.102 | 0.979× | 0.925× | — |
| Etc::CacheSimulation | 0.969 | 0.978 | 0.938 | 0.979× | 0.996× | gcc, clang |
| Etc::GameOfLife | 1.080 | 1.083 | 1.091 | 0.972× | 1.021× | — |
| Etc::LogParser | 0.446 | 1.886 | 0.541 | 4.227× | 1.275× | clang |
| Etc::NeuralNet | 1.059 | 0.945 | 0.890 | 0.852× | 0.822× | gcc, clang |
| Etc::Sieve | 1.286 | 1.685 | 1.265 | 1.311× | 1.026× | gcc, clang |
| Etc::TextRaytracer | 0.953 | 0.976 | 1.127 | 1.002× | 1.240× | gcc |
| Etc::Words | 1.044 | 1.064 | 1.062 | 0.972× | 1.044× | clang |
| Graph::AStar | 1.122 | 1.290 | 1.029 | 1.125× | 0.938× | gcc, clang |
| Graph::BFS | 1.498 | 1.277 | 1.226 | 0.853× | 0.766× | gcc |
| Graph::DFS | 1.457 | 1.247 | 1.269 | 0.850× | 0.883× | gcc |
| Hash::CRC32 | 0.275 | 0.788 | 0.829 | 2.757× | 3.166× | — |
| Hash::SHA256 | 0.414 | 1.302 | 1.224 | 3.026× | 3.014× | — |
| Json::Generate | 0.869 | 0.881 | 0.831 | 0.966× | 1.010× | gcc |
| Json::ParseDom | 1.042 | 0.988 | 0.929 | 0.944× | 0.951× | gcc |
| Json::ParseMapping | 0.991 | 0.946 | 0.903 | 0.943× | 0.962× | gcc |
| Matmul::Single | 1.267 | 1.331 | 1.244 | 1.029× | 0.989× | gcc, clang |
| Matmul::T16 | 2.521 | 2.540 | 2.447 | 0.993× | 0.991× | gcc |
| Matmul::T4 | 1.264 | 1.280 | 1.196 | 1.013× | 0.966× | gcc, clang |
| Matmul::T8 | 1.303 | 1.325 | 1.255 | 1.014× | 0.973× | gcc |
| Maze::AStar | 1.165 | 1.091 | 1.178 | 0.960× | 1.055× | gcc, clang |
| Maze::BFS | 0.932 | 0.958 | 0.979 | 1.008× | 1.038× | gcc |
| Maze::Generator | 1.367 | 1.397 | 1.349 | 1.018× | 1.001× | gcc |
| Sort::Merge | 0.795 | 1.069 | 0.925 | 1.324× | 1.191× | gcc |
| Sort::Quick | 1.243 | 1.183 | 1.147 | 0.946× | 0.976× | gcc |
| Sort::Self | 1.165 | 1.127 | 1.089 | 0.947× | 0.956× | gcc |
| Template::Parse | 1.000 | 1.030 | 1.026 | 1.015× | 1.066× | gcc |
| Template::Regex | 1.078 | 1.155 | 1.207 | 1.041× | 1.152× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.973×.
Compile clang A/A CPU ratio: 1.018×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.4 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49475905390)
