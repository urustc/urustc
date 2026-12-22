# index-cpp benchmarks

Compiler checkout: `c3803b826e8be30ec5ad3727dcca95cb74699e07` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.062× | 1.042× |
| Compile CPU | 6.484× | 5.094× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,644 |
| gcc | 540,112 | 280,921 | 486,070 |
| clang | 513,720 | 264,561 | 318,450 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.869 | 0.684 | 0.731 | 0.791× | 0.827× | — |
| Base64::Encode | 0.936 | 0.885 | 0.710 | 0.960× | 0.741× | gcc |
| Binarytrees::Arena | 1.648 | 1.667 | 1.651 | 1.029× | 1.012× | — |
| Binarytrees::Obj | 0.704 | 0.651 | 0.766 | 0.930× | 1.086× | clang |
| Brainfuck::Array | 1.051 | 1.413 | 1.286 | 1.348× | 1.217× | gcc |
| Brainfuck::Recursion | 0.886 | 0.749 | 0.873 | 0.850× | 0.978× | gcc |
| CLBG::Fannkuchredux | 0.796 | 0.774 | 0.823 | 0.986× | 0.989× | — |
| CLBG::Mandelbrot | 0.877 | 0.852 | 0.879 | 0.975× | 1.011× | clang |
| CLBG::Nbody | 0.634 | 0.631 | 0.633 | 1.006× | 1.010× | clang |
| CLBG::Spectralnorm | 0.673 | 0.730 | 1.044 | 1.099× | 1.542× | clang |
| CSV::Parse | 0.612 | 0.613 | 0.669 | 1.010× | 1.084× | gcc |
| Calculator::Ast | 0.591 | 0.605 | 0.595 | 1.041× | 1.001× | — |
| Calculator::Interpreter | 0.786 | 0.779 | 0.832 | 0.971× | 1.019× | gcc, clang |
| Compress::ArithDecode | 0.681 | 0.669 | 1.239 | 0.986× | 1.803× | clang |
| Compress::ArithEncode | 0.804 | 0.770 | 0.804 | 0.970× | 0.990× | clang |
| Compress::BWTDecode | 0.433 | 0.418 | 0.426 | 0.978× | 0.972× | gcc, clang |
| Compress::BWTEncode | 0.649 | 0.615 | 0.736 | 0.970× | 1.157× | gcc, clang |
| Compress::HuffDecode | 0.296 | 0.387 | 0.265 | 1.307× | 0.896× | clang |
| Compress::HuffEncode | 0.550 | 0.510 | 0.700 | 0.917× | 1.276× | gcc |
| Compress::LZWDecode | 0.410 | 0.418 | 0.411 | 1.015× | 1.010× | clang |
| Compress::LZWEncode | 0.748 | 0.734 | 0.748 | 0.985× | 0.993× | clang |
| Distance::Jaro | 0.925 | 0.915 | 0.901 | 0.993× | 0.971× | clang |
| Distance::NGram | 0.921 | 0.877 | 0.885 | 0.959× | 0.959× | clang |
| Etc::CacheSimulation | 0.664 | 0.635 | 0.677 | 0.956× | 1.000× | gcc |
| Etc::GameOfLife | 1.058 | 0.664 | 0.816 | 0.702× | 0.668× | gcc, clang |
| Etc::LogParser | 0.312 | 0.856 | 0.307 | 2.791× | 0.933× | clang |
| Etc::NeuralNet | 0.721 | 0.631 | 0.623 | 0.866× | 0.852× | gcc, clang |
| Etc::Sieve | 0.927 | 1.284 | 0.879 | 1.396× | 0.940× | — |
| Etc::TextRaytracer | 0.607 | 0.588 | 0.750 | 0.975× | 1.206× | gcc |
| Etc::Words | 0.747 | 0.698 | 0.768 | 0.922× | 1.034× | clang |
| Graph::AStar | 0.953 | 1.083 | 0.946 | 1.164× | 0.990× | gcc |
| Graph::BFS | 1.196 | 1.378 | 1.118 | 1.225× | 0.962× | clang |
| Graph::DFS | 1.159 | 1.108 | 1.131 | 0.940× | 0.971× | — |
| Hash::CRC32 | 0.212 | 0.589 | 0.678 | 2.797× | 3.164× | — |
| Hash::SHA256 | 0.475 | 0.914 | 0.931 | 1.951× | 1.942× | clang |
| Json::Generate | 0.679 | 0.662 | 0.688 | 0.980× | 0.994× | gcc |
| Json::ParseDom | 0.775 | 0.782 | 0.770 | 1.013× | 0.965× | gcc |
| Json::ParseMapping | 0.742 | 0.752 | 0.740 | 1.012× | 0.979× | gcc |
| Matmul::Single | 0.640 | 0.639 | 0.663 | 1.009× | 1.000× | — |
| Matmul::T16 | 1.325 | 1.323 | 1.364 | 1.007× | 1.024× | — |
| Matmul::T4 | 0.642 | 0.648 | 0.655 | 1.006× | 1.001× | gcc |
| Matmul::T8 | 0.672 | 0.674 | 0.721 | 0.993× | 1.041× | — |
| Maze::AStar | 1.121 | 1.185 | 1.232 | 1.111× | 1.106× | clang |
| Maze::BFS | 1.087 | 1.112 | 1.058 | 0.972× | 0.940× | clang |
| Maze::Generator | 1.224 | 1.236 | 1.209 | 0.997× | 0.984× | gcc, clang |
| Sort::Merge | 0.641 | 0.942 | 0.694 | 1.454× | 1.082× | gcc |
| Sort::Quick | 1.108 | 1.043 | 1.094 | 0.958× | 1.003× | gcc |
| Sort::Self | 1.066 | 1.030 | 0.994 | 0.961× | 0.928× | gcc |
| Template::Parse | 0.929 | 0.794 | 0.745 | 0.960× | 0.701× | gcc, clang |
| Template::Regex | 0.883 | 0.904 | 0.974 | 1.016× | 1.047× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.006×.
Compile clang A/A CPU ratio: 0.966×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.6 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50957530582)
