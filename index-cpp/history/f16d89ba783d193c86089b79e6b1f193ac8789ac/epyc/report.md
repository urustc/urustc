# index-cpp benchmarks

Compiler checkout: `f16d89ba783d193c86089b79e6b1f193ac8789ac` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.072× | 1.064× |
| Compile CPU | 6.332× | 5.767× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,194 | 234,658 |
| gcc | 540,112 | 280,921 | 486,006 |
| clang | 513,720 | 264,561 | 319,056 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.418 | 1.181 | 1.203 | 0.836× | 0.841× | — |
| Base64::Encode | 1.723 | 1.415 | 1.276 | 0.824× | 0.734× | — |
| Binarytrees::Arena | 2.417 | 2.396 | 2.482 | 0.992× | 1.027× | — |
| Binarytrees::Obj | 1.514 | 1.385 | 1.647 | 0.936× | 1.069× | — |
| Brainfuck::Array | 2.628 | 2.805 | 2.872 | 1.102× | 1.085× | clang |
| Brainfuck::Recursion | 1.736 | 1.736 | 1.699 | 1.001× | 0.979× | clang |
| CLBG::Fannkuchredux | 0.972 | 1.140 | 0.980 | 1.171× | 1.009× | — |
| CLBG::Mandelbrot | 1.364 | 1.348 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.035 | 1.055 | 1.055 | 1.020× | 1.018× | — |
| CLBG::Spectralnorm | 1.098 | 1.138 | 1.737 | 1.038× | 1.581× | — |
| CSV::Parse | 1.108 | 1.068 | 1.139 | 0.963× | 1.027× | — |
| Calculator::Ast | 0.982 | 0.960 | 0.983 | 0.977× | 0.999× | — |
| Calculator::Interpreter | 1.293 | 1.236 | 1.377 | 0.974× | 1.069× | — |
| Compress::ArithDecode | 0.955 | 0.946 | 1.600 | 0.991× | 1.675× | — |
| Compress::ArithEncode | 1.014 | 0.978 | 1.109 | 0.965× | 1.092× | — |
| Compress::BWTDecode | 0.643 | 0.646 | 0.657 | 1.002× | 1.023× | — |
| Compress::BWTEncode | 1.155 | 1.094 | 1.348 | 0.950× | 1.165× | — |
| Compress::HuffDecode | 0.613 | 0.774 | 0.514 | 1.260× | 0.835× | — |
| Compress::HuffEncode | 0.988 | 1.224 | 1.030 | 1.239× | 1.041× | — |
| Compress::LZWDecode | 0.730 | 0.732 | 0.698 | 1.008× | 0.961× | — |
| Compress::LZWEncode | 1.333 | 1.281 | 1.293 | 0.969× | 0.957× | — |
| Distance::Jaro | 1.193 | 1.168 | 1.147 | 0.979× | 0.961× | — |
| Distance::NGram | 1.349 | 1.313 | 1.281 | 0.974× | 0.953× | — |
| Etc::CacheSimulation | 1.115 | 1.086 | 1.099 | 0.977× | 0.983× | gcc |
| Etc::GameOfLife | 1.158 | 1.102 | 1.217 | 0.953× | 1.047× | gcc |
| Etc::LogParser | 0.676 | 1.941 | 0.653 | 2.889× | 0.977× | gcc, clang |
| Etc::NeuralNet | 1.244 | 1.107 | 1.079 | 0.892× | 0.877× | gcc |
| Etc::Sieve | 1.379 | 1.809 | 1.371 | 1.313× | 0.993× | — |
| Etc::TextRaytracer | 0.979 | 1.019 | 1.338 | 1.041× | 1.364× | — |
| Etc::Words | 1.304 | 1.268 | 1.317 | 0.966× | 0.999× | — |
| Graph::AStar | 1.048 | 1.280 | 1.040 | 1.227× | 0.976× | — |
| Graph::BFS | 1.357 | 1.129 | 1.052 | 0.845× | 0.765× | — |
| Graph::DFS | 1.223 | 1.132 | 1.196 | 0.944× | 0.968× | — |
| Hash::CRC32 | 0.293 | 0.804 | 0.915 | 2.746× | 3.121× | — |
| Hash::SHA256 | 0.452 | 1.472 | 1.375 | 3.261× | 3.049× | — |
| Json::Generate | 1.128 | 1.145 | 1.120 | 1.016× | 0.989× | — |
| Json::ParseDom | 1.226 | 1.171 | 1.195 | 0.958× | 0.974× | — |
| Json::ParseMapping | 1.166 | 1.117 | 1.139 | 0.956× | 0.974× | — |
| Matmul::Single | 1.380 | 1.383 | 1.379 | 1.002× | 1.000× | — |
| Matmul::T16 | 2.626 | 2.615 | 2.633 | 0.996× | 0.999× | — |
| Matmul::T4 | 1.352 | 1.350 | 1.349 | 1.000× | 0.996× | — |
| Matmul::T8 | 1.369 | 1.368 | 1.373 | 1.000× | 1.001× | — |
| Maze::AStar | 1.135 | 1.043 | 1.203 | 0.901× | 1.042× | gcc, clang |
| Maze::BFS | 1.161 | 1.216 | 1.486 | 1.098× | 1.060× | gcc, clang |
| Maze::Generator | 1.151 | 1.200 | 1.210 | 1.041× | 1.032× | — |
| Sort::Merge | 0.856 | 1.121 | 1.023 | 1.311× | 1.194× | — |
| Sort::Quick | 1.297 | 1.230 | 1.249 | 0.949× | 0.962× | — |
| Sort::Self | 1.273 | 1.204 | 1.227 | 0.946× | 0.963× | — |
| Template::Parse | 1.241 | 1.192 | 1.308 | 0.992× | 1.017× | gcc, clang |
| Template::Regex | 1.348 | 1.298 | 1.544 | 1.002× | 1.135× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.999×.
Compile clang A/A CPU ratio: 0.989×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50687365954)
