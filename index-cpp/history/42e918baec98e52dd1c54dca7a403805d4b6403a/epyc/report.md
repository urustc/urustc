# index-cpp benchmarks

Compiler checkout: `42e918baec98e52dd1c54dca7a403805d4b6403a` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.071× | 1.066× |
| Compile CPU | 6.418× | 5.260× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,692 |
| gcc | 540,112 | 280,921 | 486,032 |
| clang | 513,720 | 264,561 | 318,922 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.258 | 0.956 | 1.065 | 0.788× | 0.808× | gcc, clang |
| Base64::Encode | 1.435 | 1.209 | 1.097 | 0.874× | 0.732× | gcc |
| Binarytrees::Arena | 2.244 | 2.232 | 2.342 | 1.040× | 0.998× | gcc, clang |
| Binarytrees::Obj | 2.178 | 2.022 | 2.262 | 0.947× | 1.036× | gcc |
| Brainfuck::Array | 1.667 | 2.166 | 1.647 | 1.404× | 0.917× | gcc |
| Brainfuck::Recursion | 1.071 | 1.196 | 1.279 | 1.170× | 1.152× | gcc, clang |
| CLBG::Fannkuchredux | 0.952 | 0.985 | 0.974 | 1.063× | 0.992× | clang |
| CLBG::Mandelbrot | 1.278 | 1.183 | 1.208 | 0.948× | 0.914× | clang |
| CLBG::Nbody | 0.919 | 0.895 | 0.971 | 0.993× | 1.025× | clang |
| CLBG::Spectralnorm | 0.931 | 0.932 | 1.711 | 1.026× | 1.774× | clang |
| CSV::Parse | 0.908 | 0.835 | 0.970 | 0.942× | 1.023× | gcc, clang |
| Calculator::Ast | 0.835 | 0.758 | 0.845 | 0.921× | 1.011× | gcc, clang |
| Calculator::Interpreter | 1.248 | 1.151 | 1.379 | 0.913× | 1.065× | gcc |
| Compress::ArithDecode | 0.894 | 0.820 | 1.521 | 0.970× | 1.652× | clang |
| Compress::ArithEncode | 0.955 | 0.861 | 1.042 | 0.964× | 1.072× | — |
| Compress::BWTDecode | 0.571 | 0.544 | 0.613 | 0.974× | 1.040× | clang |
| Compress::BWTEncode | 0.956 | 0.860 | 1.071 | 0.904× | 1.089× | clang |
| Compress::HuffDecode | 0.497 | 0.603 | 0.462 | 1.264× | 0.878× | clang |
| Compress::HuffEncode | 0.869 | 0.784 | 0.999 | 0.917× | 1.099× | clang |
| Compress::LZWDecode | 0.633 | 0.625 | 0.615 | 1.038× | 0.950× | gcc |
| Compress::LZWEncode | 1.054 | 0.987 | 1.090 | 0.981× | 1.018× | — |
| Distance::Jaro | 1.128 | 1.063 | 1.071 | 0.987× | 0.918× | — |
| Distance::NGram | 1.171 | 1.090 | 1.147 | 0.981× | 0.954× | clang |
| Etc::CacheSimulation | 0.927 | 0.887 | 0.960 | 0.997× | 1.008× | gcc |
| Etc::GameOfLife | 1.194 | 1.052 | 1.286 | 0.977× | 0.983× | gcc |
| Etc::LogParser | 0.566 | 1.765 | 0.569 | 3.412× | 0.961× | gcc |
| Etc::NeuralNet | 1.011 | 0.940 | 0.910 | 0.904× | 0.877× | gcc, clang |
| Etc::Sieve | 1.240 | 1.567 | 1.290 | 1.324× | 1.003× | gcc, clang |
| Etc::TextRaytracer | 0.861 | 0.883 | 1.151 | 1.058× | 1.266× | gcc |
| Etc::Words | 1.044 | 0.974 | 1.086 | 0.957× | 0.994× | gcc |
| Graph::AStar | 1.078 | 1.269 | 1.103 | 1.182× | 1.013× | gcc, clang |
| Graph::BFS | 1.715 | 1.357 | 1.342 | 0.787× | 0.766× | gcc, clang |
| Graph::DFS | 1.379 | 1.259 | 1.363 | 0.922× | 0.961× | gcc, clang |
| Hash::CRC32 | 0.266 | 0.710 | 0.860 | 2.698× | 3.144× | gcc |
| Hash::SHA256 | 0.396 | 1.177 | 1.256 | 3.017× | 3.094× | gcc |
| Json::Generate | 0.826 | 0.788 | 0.841 | 1.001× | 0.976× | gcc, clang |
| Json::ParseDom | 0.951 | 0.921 | 0.962 | 0.988× | 0.951× | gcc, clang |
| Json::ParseMapping | 0.929 | 0.869 | 0.917 | 0.971× | 0.942× | clang |
| Matmul::Single | 1.222 | 1.207 | 1.302 | 1.019× | 1.000× | clang |
| Matmul::T16 | 2.454 | 2.353 | 2.502 | 0.996× | 0.997× | gcc, clang |
| Matmul::T4 | 1.228 | 1.195 | 1.275 | 1.021× | 0.999× | gcc, clang |
| Matmul::T8 | 1.273 | 1.216 | 1.326 | 0.998× | 0.992× | gcc, clang |
| Maze::AStar | 1.279 | 1.259 | 1.596 | 0.960× | 1.167× | gcc |
| Maze::BFS | 1.152 | 1.235 | 1.356 | 1.059× | 1.136× | gcc |
| Maze::Generator | 1.346 | 1.377 | 1.437 | 1.027× | 1.045× | gcc |
| Sort::Merge | 0.770 | 0.997 | 0.940 | 1.329× | 1.169× | — |
| Sort::Quick | 1.161 | 1.097 | 1.198 | 0.970× | 1.004× | gcc |
| Sort::Self | 1.123 | 1.055 | 1.140 | 0.964× | 0.983× | clang |
| Template::Parse | 1.107 | 1.027 | 1.295 | 0.962× | 1.098× | gcc |
| Template::Regex | 1.189 | 1.117 | 1.392 | 1.035× | 1.101× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.999×.
Compile clang A/A CPU ratio: 0.993×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.5 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50920364835)
