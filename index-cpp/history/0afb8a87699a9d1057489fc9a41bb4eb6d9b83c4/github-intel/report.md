# index-cpp benchmarks

Compiler checkout: `0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.081× | 1.103× |
| Compile CPU | 6.485× | 5.266× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,092 |
| gcc | 540,112 | 280,921 | 486,038 |
| clang | 513,720 | 264,561 | 319,498 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.848 | 0.737 | 0.856 | 0.868× | 1.012× | — |
| Base64::Encode | 0.927 | 1.010 | 0.802 | 1.085× | 0.864× | — |
| Binarytrees::Arena | 2.104 | 1.926 | 2.188 | 0.920× | 1.016× | gcc |
| Binarytrees::Obj | 0.995 | 0.891 | 1.248 | 0.864× | 1.247× | gcc, clang |
| Brainfuck::Array | 1.573 | 1.653 | 1.717 | 1.053× | 1.093× | — |
| Brainfuck::Recursion | 1.141 | 1.206 | 1.428 | 1.062× | 1.250× | — |
| CLBG::Fannkuchredux | 0.862 | 0.966 | 0.837 | 1.121× | 0.977× | — |
| CLBG::Mandelbrot | 0.983 | 0.983 | 0.976 | 0.998× | 0.991× | — |
| CLBG::Nbody | 0.659 | 0.625 | 0.637 | 0.947× | 0.965× | — |
| CLBG::Spectralnorm | 0.900 | 0.940 | 1.323 | 1.044× | 1.469× | — |
| CSV::Parse | 0.800 | 0.783 | 0.927 | 0.977× | 1.155× | — |
| Calculator::Ast | 0.868 | 0.808 | 0.862 | 0.926× | 0.990× | — |
| Calculator::Interpreter | 1.280 | 1.163 | 1.492 | 0.909× | 1.152× | clang |
| Compress::ArithDecode | 0.927 | 1.015 | 1.499 | 1.095× | 1.615× | — |
| Compress::ArithEncode | 1.022 | 1.000 | 1.077 | 0.981× | 1.055× | — |
| Compress::BWTDecode | 1.313 | 1.316 | 1.317 | 1.002× | 1.003× | — |
| Compress::BWTEncode | 0.786 | 0.784 | 0.929 | 0.998× | 1.186× | — |
| Compress::HuffDecode | 0.483 | 0.726 | 0.392 | 1.501× | 0.810× | — |
| Compress::HuffEncode | 0.841 | 0.930 | 0.835 | 1.105× | 0.995× | — |
| Compress::LZWDecode | 0.569 | 0.581 | 0.560 | 1.019× | 0.982× | — |
| Compress::LZWEncode | 0.962 | 0.948 | 0.958 | 0.985× | 0.993× | — |
| Distance::Jaro | 1.151 | 1.194 | 1.212 | 1.039× | 1.049× | — |
| Distance::NGram | 1.177 | 1.190 | 1.136 | 1.010× | 0.962× | clang |
| Etc::CacheSimulation | 0.811 | 0.790 | 0.805 | 0.975× | 0.994× | — |
| Etc::GameOfLife | 1.121 | 1.161 | 1.111 | 1.033× | 0.991× | — |
| Etc::LogParser | 0.459 | 1.188 | 0.441 | 2.584× | 0.964× | gcc |
| Etc::NeuralNet | 0.790 | 0.726 | 0.711 | 0.923× | 0.898× | — |
| Etc::Sieve | 2.469 | 3.191 | 2.468 | 1.287× | 0.997× | — |
| Etc::TextRaytracer | 0.637 | 0.636 | 0.829 | 0.998× | 1.300× | — |
| Etc::Words | 0.931 | 0.895 | 0.918 | 0.964× | 0.985× | — |
| Graph::AStar | 1.030 | 1.211 | 1.074 | 1.186× | 1.042× | gcc, clang |
| Graph::BFS | 0.919 | 0.845 | 0.962 | 0.982× | 1.038× | gcc, clang |
| Graph::DFS | 1.058 | 1.003 | 1.043 | 0.960× | 0.984× | gcc, clang |
| Hash::CRC32 | 0.214 | 0.718 | 1.013 | 3.355× | 4.725× | — |
| Hash::SHA256 | 0.336 | 0.917 | 0.784 | 2.730× | 2.338× | — |
| Json::Generate | 0.859 | 0.867 | 0.864 | 1.009× | 1.008× | — |
| Json::ParseDom | 1.018 | 0.985 | 0.990 | 0.968× | 0.970× | — |
| Json::ParseMapping | 0.968 | 0.935 | 0.941 | 0.966× | 0.972× | — |
| Matmul::Single | 0.774 | 0.764 | 0.773 | 0.993× | 0.998× | — |
| Matmul::T16 | 1.653 | 1.659 | 1.657 | 1.007× | 0.995× | — |
| Matmul::T4 | 0.794 | 0.790 | 0.791 | 0.995× | 0.999× | — |
| Matmul::T8 | 0.853 | 0.847 | 0.849 | 1.004× | 0.994× | — |
| Maze::AStar | 1.212 | 0.913 | 1.505 | 0.841× | 1.248× | clang |
| Maze::BFS | 0.746 | 0.738 | 0.939 | 0.973× | 1.209× | clang |
| Maze::Generator | 1.369 | 1.559 | 1.857 | 1.224× | 1.299× | gcc |
| Sort::Merge | 0.738 | 1.059 | 0.853 | 1.439× | 1.158× | — |
| Sort::Quick | 1.106 | 1.151 | 1.131 | 1.043× | 1.022× | — |
| Sort::Self | 1.194 | 1.089 | 1.110 | 0.915× | 0.927× | — |
| Template::Parse | 1.219 | 1.120 | 1.238 | 0.914× | 1.038× | clang |
| Template::Regex | 1.010 | 0.972 | 1.141 | 0.944× | 1.145× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.015×.
Compile clang A/A CPU ratio: 0.993×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.16.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51878710923)
