# Public benchmarks: AMD EPYC

Measured compiler: [`e73996f7d`](https://github.com/urustc/urustc/commit/e73996f7dadecdecf100166fd84e71ae395127d5) · [CI run](https://github.com/urustc/urustc/actions/runs/50567680370) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.18× | 79 | 3.23× | 79 |
| Compile CPU, `-O0` | 2.91× | 79 | 3.45× | 79 |
| Compile CPU, `-O3` | 4.12× | 81 | 4.11× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.30× | 81 |
| Compile peak RSS, `-O3` | 1.72× | 81 | 2.43× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.972 to 1.018; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.82× |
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
| Adobe-C++/functionobjects | 0.113 | 0.404 | 3.58× | 0.417 | 3.69× | ok |
| Adobe-C++/loop_unroll | 0.093 | 0.807 | 8.68× | 0.349 | 3.75× | ok |
| Adobe-C++/simple_types_constant_folding | 0.125 | 0.947 | 7.58× | 0.454 | 3.63× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.080 | 0.689 | 8.61× | 0.490 | 6.12× | ok |
| Adobe-C++/stepanov_abstraction | 0.084 | 0.256 | 3.05× | 0.206 | 2.45× | ok |
| Adobe-C++/stepanov_vector | 0.112 | 0.390 | 3.48× | 0.384 | 3.43× | ok |
| Bullet | 9.012 | 26.656 | 2.96× | 29.424 | 3.26× | ok |
| CLAMR | 4.013 | 13.321 | 3.32× | 13.251 | 3.30× | ok |
| CoyoteBench/almabench | 0.054 | 0.134 | 2.48× | 0.143 | 2.65× | ok |
| CoyoteBench/fftbench | 0.173 | 0.398 | 2.30× | 0.536 | 3.10× | ok |
| CoyoteBench/huffbench | 0.057 | 0.138 | 2.42× | 0.134 | 2.35× | ok |
| CoyoteBench/lpbench | 0.061 | 0.111 | 1.82× | 0.189 | 3.10× | ok |
| DOE/HACCKernels | 0.166 | 0.395 | 2.38× | 0.558 | 3.36× | ok |
| DOE/HPCCG | 1.118 | 2.389 | 2.14× | 4.595 | 4.11× | ok |
| DOE/PENNANT | 2.200 | 6.472 | 2.94× | 8.637 | 3.93× | ok |
| DOE/miniFE | 1.048 | 2.981 | 2.84× | 4.127 | 3.94× | ok |
| Misc-C++-EH/spirit | 0.763 | 3.574 | 4.68× | 3.637 | 4.77× | ok |
| Misc-C++-Large/ray | 0.161 | 0.449 | 2.79× | 0.566 | 3.52× | ok |
| Misc-C++-Large/sphereflake | 0.157 | 0.320 | 2.04× | 0.546 | 3.48× | ok |
| Misc-C++/bigfib | 0.177 | 0.540 | 3.05× | 0.632 | 3.57× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.133 | 2.77× | 0.188 | 3.92× | ok |
| Misc-C++/stepanov_container | 0.282 | 0.969 | 3.44× | 1.102 | 3.91× | ok |
| Misc-C++/stepanov_v1p2 | 0.048 | 0.177 | 3.69× | 0.160 | 3.33× | ok |
| PAQ8p | 0.099 | 0.634 | 6.40× | 0.364 | 3.68× | ok |
| Prolangs-C++/life | 0.005 | 0.042 | — | 0.040 | — | ok |
| Prolangs-C++/ocean | 0.018 | 0.096 | 5.33× | 0.076 | 4.22× | ok |
| Prolangs-C++/primes | 0.008 | 0.037 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.125 | 0.274 | 2.19× | 0.435 | 3.48× | ok |
| Shootout-C++/ackermann | 0.135 | 0.264 | 1.96× | 0.500 | 3.70× | ok |
| Shootout-C++/ary3 | 0.126 | 0.289 | 2.29× | 0.402 | 3.19× | ok |
| Shootout-C++/fibo | 0.144 | 0.271 | 1.88× | 0.436 | 3.03× | ok |
| Shootout-C++/hash | 0.213 | 0.429 | 2.01× | 0.552 | 2.59× | ok |
| Shootout-C++/hash2 | 0.156 | 0.545 | 3.49× | 0.532 | 3.41× | ok |
| Shootout-C++/heapsort | 0.135 | 0.286 | 2.12× | 0.420 | 3.11× | ok |
| Shootout-C++/lists | 0.122 | 0.303 | 2.48× | 0.409 | 3.35× | ok |
| Shootout-C++/lists1 | 0.134 | 0.331 | 2.47× | 0.445 | 3.32× | ok |
| Shootout-C++/matrix | 0.108 | 0.232 | 2.15× | 0.349 | 3.23× | ok |
| Shootout-C++/methcall | 0.110 | 0.235 | 2.14× | 0.355 | 3.23× | ok |
| Shootout-C++/moments | 0.152 | 0.378 | 2.49× | 0.482 | 3.17× | ok |
| Shootout-C++/random | 0.139 | 0.280 | 2.01× | 0.451 | 3.24× | ok |
| Shootout-C++/sieve | 0.144 | 0.339 | 2.35× | 0.461 | 3.20× | ok |
| SmallPT | 0.044 | 0.132 | 3.00× | 0.156 | 3.55× | ok |
| Stanford/Bubblesort | 0.014 | 0.040 | 2.86× | 0.047 | 3.36× | ok |
| Stanford/FloatMM | 0.013 | 0.041 | 3.15× | 0.047 | 3.62× | ok |
| Stanford/Puzzle | 0.015 | 0.051 | 3.40× | 0.052 | 3.47× | ok |
| Stanford/Treesort | 0.014 | 0.045 | 3.21× | 0.050 | 3.57× | ok |
| bg/binarytrees/2 | 0.108 | 0.244 | 2.26× | 0.376 | 3.48× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.111 | 2.13× | 0.143 | 2.75× | ok |
| bg/fasta/1 | 0.079 | 0.183 | 2.32× | 0.235 | 2.97× | ok |
| bg/fasta/2 | 0.079 | 0.189 | 2.39× | 0.238 | 3.01× | ok |
| bg/fasta/3 | 0.128 | 0.278 | 2.17× | 0.439 | 3.43× | ok |
| bg/fasta/4 | 0.116 | 0.233 | 2.01× | 0.404 | 3.48× | ok |
| bg/fasta/6 | 0.210 | 0.574 | 2.73× | 0.711 | 3.39× | ok |
| bg/mandelbrot/0 | 0.231 | 0.761 | 3.29× | 0.789 | 3.42× | ok |
| bg/mandelbrot/2 | 0.135 | 0.371 | 2.75× | 0.463 | 3.43× | ok |
| bg/mandelbrot/3 | 0.141 | 0.300 | 2.13× | 0.479 | 3.40× | ok |
| bg/mandelbrot/5 | 0.068 | 0.159 | 2.34× | 0.212 | 3.12× | ok |
| bg/mandelbrot/7 | 0.072 | 0.176 | 2.44× | 0.226 | 3.14× | ok |
| bg/mandelbrot/9 | 0.090 | 0.222 | 2.47× | 0.230 | 2.56× | ok |
| bg/nbody/1 | 0.045 | 0.148 | 3.29× | 0.154 | 3.42× | ok |
| bg/nbody/2 | 0.044 | 0.105 | 2.39× | 0.123 | 2.80× | ok |
| bg/nbody/3 | 0.047 | 0.102 | 2.17× | 0.135 | 2.87× | ok |
| bg/nbody/6 | 0.046 | 0.142 | 3.09× | 0.197 | 4.28× | ok |
| bg/pidigits/4 | 0.185 | 0.495 | 2.68× | 0.675 | 3.65× | ok |
| bg/pidigits/5 | 0.119 | 0.255 | 2.14× | 0.412 | 3.46× | ok |
| bg/revcomp/1 | 0.129 | 0.323 | 2.50× | 0.541 | 4.19× | ok |
| bg/revcomp/5 | 0.138 | 0.304 | 2.20× | 0.399 | 2.89× | ok |
| bg/spectralnorm/1 | 0.197 | 0.489 | 2.48× | 0.751 | 3.81× | ok |
| box2d | 2.292 | 6.475 | 2.83× | 10.076 | 4.40× | ok |
| fmt | 0.820 | 3.329 | 4.06× | 3.798 | 4.63× | ok |
| hexxagon | 0.463 | 0.915 | 1.98× | 1.539 | 3.32× | ok |
| lambda | 0.096 | 0.494 | 5.15× | 0.374 | 3.90× | ok |
| minisat | 0.099 | 0.468 | 4.73× | 0.425 | 4.29× | ok |
| nlohmann-json | 0.738 | 2.664 | 3.61× | 3.228 | 4.37× | ok |
| pugixml | 0.449 | 1.712 | 3.81× | 1.933 | 4.31× | ok |
| pugixml-tests | 6.285 | 22.596 | 3.60× | 23.695 | 3.77× | ok |
| rapidjson | 0.216 | 0.676 | 3.13× | 0.795 | 3.68× | ok |
| re2 | 6.345 | 15.977 | 2.52× | 12.013 | 1.89× | ok |
| re2-test-re2 | 8.157 | 23.802 | 2.92× | 28.741 | 3.52× | ok |
| re2-test-search | 7.600 | 21.106 | 2.78× | 28.568 | 3.76× | ok |
| tramp3d-v4 | 1.027 | 12.019 | 11.70× | 4.548 | 4.43× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.172 | 1.295 | 7.53× | 1.050 | 6.10× | ok |
| Adobe-C++/loop_unroll | 0.652 | 7.773 | 11.92× | 6.149 | 9.43× | ok |
| Adobe-C++/simple_types_constant_folding | 0.396 | 4.093 | 10.34× | 3.331 | 8.41× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.316 | 3.095 | 9.79× | 2.795 | 8.84× | ok |
| Adobe-C++/stepanov_abstraction | 0.166 | 1.868 | 11.25× | 0.804 | 4.84× | ok |
| Adobe-C++/stepanov_vector | 0.216 | 2.162 | 10.01× | 0.855 | 3.96× | ok |
| Bullet | 9.488 | 52.703 | 5.55× | 49.299 | 5.20× | ok |
| CLAMR | 6.127 | 33.184 | 5.42× | 31.089 | 5.07× | ok |
| CoyoteBench/almabench | 0.052 | 0.234 | 4.50× | 0.187 | 3.60× | ok |
| CoyoteBench/fftbench | 0.200 | 0.628 | 3.14× | 0.708 | 3.54× | ok |
| CoyoteBench/huffbench | 0.074 | 0.307 | 4.15× | 0.206 | 2.78× | ok |
| CoyoteBench/lpbench | 0.072 | 0.311 | 4.32× | 0.395 | 5.49× | ok |
| DOE/HACCKernels | 0.181 | 0.547 | 3.02× | 0.640 | 3.54× | ok |
| DOE/HPCCG | 1.393 | 3.342 | 2.40× | 5.187 | 3.72× | ok |
| DOE/PENNANT | 2.749 | 8.809 | 3.20× | 10.037 | 3.65× | ok |
| DOE/miniFE | 1.488 | 6.315 | 4.24× | 5.233 | 3.52× | ok |
| Misc-C++-EH/spirit | 0.928 | 5.703 | 6.15× | 4.813 | 5.19× | ok |
| Misc-C++-Large/ray | 0.168 | 0.740 | 4.40× | 0.615 | 3.66× | ok |
| Misc-C++-Large/sphereflake | 0.189 | 1.103 | 5.84× | 0.657 | 3.48× | ok |
| Misc-C++/bigfib | 0.215 | 0.763 | 3.55× | 0.805 | 3.74× | ok |
| Misc-C++/oopack_v1p8 | 0.057 | 0.241 | 4.23× | 0.334 | 5.86× | ok |
| Misc-C++/stepanov_container | 0.369 | 1.180 | 3.20× | 1.333 | 3.61× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.295 | 4.76× | 0.286 | 4.61× | ok |
| PAQ8p | 0.432 | 5.316 | 12.31× | 2.350 | 5.44× | ok |
| Prolangs-C++/life | 0.015 | 0.131 | 8.73× | 0.097 | 6.47× | ok |
| Prolangs-C++/ocean | 0.033 | 0.288 | 8.73× | 0.184 | 5.58× | ok |
| Prolangs-C++/primes | 0.011 | 0.057 | 5.18× | 0.050 | 4.55× | ok |
| Shootout-C++-EH/except | 0.122 | 0.316 | 2.59× | 0.451 | 3.70× | ok |
| Shootout-C++/ackermann | 0.128 | 0.361 | 2.82× | 0.485 | 3.79× | ok |
| Shootout-C++/ary3 | 0.121 | 0.345 | 2.85× | 0.444 | 3.67× | ok |
| Shootout-C++/fibo | 0.128 | 0.358 | 2.80× | 0.376 | 2.94× | ok |
| Shootout-C++/hash | 0.244 | 0.565 | 2.32× | 0.694 | 2.84× | ok |
| Shootout-C++/hash2 | 0.184 | 0.591 | 3.21× | 0.717 | 3.90× | ok |
| Shootout-C++/heapsort | 0.140 | 0.421 | 3.01× | 0.451 | 3.22× | ok |
| Shootout-C++/lists | 0.135 | 0.343 | 2.54× | 0.460 | 3.41× | ok |
| Shootout-C++/lists1 | 0.145 | 0.387 | 2.67× | 0.492 | 3.39× | ok |
| Shootout-C++/matrix | 0.112 | 0.305 | 2.72× | 0.490 | 4.38× | ok |
| Shootout-C++/methcall | 0.107 | 0.293 | 2.74× | 0.421 | 3.93× | ok |
| Shootout-C++/moments | 0.168 | 0.459 | 2.73× | 0.568 | 3.38× | ok |
| Shootout-C++/random | 0.144 | 0.329 | 2.28× | 0.503 | 3.49× | ok |
| Shootout-C++/sieve | 0.150 | 0.376 | 2.51× | 0.524 | 3.49× | ok |
| SmallPT | 0.064 | 0.445 | 6.95× | 0.351 | 5.48× | ok |
| Stanford/Bubblesort | 0.017 | 0.077 | 4.53× | 0.070 | 4.12× | ok |
| Stanford/FloatMM | 0.018 | 0.089 | 4.94× | 0.096 | 5.33× | ok |
| Stanford/Puzzle | 0.030 | 0.173 | 5.77× | 0.174 | 5.80× | ok |
| Stanford/Treesort | 0.021 | 0.120 | 5.71× | 0.078 | 3.71× | ok |
| bg/binarytrees/2 | 0.116 | 0.603 | 5.20× | 0.399 | 3.44× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.176 | 3.03× | 0.179 | 3.09× | ok |
| bg/fasta/1 | 0.088 | 0.233 | 2.65× | 0.292 | 3.32× | ok |
| bg/fasta/2 | 0.089 | 0.241 | 2.71× | 0.293 | 3.29× | ok |
| bg/fasta/3 | 0.136 | 0.337 | 2.48× | 0.466 | 3.43× | ok |
| bg/fasta/4 | 0.125 | 0.279 | 2.23× | 0.435 | 3.48× | ok |
| bg/fasta/6 | 0.241 | 0.780 | 3.24× | 0.873 | 3.62× | ok |
| bg/mandelbrot/0 | 0.265 | 0.950 | 3.58× | 1.054 | 3.98× | ok |
| bg/mandelbrot/2 | 0.144 | 0.401 | 2.78× | 0.492 | 3.42× | ok |
| bg/mandelbrot/3 | 0.149 | 0.363 | 2.44× | 0.560 | 3.76× | ok |
| bg/mandelbrot/5 | 0.075 | 0.221 | 2.95× | 0.251 | 3.35× | ok |
| bg/mandelbrot/7 | 0.081 | 0.265 | 3.27× | 0.282 | 3.48× | ok |
| bg/mandelbrot/9 | 0.078 | 0.257 | 3.29× | 0.271 | 3.47× | ok |
| bg/nbody/1 | 0.055 | 0.226 | 4.11× | 0.255 | 4.64× | ok |
| bg/nbody/2 | 0.048 | 0.187 | 3.90× | 0.233 | 4.85× | ok |
| bg/nbody/3 | 0.053 | 0.170 | 3.21× | 0.174 | 3.28× | ok |
| bg/nbody/6 | 0.068 | 0.250 | 3.68× | 0.290 | 4.26× | ok |
| bg/pidigits/4 | 0.193 | 0.554 | 2.87× | 0.738 | 3.82× | ok |
| bg/pidigits/5 | 0.128 | 0.301 | 2.35× | 0.434 | 3.39× | ok |
| bg/revcomp/1 | 0.135 | 0.392 | 2.90× | 0.496 | 3.67× | ok |
| bg/revcomp/5 | 0.147 | 0.347 | 2.36× | 0.444 | 3.02× | ok |
| bg/spectralnorm/1 | 0.208 | 0.551 | 2.65× | 0.811 | 3.90× | ok |
| box2d | 3.102 | 10.838 | 3.49× | 11.619 | 3.75× | ok |
| fmt | 1.406 | 8.333 | 5.93× | 5.553 | 3.95× | ok |
| hexxagon | 0.473 | 1.618 | 3.42× | 1.701 | 3.60× | ok |
| lambda | 0.190 | 1.704 | 8.97× | 0.887 | 4.67× | ok |
| minisat | 0.217 | 1.457 | 6.71× | 1.047 | 4.82× | ok |
| nlohmann-json | 1.179 | 4.824 | 4.09× | 4.903 | 4.16× | ok |
| pugixml | 1.087 | 6.796 | 6.25× | 6.257 | 5.76× | ok |
| pugixml-tests | 8.724 | 52.985 | 6.07× | 42.300 | 4.85× | ok |
| rapidjson | 0.330 | 1.766 | 5.35× | 1.261 | 3.82× | ok |
| re2 | 4.859 | 26.837 | 5.52× | 16.592 | 3.41× | ok |
| re2-test-re2 | 10.084 | 40.471 | 4.01× | 38.603 | 3.83× | ok |
| re2-test-search | 9.366 | 37.407 | 3.99× | 35.311 | 3.77× | ok |
| tramp3d-v4 | 3.057 | 23.442 | 7.67× | 19.885 | 6.50× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.105 | 0.227 | 2.16× | 0.287 | 2.73× | ok |
| Adobe-C++/loop_unroll | 0.063 | 0.172 | 2.73× | 0.209 | 3.32× | ok |
| Adobe-C++/simple_types_constant_folding | 0.078 | 0.181 | 2.32× | 0.227 | 2.91× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.058 | 0.165 | 2.84× | 0.295 | 5.09× | ok |
| Adobe-C++/stepanov_abstraction | 0.059 | 0.109 | 1.85× | 0.158 | 2.68× | ok |
| Adobe-C++/stepanov_vector | 0.123 | 0.188 | 1.53× | 0.314 | 2.55× | ok |
| Bullet | 9.030 | 16.551 | 1.83× | 24.320 | 2.69× | ok |
| CLAMR | 3.750 | 7.414 | 1.98× | 11.421 | 3.05× | ok |
| CoyoteBench/almabench | 0.056 | 0.109 | 1.95× | 0.137 | 2.45× | ok |
| CoyoteBench/fftbench | 0.170 | 0.357 | 2.10× | 0.515 | 3.03× | ok |
| CoyoteBench/huffbench | 0.054 | 0.120 | 2.22× | 0.127 | 2.35× | ok |
| CoyoteBench/lpbench | 0.059 | 0.093 | 1.58× | 0.200 | 3.39× | ok |
| DOE/HACCKernels | 0.161 | 0.357 | 2.22× | 0.524 | 3.25× | ok |
| DOE/HPCCG | 0.954 | 2.165 | 2.27× | 4.342 | 4.55× | ok |
| DOE/PENNANT | 2.369 | 5.749 | 2.43× | 8.091 | 3.42× | ok |
| DOE/miniFE | 1.022 | 2.108 | 2.06× | 3.946 | 3.86× | ok |
| Misc-C++-EH/spirit | 0.550 | 1.306 | 2.37× | 2.332 | 4.24× | ok |
| Misc-C++-Large/ray | 0.156 | 0.383 | 2.46× | 0.523 | 3.35× | ok |
| Misc-C++-Large/sphereflake | 0.147 | 0.292 | 1.99× | 0.529 | 3.60× | ok |
| Misc-C++/bigfib | 0.163 | 0.375 | 2.30× | 0.555 | 3.40× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.116 | 2.52× | 0.170 | 3.70× | ok |
| Misc-C++/stepanov_container | 0.263 | 0.607 | 2.31× | 0.918 | 3.49× | ok |
| Misc-C++/stepanov_v1p2 | 0.045 | 0.095 | 2.11× | 0.138 | 3.07× | ok |
| PAQ8p | 0.069 | 0.182 | 2.64× | 0.220 | 3.19× | ok |
| Prolangs-C++/life | 0.004 | 0.014 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.038 | 2.71× | 0.051 | 3.64× | ok |
| Prolangs-C++/primes | 0.008 | 0.027 | — | 0.038 | — | ok |
| Shootout-C++-EH/except | 0.123 | 0.272 | 2.21× | 0.424 | 3.45× | ok |
| Shootout-C++/ackermann | 0.122 | 0.274 | 2.25× | 0.468 | 3.84× | ok |
| Shootout-C++/ary3 | 0.121 | 0.269 | 2.22× | 0.382 | 3.16× | ok |
| Shootout-C++/fibo | 0.143 | 0.273 | 1.91× | 0.424 | 2.97× | ok |
| Shootout-C++/hash | 0.206 | 0.334 | 1.62× | 0.500 | 2.43× | ok |
| Shootout-C++/hash2 | 0.146 | 0.437 | 2.99× | 0.479 | 3.28× | ok |
| Shootout-C++/heapsort | 0.136 | 0.290 | 2.13× | 0.417 | 3.07× | ok |
| Shootout-C++/lists | 0.119 | 0.258 | 2.17× | 0.370 | 3.11× | ok |
| Shootout-C++/lists1 | 0.139 | 0.278 | 2.00× | 0.406 | 2.92× | ok |
| Shootout-C++/matrix | 0.106 | 0.231 | 2.18× | 0.330 | 3.11× | ok |
| Shootout-C++/methcall | 0.109 | 0.234 | 2.15× | 0.336 | 3.08× | ok |
| Shootout-C++/moments | 0.145 | 0.302 | 2.08× | 0.431 | 2.97× | ok |
| Shootout-C++/random | 0.142 | 0.282 | 1.99× | 0.437 | 3.08× | ok |
| Shootout-C++/sieve | 0.136 | 0.286 | 2.10× | 0.425 | 3.12× | ok |
| SmallPT | 0.042 | 0.089 | 2.12× | 0.145 | 3.45× | ok |
| Stanford/Bubblesort | 0.014 | 0.037 | 2.64× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.045 | 3.21× | ok |
| Stanford/Puzzle | 0.014 | 0.038 | 2.71× | 0.048 | 3.43× | ok |
| Stanford/Treesort | 0.014 | 0.038 | 2.71× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.108 | 0.243 | 2.25× | 0.361 | 3.34× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.098 | 1.85× | 0.139 | 2.62× | ok |
| bg/fasta/1 | 0.077 | 0.150 | 1.95× | 0.220 | 2.86× | ok |
| bg/fasta/2 | 0.077 | 0.154 | 2.00× | 0.221 | 2.87× | ok |
| bg/fasta/3 | 0.126 | 0.265 | 2.10× | 0.455 | 3.61× | ok |
| bg/fasta/4 | 0.116 | 0.229 | 1.97× | 0.394 | 3.40× | ok |
| bg/fasta/6 | 0.197 | 0.426 | 2.16× | 0.648 | 3.29× | ok |
| bg/mandelbrot/0 | 0.208 | 0.496 | 2.38× | 0.685 | 3.29× | ok |
| bg/mandelbrot/2 | 0.131 | 0.324 | 2.47× | 0.425 | 3.24× | ok |
| bg/mandelbrot/3 | 0.155 | 0.295 | 1.90× | 0.535 | 3.45× | ok |
| bg/mandelbrot/5 | 0.066 | 0.133 | 2.02× | 0.197 | 2.98× | ok |
| bg/mandelbrot/7 | 0.077 | 0.133 | 1.73× | 0.203 | 2.64× | ok |
| bg/mandelbrot/9 | 0.088 | 0.134 | 1.52× | 0.210 | 2.39× | ok |
| bg/nbody/1 | 0.042 | 0.090 | 2.14× | 0.129 | 3.07× | ok |
| bg/nbody/2 | 0.043 | 0.090 | 2.09× | 0.117 | 2.72× | ok |
| bg/nbody/3 | 0.046 | 0.083 | 1.80× | 0.130 | 2.83× | ok |
| bg/nbody/6 | 0.043 | 0.088 | 2.05× | 0.138 | 3.21× | ok |
| bg/pidigits/4 | 0.225 | 0.423 | 1.88× | 0.629 | 2.80× | ok |
| bg/pidigits/5 | 0.127 | 0.251 | 1.98× | 0.407 | 3.20× | ok |
| bg/revcomp/1 | 0.123 | 0.264 | 2.15× | 0.515 | 4.19× | ok |
| bg/revcomp/5 | 0.123 | 0.263 | 2.14× | 0.358 | 2.91× | ok |
| bg/spectralnorm/1 | 0.203 | 0.456 | 2.25× | 0.747 | 3.68× | ok |
| box2d | 2.241 | 4.929 | 2.20× | 8.576 | 3.83× | ok |
| fmt | 0.715 | 1.567 | 2.19× | 3.025 | 4.23× | ok |
| hexxagon | 0.474 | 0.849 | 1.79× | 1.542 | 3.25× | ok |
| lambda | 0.080 | 0.224 | 2.80× | 0.278 | 3.48× | ok |
| minisat | 0.085 | 0.224 | 2.64× | 0.328 | 3.86× | ok |
| nlohmann-json | 0.572 | 1.337 | 2.34× | 2.590 | 4.53× | ok |
| pugixml | 0.393 | 0.708 | 1.80× | 1.386 | 3.53× | ok |
| pugixml-tests | 5.643 | 12.299 | 2.18× | 18.792 | 3.33× | ok |
| rapidjson | 0.159 | 0.399 | 2.51× | 0.552 | 3.47× | ok |
| re2 | 5.037 | 10.528 | 2.09× | 10.386 | 2.06× | ok |
| re2-test-re2 | 7.448 | 16.123 | 2.16× | 24.945 | 3.35× | ok |
| re2-test-search | 7.357 | 16.090 | 2.19× | 25.379 | 3.45× | ok |
| tramp3d-v4 | 0.633 | 3.567 | 5.64× | 2.697 | 4.26× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
