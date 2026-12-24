# index-cpp benchmarks

Compiler checkout: `2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.089× | 1.074× |
| Compile CPU | 6.547× | 5.196× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 305,938 | 234,870 |
| gcc | 540,112 | 280,921 | 486,100 |
| clang | 513,720 | 264,561 | 319,364 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.839 | 0.734 | 0.841 | 0.875× | 1.001× | — |
| Base64::Encode | 0.916 | 1.006 | 0.793 | 1.095× | 0.868× | — |
| Binarytrees::Arena | 2.062 | 2.025 | 2.112 | 0.960× | 1.011× | gcc |
| Binarytrees::Obj | 0.976 | 0.929 | 1.216 | 0.948× | 1.243× | — |
| Brainfuck::Array | 1.570 | 1.661 | 1.710 | 1.056× | 1.083× | — |
| Brainfuck::Recursion | 1.133 | 1.204 | 1.426 | 1.067× | 1.261× | gcc |
| CLBG::Fannkuchredux | 0.857 | 0.964 | 0.835 | 1.140× | 0.963× | gcc |
| CLBG::Mandelbrot | 0.960 | 0.982 | 0.974 | 1.021× | 1.014× | — |
| CLBG::Nbody | 0.661 | 0.626 | 0.637 | 0.948× | 0.964× | — |
| CLBG::Spectralnorm | 0.901 | 0.942 | 1.321 | 1.046× | 1.463× | — |
| CSV::Parse | 0.830 | 0.782 | 0.927 | 0.941× | 1.118× | — |
| Calculator::Ast | 0.835 | 0.813 | 0.802 | 0.977× | 0.958× | — |
| Calculator::Interpreter | 1.258 | 1.169 | 1.181 | 0.896× | 0.954× | gcc, clang |
| Compress::ArithDecode | 0.933 | 1.015 | 1.495 | 1.090× | 1.603× | — |
| Compress::ArithEncode | 1.055 | 1.002 | 1.077 | 0.951× | 1.020× | — |
| Compress::BWTDecode | 1.308 | 1.306 | 1.308 | 1.001× | 0.998× | — |
| Compress::BWTEncode | 0.790 | 0.784 | 0.923 | 0.991× | 1.170× | — |
| Compress::HuffDecode | 0.455 | 0.724 | 0.385 | 1.581× | 0.843× | — |
| Compress::HuffEncode | 0.796 | 0.925 | 0.835 | 1.162× | 1.047× | — |
| Compress::LZWDecode | 0.565 | 0.573 | 0.547 | 1.013× | 0.973× | clang |
| Compress::LZWEncode | 0.966 | 0.948 | 0.956 | 0.984× | 0.989× | — |
| Distance::Jaro | 1.163 | 1.194 | 1.208 | 1.027× | 1.041× | — |
| Distance::NGram | 1.179 | 1.192 | 1.132 | 1.012× | 0.962× | — |
| Etc::CacheSimulation | 0.810 | 0.790 | 0.810 | 0.978× | 0.997× | — |
| Etc::GameOfLife | 1.103 | 1.138 | 1.097 | 1.035× | 0.993× | gcc |
| Etc::LogParser | 0.462 | 1.199 | 0.442 | 2.594× | 0.955× | — |
| Etc::NeuralNet | 0.791 | 0.729 | 0.712 | 0.921× | 0.901× | — |
| Etc::Sieve | 2.421 | 3.120 | 2.402 | 1.289× | 0.989× | — |
| Etc::TextRaytracer | 0.636 | 0.635 | 0.830 | 1.000× | 1.303× | — |
| Etc::Words | 0.923 | 0.897 | 0.909 | 0.983× | 0.982× | — |
| Graph::AStar | 1.016 | 1.207 | 1.053 | 1.192× | 0.995× | gcc |
| Graph::BFS | 0.853 | 0.875 | 0.770 | 0.949× | 0.932× | gcc, clang |
| Graph::DFS | 1.047 | 1.003 | 1.020 | 0.965× | 0.902× | gcc |
| Hash::CRC32 | 0.214 | 0.719 | 1.008 | 3.365× | 4.702× | — |
| Hash::SHA256 | 0.361 | 0.917 | 0.782 | 2.539× | 2.165× | — |
| Json::Generate | 0.852 | 0.861 | 0.859 | 1.008× | 1.004× | — |
| Json::ParseDom | 1.000 | 0.976 | 0.981 | 0.976× | 0.979× | clang |
| Json::ParseMapping | 0.953 | 0.927 | 0.935 | 0.971× | 0.980× | — |
| Matmul::Single | 0.762 | 0.762 | 0.762 | 0.995× | 0.995× | — |
| Matmul::T16 | 1.627 | 1.623 | 1.629 | 1.000× | 0.989× | — |
| Matmul::T4 | 0.782 | 0.782 | 0.775 | 0.994× | 0.990× | — |
| Matmul::T8 | 0.833 | 0.829 | 0.834 | 0.996× | 1.002× | — |
| Maze::AStar | 1.054 | 1.062 | 1.056 | 0.994× | 0.948× | gcc |
| Maze::BFS | 0.718 | 0.718 | 0.746 | 0.990× | 0.997× | — |
| Maze::Generator | 1.366 | 1.679 | 1.536 | 1.224× | 1.118× | clang |
| Sort::Merge | 0.735 | 1.058 | 0.849 | 1.442× | 1.154× | — |
| Sort::Quick | 1.110 | 1.147 | 1.125 | 1.037× | 1.013× | — |
| Sort::Self | 1.164 | 1.086 | 1.103 | 0.935× | 0.948× | — |
| Template::Parse | 1.155 | 1.056 | 1.093 | 0.894× | 0.945× | — |
| Template::Regex | 0.988 | 0.957 | 1.101 | 0.966× | 1.113× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.007×.
Compile clang A/A CPU ratio: 1.002×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.16.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51576787642)
