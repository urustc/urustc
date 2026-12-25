# Public benchmarks: AMD EPYC

Measured compiler: [`673fb43de`](https://github.com/urustc/urustc/commit/673fb43de475dfdff9623a74b5c2f6f527c008c3) · [CI run](https://github.com/urustc/urustc/actions/runs/51842999843) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.21× | 79 | 2.92× | 79 |
| Compile CPU, `-O0` | 3.00× | 79 | 3.16× | 79 |
| Compile CPU, `-O3` | 4.11× | 80 | 3.79× | 80 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.31× | 81 |
| Compile peak RSS, `-O3` | 1.69× | 81 | 2.40× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.22× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.03× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.932 to 1.082; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.088 | 0.292 | 3.32× | 0.230 | 2.61× | ok |
| Adobe-C++/loop_unroll | 0.064 | 0.603 | 9.42× | 0.237 | 3.70× | ok |
| Adobe-C++/simple_types_constant_folding | 0.077 | 0.692 | 8.99× | 0.289 | 3.75× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.063 | 0.518 | 8.22× | 0.319 | 5.06× | ok |
| Adobe-C++/stepanov_abstraction | 0.059 | 0.222 | 3.76× | 0.193 | 3.27× | ok |
| Adobe-C++/stepanov_vector | 0.087 | 0.342 | 3.93× | 0.314 | 3.61× | ok |
| Bullet | 5.806 | 20.823 | 3.59× | 19.865 | 3.42× | ok |
| CLAMR | 2.991 | 10.440 | 3.49× | 10.906 | 3.65× | ok |
| CoyoteBench/almabench | 0.036 | 0.100 | 2.78× | 0.099 | 2.75× | ok |
| CoyoteBench/fftbench | 0.134 | 0.300 | 2.24× | 0.377 | 2.81× | ok |
| CoyoteBench/huffbench | 0.035 | 0.090 | 2.57× | 0.094 | 2.69× | ok |
| CoyoteBench/lpbench | 0.034 | 0.088 | 2.59× | 0.095 | 2.79× | ok |
| DOE/HACCKernels | 0.135 | 0.316 | 2.34× | 0.401 | 2.97× | ok |
| DOE/HPCCG | 0.774 | 1.889 | 2.44× | 2.392 | 3.09× | ok |
| DOE/PENNANT | 1.819 | 4.367 | 2.40× | 5.358 | 2.95× | ok |
| DOE/miniFE | 0.794 | 2.221 | 2.80× | 2.913 | 3.67× | ok |
| Misc-C++-EH/spirit | 0.494 | 2.931 | 5.93× | 2.435 | 4.93× | ok |
| Misc-C++-Large/ray | 0.123 | 0.330 | 2.68× | 0.510 | 4.15× | ok |
| Misc-C++-Large/sphereflake | 0.110 | 0.264 | 2.40× | 0.382 | 3.47× | ok |
| Misc-C++/bigfib | 0.158 | 0.501 | 3.17× | 0.564 | 3.57× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.124 | 3.02× | 0.118 | 2.88× | ok |
| Misc-C++/stepanov_container | 0.196 | 0.654 | 3.34× | 0.801 | 4.09× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.147 | 3.97× | 0.113 | 3.05× | ok |
| PAQ8p | 0.083 | 0.503 | 6.06× | 0.266 | 3.20× | ok |
| Prolangs-C++/life | 0.004 | 0.036 | — | 0.032 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.076 | 5.85× | 0.056 | 4.31× | ok |
| Prolangs-C++/primes | 0.007 | 0.029 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.098 | 0.186 | 1.90× | 0.270 | 2.76× | ok |
| Shootout-C++/ackermann | 0.104 | 0.220 | 2.12× | 0.258 | 2.48× | ok |
| Shootout-C++/ary3 | 0.102 | 0.236 | 2.31× | 0.316 | 3.10× | ok |
| Shootout-C++/fibo | 0.087 | 0.199 | 2.29× | 0.266 | 3.06× | ok |
| Shootout-C++/hash | 0.135 | 0.344 | 2.55× | 0.388 | 2.87× | ok |
| Shootout-C++/hash2 | 0.119 | 0.419 | 3.52× | 0.415 | 3.49× | ok |
| Shootout-C++/heapsort | 0.112 | 0.205 | 1.83× | 0.311 | 2.78× | ok |
| Shootout-C++/lists | 0.095 | 0.291 | 3.06× | 0.307 | 3.23× | ok |
| Shootout-C++/lists1 | 0.112 | 0.261 | 2.33× | 0.329 | 2.94× | ok |
| Shootout-C++/matrix | 0.085 | 0.184 | 2.16× | 0.258 | 3.04× | ok |
| Shootout-C++/methcall | 0.095 | 0.192 | 2.02× | 0.238 | 2.51× | ok |
| Shootout-C++/moments | 0.120 | 0.288 | 2.40× | 0.340 | 2.83× | ok |
| Shootout-C++/random | 0.104 | 0.222 | 2.13× | 0.298 | 2.87× | ok |
| Shootout-C++/sieve | 0.109 | 0.283 | 2.60× | 0.329 | 3.02× | ok |
| SmallPT | 0.036 | 0.111 | 3.08× | 0.103 | 2.86× | ok |
| Stanford/Bubblesort | 0.011 | 0.035 | 3.18× | 0.039 | 3.55× | ok |
| Stanford/FloatMM | 0.010 | 0.035 | 3.50× | 0.039 | 3.90× | ok |
| Stanford/Puzzle | 0.012 | 0.039 | 3.25× | 0.041 | 3.42× | ok |
| Stanford/Treesort | 0.011 | 0.037 | 3.36× | 0.042 | 3.82× | ok |
| bg/binarytrees/2 | 0.096 | 0.190 | 1.98× | 0.256 | 2.67× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.086 | 2.10× | 0.104 | 2.54× | ok |
| bg/fasta/1 | 0.065 | 0.149 | 2.29× | 0.167 | 2.57× | ok |
| bg/fasta/2 | 0.064 | 0.143 | 2.23× | 0.172 | 2.69× | ok |
| bg/fasta/3 | 0.102 | 0.222 | 2.18× | 0.284 | 2.78× | ok |
| bg/fasta/4 | 0.089 | 0.188 | 2.11× | 0.228 | 2.56× | ok |
| bg/fasta/6 | 0.156 | 0.461 | 2.96× | 0.546 | 3.50× | ok |
| bg/mandelbrot/0 | 0.189 | 0.544 | 2.88× | 0.540 | 2.86× | ok |
| bg/mandelbrot/2 | 0.108 | 0.256 | 2.37× | 0.338 | 3.13× | ok |
| bg/mandelbrot/3 | 0.118 | 0.261 | 2.21× | 0.330 | 2.80× | ok |
| bg/mandelbrot/5 | 0.050 | 0.115 | 2.30× | 0.157 | 3.14× | ok |
| bg/mandelbrot/7 | 0.058 | 0.147 | 2.53× | 0.215 | 3.71× | ok |
| bg/mandelbrot/9 | 0.054 | 0.160 | 2.96× | 0.146 | 2.70× | ok |
| bg/nbody/1 | 0.036 | 0.125 | 3.47× | 0.108 | 3.00× | ok |
| bg/nbody/2 | 0.034 | 0.082 | 2.41× | 0.098 | 2.88× | ok |
| bg/nbody/3 | 0.035 | 0.081 | 2.31× | 0.101 | 2.89× | ok |
| bg/nbody/6 | 0.036 | 0.121 | 3.36× | 0.115 | 3.19× | ok |
| bg/pidigits/4 | 0.152 | 0.350 | 2.30× | 0.457 | 3.01× | ok |
| bg/pidigits/5 | 0.102 | 0.207 | 2.03× | 0.281 | 2.75× | ok |
| bg/revcomp/1 | 0.120 | 0.260 | 2.17× | 0.309 | 2.58× | ok |
| bg/revcomp/5 | 0.100 | 0.233 | 2.33× | 0.269 | 2.69× | ok |
| bg/spectralnorm/1 | 0.149 | 0.304 | 2.04× | 0.456 | 3.06× | ok |
| box2d | 1.878 | 5.243 | 2.79× | 6.501 | 3.46× | ok |
| fmt | 0.592 | 2.490 | 4.21× | 2.346 | 3.96× | ok |
| hexxagon | 0.341 | 0.762 | 2.23× | 0.981 | 2.88× | ok |
| lambda | 0.066 | 0.361 | 5.47× | 0.285 | 4.32× | ok |
| minisat | 0.085 | 0.350 | 4.12× | 0.338 | 3.98× | ok |
| nlohmann-json | 0.457 | 2.222 | 4.86× | 1.847 | 4.04× | ok |
| pugixml | 0.343 | 1.455 | 4.24× | 1.335 | 3.89× | ok |
| pugixml-tests | 4.866 | 16.828 | 3.46× | 16.192 | 3.33× | ok |
| rapidjson | 0.155 | 0.546 | 3.52× | 0.508 | 3.28× | ok |
| re2 | 4.117 | 12.064 | 2.93× | 8.482 | 2.06× | ok |
| re2-test-re2 | 6.143 | 17.325 | 2.82× | 20.313 | 3.31× | ok |
| re2-test-search | 6.244 | 17.409 | 2.79× | 16.585 | 2.66× | ok |
| tramp3d-v4 | 0.902 | 9.474 | 10.50× | 3.367 | 3.73× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.162 | 0.995 | 6.14× | 0.549 | 3.39× | ok |
| Adobe-C++/loop_unroll | 0.533 | 5.789 | 10.86× | 4.692 | 8.80× | ok |
| Adobe-C++/simple_types_constant_folding | 0.287 | 3.159 | 11.01× | 2.445 | 8.52× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.241 | 2.507 | 10.40× | 2.010 | 8.34× | ok |
| Adobe-C++/stepanov_abstraction | 0.125 | 1.307 | 10.46× | 0.553 | 4.42× | ok |
| Adobe-C++/stepanov_vector | 0.166 | 1.583 | 9.54× | 0.765 | 4.61× | ok |
| Bullet | 7.474 | 43.365 | 5.80× | 30.483 | 4.08× | ok |
| CLAMR | 4.930 | 26.437 | 5.36× | 20.043 | 4.07× | ok |
| CoyoteBench/almabench | 0.044 | 0.178 | 4.05× | 0.131 | 2.98× | ok |
| CoyoteBench/fftbench | 0.155 | 0.476 | 3.07× | 0.502 | 3.24× | ok |
| CoyoteBench/huffbench | 0.046 | 0.255 | 5.54× | 0.167 | 3.63× | ok |
| CoyoteBench/lpbench | 0.045 | 0.196 | 4.36× | 0.209 | 4.64× | ok |
| DOE/HACCKernels | 0.146 | 0.426 | 2.92× | 0.466 | 3.19× | ok |
| DOE/HPCCG | 0.820 | 2.633 | 3.21× | 2.751 | 3.35× | ok |
| DOE/PENNANT | 2.189 | 6.796 | 3.10× | 7.555 | 3.45× | ok |
| DOE/miniFE | 1.115 | 4.403 | 3.95× | 4.477 | 4.02× | ok |
| Misc-C++-EH/spirit | 0.712 | 4.011 | 5.63× | 4.443 | 6.24× | ok |
| Misc-C++-Large/ray | 0.134 | 0.520 | 3.88× | 0.545 | 4.07× | ok |
| Misc-C++-Large/sphereflake | 0.150 | 0.873 | 5.82× | 0.424 | 2.83× | ok |
| Misc-C++/bigfib | 0.176 | 0.652 | 3.70× | 0.764 | 4.34× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.189 | 4.02× | 0.188 | 4.00× | ok |
| Misc-C++/stepanov_container | 0.286 | 1.059 | 3.70× | 1.108 | 3.87× | ok |
| Misc-C++/stepanov_v1p2 | 0.049 | 0.257 | 5.24× | 0.217 | 4.43× | ok |
| PAQ8p | 0.349 | 4.571 | 13.10× | 1.832 | 5.25× | ok |
| Prolangs-C++/life | 0.010 | 0.110 | 11.00× | 0.072 | 7.20× | ok |
| Prolangs-C++/ocean | 0.024 | 0.220 | 9.17× | 0.126 | 5.25× | ok |
| Prolangs-C++/primes | 0.008 | 0.040 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.095 | 0.217 | 2.28× | 0.279 | 2.94× | ok |
| Shootout-C++/ackermann | 0.107 | 0.248 | 2.32× | 0.274 | 2.56× | ok |
| Shootout-C++/ary3 | 0.110 | 0.281 | 2.55× | 0.415 | 3.77× | ok |
| Shootout-C++/fibo | 0.092 | 0.238 | 2.59× | 0.272 | 2.96× | ok |
| Shootout-C++/hash | 0.145 | 0.448 | 3.09× | 0.457 | 3.15× | ok |
| Shootout-C++/hash2 | 0.138 | 0.446 | 3.23× | 0.509 | 3.69× | ok |
| Shootout-C++/heapsort | 0.119 | 0.282 | 2.37× | 0.332 | 2.79× | ok |
| Shootout-C++/lists | 0.109 | 0.275 | 2.52× | 0.325 | 2.98× | ok |
| Shootout-C++/lists1 | 0.123 | 0.295 | 2.40× | 0.366 | 2.98× | ok |
| Shootout-C++/matrix | 0.099 | 0.247 | 2.49× | 0.375 | 3.79× | ok |
| Shootout-C++/methcall | 0.092 | 0.224 | 2.43× | 0.271 | 2.95× | ok |
| Shootout-C++/moments | 0.133 | 0.372 | 2.80× | 0.400 | 3.01× | ok |
| Shootout-C++/random | 0.108 | 0.240 | 2.22× | 0.319 | 2.95× | ok |
| Shootout-C++/sieve | 0.115 | 0.290 | 2.52× | 0.361 | 3.14× | ok |
| SmallPT | 0.048 | 0.329 | 6.85× | 0.192 | 4.00× | ok |
| Stanford/Bubblesort | 0.014 | 0.064 | 4.57× | 0.058 | 4.14× | ok |
| Stanford/FloatMM | 0.014 | 0.070 | 5.00× | 0.072 | 5.14× | ok |
| Stanford/Puzzle | 0.025 | 0.128 | 5.12× | 0.130 | 5.20× | ok |
| Stanford/Treesort | 0.017 | 0.095 | 5.59× | 0.064 | 3.76× | ok |
| bg/binarytrees/2 | 0.091 | 0.466 | 5.12× | 0.271 | 2.98× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.139 | 3.09× | 0.134 | 2.98× | ok |
| bg/fasta/1 | 0.074 | 0.201 | 2.72× | 0.205 | 2.77× | ok |
| bg/fasta/2 | 0.068 | 0.187 | 2.75× | 0.210 | 3.09× | ok |
| bg/fasta/3 | 0.104 | 0.254 | 2.44× | 0.313 | 3.01× | ok |
| bg/fasta/4 | 0.093 | 0.222 | 2.39× | 0.287 | 3.09× | ok |
| bg/fasta/6 | 0.175 | 0.504 | 2.88× | 0.644 | 3.68× | ok |
| bg/mandelbrot/0 | 0.210 | 0.739 | 3.52× | 0.697 | 3.32× | ok |
| bg/mandelbrot/2 | 0.114 | 0.321 | 2.82× | 0.372 | 3.26× | ok |
| bg/mandelbrot/3 | 0.120 | 0.290 | 2.42× | 0.354 | 2.95× | ok |
| bg/mandelbrot/5 | 0.055 | 0.152 | 2.76× | 0.183 | 3.33× | ok |
| bg/mandelbrot/7 | 0.065 | 0.227 | 3.49× | 0.204 | 3.14× | ok |
| bg/mandelbrot/9 | 0.060 | 0.230 | 3.83× | 0.197 | 3.28× | ok |
| bg/nbody/1 | 0.043 | 0.176 | 4.09× | 0.191 | 4.44× | ok |
| bg/nbody/2 | 0.037 | 0.150 | 4.05× | 0.140 | 3.78× | ok |
| bg/nbody/3 | 0.039 | 0.135 | 3.46× | 0.132 | 3.38× | ok |
| bg/nbody/6 | 0.045 | 0.189 | 4.20× | 0.211 | 4.69× | ok |
| bg/pidigits/4 | 0.152 | 0.405 | 2.66× | 0.503 | 3.31× | ok |
| bg/pidigits/5 | 0.089 | 0.244 | 2.74× | 0.309 | 3.47× | ok |
| bg/revcomp/1 | 0.107 | 0.280 | 2.62× | 0.362 | 3.38× | ok |
| bg/revcomp/5 | 0.106 | 0.255 | 2.41× | 0.307 | 2.90× | ok |
| bg/spectralnorm/1 | 0.156 | 0.397 | 2.54× | 0.411 | 2.63× | ok |
| box2d | 2.325 | 8.500 | 3.66× | 8.969 | 3.86× | ok |
| fmt | 1.068 | 5.382 | 5.04× | 4.751 | 4.45× | ok |
| hexxagon | 0.375 | 1.340 | 3.57× | 1.326 | 3.54× | ok |
| lambda | 0.146 | 1.244 | 8.52× | 0.689 | 4.72× | ok |
| minisat | 0.181 | 1.143 | 6.31× | 0.784 | 4.33× | ok |
| nlohmann-json | 0.775 | 4.084 | 5.27× | 3.088 | 3.98× | ok |
| pugixml | 0.761 | 6.309 | 8.29× | 4.242 | 5.57× | ok |
| pugixml-tests | 6.548 | 39.338 | 6.01× | 29.744 | 4.54× | ok |
| rapidjson | 0.247 | 1.333 | 5.40× | 0.919 | 3.72× | ok |
| re2 | 3.926 | 19.622 | 5.00× | 11.791 | 3.00× | ok |
| re2-test-re2 | 7.199 | 30.958 | 4.30× | 27.645 | 3.84× | ok |
| re2-test-search | 7.614 | 27.900 | 3.66× | 24.009 | 3.15× | ok |
| tramp3d-v4 | 2.571 | 20.399 | 7.93× | 15.650 | 6.09× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.084 | 0.166 | 1.98× | 0.193 | 2.30× | ok |
| Adobe-C++/loop_unroll | 0.046 | 0.118 | 2.57× | 0.137 | 2.98× | ok |
| Adobe-C++/simple_types_constant_folding | 0.053 | 0.131 | 2.47× | 0.145 | 2.74× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.110 | 2.39× | 0.166 | 3.61× | ok |
| Adobe-C++/stepanov_abstraction | 0.048 | 0.091 | 1.90× | 0.145 | 3.02× | ok |
| Adobe-C++/stepanov_vector | 0.085 | 0.155 | 1.82× | 0.253 | 2.98× | ok |
| Bullet | 5.445 | 13.037 | 2.39× | 16.343 | 3.00× | ok |
| CLAMR | 2.679 | 5.663 | 2.11× | 8.529 | 3.18× | ok |
| CoyoteBench/almabench | 0.035 | 0.083 | 2.37× | 0.094 | 2.69× | ok |
| CoyoteBench/fftbench | 0.133 | 0.272 | 2.05× | 0.349 | 2.62× | ok |
| CoyoteBench/huffbench | 0.036 | 0.079 | 2.19× | 0.090 | 2.50× | ok |
| CoyoteBench/lpbench | 0.034 | 0.073 | 2.15× | 0.089 | 2.62× | ok |
| DOE/HACCKernels | 0.134 | 0.282 | 2.10× | 0.374 | 2.79× | ok |
| DOE/HPCCG | 0.754 | 1.682 | 2.23× | 2.229 | 2.96× | ok |
| DOE/PENNANT | 1.805 | 3.417 | 1.89× | 4.831 | 2.68× | ok |
| DOE/miniFE | 0.745 | 1.516 | 2.03× | 2.621 | 3.52× | ok |
| Misc-C++-EH/spirit | 0.361 | 1.016 | 2.81× | 1.675 | 4.64× | ok |
| Misc-C++-Large/ray | 0.119 | 0.271 | 2.28× | 0.402 | 3.38× | ok |
| Misc-C++-Large/sphereflake | 0.107 | 0.239 | 2.23× | 0.381 | 3.56× | ok |
| Misc-C++/bigfib | 0.142 | 0.340 | 2.39× | 0.471 | 3.32× | ok |
| Misc-C++/oopack_v1p8 | 0.042 | 0.093 | 2.21× | 0.105 | 2.50× | ok |
| Misc-C++/stepanov_container | 0.175 | 0.370 | 2.11× | 0.693 | 3.96× | ok |
| Misc-C++/stepanov_v1p2 | 0.035 | 0.080 | 2.29× | 0.096 | 2.74× | ok |
| PAQ8p | 0.058 | 0.141 | 2.43× | 0.158 | 2.72× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.028 | 2.55× | 0.038 | 3.45× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.092 | 0.187 | 2.03× | 0.254 | 2.76× | ok |
| Shootout-C++/ackermann | 0.102 | 0.225 | 2.21× | 0.245 | 2.40× | ok |
| Shootout-C++/ary3 | 0.099 | 0.215 | 2.17× | 0.291 | 2.94× | ok |
| Shootout-C++/fibo | 0.088 | 0.197 | 2.24× | 0.252 | 2.86× | ok |
| Shootout-C++/hash | 0.127 | 0.267 | 2.10× | 0.370 | 2.91× | ok |
| Shootout-C++/hash2 | 0.113 | 0.335 | 2.96× | 0.409 | 3.62× | ok |
| Shootout-C++/heapsort | 0.115 | 0.208 | 1.81× | 0.290 | 2.52× | ok |
| Shootout-C++/lists | 0.094 | 0.253 | 2.69× | 0.285 | 3.03× | ok |
| Shootout-C++/lists1 | 0.107 | 0.215 | 2.01× | 0.298 | 2.79× | ok |
| Shootout-C++/matrix | 0.084 | 0.179 | 2.13× | 0.249 | 2.96× | ok |
| Shootout-C++/methcall | 0.088 | 0.187 | 2.12× | 0.224 | 2.55× | ok |
| Shootout-C++/moments | 0.121 | 0.243 | 2.01× | 0.299 | 2.47× | ok |
| Shootout-C++/random | 0.105 | 0.225 | 2.14× | 0.278 | 2.65× | ok |
| Shootout-C++/sieve | 0.105 | 0.226 | 2.15× | 0.305 | 2.90× | ok |
| SmallPT | 0.036 | 0.073 | 2.03× | 0.092 | 2.56× | ok |
| Stanford/Bubblesort | 0.012 | 0.032 | 2.67× | 0.038 | 3.17× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.036 | 3.27× | ok |
| Stanford/Puzzle | 0.012 | 0.029 | 2.42× | 0.037 | 3.08× | ok |
| Stanford/Treesort | 0.012 | 0.030 | 2.50× | 0.038 | 3.17× | ok |
| bg/binarytrees/2 | 0.111 | 0.180 | 1.62× | 0.247 | 2.23× | ok |
| bg/fannkuchredux/3 | 0.040 | 0.075 | 1.88× | 0.099 | 2.48× | ok |
| bg/fasta/1 | 0.062 | 0.119 | 1.92× | 0.153 | 2.47× | ok |
| bg/fasta/2 | 0.062 | 0.116 | 1.87× | 0.157 | 2.53× | ok |
| bg/fasta/3 | 0.100 | 0.211 | 2.11× | 0.273 | 2.73× | ok |
| bg/fasta/4 | 0.091 | 0.175 | 1.92× | 0.215 | 2.36× | ok |
| bg/fasta/6 | 0.145 | 0.333 | 2.30× | 0.491 | 3.39× | ok |
| bg/mandelbrot/0 | 0.168 | 0.356 | 2.12× | 0.478 | 2.85× | ok |
| bg/mandelbrot/2 | 0.103 | 0.232 | 2.25× | 0.323 | 3.14× | ok |
| bg/mandelbrot/3 | 0.121 | 0.254 | 2.10× | 0.311 | 2.57× | ok |
| bg/mandelbrot/5 | 0.048 | 0.094 | 1.96× | 0.140 | 2.92× | ok |
| bg/mandelbrot/7 | 0.055 | 0.106 | 1.93× | 0.147 | 2.67× | ok |
| bg/mandelbrot/9 | 0.051 | 0.122 | 2.39× | 0.129 | 2.53× | ok |
| bg/nbody/1 | 0.034 | 0.075 | 2.21× | 0.090 | 2.65× | ok |
| bg/nbody/2 | 0.033 | 0.068 | 2.06× | 0.090 | 2.73× | ok |
| bg/nbody/3 | 0.034 | 0.069 | 2.03× | 0.093 | 2.74× | ok |
| bg/nbody/6 | 0.035 | 0.073 | 2.09× | 0.094 | 2.69× | ok |
| bg/pidigits/4 | 0.149 | 0.320 | 2.15× | 0.422 | 2.83× | ok |
| bg/pidigits/5 | 0.089 | 0.205 | 2.30× | 0.302 | 3.39× | ok |
| bg/revcomp/1 | 0.120 | 0.209 | 1.74× | 0.275 | 2.29× | ok |
| bg/revcomp/5 | 0.095 | 0.190 | 2.00× | 0.242 | 2.55× | ok |
| bg/spectralnorm/1 | 0.134 | 0.286 | 2.13× | 0.426 | 3.18× | ok |
| box2d | 1.772 | 3.463 | 1.95× | 6.059 | 3.42× | ok |
| fmt | 0.523 | 1.144 | 2.19× | 1.686 | 3.22× | ok |
| hexxagon | 0.335 | 0.621 | 1.85× | 1.092 | 3.26× | ok |
| lambda | 0.052 | 0.168 | 3.23× | 0.212 | 4.08× | ok |
| minisat | 0.071 | 0.164 | 2.31× | 0.250 | 3.52× | ok |
| nlohmann-json | 0.420 | 1.068 | 2.54× | 1.404 | 3.34× | ok |
| pugixml | 0.280 | 0.602 | 2.15× | 0.872 | 3.11× | ok |
| pugixml-tests | 3.875 | 8.676 | 2.24× | 13.233 | 3.41× | ok |
| rapidjson | 0.133 | 0.292 | 2.20× | 0.366 | 2.75× | ok |
| re2 | 3.864 | 7.869 | 2.04× | 7.401 | 1.92× | ok |
| re2-test-re2 | 5.563 | 11.530 | 2.07× | 16.907 | 3.04× | ok |
| re2-test-search | 4.885 | 11.886 | 2.43× | 17.847 | 3.65× | ok |
| tramp3d-v4 | 0.531 | 2.927 | 5.51× | 1.965 | 3.70× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
