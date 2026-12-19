# index-cpp benchmarks

Compiler checkout: `f66f2a25a0f239d3be4e85bf7c66a3b4530133f1` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.075× | 1.064× |
| Compile CPU | 6.691× | 6.165× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 620,648 | 322,354 | 234,594 |
| gcc | 540,112 | 280,921 | 486,138 |
| clang | 513,720 | 264,561 | 319,156 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.393 | 1.184 | 1.200 | 0.847× | 0.860× | — |
| Base64::Encode | 1.734 | 1.421 | 1.272 | 0.817× | 0.732× | — |
| Binarytrees::Arena | 2.301 | 2.375 | 2.452 | 1.027× | 1.066× | — |
| Binarytrees::Obj | 1.347 | 1.353 | 1.563 | 0.998× | 1.177× | gcc |
| Brainfuck::Array | 2.538 | 2.804 | 2.843 | 1.125× | 1.121× | — |
| Brainfuck::Recursion | 1.741 | 1.736 | 1.709 | 0.995× | 0.976× | — |
| CLBG::Fannkuchredux | 0.999 | 1.142 | 0.979 | 1.137× | 0.978× | — |
| CLBG::Mandelbrot | 1.363 | 1.349 | 1.333 | 0.989× | 0.979× | — |
| CLBG::Nbody | 1.036 | 1.054 | 1.057 | 1.015× | 1.020× | — |
| CLBG::Spectralnorm | 1.092 | 1.139 | 1.735 | 1.044× | 1.589× | — |
| CSV::Parse | 1.200 | 1.069 | 1.126 | 0.893× | 0.941× | — |
| Calculator::Ast | 1.002 | 0.963 | 0.980 | 0.960× | 0.983× | gcc |
| Calculator::Interpreter | 1.310 | 1.268 | 1.364 | 0.928× | 1.035× | — |
| Compress::ArithDecode | 0.942 | 0.944 | 1.600 | 1.003× | 1.699× | — |
| Compress::ArithEncode | 1.086 | 0.980 | 1.109 | 0.901× | 1.021× | — |
| Compress::BWTDecode | 0.641 | 0.646 | 0.657 | 1.009× | 1.020× | — |
| Compress::BWTEncode | 1.101 | 1.139 | 1.343 | 1.021× | 1.197× | gcc |
| Compress::HuffDecode | 0.604 | 0.778 | 0.514 | 1.281× | 0.850× | — |
| Compress::HuffEncode | 0.968 | 1.227 | 1.032 | 1.266× | 1.066× | — |
| Compress::LZWDecode | 0.732 | 0.730 | 0.703 | 0.998× | 0.959× | — |
| Compress::LZWEncode | 1.348 | 1.287 | 1.300 | 0.951× | 0.967× | — |
| Distance::Jaro | 1.210 | 1.168 | 1.147 | 0.966× | 0.948× | — |
| Distance::NGram | 1.351 | 1.318 | 1.282 | 0.976× | 0.953× | — |
| Etc::CacheSimulation | 1.144 | 1.088 | 1.118 | 0.948× | 0.967× | clang |
| Etc::GameOfLife | 1.211 | 1.113 | 1.181 | 0.936× | 0.981× | — |
| Etc::LogParser | 0.519 | 1.905 | 0.653 | 3.657× | 1.271× | gcc |
| Etc::NeuralNet | 1.252 | 1.103 | 1.081 | 0.882× | 0.853× | — |
| Etc::Sieve | 1.380 | 1.893 | 1.376 | 1.380× | 0.993× | gcc, clang |
| Etc::TextRaytracer | 1.044 | 1.022 | 1.338 | 0.978× | 1.282× | — |
| Etc::Words | 1.318 | 1.273 | 1.313 | 0.963× | 1.001× | — |
| Graph::AStar | 1.123 | 1.293 | 1.037 | 1.146× | 0.925× | — |
| Graph::BFS | 1.402 | 1.177 | 1.064 | 0.851× | 0.756× | gcc, clang |
| Graph::DFS | 1.333 | 1.159 | 1.216 | 0.883× | 0.905× | — |
| Hash::CRC32 | 0.293 | 0.804 | 0.914 | 2.744× | 3.119× | — |
| Hash::SHA256 | 0.451 | 1.472 | 1.378 | 3.260× | 3.052× | — |
| Json::Generate | 1.126 | 1.131 | 1.096 | 1.002× | 0.973× | — |
| Json::ParseDom | 1.231 | 1.167 | 1.185 | 0.947× | 0.964× | clang |
| Json::ParseMapping | 1.170 | 1.111 | 1.133 | 0.948× | 0.969× | — |
| Matmul::Single | 1.381 | 1.386 | 1.383 | 1.004× | 1.001× | — |
| Matmul::T16 | 2.615 | 2.620 | 2.626 | 0.997× | 1.006× | — |
| Matmul::T4 | 1.355 | 1.353 | 1.353 | 0.998× | 1.000× | — |
| Matmul::T8 | 1.372 | 1.368 | 1.375 | 0.997× | 1.004× | — |
| Maze::AStar | 1.172 | 1.074 | 1.272 | 0.940× | 1.035× | clang |
| Maze::BFS | 1.234 | 1.405 | 1.438 | 1.189× | 1.160× | gcc, clang |
| Maze::Generator | 1.173 | 1.218 | 1.219 | 1.052× | 1.043× | — |
| Sort::Merge | 0.857 | 1.125 | 1.022 | 1.313× | 1.191× | — |
| Sort::Quick | 1.347 | 1.230 | 1.248 | 0.913× | 0.927× | — |
| Sort::Self | 1.247 | 1.204 | 1.227 | 0.966× | 0.984× | — |
| Template::Parse | 1.282 | 1.240 | 1.250 | 0.982× | 0.959× | clang |
| Template::Regex | 1.341 | 1.339 | 1.536 | 1.047× | 1.160× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.007×.
Compile clang A/A CPU ratio: 0.995×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.6 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50464197108)
