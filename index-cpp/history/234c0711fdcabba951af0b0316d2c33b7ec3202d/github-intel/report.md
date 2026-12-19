# index-cpp benchmarks

Compiler checkout: `234c0711fdcabba951af0b0316d2c33b7ec3202d` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.098× | 1.094× |
| Compile CPU | 6.767× | 5.337× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 620,648 | 322,354 | 234,538 |
| gcc | 540,112 | 280,921 | 486,068 |
| clang | 513,720 | 264,561 | 319,094 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.980 | 0.740 | 0.845 | 0.769× | 0.866× | — |
| Base64::Encode | 0.909 | 1.025 | 0.792 | 1.112× | 0.873× | — |
| Binarytrees::Arena | 1.950 | 2.038 | 2.143 | 1.028× | 1.101× | gcc, clang |
| Binarytrees::Obj | 1.050 | 0.939 | 1.208 | 0.894× | 1.166× | gcc, clang |
| Brainfuck::Array | 1.522 | 1.664 | 1.711 | 1.088× | 1.127× | — |
| Brainfuck::Recursion | 1.130 | 1.206 | 1.422 | 1.068× | 1.260× | — |
| CLBG::Fannkuchredux | 0.886 | 0.964 | 0.845 | 1.083× | 0.954× | — |
| CLBG::Mandelbrot | 0.947 | 0.980 | 0.974 | 1.039× | 1.029× | — |
| CLBG::Nbody | 0.661 | 0.625 | 0.636 | 0.947× | 0.964× | — |
| CLBG::Spectralnorm | 0.899 | 0.940 | 1.320 | 1.046× | 1.467× | — |
| CSV::Parse | 0.869 | 0.784 | 0.924 | 0.904× | 1.066× | — |
| Calculator::Ast | 0.852 | 0.851 | 0.854 | 0.980× | 0.991× | gcc |
| Calculator::Interpreter | 1.417 | 1.354 | 1.464 | 0.902× | 1.019× | gcc, clang |
| Compress::ArithDecode | 0.896 | 1.018 | 1.495 | 1.133× | 1.668× | — |
| Compress::ArithEncode | 1.014 | 1.002 | 1.077 | 0.985× | 1.062× | — |
| Compress::BWTDecode | 1.307 | 1.313 | 1.312 | 1.002× | 1.004× | — |
| Compress::BWTEncode | 0.756 | 0.780 | 0.925 | 1.035× | 1.225× | — |
| Compress::HuffDecode | 0.436 | 0.728 | 0.389 | 1.670× | 0.886× | — |
| Compress::HuffEncode | 0.818 | 0.936 | 0.830 | 1.130× | 1.001× | — |
| Compress::LZWDecode | 0.569 | 0.575 | 0.554 | 1.009× | 0.980× | — |
| Compress::LZWEncode | 0.970 | 0.952 | 0.959 | 0.977× | 0.991× | — |
| Distance::Jaro | 1.161 | 1.193 | 1.208 | 1.025× | 1.041× | — |
| Distance::NGram | 1.174 | 1.192 | 1.129 | 1.013× | 0.962× | — |
| Etc::CacheSimulation | 0.831 | 0.802 | 0.815 | 0.965× | 0.980× | — |
| Etc::GameOfLife | 1.101 | 1.143 | 1.118 | 1.037× | 1.015× | — |
| Etc::LogParser | 0.397 | 1.216 | 0.439 | 3.069× | 1.106× | gcc |
| Etc::NeuralNet | 0.784 | 0.730 | 0.712 | 0.929× | 0.908× | — |
| Etc::Sieve | 2.424 | 3.143 | 2.445 | 1.295× | 1.009× | clang |
| Etc::TextRaytracer | 0.649 | 0.637 | 0.829 | 0.976× | 1.280× | — |
| Etc::Words | 0.929 | 0.901 | 0.908 | 0.968× | 0.980× | — |
| Graph::AStar | 1.058 | 1.228 | 1.073 | 1.153× | 1.014× | gcc |
| Graph::BFS | 0.959 | 0.951 | 0.941 | 0.975× | 1.011× | gcc, clang |
| Graph::DFS | 1.052 | 1.023 | 1.030 | 0.964× | 0.976× | gcc |
| Hash::CRC32 | 0.245 | 0.718 | 1.007 | 2.923× | 4.108× | — |
| Hash::SHA256 | 0.337 | 0.917 | 0.781 | 2.724× | 2.326× | — |
| Json::Generate | 0.860 | 0.869 | 0.861 | 1.007× | 1.003× | — |
| Json::ParseDom | 1.022 | 0.984 | 0.978 | 0.959× | 0.958× | — |
| Json::ParseMapping | 0.966 | 0.936 | 0.931 | 0.965× | 0.964× | — |
| Matmul::Single | 0.762 | 0.766 | 0.770 | 0.997× | 1.015× | — |
| Matmul::T16 | 1.750 | 1.753 | 1.748 | 1.011× | 1.001× | — |
| Matmul::T4 | 0.787 | 0.789 | 0.785 | 1.003× | 0.997× | — |
| Matmul::T8 | 0.871 | 0.883 | 0.864 | 1.013× | 0.994× | gcc, clang |
| Maze::AStar | 1.455 | 1.553 | 1.473 | 1.193× | 1.025× | gcc, clang |
| Maze::BFS | 0.756 | 0.764 | 0.839 | 1.023× | 1.096× | — |
| Maze::Generator | 1.448 | 1.878 | 1.808 | 1.269× | 1.231× | gcc |
| Sort::Merge | 0.726 | 1.060 | 0.853 | 1.459× | 1.176× | — |
| Sort::Quick | 1.118 | 1.151 | 1.129 | 1.028× | 1.011× | — |
| Sort::Self | 1.173 | 1.090 | 1.106 | 0.926× | 0.941× | — |
| Template::Parse | 1.109 | 1.156 | 1.179 | 0.944× | 1.106× | clang |
| Template::Regex | 0.936 | 1.002 | 1.140 | 1.023× | 1.211× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.998×.
Compile clang A/A CPU ratio: 1.002×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.7 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50502673873)
