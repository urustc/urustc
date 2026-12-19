# index-cpp benchmarks

Compiler checkout: `af0499db322ce6ed4f8746ae337c0563a44952c1` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.092× | 1.057× |
| Compile CPU | 6.689× | 5.669× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 620,648 | 322,354 | 234,462 |
| gcc | 540,112 | 280,921 | 486,060 |
| clang | 513,720 | 264,561 | 319,116 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.208 | 0.971 | 1.004 | 0.802× | 0.852× | clang |
| Base64::Encode | 1.415 | 1.225 | 1.014 | 0.866× | 0.717× | clang |
| Binarytrees::Arena | 2.099 | 2.210 | 2.173 | 1.058× | 1.029× | gcc, clang |
| Binarytrees::Obj | 2.180 | 2.037 | 2.178 | 0.936× | 0.994× | gcc, clang |
| Brainfuck::Array | 1.566 | 2.160 | 1.526 | 1.372× | 0.958× | gcc, clang |
| Brainfuck::Recursion | 1.084 | 1.192 | 1.173 | 1.109× | 1.070× | gcc, clang |
| CLBG::Fannkuchredux | 0.923 | 1.026 | 0.927 | 1.152× | 1.003× | gcc, clang |
| CLBG::Mandelbrot | 1.249 | 1.220 | 1.131 | 0.982× | 0.903× | gcc, clang |
| CLBG::Nbody | 0.906 | 0.921 | 0.913 | 1.008× | 1.005× | gcc, clang |
| CLBG::Spectralnorm | 0.911 | 0.954 | 1.610 | 1.043× | 1.771× | clang |
| CSV::Parse | 0.950 | 0.841 | 0.917 | 0.890× | 0.970× | gcc, clang |
| Calculator::Ast | 0.839 | 0.782 | 0.817 | 0.934× | 0.960× | gcc, clang |
| Calculator::Interpreter | 1.308 | 1.203 | 1.289 | 0.931× | 0.983× | gcc |
| Compress::ArithDecode | 0.825 | 0.857 | 1.411 | 1.024× | 1.706× | gcc, clang |
| Compress::ArithEncode | 0.955 | 0.892 | 0.969 | 0.939× | 1.012× | clang |
| Compress::BWTDecode | 0.564 | 0.558 | 0.578 | 0.992× | 1.028× | gcc, clang |
| Compress::BWTEncode | 0.845 | 0.896 | 1.010 | 1.087× | 1.190× | clang |
| Compress::HuffDecode | 0.457 | 0.622 | 0.427 | 1.383× | 0.934× | gcc, clang |
| Compress::HuffEncode | 0.742 | 0.807 | 0.944 | 1.114× | 1.262× | clang |
| Compress::LZWDecode | 0.613 | 0.658 | 0.584 | 1.089× | 0.932× | — |
| Compress::LZWEncode | 1.015 | 1.015 | 1.022 | 1.007× | 1.003× | clang |
| Distance::Jaro | 1.046 | 1.101 | 1.002 | 1.044× | 0.945× | clang |
| Distance::NGram | 1.119 | 1.125 | 1.071 | 1.012× | 0.947× | gcc |
| Etc::CacheSimulation | 0.933 | 0.894 | 0.903 | 0.970× | 0.962× | gcc, clang |
| Etc::GameOfLife | 1.216 | 1.265 | 1.221 | 0.965× | 1.001× | gcc, clang |
| Etc::LogParser | 0.426 | 1.804 | 0.524 | 4.275× | 1.230× | gcc, clang |
| Etc::NeuralNet | 1.046 | 0.871 | 0.827 | 0.812× | 0.825× | gcc, clang |
| Etc::Sieve | 1.215 | 1.583 | 1.206 | 1.335× | 0.997× | clang |
| Etc::TextRaytracer | 0.911 | 0.899 | 1.071 | 0.985× | 1.185× | clang |
| Etc::Words | 1.043 | 0.983 | 1.015 | 0.981× | 0.960× | gcc, clang |
| Graph::AStar | 1.161 | 1.280 | 1.063 | 1.117× | 0.927× | gcc, clang |
| Graph::BFS | 1.703 | 1.427 | 1.286 | 0.859× | 0.766× | gcc, clang |
| Graph::DFS | 1.518 | 1.293 | 1.319 | 0.859× | 0.882× | gcc |
| Hash::CRC32 | 0.262 | 0.722 | 0.814 | 2.744× | 3.122× | gcc |
| Hash::SHA256 | 0.394 | 1.187 | 1.202 | 2.978× | 3.092× | gcc |
| Json::Generate | 0.826 | 0.798 | 0.804 | 0.963× | 0.981× | clang |
| Json::ParseDom | 0.986 | 0.935 | 0.911 | 0.940× | 0.928× | gcc, clang |
| Json::ParseMapping | 0.939 | 0.893 | 0.873 | 0.960× | 0.935× | gcc, clang |
| Matmul::Single | 1.215 | 1.204 | 1.196 | 0.984× | 0.976× | gcc, clang |
| Matmul::T16 | 2.400 | 2.402 | 2.368 | 1.001× | 0.989× | clang |
| Matmul::T4 | 1.192 | 1.196 | 1.176 | 0.988× | 0.973× | gcc, clang |
| Matmul::T8 | 1.239 | 1.256 | 1.216 | 1.023× | 0.971× | clang |
| Maze::AStar | 1.409 | 1.366 | 1.484 | 0.969× | 1.077× | gcc |
| Maze::BFS | 1.194 | 1.323 | 1.222 | 1.057× | 1.069× | gcc |
| Maze::Generator | 1.382 | 1.443 | 1.388 | 1.023× | 1.021× | clang |
| Sort::Merge | 0.756 | 1.008 | 0.887 | 1.391× | 1.173× | gcc, clang |
| Sort::Quick | 1.160 | 1.093 | 1.110 | 0.984× | 0.965× | clang |
| Sort::Self | 1.090 | 1.053 | 1.068 | 1.007× | 0.975× | clang |
| Template::Parse | 1.133 | 1.478 | 1.139 | 1.171× | 1.101× | gcc, clang |
| Template::Regex | 1.123 | 1.324 | 1.212 | 1.096× | 1.100× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.981×.
Compile clang A/A CPU ratio: 0.999×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.7 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50497786039)
