# Public benchmarks: Intel (GitHub)

Measured compiler: [`d108bbbd6`](https://github.com/urustc/urustc/commit/d108bbbd621fc5c84179950cbcf1fe19645076b3) · [CI run](https://github.com/urustc/urustc/actions/runs/50647166146) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 79 | 3.00× | 79 |
| Compile CPU, `-O0` | 3.05× | 79 | 3.16× | 79 |
| Compile CPU, `-O3` | 4.34× | 81 | 3.88× | 81 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.14× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.26× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.28× | 81 | 1.20× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.02× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.966 to 1.014; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.72× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/nbody/2 | 0.88× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.110 | 0.383 | 3.48× | 0.286 | 2.60× | ok |
| Adobe-C++/loop_unroll | 0.081 | 0.799 | 9.86× | 0.296 | 3.65× | ok |
| Adobe-C++/simple_types_constant_folding | 0.089 | 0.931 | 10.46× | 0.359 | 4.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.074 | 0.684 | 9.24× | 0.300 | 4.05× | ok |
| Adobe-C++/stepanov_abstraction | 0.059 | 0.248 | 4.20× | 0.185 | 3.14× | ok |
| Adobe-C++/stepanov_vector | 0.113 | 0.419 | 3.71× | 0.392 | 3.47× | ok |
| Bullet | 7.816 | 25.992 | 3.33× | 25.193 | 3.22× | ok |
| CLAMR | 3.607 | 13.506 | 3.74× | 14.273 | 3.96× | ok |
| CoyoteBench/almabench | 0.044 | 0.120 | 2.73× | 0.118 | 2.68× | ok |
| CoyoteBench/fftbench | 0.178 | 0.398 | 2.24× | 0.523 | 2.94× | ok |
| CoyoteBench/huffbench | 0.049 | 0.091 | 1.86× | 0.147 | 3.00× | ok |
| CoyoteBench/lpbench | 0.043 | 0.105 | 2.44× | 0.123 | 2.86× | ok |
| DOE/HACCKernels | 0.166 | 0.452 | 2.72× | 0.519 | 3.13× | ok |
| DOE/HPCCG | 1.016 | 2.440 | 2.40× | 3.319 | 3.27× | ok |
| DOE/PENNANT | 2.207 | 5.802 | 2.63× | 6.301 | 2.86× | ok |
| DOE/miniFE | 0.982 | 3.327 | 3.39× | 3.295 | 3.36× | ok |
| Misc-C++-EH/spirit | 0.702 | 3.607 | 5.14× | 3.089 | 4.40× | ok |
| Misc-C++-Large/ray | 0.161 | 0.416 | 2.58× | 0.442 | 2.75× | ok |
| Misc-C++-Large/sphereflake | 0.129 | 0.305 | 2.36× | 0.461 | 3.57× | ok |
| Misc-C++/bigfib | 0.180 | 0.506 | 2.81× | 0.598 | 3.32× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.134 | 2.79× | 0.144 | 3.00× | ok |
| Misc-C++/stepanov_container | 0.243 | 0.835 | 3.44× | 0.871 | 3.58× | ok |
| Misc-C++/stepanov_v1p2 | 0.045 | 0.165 | 3.67× | 0.139 | 3.09× | ok |
| PAQ8p | 0.095 | 0.619 | 6.52× | 0.323 | 3.40× | ok |
| Prolangs-C++/life | 0.005 | 0.043 | — | 0.035 | — | ok |
| Prolangs-C++/ocean | 0.016 | 0.086 | 5.37× | 0.069 | 4.31× | ok |
| Prolangs-C++/primes | 0.008 | 0.032 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.105 | 0.261 | 2.49× | 0.319 | 3.04× | ok |
| Shootout-C++/ackermann | 0.103 | 0.247 | 2.40× | 0.311 | 3.02× | ok |
| Shootout-C++/ary3 | 0.131 | 0.321 | 2.45× | 0.445 | 3.40× | ok |
| Shootout-C++/fibo | 0.094 | 0.222 | 2.36× | 0.294 | 3.13× | ok |
| Shootout-C++/hash | 0.154 | 0.393 | 2.55× | 0.454 | 2.95× | ok |
| Shootout-C++/hash2 | 0.162 | 0.426 | 2.63× | 0.449 | 2.77× | ok |
| Shootout-C++/heapsort | 0.146 | 0.269 | 1.84× | 0.388 | 2.66× | ok |
| Shootout-C++/lists | 0.113 | 0.294 | 2.60× | 0.358 | 3.17× | ok |
| Shootout-C++/lists1 | 0.131 | 0.347 | 2.65× | 0.394 | 3.01× | ok |
| Shootout-C++/matrix | 0.106 | 0.226 | 2.13× | 0.318 | 3.00× | ok |
| Shootout-C++/methcall | 0.103 | 0.246 | 2.39× | 0.304 | 2.95× | ok |
| Shootout-C++/moments | 0.150 | 0.378 | 2.52× | 0.440 | 2.93× | ok |
| Shootout-C++/random | 0.132 | 0.273 | 2.07× | 0.379 | 2.87× | ok |
| Shootout-C++/sieve | 0.139 | 0.309 | 2.22× | 0.434 | 3.12× | ok |
| SmallPT | 0.044 | 0.135 | 3.07× | 0.139 | 3.16× | ok |
| Stanford/Bubblesort | 0.012 | 0.037 | 3.08× | 0.042 | 3.50× | ok |
| Stanford/FloatMM | 0.012 | 0.038 | 3.17× | 0.042 | 3.50× | ok |
| Stanford/Puzzle | 0.013 | 0.048 | 3.69× | 0.045 | 3.46× | ok |
| Stanford/Treesort | 0.012 | 0.040 | 3.33× | 0.042 | 3.50× | ok |
| bg/binarytrees/2 | 0.105 | 0.222 | 2.11× | 0.308 | 2.93× | ok |
| bg/fannkuchredux/3 | 0.048 | 0.102 | 2.12× | 0.122 | 2.54× | ok |
| bg/fasta/1 | 0.085 | 0.177 | 2.08× | 0.198 | 2.33× | ok |
| bg/fasta/2 | 0.080 | 0.174 | 2.17× | 0.197 | 2.46× | ok |
| bg/fasta/3 | 0.121 | 0.298 | 2.46× | 0.374 | 3.09× | ok |
| bg/fasta/4 | 0.124 | 0.227 | 1.83× | 0.336 | 2.71× | ok |
| bg/fasta/6 | 0.204 | 0.544 | 2.67× | 0.711 | 3.49× | ok |
| bg/mandelbrot/0 | 0.236 | 0.636 | 2.69× | 0.727 | 3.08× | ok |
| bg/mandelbrot/2 | 0.136 | 0.314 | 2.31× | 0.451 | 3.32× | ok |
| bg/mandelbrot/3 | 0.137 | 0.289 | 2.11× | 0.405 | 2.96× | ok |
| bg/mandelbrot/5 | 0.071 | 0.154 | 2.17× | 0.199 | 2.80× | ok |
| bg/mandelbrot/7 | 0.075 | 0.194 | 2.59× | 0.202 | 2.69× | ok |
| bg/mandelbrot/9 | 0.062 | 0.179 | 2.89× | 0.177 | 2.85× | ok |
| bg/nbody/1 | 0.048 | 0.164 | 3.42× | 0.150 | 3.12× | ok |
| bg/nbody/2 | 0.044 | 0.108 | 2.45× | 0.129 | 2.93× | ok |
| bg/nbody/3 | 0.044 | 0.097 | 2.20× | 0.121 | 2.75× | ok |
| bg/nbody/6 | 0.044 | 0.159 | 3.61× | 0.142 | 3.23× | ok |
| bg/pidigits/4 | 0.199 | 0.511 | 2.57× | 0.612 | 3.08× | ok |
| bg/pidigits/5 | 0.118 | 0.252 | 2.14× | 0.375 | 3.18× | ok |
| bg/revcomp/1 | 0.137 | 0.325 | 2.37× | 0.421 | 3.07× | ok |
| bg/revcomp/5 | 0.122 | 0.290 | 2.38× | 0.347 | 2.84× | ok |
| bg/spectralnorm/1 | 0.180 | 0.401 | 2.23× | 0.606 | 3.37× | ok |
| box2d | 2.224 | 6.405 | 2.88× | 4.743 | 2.13× | ok |
| fmt | 0.754 | 3.497 | 4.64× | 3.148 | 4.18× | ok |
| hexxagon | 0.399 | 0.951 | 2.38× | 1.315 | 3.30× | ok |
| lambda | 0.084 | 0.453 | 5.39× | 0.341 | 4.06× | ok |
| minisat | 0.099 | 0.439 | 4.43× | 0.348 | 3.52× | ok |
| nlohmann-json | 0.538 | 2.583 | 4.80× | 2.321 | 4.31× | ok |
| pugixml | 0.421 | 1.973 | 4.69× | 1.616 | 3.84× | ok |
| pugixml-tests | 5.708 | 22.107 | 3.87× | 18.541 | 3.25× | ok |
| rapidjson | 0.179 | 0.696 | 3.89× | 0.576 | 3.22× | ok |
| re2 | 4.303 | 15.745 | 3.66× | 10.057 | 2.34× | ok |
| re2-test-re2 | 7.050 | 22.665 | 3.21× | 24.627 | 3.49× | ok |
| re2-test-search | 6.925 | 21.167 | 3.06× | 22.377 | 3.23× | ok |
| tramp3d-v4 | 0.983 | 11.790 | 11.99× | 3.919 | 3.99× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.178 | 1.363 | 7.66× | 0.710 | 3.99× | ok |
| Adobe-C++/loop_unroll | 0.691 | 8.260 | 11.95× | 6.535 | 9.46× | ok |
| Adobe-C++/simple_types_constant_folding | 0.370 | 4.185 | 11.31× | 3.206 | 8.66× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.309 | 3.512 | 11.37× | 2.997 | 9.70× | ok |
| Adobe-C++/stepanov_abstraction | 0.161 | 1.532 | 9.52× | 0.798 | 4.96× | ok |
| Adobe-C++/stepanov_vector | 0.206 | 2.237 | 10.86× | 0.774 | 3.76× | ok |
| Bullet | 9.462 | 56.056 | 5.92× | 41.152 | 4.35× | ok |
| CLAMR | 6.107 | 34.441 | 5.64× | 27.540 | 4.51× | ok |
| CoyoteBench/almabench | 0.054 | 0.235 | 4.35× | 0.163 | 3.02× | ok |
| CoyoteBench/fftbench | 0.194 | 0.647 | 3.34× | 0.683 | 3.52× | ok |
| CoyoteBench/huffbench | 0.061 | 0.286 | 4.69× | 0.211 | 3.46× | ok |
| CoyoteBench/lpbench | 0.054 | 0.259 | 4.80× | 0.319 | 5.91× | ok |
| DOE/HACCKernels | 0.180 | 0.625 | 3.47× | 0.612 | 3.40× | ok |
| DOE/HPCCG | 1.199 | 3.435 | 2.86× | 4.229 | 3.53× | ok |
| DOE/PENNANT | 2.655 | 8.995 | 3.39× | 8.750 | 3.30× | ok |
| DOE/miniFE | 1.327 | 6.282 | 4.73× | 5.244 | 3.95× | ok |
| Misc-C++-EH/spirit | 0.911 | 5.535 | 6.08× | 4.633 | 5.09× | ok |
| Misc-C++-Large/ray | 0.157 | 0.703 | 4.48× | 0.507 | 3.23× | ok |
| Misc-C++-Large/sphereflake | 0.158 | 1.027 | 6.50× | 0.586 | 3.71× | ok |
| Misc-C++/bigfib | 0.218 | 0.728 | 3.34× | 0.784 | 3.60× | ok |
| Misc-C++/oopack_v1p8 | 0.058 | 0.261 | 4.50× | 0.237 | 4.09× | ok |
| Misc-C++/stepanov_container | 0.326 | 1.349 | 4.14× | 1.214 | 3.72× | ok |
| Misc-C++/stepanov_v1p2 | 0.060 | 0.310 | 5.17× | 0.276 | 4.60× | ok |
| PAQ8p | 0.449 | 5.405 | 12.04× | 2.327 | 5.18× | ok |
| Prolangs-C++/life | 0.012 | 0.135 | 11.25× | 0.083 | 6.92× | ok |
| Prolangs-C++/ocean | 0.032 | 0.277 | 8.66× | 0.166 | 5.19× | ok |
| Prolangs-C++/primes | 0.010 | 0.049 | 4.90× | 0.046 | 4.60× | ok |
| Shootout-C++-EH/except | 0.108 | 0.305 | 2.82× | 0.337 | 3.12× | ok |
| Shootout-C++/ackermann | 0.106 | 0.315 | 2.97× | 0.322 | 3.04× | ok |
| Shootout-C++/ary3 | 0.142 | 0.381 | 2.68× | 0.405 | 2.85× | ok |
| Shootout-C++/fibo | 0.096 | 0.304 | 3.17× | 0.322 | 3.35× | ok |
| Shootout-C++/hash | 0.176 | 0.543 | 3.09× | 0.579 | 3.29× | ok |
| Shootout-C++/hash2 | 0.172 | 0.656 | 3.81× | 0.639 | 3.72× | ok |
| Shootout-C++/heapsort | 0.137 | 0.320 | 2.34× | 0.406 | 2.96× | ok |
| Shootout-C++/lists | 0.126 | 0.326 | 2.59× | 0.409 | 3.25× | ok |
| Shootout-C++/lists1 | 0.142 | 0.402 | 2.83× | 0.447 | 3.15× | ok |
| Shootout-C++/matrix | 0.114 | 0.301 | 2.64× | 0.482 | 4.23× | ok |
| Shootout-C++/methcall | 0.096 | 0.289 | 3.01× | 0.311 | 3.24× | ok |
| Shootout-C++/moments | 0.168 | 0.466 | 2.77× | 0.521 | 3.10× | ok |
| Shootout-C++/random | 0.136 | 0.316 | 2.32× | 0.386 | 2.84× | ok |
| Shootout-C++/sieve | 0.147 | 0.354 | 2.41× | 0.434 | 2.95× | ok |
| SmallPT | 0.058 | 0.442 | 7.62× | 0.259 | 4.47× | ok |
| Stanford/Bubblesort | 0.015 | 0.071 | 4.73× | 0.061 | 4.07× | ok |
| Stanford/FloatMM | 0.017 | 0.081 | 4.76× | 0.088 | 5.18× | ok |
| Stanford/Puzzle | 0.029 | 0.173 | 5.97× | 0.154 | 5.31× | ok |
| Stanford/Treesort | 0.018 | 0.112 | 6.22× | 0.065 | 3.61× | ok |
| bg/binarytrees/2 | 0.112 | 0.585 | 5.22× | 0.352 | 3.14× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.165 | 3.11× | 0.156 | 2.94× | ok |
| bg/fasta/1 | 0.093 | 0.224 | 2.41× | 0.245 | 2.63× | ok |
| bg/fasta/2 | 0.082 | 0.229 | 2.79× | 0.312 | 3.80× | ok |
| bg/fasta/3 | 0.129 | 0.361 | 2.80× | 0.391 | 3.03× | ok |
| bg/fasta/4 | 0.113 | 0.293 | 2.59× | 0.384 | 3.40× | ok |
| bg/fasta/6 | 0.222 | 0.723 | 3.26× | 0.812 | 3.66× | ok |
| bg/mandelbrot/0 | 0.273 | 0.889 | 3.26× | 0.892 | 3.27× | ok |
| bg/mandelbrot/2 | 0.137 | 0.397 | 2.90× | 0.543 | 3.96× | ok |
| bg/mandelbrot/3 | 0.141 | 0.353 | 2.50× | 0.474 | 3.36× | ok |
| bg/mandelbrot/5 | 0.078 | 0.212 | 2.72× | 0.239 | 3.06× | ok |
| bg/mandelbrot/7 | 0.085 | 0.299 | 3.52× | 0.271 | 3.19× | ok |
| bg/mandelbrot/9 | 0.072 | 0.285 | 3.96× | 0.230 | 3.19× | ok |
| bg/nbody/1 | 0.060 | 0.238 | 3.97× | 0.272 | 4.53× | ok |
| bg/nbody/2 | 0.053 | 0.203 | 3.83× | 0.198 | 3.74× | ok |
| bg/nbody/3 | 0.053 | 0.168 | 3.17× | 0.164 | 3.09× | ok |
| bg/nbody/6 | 0.058 | 0.263 | 4.53× | 0.254 | 4.38× | ok |
| bg/pidigits/4 | 0.207 | 0.569 | 2.75× | 0.699 | 3.38× | ok |
| bg/pidigits/5 | 0.131 | 0.304 | 2.32× | 0.428 | 3.27× | ok |
| bg/revcomp/1 | 0.150 | 0.367 | 2.45× | 0.420 | 2.80× | ok |
| bg/revcomp/5 | 0.129 | 0.382 | 2.96× | 0.388 | 3.01× | ok |
| bg/spectralnorm/1 | 0.194 | 0.565 | 2.91× | 0.678 | 3.49× | ok |
| box2d | 2.728 | 10.869 | 3.98× | 9.704 | 3.56× | ok |
| fmt | 1.422 | 8.028 | 5.65× | 6.148 | 4.32× | ok |
| hexxagon | 0.459 | 1.601 | 3.49× | 1.673 | 3.64× | ok |
| lambda | 0.176 | 1.649 | 9.37× | 0.817 | 4.64× | ok |
| minisat | 0.208 | 1.523 | 7.32× | 1.015 | 4.88× | ok |
| nlohmann-json | 0.995 | 4.377 | 4.40× | 4.456 | 4.48× | ok |
| pugixml | 1.047 | 8.106 | 7.74× | 5.825 | 5.56× | ok |
| pugixml-tests | 8.214 | 52.343 | 6.37× | 35.946 | 4.38× | ok |
| rapidjson | 0.321 | 1.755 | 5.47× | 1.052 | 3.28× | ok |
| re2 | 3.954 | 26.745 | 6.76× | 14.207 | 3.59× | ok |
| re2-test-re2 | 8.694 | 39.221 | 4.51× | 33.795 | 3.89× | ok |
| re2-test-search | 8.483 | 35.692 | 4.21× | 30.137 | 3.55× | ok |
| tramp3d-v4 | 3.188 | 32.491 | 10.19× | 18.905 | 5.93× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.101 | 0.219 | 2.17× | 0.246 | 2.44× | ok |
| Adobe-C++/loop_unroll | 0.055 | 0.161 | 2.93× | 0.171 | 3.11× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.169 | 2.91× | 0.179 | 3.09× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.053 | 0.157 | 2.96× | 0.160 | 3.02× | ok |
| Adobe-C++/stepanov_abstraction | 0.047 | 0.100 | 2.13× | 0.141 | 3.00× | ok |
| Adobe-C++/stepanov_vector | 0.104 | 0.190 | 1.83× | 0.315 | 3.03× | ok |
| Bullet | 7.542 | 16.071 | 2.13× | 20.458 | 2.71× | ok |
| CLAMR | 3.207 | 7.382 | 2.30× | 11.225 | 3.50× | ok |
| CoyoteBench/almabench | 0.041 | 0.099 | 2.41× | 0.110 | 2.68× | ok |
| CoyoteBench/fftbench | 0.170 | 0.357 | 2.10× | 0.485 | 2.85× | ok |
| CoyoteBench/huffbench | 0.046 | 0.078 | 1.70× | 0.139 | 3.02× | ok |
| CoyoteBench/lpbench | 0.043 | 0.088 | 2.05× | 0.114 | 2.65× | ok |
| DOE/HACCKernels | 0.161 | 0.413 | 2.57× | 0.475 | 2.95× | ok |
| DOE/HPCCG | 0.972 | 2.185 | 2.25× | 3.106 | 3.20× | ok |
| DOE/PENNANT | 2.096 | 4.457 | 2.13× | 6.041 | 2.88× | ok |
| DOE/miniFE | 0.899 | 2.223 | 2.47× | 2.853 | 3.17× | ok |
| Misc-C++-EH/spirit | 0.480 | 1.299 | 2.71× | 2.008 | 4.18× | ok |
| Misc-C++-Large/ray | 0.159 | 0.337 | 2.12× | 0.407 | 2.56× | ok |
| Misc-C++-Large/sphereflake | 0.126 | 0.300 | 2.38× | 0.430 | 3.41× | ok |
| Misc-C++/bigfib | 0.165 | 0.346 | 2.10× | 0.524 | 3.18× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.097 | 2.11× | 0.129 | 2.80× | ok |
| Misc-C++/stepanov_container | 0.222 | 0.517 | 2.33× | 0.728 | 3.28× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.094 | 2.24× | 0.117 | 2.79× | ok |
| PAQ8p | 0.064 | 0.167 | 2.61× | 0.190 | 2.97× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.030 | 2.31× | 0.044 | 3.38× | ok |
| Prolangs-C++/primes | 0.008 | 0.023 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.103 | 0.262 | 2.54× | 0.307 | 2.98× | ok |
| Shootout-C++/ackermann | 0.102 | 0.256 | 2.51× | 0.299 | 2.93× | ok |
| Shootout-C++/ary3 | 0.127 | 0.259 | 2.04× | 0.419 | 3.30× | ok |
| Shootout-C++/fibo | 0.092 | 0.225 | 2.45× | 0.283 | 3.08× | ok |
| Shootout-C++/hash | 0.144 | 0.305 | 2.12× | 0.405 | 2.81× | ok |
| Shootout-C++/hash2 | 0.153 | 0.322 | 2.10× | 0.401 | 2.62× | ok |
| Shootout-C++/heapsort | 0.138 | 0.280 | 2.03× | 0.374 | 2.71× | ok |
| Shootout-C++/lists | 0.108 | 0.249 | 2.31× | 0.330 | 3.06× | ok |
| Shootout-C++/lists1 | 0.124 | 0.314 | 2.53× | 0.358 | 2.89× | ok |
| Shootout-C++/matrix | 0.105 | 0.224 | 2.13× | 0.304 | 2.90× | ok |
| Shootout-C++/methcall | 0.102 | 0.240 | 2.35× | 0.292 | 2.86× | ok |
| Shootout-C++/moments | 0.143 | 0.307 | 2.15× | 0.400 | 2.80× | ok |
| Shootout-C++/random | 0.132 | 0.283 | 2.14× | 0.367 | 2.78× | ok |
| Shootout-C++/sieve | 0.133 | 0.255 | 1.92× | 0.401 | 3.02× | ok |
| SmallPT | 0.045 | 0.084 | 1.87× | 0.125 | 2.78× | ok |
| Stanford/Bubblesort | 0.012 | 0.032 | 2.67× | 0.047 | 3.92× | ok |
| Stanford/FloatMM | 0.012 | 0.031 | 2.58× | 0.039 | 3.25× | ok |
| Stanford/Puzzle | 0.013 | 0.033 | 2.54× | 0.041 | 3.15× | ok |
| Stanford/Treesort | 0.012 | 0.032 | 2.67× | 0.039 | 3.25× | ok |
| bg/binarytrees/2 | 0.105 | 0.219 | 2.09× | 0.297 | 2.83× | ok |
| bg/fannkuchredux/3 | 0.047 | 0.088 | 1.87× | 0.116 | 2.47× | ok |
| bg/fasta/1 | 0.081 | 0.142 | 1.75× | 0.180 | 2.22× | ok |
| bg/fasta/2 | 0.078 | 0.140 | 1.79× | 0.183 | 2.35× | ok |
| bg/fasta/3 | 0.120 | 0.287 | 2.39× | 0.377 | 3.14× | ok |
| bg/fasta/4 | 0.124 | 0.221 | 1.78× | 0.294 | 2.37× | ok |
| bg/fasta/6 | 0.187 | 0.396 | 2.12× | 0.625 | 3.34× | ok |
| bg/mandelbrot/0 | 0.199 | 0.456 | 2.29× | 0.679 | 3.41× | ok |
| bg/mandelbrot/2 | 0.121 | 0.292 | 2.41× | 0.421 | 3.48× | ok |
| bg/mandelbrot/3 | 0.134 | 0.284 | 2.12× | 0.391 | 2.92× | ok |
| bg/mandelbrot/5 | 0.068 | 0.152 | 2.24× | 0.182 | 2.68× | ok |
| bg/mandelbrot/7 | 0.070 | 0.146 | 2.09× | 0.210 | 3.00× | ok |
| bg/mandelbrot/9 | 0.058 | 0.133 | 2.29× | 0.159 | 2.74× | ok |
| bg/nbody/1 | 0.045 | 0.095 | 2.11× | 0.127 | 2.82× | ok |
| bg/nbody/2 | 0.043 | 0.091 | 2.12× | 0.122 | 2.84× | ok |
| bg/nbody/3 | 0.045 | 0.078 | 1.73× | 0.128 | 2.84× | ok |
| bg/nbody/6 | 0.041 | 0.096 | 2.34× | 0.120 | 2.93× | ok |
| bg/pidigits/4 | 0.195 | 0.465 | 2.38× | 0.564 | 2.89× | ok |
| bg/pidigits/5 | 0.116 | 0.276 | 2.38× | 0.344 | 2.97× | ok |
| bg/revcomp/1 | 0.136 | 0.266 | 1.96× | 0.411 | 3.02× | ok |
| bg/revcomp/5 | 0.116 | 0.244 | 2.10× | 0.314 | 2.71× | ok |
| bg/spectralnorm/1 | 0.178 | 0.372 | 2.09× | 0.569 | 3.20× | ok |
| box2d | 2.145 | 4.626 | 2.16× | 5.867 | 2.74× | ok |
| fmt | 0.678 | 1.667 | 2.46× | 2.528 | 3.73× | ok |
| hexxagon | 0.389 | 0.800 | 2.06× | 1.251 | 3.22× | ok |
| lambda | 0.065 | 0.199 | 3.06× | 0.236 | 3.63× | ok |
| minisat | 0.083 | 0.205 | 2.47× | 0.256 | 3.08× | ok |
| nlohmann-json | 0.425 | 1.179 | 2.77× | 1.741 | 4.10× | ok |
| pugixml | 0.319 | 0.803 | 2.52× | 1.218 | 3.82× | ok |
| pugixml-tests | 4.899 | 11.226 | 2.29× | 15.507 | 3.17× | ok |
| rapidjson | 0.147 | 0.378 | 2.57× | 0.451 | 3.07× | ok |
| re2 | 4.474 | 10.461 | 2.34× | 8.587 | 1.92× | ok |
| re2-test-re2 | 6.407 | 14.974 | 2.34× | 20.557 | 3.21× | ok |
| re2-test-search | 6.260 | 14.750 | 2.36× | 20.614 | 3.29× | ok |
| tramp3d-v4 | 0.592 | 3.330 | 5.63× | 2.282 | 3.85× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
