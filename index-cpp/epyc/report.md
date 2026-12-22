# index-cpp benchmarks

Compiler checkout: `d39ec895698d62a10bd96a3b712f0953f80f752b` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.073× | 1.069× |
| Compile CPU | 6.286× | 5.774× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,066 | 234,580 |
| gcc | 540,112 | 280,921 | 486,056 |
| clang | 513,720 | 264,561 | 319,414 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.417 | 1.178 | 1.192 | 0.830× | 0.841× | — |
| Base64::Encode | 1.720 | 1.413 | 1.264 | 0.821× | 0.736× | clang |
| Binarytrees::Arena | 2.395 | 2.371 | 2.455 | 0.988× | 1.026× | — |
| Binarytrees::Obj | 1.373 | 1.460 | 1.776 | 1.071× | 1.269× | gcc, clang |
| Brainfuck::Array | 2.494 | 2.808 | 2.865 | 1.080× | 1.143× | — |
| Brainfuck::Recursion | 1.639 | 1.736 | 1.710 | 1.059× | 1.044× | — |
| CLBG::Fannkuchredux | 0.981 | 1.142 | 0.979 | 1.167× | 1.010× | — |
| CLBG::Mandelbrot | 1.364 | 1.349 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.034 | 1.054 | 1.056 | 1.018× | 1.022× | — |
| CLBG::Spectralnorm | 1.091 | 1.138 | 1.738 | 1.042× | 1.593× | — |
| CSV::Parse | 1.107 | 1.069 | 1.127 | 0.965× | 1.015× | — |
| Calculator::Ast | 1.010 | 0.968 | 0.976 | 0.957× | 0.955× | — |
| Calculator::Interpreter | 1.294 | 1.239 | 1.333 | 0.956× | 1.030× | — |
| Compress::ArithDecode | 0.956 | 0.946 | 1.602 | 0.987× | 1.676× | — |
| Compress::ArithEncode | 1.014 | 0.979 | 1.109 | 0.965× | 1.089× | — |
| Compress::BWTDecode | 0.640 | 0.643 | 0.653 | 1.005× | 1.019× | — |
| Compress::BWTEncode | 1.191 | 1.090 | 1.342 | 0.915× | 1.128× | — |
| Compress::HuffDecode | 0.613 | 0.769 | 0.513 | 1.253× | 0.834× | — |
| Compress::HuffEncode | 0.990 | 1.230 | 1.033 | 1.236× | 1.042× | — |
| Compress::LZWDecode | 0.726 | 0.724 | 0.694 | 0.998× | 0.957× | — |
| Compress::LZWEncode | 1.335 | 1.282 | 1.296 | 0.956× | 0.970× | — |
| Distance::Jaro | 1.194 | 1.168 | 1.147 | 0.979× | 0.962× | — |
| Distance::NGram | 1.347 | 1.315 | 1.284 | 0.978× | 0.956× | — |
| Etc::CacheSimulation | 1.115 | 1.103 | 1.115 | 0.977× | 0.996× | clang |
| Etc::GameOfLife | 1.134 | 1.091 | 1.156 | 0.971× | 1.013× | — |
| Etc::LogParser | 0.685 | 2.042 | 0.653 | 2.977× | 0.965× | — |
| Etc::NeuralNet | 1.225 | 1.101 | 1.082 | 0.898× | 0.881× | gcc, clang |
| Etc::Sieve | 1.374 | 1.807 | 1.368 | 1.316× | 0.996× | — |
| Etc::TextRaytracer | 0.978 | 1.020 | 1.337 | 1.041× | 1.366× | — |
| Etc::Words | 1.311 | 1.275 | 1.305 | 0.974× | 0.990× | — |
| Graph::AStar | 1.059 | 1.292 | 1.043 | 1.210× | 0.982× | — |
| Graph::BFS | 1.284 | 1.103 | 1.087 | 0.875× | 0.868× | — |
| Graph::DFS | 1.221 | 1.130 | 1.188 | 0.925× | 0.995× | clang |
| Hash::CRC32 | 0.293 | 0.805 | 0.914 | 2.747× | 3.119× | — |
| Hash::SHA256 | 0.451 | 1.472 | 1.378 | 3.258× | 3.055× | — |
| Json::Generate | 1.120 | 1.137 | 1.110 | 1.015× | 0.993× | clang |
| Json::ParseDom | 1.221 | 1.167 | 1.187 | 0.956× | 0.970× | — |
| Json::ParseMapping | 1.164 | 1.111 | 1.131 | 0.957× | 0.969× | — |
| Matmul::Single | 1.379 | 1.381 | 1.379 | 1.002× | 1.000× | — |
| Matmul::T16 | 2.613 | 2.602 | 2.593 | 0.996× | 0.990× | — |
| Matmul::T4 | 1.351 | 1.349 | 1.349 | 0.998× | 0.998× | — |
| Matmul::T8 | 1.368 | 1.372 | 1.369 | 1.002× | 1.000× | — |
| Maze::AStar | 1.122 | 1.007 | 1.155 | 0.904× | 1.007× | clang |
| Maze::BFS | 1.133 | 1.207 | 1.220 | 1.039× | 1.080× | gcc |
| Maze::Generator | 1.176 | 1.224 | 1.208 | 1.051× | 1.037× | — |
| Sort::Merge | 0.855 | 1.119 | 1.022 | 1.310× | 1.195× | — |
| Sort::Quick | 1.297 | 1.229 | 1.248 | 0.948× | 0.963× | — |
| Sort::Self | 1.254 | 1.204 | 1.225 | 0.960× | 0.977× | — |
| Template::Parse | 1.156 | 1.139 | 1.147 | 0.981× | 0.989× | — |
| Template::Regex | 1.308 | 1.265 | 1.418 | 0.967× | 1.085× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.995×.
Compile clang A/A CPU ratio: 1.002×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.7 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50993737526)
