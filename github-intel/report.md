# Public benchmarks: Intel (GitHub)

Measured compiler: [`eba502479`](https://github.com/urustc/urustc/commit/eba5024796d0ba2458b90cb8ed653b9713fa8771) · [CI run](https://github.com/urustc/urustc/actions/runs/51600828495) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6973P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 75 | 2.82× | 75 |
| Compile CPU, `-O0` | 3.16× | 76 | 3.08× | 76 |
| Compile CPU, `-O3` | 4.24× | 80 | 3.75× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.13× | 81 | 1.09× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.903 to 1.107; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.068 | 0.262 | 3.85× | 0.253 | 3.72× | ok |
| Adobe-C++/loop_unroll | 0.057 | 0.585 | 10.26× | 0.185 | 3.25× | ok |
| Adobe-C++/simple_types_constant_folding | 0.057 | 0.682 | 11.96× | 0.211 | 3.70× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.052 | 0.491 | 9.44× | 0.198 | 3.81× | ok |
| Adobe-C++/stepanov_abstraction | 0.041 | 0.178 | 4.34× | 0.125 | 3.05× | ok |
| Adobe-C++/stepanov_vector | 0.065 | 0.310 | 4.77× | 0.183 | 2.82× | ok |
| Bullet | 4.225 | 18.104 | 4.28× | 15.236 | 3.61× | ok |
| CLAMR | 2.128 | 9.508 | 4.47× | 8.685 | 4.08× | ok |
| CoyoteBench/almabench | 0.025 | 0.082 | 3.28× | 0.076 | 3.04× | ok |
| CoyoteBench/fftbench | 0.095 | 0.240 | 2.53× | 0.285 | 3.00× | ok |
| CoyoteBench/huffbench | 0.029 | 0.071 | 2.45× | 0.075 | 2.59× | ok |
| CoyoteBench/lpbench | 0.026 | 0.064 | 2.46× | 0.068 | 2.62× | ok |
| DOE/HACCKernels | 0.106 | 0.238 | 2.25× | 0.303 | 2.86× | ok |
| DOE/HPCCG | 0.746 | 1.766 | 2.37× | 2.264 | 3.03× | ok |
| DOE/PENNANT | 1.340 | 4.204 | 3.14× | 3.911 | 2.92× | ok |
| DOE/miniFE | 0.673 | 2.202 | 3.27× | 1.953 | 2.90× | ok |
| Misc-C++-EH/spirit | 0.392 | 2.858 | 7.29× | 1.897 | 4.84× | ok |
| Misc-C++-Large/ray | 0.112 | 0.284 | 2.54× | 0.374 | 3.34× | ok |
| Misc-C++-Large/sphereflake | 0.096 | 0.232 | 2.42× | 0.311 | 3.24× | ok |
| Misc-C++/bigfib | 0.125 | 0.383 | 3.06× | 0.422 | 3.38× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.084 | 2.71× | 0.086 | 2.77× | ok |
| Misc-C++/stepanov_container | 0.157 | 0.539 | 3.43× | 0.435 | 2.77× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.106 | 3.42× | 0.104 | 3.35× | ok |
| PAQ8p | 0.061 | 0.410 | 6.72× | 0.227 | 3.72× | ok |
| Prolangs-C++/life | 0.003 | 0.033 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.063 | 5.73× | 0.051 | 4.64× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.079 | 0.165 | 2.09× | 0.234 | 2.96× | ok |
| Shootout-C++/ackermann | 0.072 | 0.166 | 2.31× | 0.195 | 2.71× | ok |
| Shootout-C++/ary3 | 0.094 | 0.226 | 2.40× | 0.268 | 2.85× | ok |
| Shootout-C++/fibo | 0.071 | 0.160 | 2.25× | 0.209 | 2.94× | ok |
| Shootout-C++/hash | 0.095 | 0.261 | 2.75× | 0.313 | 3.29× | ok |
| Shootout-C++/hash2 | 0.129 | 0.349 | 2.71× | 0.293 | 2.27× | ok |
| Shootout-C++/heapsort | 0.084 | 0.197 | 2.35× | 0.235 | 2.80× | ok |
| Shootout-C++/lists | 0.085 | 0.237 | 2.79× | 0.336 | 3.95× | ok |
| Shootout-C++/lists1 | 0.083 | 0.230 | 2.77× | 0.239 | 2.88× | ok |
| Shootout-C++/matrix | 0.080 | 0.143 | 1.79× | 0.191 | 2.39× | ok |
| Shootout-C++/methcall | 0.069 | 0.152 | 2.20× | 0.224 | 3.25× | ok |
| Shootout-C++/moments | 0.096 | 0.243 | 2.53× | 0.252 | 2.62× | ok |
| Shootout-C++/random | 0.081 | 0.170 | 2.10× | 0.231 | 2.85× | ok |
| Shootout-C++/sieve | 0.087 | 0.229 | 2.63× | 0.246 | 2.83× | ok |
| SmallPT | 0.029 | 0.080 | 2.76× | 0.081 | 2.79× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.031 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.010 | 0.032 | 3.20× | 0.037 | 3.70× | ok |
| Stanford/Treesort | 0.009 | 0.030 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.072 | 0.150 | 2.08× | 0.186 | 2.58× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.065 | 1.97× | 0.101 | 3.06× | ok |
| bg/fasta/1 | 0.048 | 0.117 | 2.44× | 0.121 | 2.52× | ok |
| bg/fasta/2 | 0.054 | 0.120 | 2.22× | 0.137 | 2.54× | ok |
| bg/fasta/3 | 0.080 | 0.183 | 2.29× | 0.200 | 2.50× | ok |
| bg/fasta/4 | 0.071 | 0.138 | 1.94× | 0.160 | 2.25× | ok |
| bg/fasta/6 | 0.131 | 0.394 | 3.01× | 0.422 | 3.22× | ok |
| bg/mandelbrot/0 | 0.139 | 0.403 | 2.90× | 0.500 | 3.60× | ok |
| bg/mandelbrot/2 | 0.087 | 0.234 | 2.69× | 0.262 | 3.01× | ok |
| bg/mandelbrot/3 | 0.086 | 0.192 | 2.23× | 0.269 | 3.13× | ok |
| bg/mandelbrot/5 | 0.039 | 0.098 | 2.51× | 0.114 | 2.92× | ok |
| bg/mandelbrot/7 | 0.059 | 0.108 | 1.83× | 0.123 | 2.08× | ok |
| bg/mandelbrot/9 | 0.040 | 0.115 | 2.88× | 0.114 | 2.85× | ok |
| bg/nbody/1 | 0.027 | 0.095 | 3.52× | 0.088 | 3.26× | ok |
| bg/nbody/2 | 0.024 | 0.064 | 2.67× | 0.069 | 2.88× | ok |
| bg/nbody/3 | 0.028 | 0.064 | 2.29× | 0.070 | 2.50× | ok |
| bg/nbody/6 | 0.027 | 0.106 | 3.93× | 0.097 | 3.59× | ok |
| bg/pidigits/4 | 0.112 | 0.287 | 2.56× | 0.368 | 3.29× | ok |
| bg/pidigits/5 | 0.078 | 0.160 | 2.05× | 0.215 | 2.76× | ok |
| bg/revcomp/1 | 0.087 | 0.219 | 2.52× | 0.221 | 2.54× | ok |
| bg/revcomp/5 | 0.074 | 0.190 | 2.57× | 0.304 | 4.11× | ok |
| bg/spectralnorm/1 | 0.097 | 0.240 | 2.47× | 0.275 | 2.84× | ok |
| box2d | 1.308 | 4.042 | 3.09× | 3.903 | 2.98× | ok |
| fmt | 0.500 | 2.174 | 4.35× | 1.971 | 3.94× | ok |
| hexxagon | 0.240 | 0.696 | 2.90× | 0.780 | 3.25× | ok |
| lambda | 0.048 | 0.260 | 5.42× | 0.179 | 3.73× | ok |
| minisat | 0.050 | 0.282 | 5.64× | 0.196 | 3.92× | ok |
| nlohmann-json | 0.383 | 1.667 | 4.35× | 1.768 | 4.62× | ok |
| pugixml | 0.267 | 1.340 | 5.02× | 0.841 | 3.15× | ok |
| pugixml-tests | 3.399 | 14.864 | 4.37× | 11.529 | 3.39× | ok |
| rapidjson | 0.114 | 0.454 | 3.98× | 0.382 | 3.35× | ok |
| re2 | 2.729 | 11.322 | 4.15× | 6.266 | 2.30× | ok |
| re2-test-re2 | 4.891 | 15.308 | 3.13× | 16.201 | 3.31× | ok |
| re2-test-search | 4.747 | 13.990 | 2.95× | 15.391 | 3.24× | ok |
| tramp3d-v4 | 1.002 | 8.949 | 8.93× | 2.567 | 2.56× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.140 | 0.842 | 6.01× | 0.539 | 3.85× | ok |
| Adobe-C++/loop_unroll | 0.505 | 5.671 | 11.23× | 4.071 | 8.06× | ok |
| Adobe-C++/simple_types_constant_folding | 0.260 | 3.271 | 12.58× | 2.348 | 9.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.231 | 2.375 | 10.28× | 1.855 | 8.03× | ok |
| Adobe-C++/stepanov_abstraction | 0.113 | 1.028 | 9.10× | 0.441 | 3.90× | ok |
| Adobe-C++/stepanov_vector | 0.160 | 1.222 | 7.64× | 0.599 | 3.74× | ok |
| Bullet | 6.050 | 37.032 | 6.12× | 26.177 | 4.33× | ok |
| CLAMR | 4.650 | 23.124 | 4.97× | 16.134 | 3.47× | ok |
| CoyoteBench/almabench | 0.032 | 0.183 | 5.72× | 0.114 | 3.56× | ok |
| CoyoteBench/fftbench | 0.114 | 0.365 | 3.20× | 0.381 | 3.34× | ok |
| CoyoteBench/huffbench | 0.036 | 0.195 | 5.42× | 0.121 | 3.36× | ok |
| CoyoteBench/lpbench | 0.034 | 0.168 | 4.94× | 0.171 | 5.03× | ok |
| DOE/HACCKernels | 0.115 | 0.356 | 3.10× | 0.370 | 3.22× | ok |
| DOE/HPCCG | 0.774 | 2.436 | 3.15× | 2.805 | 3.62× | ok |
| DOE/PENNANT | 1.750 | 5.747 | 3.28× | 5.314 | 3.04× | ok |
| DOE/miniFE | 0.855 | 4.030 | 4.71× | 3.727 | 4.36× | ok |
| Misc-C++-EH/spirit | 0.695 | 3.325 | 4.78× | 3.706 | 5.33× | ok |
| Misc-C++-Large/ray | 0.126 | 0.480 | 3.81× | 0.382 | 3.03× | ok |
| Misc-C++-Large/sphereflake | 0.113 | 0.792 | 7.01× | 0.363 | 3.21× | ok |
| Misc-C++/bigfib | 0.173 | 0.587 | 3.39× | 0.540 | 3.12× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.162 | 4.38× | 0.153 | 4.14× | ok |
| Misc-C++/stepanov_container | 0.196 | 0.898 | 4.58× | 0.773 | 3.94× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.188 | 4.95× | 0.175 | 4.61× | ok |
| PAQ8p | 0.317 | 3.462 | 10.92× | 1.672 | 5.27× | ok |
| Prolangs-C++/life | 0.010 | 0.093 | 9.30× | 0.067 | 6.70× | ok |
| Prolangs-C++/ocean | 0.022 | 0.219 | 9.95× | 0.122 | 5.55× | ok |
| Prolangs-C++/primes | 0.007 | 0.034 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.074 | 0.205 | 2.77× | 0.263 | 3.55× | ok |
| Shootout-C++/ackermann | 0.074 | 0.194 | 2.62× | 0.207 | 2.80× | ok |
| Shootout-C++/ary3 | 0.091 | 0.278 | 3.05× | 0.345 | 3.79× | ok |
| Shootout-C++/fibo | 0.067 | 0.189 | 2.82× | 0.199 | 2.97× | ok |
| Shootout-C++/hash | 0.110 | 0.347 | 3.15× | 0.413 | 3.75× | ok |
| Shootout-C++/hash2 | 0.116 | 0.458 | 3.95× | 0.521 | 4.49× | ok |
| Shootout-C++/heapsort | 0.086 | 0.241 | 2.80× | 0.261 | 3.03× | ok |
| Shootout-C++/lists | 0.091 | 0.219 | 2.41× | 0.246 | 2.70× | ok |
| Shootout-C++/lists1 | 0.101 | 0.278 | 2.75× | 0.277 | 2.74× | ok |
| Shootout-C++/matrix | 0.072 | 0.191 | 2.65× | 0.287 | 3.99× | ok |
| Shootout-C++/methcall | 0.067 | 0.185 | 2.76× | 0.214 | 3.19× | ok |
| Shootout-C++/moments | 0.108 | 0.301 | 2.79× | 0.308 | 2.85× | ok |
| Shootout-C++/random | 0.086 | 0.193 | 2.24× | 0.237 | 2.76× | ok |
| Shootout-C++/sieve | 0.091 | 0.256 | 2.81× | 0.269 | 2.96× | ok |
| SmallPT | 0.038 | 0.324 | 8.53× | 0.160 | 4.21× | ok |
| Stanford/Bubblesort | 0.011 | 0.051 | 4.64× | 0.048 | 4.36× | ok |
| Stanford/FloatMM | 0.013 | 0.058 | 4.46× | 0.065 | 5.00× | ok |
| Stanford/Puzzle | 0.026 | 0.115 | 4.42× | 0.121 | 4.65× | ok |
| Stanford/Treesort | 0.015 | 0.088 | 5.87× | 0.050 | 3.33× | ok |
| bg/binarytrees/2 | 0.078 | 0.396 | 5.08× | 0.205 | 2.63× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.112 | 2.67× | 0.120 | 2.86× | ok |
| bg/fasta/1 | 0.056 | 0.159 | 2.84× | 0.189 | 3.38× | ok |
| bg/fasta/2 | 0.056 | 0.176 | 3.14× | 0.172 | 3.07× | ok |
| bg/fasta/3 | 0.086 | 0.214 | 2.49× | 0.250 | 2.91× | ok |
| bg/fasta/4 | 0.072 | 0.171 | 2.38× | 0.210 | 2.92× | ok |
| bg/fasta/6 | 0.139 | 0.489 | 3.52× | 0.541 | 3.89× | ok |
| bg/mandelbrot/0 | 0.176 | 0.583 | 3.31× | 0.683 | 3.88× | ok |
| bg/mandelbrot/2 | 0.094 | 0.267 | 2.84× | 0.345 | 3.67× | ok |
| bg/mandelbrot/3 | 0.108 | 0.232 | 2.15× | 0.276 | 2.56× | ok |
| bg/mandelbrot/5 | 0.047 | 0.133 | 2.83× | 0.142 | 3.02× | ok |
| bg/mandelbrot/7 | 0.061 | 0.178 | 2.92× | 0.173 | 2.84× | ok |
| bg/mandelbrot/9 | 0.050 | 0.177 | 3.54× | 0.157 | 3.14× | ok |
| bg/nbody/1 | 0.037 | 0.161 | 4.35× | 0.176 | 4.76× | ok |
| bg/nbody/2 | 0.032 | 0.146 | 4.56× | 0.121 | 3.78× | ok |
| bg/nbody/3 | 0.029 | 0.113 | 3.90× | 0.102 | 3.52× | ok |
| bg/nbody/6 | 0.036 | 0.170 | 4.72× | 0.182 | 5.06× | ok |
| bg/pidigits/4 | 0.116 | 0.342 | 2.95× | 0.418 | 3.60× | ok |
| bg/pidigits/5 | 0.084 | 0.198 | 2.36× | 0.233 | 2.77× | ok |
| bg/revcomp/1 | 0.085 | 0.233 | 2.74× | 0.283 | 3.33× | ok |
| bg/revcomp/5 | 0.083 | 0.219 | 2.64× | 0.322 | 3.88× | ok |
| bg/spectralnorm/1 | 0.106 | 0.322 | 3.04× | 0.325 | 3.07× | ok |
| box2d | 1.768 | 7.400 | 4.19× | 4.225 | 2.39× | ok |
| fmt | 0.953 | 5.476 | 5.75× | 3.772 | 3.96× | ok |
| hexxagon | 0.296 | 0.928 | 3.14× | 1.023 | 3.46× | ok |
| lambda | 0.119 | 0.958 | 8.05× | 0.467 | 3.92× | ok |
| minisat | 0.140 | 0.857 | 6.12× | 0.645 | 4.61× | ok |
| nlohmann-json | 0.853 | 3.301 | 3.87× | 2.954 | 3.46× | ok |
| pugixml | 0.687 | 5.284 | 7.69× | 3.610 | 5.25× | ok |
| pugixml-tests | 4.846 | 34.241 | 7.07× | 24.100 | 4.97× | ok |
| rapidjson | 0.244 | 1.182 | 4.84× | 0.719 | 2.95× | ok |
| re2 | 2.857 | 17.696 | 6.19× | 9.826 | 3.44× | ok |
| re2-test-re2 | 5.913 | 26.122 | 4.42× | 20.899 | 3.53× | ok |
| re2-test-search | 6.094 | 23.818 | 3.91× | 20.366 | 3.34× | ok |
| tramp3d-v4 | 2.370 | 19.954 | 8.42× | 13.370 | 5.64× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.065 | 0.142 | 2.18× | 0.217 | 3.34× | ok |
| Adobe-C++/loop_unroll | 0.041 | 0.107 | 2.61× | 0.101 | 2.46× | ok |
| Adobe-C++/simple_types_constant_folding | 0.040 | 0.107 | 2.67× | 0.110 | 2.75× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.039 | 0.097 | 2.49× | 0.105 | 2.69× | ok |
| Adobe-C++/stepanov_abstraction | 0.030 | 0.070 | 2.33× | 0.097 | 3.23× | ok |
| Adobe-C++/stepanov_vector | 0.057 | 0.139 | 2.44× | 0.148 | 2.60× | ok |
| Bullet | 4.124 | 9.629 | 2.33× | 12.789 | 3.10× | ok |
| CLAMR | 1.925 | 4.618 | 2.40× | 6.923 | 3.60× | ok |
| CoyoteBench/almabench | 0.026 | 0.068 | 2.62× | 0.073 | 2.81× | ok |
| CoyoteBench/fftbench | 0.095 | 0.211 | 2.22× | 0.263 | 2.77× | ok |
| CoyoteBench/huffbench | 0.035 | 0.061 | 1.74× | 0.073 | 2.09× | ok |
| CoyoteBench/lpbench | 0.026 | 0.050 | 1.92× | 0.067 | 2.58× | ok |
| DOE/HACCKernels | 0.119 | 0.209 | 1.76× | 0.279 | 2.34× | ok |
| DOE/HPCCG | 0.701 | 1.486 | 2.12× | 2.166 | 3.09× | ok |
| DOE/PENNANT | 1.344 | 3.177 | 2.36× | 3.745 | 2.79× | ok |
| DOE/miniFE | 0.581 | 1.356 | 2.33× | 1.801 | 3.10× | ok |
| Misc-C++-EH/spirit | 0.318 | 1.048 | 3.30× | 1.269 | 3.99× | ok |
| Misc-C++-Large/ray | 0.107 | 0.229 | 2.14× | 0.310 | 2.90× | ok |
| Misc-C++-Large/sphereflake | 0.094 | 0.201 | 2.14× | 0.296 | 3.15× | ok |
| Misc-C++/bigfib | 0.114 | 0.267 | 2.34× | 0.367 | 3.22× | ok |
| Misc-C++/oopack_v1p8 | 0.027 | 0.057 | 2.11× | 0.075 | 2.78× | ok |
| Misc-C++/stepanov_container | 0.151 | 0.319 | 2.11× | 0.366 | 2.42× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.058 | 2.00× | 0.087 | 3.00× | ok |
| PAQ8p | 0.040 | 0.106 | 2.65× | 0.129 | 3.23× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.022 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.022 | — | 0.034 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.016 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.074 | 0.158 | 2.14× | 0.209 | 2.82× | ok |
| Shootout-C++/ackermann | 0.070 | 0.155 | 2.21× | 0.186 | 2.66× | ok |
| Shootout-C++/ary3 | 0.089 | 0.204 | 2.29× | 0.251 | 2.82× | ok |
| Shootout-C++/fibo | 0.074 | 0.162 | 2.19× | 0.209 | 2.82× | ok |
| Shootout-C++/hash | 0.089 | 0.197 | 2.21× | 0.279 | 3.13× | ok |
| Shootout-C++/hash2 | 0.117 | 0.256 | 2.19× | 0.269 | 2.30× | ok |
| Shootout-C++/heapsort | 0.084 | 0.197 | 2.35× | 0.225 | 2.68× | ok |
| Shootout-C++/lists | 0.081 | 0.194 | 2.40× | 0.260 | 3.21× | ok |
| Shootout-C++/lists1 | 0.079 | 0.190 | 2.41× | 0.242 | 3.06× | ok |
| Shootout-C++/matrix | 0.072 | 0.141 | 1.96× | 0.183 | 2.54× | ok |
| Shootout-C++/methcall | 0.068 | 0.150 | 2.21× | 0.200 | 2.94× | ok |
| Shootout-C++/moments | 0.092 | 0.190 | 2.07× | 0.227 | 2.47× | ok |
| Shootout-C++/random | 0.081 | 0.169 | 2.09× | 0.263 | 3.25× | ok |
| Shootout-C++/sieve | 0.083 | 0.187 | 2.25× | 0.226 | 2.72× | ok |
| SmallPT | 0.029 | 0.060 | 2.07× | 0.075 | 2.59× | ok |
| Stanford/Bubblesort | 0.009 | 0.022 | — | 0.030 | — | ok |
| Stanford/FloatMM | 0.008 | 0.021 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.010 | 0.022 | 2.20× | 0.034 | 3.40× | ok |
| Stanford/Treesort | 0.009 | 0.024 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.086 | 0.160 | 1.86× | 0.180 | 2.09× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.056 | 1.70× | 0.089 | 2.70× | ok |
| bg/fasta/1 | 0.047 | 0.091 | 1.94× | 0.112 | 2.38× | ok |
| bg/fasta/2 | 0.053 | 0.097 | 1.83× | 0.143 | 2.70× | ok |
| bg/fasta/3 | 0.075 | 0.174 | 2.32× | 0.211 | 2.81× | ok |
| bg/fasta/4 | 0.074 | 0.134 | 1.81× | 0.155 | 2.09× | ok |
| bg/fasta/6 | 0.120 | 0.266 | 2.22× | 0.400 | 3.33× | ok |
| bg/mandelbrot/0 | 0.126 | 0.276 | 2.19× | 0.426 | 3.38× | ok |
| bg/mandelbrot/2 | 0.083 | 0.208 | 2.51× | 0.243 | 2.93× | ok |
| bg/mandelbrot/3 | 0.093 | 0.214 | 2.30× | 0.246 | 2.65× | ok |
| bg/mandelbrot/5 | 0.039 | 0.079 | 2.03× | 0.112 | 2.87× | ok |
| bg/mandelbrot/7 | 0.050 | 0.080 | 1.60× | 0.110 | 2.20× | ok |
| bg/mandelbrot/9 | 0.041 | 0.091 | 2.22× | 0.103 | 2.51× | ok |
| bg/nbody/1 | 0.027 | 0.054 | 2.00× | 0.081 | 3.00× | ok |
| bg/nbody/2 | 0.025 | 0.054 | 2.16× | 0.063 | 2.52× | ok |
| bg/nbody/3 | 0.027 | 0.054 | 2.00× | 0.068 | 2.52× | ok |
| bg/nbody/6 | 0.026 | 0.056 | 2.15× | 0.078 | 3.00× | ok |
| bg/pidigits/4 | 0.111 | 0.284 | 2.56× | 0.376 | 3.39× | ok |
| bg/pidigits/5 | 0.080 | 0.158 | 1.97× | 0.197 | 2.46× | ok |
| bg/revcomp/1 | 0.084 | 0.189 | 2.25× | 0.198 | 2.36× | ok |
| bg/revcomp/5 | 0.074 | 0.168 | 2.27× | 0.239 | 3.23× | ok |
| bg/spectralnorm/1 | 0.112 | 0.213 | 1.90× | 0.263 | 2.35× | ok |
| box2d | 1.381 | 2.677 | 1.94× | 2.598 | 1.88× | ok |
| fmt | 0.464 | 0.942 | 2.03× | 1.539 | 3.32× | ok |
| hexxagon | 0.229 | 0.643 | 2.81× | 0.667 | 2.91× | ok |
| lambda | 0.043 | 0.101 | 2.35× | 0.139 | 3.23× | ok |
| minisat | 0.042 | 0.109 | 2.60× | 0.152 | 3.62× | ok |
| nlohmann-json | 0.316 | 0.784 | 2.48× | 1.273 | 4.03× | ok |
| pugixml | 0.211 | 0.547 | 2.59× | 0.671 | 3.18× | ok |
| pugixml-tests | 3.022 | 7.281 | 2.41× | 9.116 | 3.02× | ok |
| rapidjson | 0.092 | 0.235 | 2.55× | 0.255 | 2.77× | ok |
| re2 | 2.859 | 6.366 | 2.23× | 5.652 | 1.98× | ok |
| re2-test-re2 | 4.343 | 10.394 | 2.39× | 13.181 | 3.03× | ok |
| re2-test-search | 3.959 | 9.900 | 2.50× | 13.998 | 3.54× | ok |
| tramp3d-v4 | 0.611 | 2.253 | 3.69× | 1.427 | 2.34× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
