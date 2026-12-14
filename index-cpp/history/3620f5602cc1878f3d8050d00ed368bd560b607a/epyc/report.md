# index-cpp benchmarks

Compiler checkout: `3620f5602cc1878f3d8050d00ed368bd560b607a` · CPU: AMD EPYC 9V74 80-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.063× | 1.060× |
| Compile CPU | 6.439× | 5.535× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,476 |
| gcc | 540,112 | 280,921 | 486,044 |
| clang | 513,720 | 264,561 | 319,202 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.177 | 0.960 | 1.006 | 0.814× | 0.855× | — |
| Base64::Encode | 1.407 | 1.212 | 1.030 | 0.863× | 0.730× | clang |
| Binarytrees::Arena | 2.075 | 2.187 | 2.157 | 1.050× | 1.039× | — |
| Binarytrees::Obj | 2.134 | 1.972 | 2.209 | 0.935× | 1.014× | — |
| Brainfuck::Array | 1.517 | 2.138 | 1.659 | 1.412× | 1.086× | gcc, clang |
| Brainfuck::Recursion | 1.171 | 1.178 | 1.151 | 0.998× | 0.984× | clang |
| CLBG::Fannkuchredux | 0.909 | 0.979 | 0.895 | 1.074× | 0.993× | clang |
| CLBG::Mandelbrot | 1.228 | 1.171 | 1.115 | 0.954× | 0.908× | — |
| CLBG::Nbody | 0.890 | 0.892 | 0.895 | 1.003× | 1.006× | — |
| CLBG::Spectralnorm | 0.894 | 0.927 | 1.575 | 1.037× | 1.762× | — |
| CSV::Parse | 0.911 | 0.823 | 0.903 | 0.902× | 0.996× | — |
| Calculator::Ast | 0.815 | 0.751 | 0.789 | 0.916× | 0.973× | — |
| Calculator::Interpreter | 1.379 | 1.183 | 1.450 | 0.864× | 1.014× | gcc, clang |
| Compress::ArithDecode | 0.821 | 0.812 | 1.396 | 0.990× | 1.700× | — |
| Compress::ArithEncode | 0.927 | 0.855 | 0.952 | 0.921× | 1.025× | — |
| Compress::BWTDecode | 0.558 | 0.542 | 0.571 | 0.972× | 1.021× | — |
| Compress::BWTEncode | 0.835 | 0.859 | 0.987 | 1.028× | 1.198× | — |
| Compress::HuffDecode | 0.452 | 0.599 | 0.414 | 1.328× | 0.917× | — |
| Compress::HuffEncode | 0.724 | 0.776 | 0.917 | 1.057× | 1.315× | — |
| Compress::LZWDecode | 0.600 | 0.617 | 0.572 | 1.032× | 0.952× | — |
| Compress::LZWEncode | 1.013 | 0.978 | 0.998 | 0.969× | 0.985× | — |
| Distance::Jaro | 1.038 | 1.051 | 0.978 | 1.005× | 0.942× | — |
| Distance::NGram | 1.111 | 1.075 | 1.054 | 0.971× | 0.946× | gcc |
| Etc::CacheSimulation | 0.903 | 0.885 | 0.891 | 0.975× | 0.990× | — |
| Etc::GameOfLife | 1.486 | 1.154 | 1.523 | 0.861× | 0.979× | gcc, clang |
| Etc::LogParser | 0.413 | 1.754 | 0.524 | 4.235× | 1.272× | clang |
| Etc::NeuralNet | 0.972 | 0.847 | 0.821 | 0.873× | 0.842× | gcc |
| Etc::Sieve | 1.183 | 1.565 | 1.193 | 1.323× | 1.004× | — |
| Etc::TextRaytracer | 0.895 | 0.881 | 1.060 | 0.996× | 1.188× | — |
| Etc::Words | 1.008 | 0.968 | 1.010 | 0.966× | 1.009× | — |
| Graph::AStar | 1.123 | 1.262 | 1.042 | 1.124× | 0.923× | — |
| Graph::BFS | 1.651 | 1.373 | 1.282 | 0.838× | 0.768× | clang |
| Graph::DFS | 1.446 | 1.241 | 1.286 | 0.862× | 0.870× | gcc |
| Hash::CRC32 | 0.257 | 0.706 | 0.802 | 2.747× | 3.123× | — |
| Hash::SHA256 | 0.385 | 1.175 | 1.183 | 3.055× | 3.070× | — |
| Json::Generate | 0.784 | 0.790 | 0.792 | 1.005× | 1.015× | — |
| Json::ParseDom | 0.980 | 0.920 | 0.911 | 0.943× | 0.913× | — |
| Json::ParseMapping | 0.931 | 0.869 | 0.875 | 0.937× | 0.920× | gcc |
| Matmul::Single | 1.189 | 1.187 | 1.185 | 1.000× | 0.999× | — |
| Matmul::T16 | 2.348 | 2.320 | 2.319 | 0.989× | 0.989× | — |
| Matmul::T4 | 1.165 | 1.169 | 1.165 | 1.003× | 0.998× | — |
| Matmul::T8 | 1.205 | 1.202 | 1.204 | 0.995× | 1.002× | — |
| Maze::AStar | 1.437 | 1.317 | 1.619 | 0.933× | 1.116× | clang |
| Maze::BFS | 1.319 | 1.263 | 1.425 | 0.996× | 1.063× | gcc |
| Maze::Generator | 1.400 | 1.357 | 1.460 | 0.999× | 1.027× | — |
| Sort::Merge | 0.747 | 0.988 | 0.881 | 1.322× | 1.180× | — |
| Sort::Quick | 1.138 | 1.087 | 1.101 | 0.955× | 0.967× | — |
| Sort::Self | 1.099 | 1.043 | 1.059 | 0.947× | 0.963× | — |
| Template::Parse | 1.873 | 1.269 | 1.720 | 0.873× | 0.866× | gcc |
| Template::Regex | 1.438 | 1.244 | 1.616 | 0.985× | 1.073× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.016×.
Compile clang A/A CPU ratio: 0.996×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49331661399)
