# index-cpp benchmarks

Compiler checkout: `f5550e724633a4955336fdbf60f1b9ceed27fc5e` · CPU: AMD EPYC 7763 64-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.058× | 1.067× |
| Compile CPU | 6.367× | 5.814× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 601,608 | 306,194 | 234,646 |
| gcc | 540,112 | 280,921 | 486,048 |
| clang | 513,720 | 264,561 | 319,134 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 1.425 | 1.205 | 1.201 | 0.840× | 0.843× | gcc |
| Base64::Encode | 1.732 | 1.454 | 1.282 | 0.831× | 0.740× | gcc, clang |
| Binarytrees::Arena | 2.433 | 2.432 | 2.490 | 0.991× | 1.020× | — |
| Binarytrees::Obj | 1.500 | 1.521 | 1.634 | 0.997× | 1.089× | — |
| Brainfuck::Array | 2.473 | 2.806 | 2.837 | 1.143× | 1.139× | — |
| Brainfuck::Recursion | 1.734 | 1.736 | 1.703 | 1.001× | 0.984× | — |
| CLBG::Fannkuchredux | 0.982 | 1.154 | 0.973 | 1.170× | 1.001× | — |
| CLBG::Mandelbrot | 1.364 | 1.349 | 1.334 | 0.989× | 0.978× | — |
| CLBG::Nbody | 1.035 | 1.051 | 1.056 | 1.015× | 1.021× | — |
| CLBG::Spectralnorm | 1.097 | 1.139 | 1.736 | 1.039× | 1.580× | — |
| CSV::Parse | 1.131 | 1.074 | 1.129 | 0.946× | 1.001× | — |
| Calculator::Ast | 0.987 | 0.978 | 0.983 | 0.992× | 0.998× | — |
| Calculator::Interpreter | 1.383 | 1.276 | 1.383 | 0.910× | 1.008× | gcc, clang |
| Compress::ArithDecode | 0.956 | 0.946 | 1.602 | 0.990× | 1.672× | — |
| Compress::ArithEncode | 1.014 | 0.980 | 1.109 | 0.965× | 1.093× | — |
| Compress::BWTDecode | 0.643 | 0.646 | 0.657 | 1.001× | 1.019× | gcc |
| Compress::BWTEncode | 1.169 | 1.102 | 1.352 | 0.951× | 1.156× | — |
| Compress::HuffDecode | 0.618 | 0.774 | 0.512 | 1.258× | 0.835× | gcc |
| Compress::HuffEncode | 0.989 | 1.228 | 1.031 | 1.241× | 1.041× | — |
| Compress::LZWDecode | 0.735 | 0.730 | 0.700 | 0.994× | 0.952× | — |
| Compress::LZWEncode | 1.338 | 1.276 | 1.294 | 0.959× | 0.965× | — |
| Distance::Jaro | 1.192 | 1.168 | 1.146 | 0.979× | 0.960× | — |
| Distance::NGram | 1.355 | 1.313 | 1.288 | 0.967× | 0.949× | — |
| Etc::CacheSimulation | 1.111 | 1.095 | 1.128 | 0.990× | 1.012× | clang |
| Etc::GameOfLife | 1.193 | 1.212 | 1.185 | 0.982× | 1.033× | gcc, clang |
| Etc::LogParser | 0.686 | 1.968 | 0.666 | 2.850× | 0.986× | clang |
| Etc::NeuralNet | 1.240 | 1.105 | 1.143 | 0.883× | 0.921× | — |
| Etc::Sieve | 1.383 | 1.910 | 1.535 | 1.314× | 1.058× | gcc, clang |
| Etc::TextRaytracer | 0.978 | 1.015 | 1.337 | 1.037× | 1.366× | — |
| Etc::Words | 1.317 | 1.279 | 1.322 | 0.976× | 1.003× | — |
| Graph::AStar | 1.090 | 1.317 | 1.068 | 1.208× | 0.989× | gcc |
| Graph::BFS | 1.544 | 1.225 | 1.151 | 0.745× | 0.774× | gcc |
| Graph::DFS | 1.294 | 1.186 | 1.260 | 0.920× | 1.001× | gcc |
| Hash::CRC32 | 0.293 | 0.804 | 0.914 | 2.747× | 3.119× | — |
| Hash::SHA256 | 0.452 | 1.473 | 1.377 | 3.263× | 3.049× | — |
| Json::Generate | 1.135 | 1.141 | 1.119 | 0.995× | 0.987× | — |
| Json::ParseDom | 1.229 | 1.179 | 1.188 | 0.950× | 0.971× | — |
| Json::ParseMapping | 1.169 | 1.133 | 1.135 | 0.954× | 0.972× | gcc |
| Matmul::Single | 1.380 | 1.384 | 1.379 | 1.003× | 1.000× | — |
| Matmul::T16 | 2.628 | 2.620 | 2.610 | 1.003× | 0.992× | — |
| Matmul::T4 | 1.353 | 1.352 | 1.351 | 0.999× | 0.999× | — |
| Matmul::T8 | 1.373 | 1.372 | 1.381 | 0.999× | 1.007× | — |
| Maze::AStar | 1.282 | 1.173 | 1.246 | 0.864× | 1.043× | gcc, clang |
| Maze::BFS | 1.420 | 1.418 | 1.444 | 0.956× | 1.076× | gcc, clang |
| Maze::Generator | 1.230 | 1.296 | 1.261 | 1.011× | 1.031× | gcc, clang |
| Sort::Merge | 0.857 | 1.127 | 1.023 | 1.304× | 1.195× | — |
| Sort::Quick | 1.298 | 1.230 | 1.248 | 0.947× | 0.963× | — |
| Sort::Self | 1.276 | 1.205 | 1.227 | 0.946× | 0.963× | — |
| Template::Parse | 1.312 | 1.284 | 1.256 | 0.893× | 0.979× | gcc, clang |
| Template::Regex | 1.417 | 1.377 | 1.540 | 0.842× | 1.143× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.010×.
Compile clang A/A CPU ratio: 1.011×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.15.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50676103268)
