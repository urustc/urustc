# index-cpp benchmarks

Compiler checkout: `26ca4594d6efae92be6e21481565455eae8d265a` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.080× | 1.065× |
| Compile CPU | 6.302× | 5.807× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,194 | 234,634 |
| gcc | 540,112 | 280,921 | 485,956 |
| clang | 513,720 | 264,561 | 318,548 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.435 | 1.199 | 1.211 | 0.839× | 0.840× | — |
| Base64::Encode | 1.752 | 1.440 | 1.294 | 0.822× | 0.733× | — |
| Binarytrees::Arena | 2.422 | 2.404 | 2.482 | 0.995× | 1.024× | — |
| Binarytrees::Obj | 1.417 | 1.530 | 1.696 | 1.068× | 1.202× | gcc |
| Brainfuck::Array | 2.421 | 2.806 | 2.852 | 1.136× | 1.150× | gcc, clang |
| Brainfuck::Recursion | 1.735 | 1.736 | 1.703 | 1.014× | 0.979× | — |
| CLBG::Fannkuchredux | 0.978 | 1.145 | 0.974 | 1.182× | 0.997× | — |
| CLBG::Mandelbrot | 1.363 | 1.349 | 1.333 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.034 | 1.056 | 1.056 | 1.016× | 1.022× | — |
| CLBG::Spectralnorm | 1.097 | 1.139 | 1.739 | 1.039× | 1.586× | — |
| CSV::Parse | 1.107 | 1.078 | 1.131 | 0.984× | 1.016× | — |
| Calculator::Ast | 0.984 | 0.968 | 0.988 | 0.980× | 1.003× | — |
| Calculator::Interpreter | 1.347 | 1.302 | 1.413 | 0.970× | 1.023× | clang |
| Compress::ArithDecode | 0.957 | 0.947 | 1.601 | 0.986× | 1.675× | — |
| Compress::ArithEncode | 1.015 | 0.980 | 1.109 | 0.964× | 1.091× | — |
| Compress::BWTDecode | 0.648 | 0.655 | 0.658 | 1.008× | 1.018× | — |
| Compress::BWTEncode | 1.185 | 1.135 | 1.353 | 0.954× | 1.151× | — |
| Compress::HuffDecode | 0.617 | 0.778 | 0.514 | 1.259× | 0.833× | — |
| Compress::HuffEncode | 0.990 | 1.232 | 1.031 | 1.246× | 1.041× | — |
| Compress::LZWDecode | 0.736 | 0.734 | 0.704 | 0.994× | 0.957× | — |
| Compress::LZWEncode | 1.329 | 1.281 | 1.297 | 0.965× | 0.970× | — |
| Distance::Jaro | 1.194 | 1.169 | 1.147 | 0.977× | 0.960× | — |
| Distance::NGram | 1.347 | 1.319 | 1.283 | 0.984× | 0.953× | — |
| Etc::CacheSimulation | 1.103 | 1.091 | 1.122 | 0.998× | 1.015× | — |
| Etc::GameOfLife | 1.184 | 1.161 | 1.211 | 0.977× | 1.022× | — |
| Etc::LogParser | 0.682 | 1.938 | 0.665 | 2.892× | 0.956× | gcc |
| Etc::NeuralNet | 1.243 | 1.213 | 1.079 | 0.925× | 0.873× | clang |
| Etc::Sieve | 1.546 | 1.969 | 1.372 | 1.291× | 0.888× | — |
| Etc::TextRaytracer | 0.978 | 1.022 | 1.337 | 1.044× | 1.367× | — |
| Etc::Words | 1.314 | 1.280 | 1.320 | 0.971× | 1.002× | clang |
| Graph::AStar | 1.080 | 1.298 | 1.060 | 1.198× | 0.982× | — |
| Graph::BFS | 1.486 | 1.221 | 1.159 | 0.818× | 0.760× | clang |
| Graph::DFS | 1.276 | 1.165 | 1.244 | 0.910× | 0.976× | — |
| Hash::CRC32 | 0.293 | 0.804 | 0.914 | 2.746× | 3.119× | — |
| Hash::SHA256 | 0.452 | 1.474 | 1.379 | 3.255× | 3.052× | — |
| Json::Generate | 1.137 | 1.147 | 1.115 | 1.007× | 0.979× | — |
| Json::ParseDom | 1.230 | 1.175 | 1.191 | 0.956× | 0.968× | — |
| Json::ParseMapping | 1.173 | 1.119 | 1.137 | 0.954× | 0.971× | — |
| Matmul::Single | 1.382 | 1.386 | 1.383 | 1.002× | 1.001× | — |
| Matmul::T16 | 2.618 | 2.615 | 2.624 | 0.996× | 1.000× | — |
| Matmul::T4 | 1.354 | 1.352 | 1.353 | 0.998× | 0.999× | — |
| Matmul::T8 | 1.373 | 1.368 | 1.372 | 0.996× | 0.999× | — |
| Maze::AStar | 1.314 | 1.208 | 1.393 | 0.905× | 1.042× | clang |
| Maze::BFS | 1.438 | 1.542 | 1.659 | 1.070× | 1.139× | clang |
| Maze::Generator | 1.204 | 1.281 | 1.245 | 1.060× | 1.026× | — |
| Sort::Merge | 0.858 | 1.128 | 1.024 | 1.313× | 1.196× | — |
| Sort::Quick | 1.298 | 1.232 | 1.249 | 0.947× | 0.963× | — |
| Sort::Self | 1.275 | 1.206 | 1.228 | 0.946× | 0.964× | — |
| Template::Parse | 1.343 | 1.527 | 1.466 | 1.159× | 1.040× | gcc, clang |
| Template::Regex | 1.377 | 1.492 | 1.656 | 1.074× | 1.121× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.992×.
Compile clang A/A CPU ratio: 0.991×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.3 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50725813871)
