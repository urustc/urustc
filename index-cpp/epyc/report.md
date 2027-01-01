# index-cpp benchmarks

Compiler checkout: `5c372eace30c7aad67cdea0da93715c9bc7e1526` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.072× | 1.055× |
| Compile CPU | 6.555× | 5.495× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,138 | 234,974 |
| gcc | 540,112 | 280,921 | 486,100 |
| clang | 513,720 | 264,561 | 319,208 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.163 | 0.954 | 0.998 | 0.819× | 0.859× | — |
| Base64::Encode | 1.387 | 1.201 | 1.013 | 0.861× | 0.728× | — |
| Binarytrees::Arena | 2.122 | 2.171 | 2.152 | 1.031× | 1.024× | — |
| Binarytrees::Obj | 2.059 | 1.909 | 2.032 | 0.932× | 0.996× | gcc |
| Brainfuck::Array | 1.653 | 2.136 | 1.562 | 1.343× | 0.952× | gcc, clang |
| Brainfuck::Recursion | 1.008 | 1.180 | 1.146 | 1.172× | 1.137× | — |
| CLBG::Fannkuchredux | 0.915 | 0.983 | 0.908 | 1.078× | 0.989× | — |
| CLBG::Mandelbrot | 1.239 | 1.171 | 1.116 | 0.945× | 0.901× | — |
| CLBG::Nbody | 0.890 | 0.891 | 0.895 | 1.002× | 1.007× | — |
| CLBG::Spectralnorm | 0.893 | 0.927 | 1.578 | 1.038× | 1.768× | — |
| CSV::Parse | 0.923 | 0.827 | 0.903 | 0.897× | 0.981× | — |
| Calculator::Ast | 0.798 | 0.749 | 0.789 | 0.940× | 0.993× | — |
| Calculator::Interpreter | 1.259 | 1.140 | 1.216 | 0.901× | 0.994× | — |
| Compress::ArithDecode | 0.847 | 0.812 | 1.396 | 0.956× | 1.644× | — |
| Compress::ArithEncode | 0.878 | 0.855 | 0.953 | 0.973× | 1.084× | — |
| Compress::BWTDecode | 0.543 | 0.540 | 0.560 | 0.994× | 1.031× | — |
| Compress::BWTEncode | 0.893 | 0.855 | 0.976 | 0.958× | 1.090× | — |
| Compress::HuffDecode | 0.470 | 0.600 | 0.414 | 1.261× | 0.884× | gcc |
| Compress::HuffEncode | 0.776 | 0.776 | 0.919 | 1.006× | 1.161× | — |
| Compress::LZWDecode | 0.594 | 0.615 | 0.558 | 1.029× | 0.947× | — |
| Compress::LZWEncode | 0.997 | 0.977 | 0.996 | 0.980× | 0.999× | — |
| Distance::Jaro | 1.058 | 1.052 | 0.978 | 0.995× | 0.924× | — |
| Distance::NGram | 1.095 | 1.075 | 1.054 | 0.982× | 0.964× | — |
| Etc::CacheSimulation | 0.893 | 0.887 | 0.889 | 0.998× | 0.986× | — |
| Etc::GameOfLife | 1.120 | 1.098 | 1.070 | 0.956× | 0.943× | gcc, clang |
| Etc::LogParser | 0.528 | 1.751 | 0.522 | 3.348× | 0.968× | gcc |
| Etc::NeuralNet | 0.966 | 0.849 | 0.818 | 0.879× | 0.857× | clang |
| Etc::Sieve | 1.186 | 1.566 | 1.196 | 1.322× | 1.012× | — |
| Etc::TextRaytracer | 0.833 | 0.881 | 1.062 | 1.058× | 1.275× | — |
| Etc::Words | 1.006 | 0.964 | 1.002 | 0.954× | 0.999× | — |
| Graph::AStar | 1.065 | 1.243 | 1.022 | 1.170× | 0.960× | — |
| Graph::BFS | 1.702 | 1.358 | 1.194 | 0.791× | 0.708× | clang |
| Graph::DFS | 1.333 | 1.229 | 1.254 | 0.921× | 0.946× | — |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.123× | — |
| Hash::SHA256 | 0.384 | 1.171 | 1.177 | 3.042× | 3.065× | — |
| Json::Generate | 0.775 | 0.780 | 0.789 | 0.996× | 1.019× | — |
| Json::ParseDom | 0.921 | 0.925 | 0.904 | 0.988× | 0.982× | — |
| Json::ParseMapping | 0.877 | 0.877 | 0.855 | 0.997× | 0.976× | — |
| Matmul::Single | 1.185 | 1.187 | 1.191 | 1.002× | 1.002× | — |
| Matmul::T16 | 2.309 | 2.321 | 2.308 | 0.997× | 0.993× | — |
| Matmul::T4 | 1.165 | 1.168 | 1.164 | 1.002× | 1.000× | — |
| Matmul::T8 | 1.203 | 1.206 | 1.204 | 1.000× | 0.998× | — |
| Maze::AStar | 1.345 | 1.263 | 1.393 | 0.945× | 1.053× | — |
| Maze::BFS | 1.199 | 1.195 | 1.191 | 0.989× | 1.001× | — |
| Maze::Generator | 1.304 | 1.323 | 1.321 | 1.004× | 1.017× | — |
| Sort::Merge | 0.738 | 0.988 | 0.879 | 1.339× | 1.192× | — |
| Sort::Quick | 1.117 | 1.085 | 1.100 | 0.972× | 0.985× | — |
| Sort::Self | 1.057 | 1.042 | 1.056 | 0.985× | 1.000× | — |
| Template::Parse | 1.131 | 1.142 | 1.056 | 1.042× | 0.969× | gcc, clang |
| Template::Regex | 1.113 | 1.169 | 1.231 | 1.051× | 1.099× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.994×.
Compile clang A/A CPU ratio: 1.007×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53194760150)
