# index-cpp benchmarks

Compiler checkout: `f854074f08eac9fdf9ad7473b6989694245accc1` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.071× | 1.067× |
| Compile CPU | 6.331× | 5.782× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,194 | 234,614 |
| gcc | 540,112 | 280,921 | 486,020 |
| clang | 513,720 | 264,561 | 319,198 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.425 | 1.187 | 1.198 | 0.831× | 0.842× | — |
| Base64::Encode | 1.731 | 1.425 | 1.276 | 0.823× | 0.738× | — |
| Binarytrees::Arena | 2.413 | 2.393 | 2.465 | 0.993× | 1.020× | — |
| Binarytrees::Obj | 1.430 | 1.411 | 1.708 | 1.002× | 1.235× | — |
| Brainfuck::Array | 2.374 | 2.804 | 2.861 | 1.189× | 1.139× | — |
| Brainfuck::Recursion | 1.735 | 1.740 | 1.702 | 1.000× | 0.971× | — |
| CLBG::Fannkuchredux | 0.974 | 1.149 | 0.974 | 1.193× | 0.998× | — |
| CLBG::Mandelbrot | 1.364 | 1.348 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.035 | 1.054 | 1.055 | 1.019× | 1.020× | — |
| CLBG::Spectralnorm | 1.097 | 1.139 | 1.733 | 1.038× | 1.581× | — |
| CSV::Parse | 1.105 | 1.071 | 1.133 | 0.969× | 1.023× | — |
| Calculator::Ast | 0.984 | 0.970 | 0.985 | 0.982× | 0.997× | — |
| Calculator::Interpreter | 1.338 | 1.257 | 1.368 | 0.940× | 1.014× | — |
| Compress::ArithDecode | 0.957 | 0.947 | 1.599 | 0.991× | 1.670× | — |
| Compress::ArithEncode | 1.014 | 0.979 | 1.109 | 0.964× | 1.092× | — |
| Compress::BWTDecode | 0.643 | 0.645 | 0.655 | 1.002× | 1.021× | — |
| Compress::BWTEncode | 1.161 | 1.094 | 1.355 | 0.950× | 1.162× | — |
| Compress::HuffDecode | 0.615 | 0.773 | 0.516 | 1.256× | 0.840× | — |
| Compress::HuffEncode | 0.988 | 1.227 | 1.031 | 1.241× | 1.044× | — |
| Compress::LZWDecode | 0.732 | 0.729 | 0.702 | 0.997× | 0.961× | — |
| Compress::LZWEncode | 1.331 | 1.276 | 1.288 | 0.958× | 0.966× | — |
| Distance::Jaro | 1.195 | 1.167 | 1.147 | 0.978× | 0.961× | — |
| Distance::NGram | 1.355 | 1.315 | 1.280 | 0.972× | 0.947× | — |
| Etc::CacheSimulation | 1.103 | 1.082 | 1.111 | 0.972× | 1.005× | — |
| Etc::GameOfLife | 1.179 | 1.123 | 1.184 | 0.949× | 1.007× | — |
| Etc::LogParser | 0.679 | 1.982 | 0.663 | 2.949× | 0.975× | — |
| Etc::NeuralNet | 1.245 | 1.105 | 1.078 | 0.917× | 0.869× | gcc |
| Etc::Sieve | 1.540 | 1.813 | 1.531 | 1.294× | 0.994× | gcc, clang |
| Etc::TextRaytracer | 0.979 | 1.020 | 1.337 | 1.040× | 1.366× | — |
| Etc::Words | 1.316 | 1.268 | 1.302 | 0.969× | 0.992× | — |
| Graph::AStar | 1.067 | 1.290 | 1.048 | 1.214× | 0.979× | — |
| Graph::BFS | 1.377 | 1.155 | 1.082 | 0.829× | 0.788× | — |
| Graph::DFS | 1.248 | 1.151 | 1.212 | 0.923× | 0.971× | — |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.746× | 3.119× | — |
| Hash::SHA256 | 0.451 | 1.470 | 1.381 | 3.257× | 3.060× | — |
| Json::Generate | 1.132 | 1.142 | 1.117 | 1.011× | 0.982× | — |
| Json::ParseDom | 1.227 | 1.171 | 1.190 | 0.954× | 0.971× | — |
| Json::ParseMapping | 1.169 | 1.114 | 1.136 | 0.948× | 0.977× | — |
| Matmul::Single | 1.381 | 1.385 | 1.382 | 1.003× | 1.000× | — |
| Matmul::T16 | 2.609 | 2.609 | 2.635 | 1.002× | 1.008× | — |
| Matmul::T4 | 1.352 | 1.350 | 1.351 | 0.999× | 0.999× | — |
| Matmul::T8 | 1.371 | 1.367 | 1.372 | 0.998× | 1.000× | — |
| Maze::AStar | 1.198 | 1.069 | 1.236 | 0.887× | 1.015× | gcc, clang |
| Maze::BFS | 1.332 | 1.323 | 1.421 | 1.010× | 1.107× | clang |
| Maze::Generator | 1.166 | 1.224 | 1.208 | 1.046× | 1.042× | — |
| Sort::Merge | 0.857 | 1.126 | 1.023 | 1.311× | 1.194× | — |
| Sort::Quick | 1.297 | 1.230 | 1.248 | 0.948× | 0.962× | — |
| Sort::Self | 1.274 | 1.204 | 1.227 | 0.945× | 0.962× | — |
| Template::Parse | 1.241 | 1.237 | 1.228 | 0.997× | 0.997× | clang |
| Template::Regex | 1.349 | 1.321 | 1.480 | 0.994× | 1.107× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.003×.
Compile clang A/A CPU ratio: 1.005×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50729114862)
