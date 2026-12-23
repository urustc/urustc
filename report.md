# Public benchmarks: AMD EPYC

Measured compiler: [`e0587e98b`](https://github.com/urustc/urustc/commit/e0587e98bfd0134f26d4345c32466593186ebf33) · [CI run](https://github.com/urustc/urustc/actions/runs/51314049146) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.21× | 79 | 2.94× | 79 |
| Compile CPU, `-O0` | 2.95× | 79 | 3.16× | 79 |
| Compile CPU, `-O3` | 4.02× | 80 | 3.74× | 80 |
| Compile peak RSS, `-O0` | 1.45× | 81 | 2.32× | 81 |
| Compile peak RSS, `-O3` | 1.73× | 81 | 2.45× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.25× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.02× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.927 to 1.056; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.079 | 0.290 | 3.67× | 0.292 | 3.70× | ok |
| Adobe-C++/loop_unroll | 0.067 | 0.604 | 9.01× | 0.239 | 3.57× | ok |
| Adobe-C++/simple_types_constant_folding | 0.064 | 0.703 | 10.98× | 0.294 | 4.59× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.058 | 0.498 | 8.59× | 0.237 | 4.09× | ok |
| Adobe-C++/stepanov_abstraction | 0.047 | 0.199 | 4.23× | 0.176 | 3.74× | ok |
| Adobe-C++/stepanov_vector | 0.083 | 0.285 | 3.43× | 0.249 | 3.00× | ok |
| Bullet | 6.764 | 21.293 | 3.15× | 20.545 | 3.04× | ok |
| CLAMR | 3.216 | 10.741 | 3.34× | 10.272 | 3.19× | ok |
| CoyoteBench/almabench | 0.034 | 0.082 | 2.41× | 0.099 | 2.91× | ok |
| CoyoteBench/fftbench | 0.124 | 0.278 | 2.24× | 0.367 | 2.96× | ok |
| CoyoteBench/huffbench | 0.035 | 0.091 | 2.60× | 0.120 | 3.43× | ok |
| CoyoteBench/lpbench | 0.043 | 0.086 | 2.00× | 0.124 | 2.88× | ok |
| DOE/HACCKernels | 0.136 | 0.357 | 2.62× | 0.398 | 2.93× | ok |
| DOE/HPCCG | 0.788 | 1.818 | 2.31× | 2.362 | 3.00× | ok |
| DOE/PENNANT | 1.878 | 4.337 | 2.31× | 5.338 | 2.84× | ok |
| DOE/miniFE | 0.735 | 2.184 | 2.97× | 2.574 | 3.50× | ok |
| Misc-C++-EH/spirit | 0.563 | 2.851 | 5.06× | 2.497 | 4.44× | ok |
| Misc-C++-Large/ray | 0.131 | 0.343 | 2.62× | 0.463 | 3.53× | ok |
| Misc-C++-Large/sphereflake | 0.117 | 0.286 | 2.44× | 0.453 | 3.87× | ok |
| Misc-C++/bigfib | 0.137 | 0.399 | 2.91× | 0.409 | 2.99× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.099 | 2.61× | 0.108 | 2.84× | ok |
| Misc-C++/stepanov_container | 0.180 | 0.641 | 3.56× | 0.577 | 3.21× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.128 | 3.20× | 0.108 | 2.70× | ok |
| PAQ8p | 0.090 | 0.495 | 5.50× | 0.275 | 3.06× | ok |
| Prolangs-C++/life | 0.004 | 0.035 | — | 0.031 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.072 | 5.54× | 0.056 | 4.31× | ok |
| Prolangs-C++/primes | 0.006 | 0.027 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.089 | 0.187 | 2.10× | 0.313 | 3.52× | ok |
| Shootout-C++/ackermann | 0.089 | 0.198 | 2.22× | 0.250 | 2.81× | ok |
| Shootout-C++/ary3 | 0.097 | 0.232 | 2.39× | 0.381 | 3.93× | ok |
| Shootout-C++/fibo | 0.089 | 0.180 | 2.02× | 0.256 | 2.88× | ok |
| Shootout-C++/hash | 0.113 | 0.335 | 2.96× | 0.349 | 3.09× | ok |
| Shootout-C++/hash2 | 0.134 | 0.329 | 2.46× | 0.358 | 2.67× | ok |
| Shootout-C++/heapsort | 0.105 | 0.217 | 2.07× | 0.284 | 2.70× | ok |
| Shootout-C++/lists | 0.096 | 0.215 | 2.24× | 0.284 | 2.96× | ok |
| Shootout-C++/lists1 | 0.110 | 0.265 | 2.41× | 0.316 | 2.87× | ok |
| Shootout-C++/matrix | 0.084 | 0.182 | 2.17× | 0.245 | 2.92× | ok |
| Shootout-C++/methcall | 0.085 | 0.179 | 2.11× | 0.252 | 2.96× | ok |
| Shootout-C++/moments | 0.116 | 0.287 | 2.47× | 0.316 | 2.72× | ok |
| Shootout-C++/random | 0.101 | 0.209 | 2.07× | 0.286 | 2.83× | ok |
| Shootout-C++/sieve | 0.105 | 0.284 | 2.70× | 0.307 | 2.92× | ok |
| SmallPT | 0.036 | 0.100 | 2.78× | 0.097 | 2.69× | ok |
| Stanford/Bubblesort | 0.011 | 0.032 | 2.91× | 0.036 | 3.27× | ok |
| Stanford/FloatMM | 0.010 | 0.033 | 3.30× | 0.035 | 3.50× | ok |
| Stanford/Puzzle | 0.012 | 0.037 | 3.08× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.011 | 0.035 | 3.18× | 0.038 | 3.45× | ok |
| bg/binarytrees/2 | 0.085 | 0.178 | 2.09× | 0.262 | 3.08× | ok |
| bg/fannkuchredux/3 | 0.039 | 0.086 | 2.21× | 0.099 | 2.54× | ok |
| bg/fasta/1 | 0.064 | 0.153 | 2.39× | 0.181 | 2.83× | ok |
| bg/fasta/2 | 0.062 | 0.146 | 2.35× | 0.161 | 2.60× | ok |
| bg/fasta/3 | 0.095 | 0.212 | 2.23× | 0.278 | 2.93× | ok |
| bg/fasta/4 | 0.090 | 0.173 | 1.92× | 0.229 | 2.54× | ok |
| bg/fasta/6 | 0.156 | 0.433 | 2.78× | 0.519 | 3.33× | ok |
| bg/mandelbrot/0 | 0.175 | 0.502 | 2.87× | 0.524 | 2.99× | ok |
| bg/mandelbrot/2 | 0.104 | 0.245 | 2.36× | 0.421 | 4.05× | ok |
| bg/mandelbrot/3 | 0.116 | 0.234 | 2.02× | 0.315 | 2.72× | ok |
| bg/mandelbrot/5 | 0.053 | 0.112 | 2.11× | 0.148 | 2.79× | ok |
| bg/mandelbrot/7 | 0.050 | 0.139 | 2.78× | 0.168 | 3.36× | ok |
| bg/mandelbrot/9 | 0.051 | 0.155 | 3.04× | 0.141 | 2.76× | ok |
| bg/nbody/1 | 0.035 | 0.131 | 3.74× | 0.114 | 3.26× | ok |
| bg/nbody/2 | 0.039 | 0.081 | 2.08× | 0.097 | 2.49× | ok |
| bg/nbody/3 | 0.034 | 0.078 | 2.29× | 0.090 | 2.65× | ok |
| bg/nbody/6 | 0.041 | 0.119 | 2.90× | 0.105 | 2.56× | ok |
| bg/pidigits/4 | 0.144 | 0.336 | 2.33× | 0.528 | 3.67× | ok |
| bg/pidigits/5 | 0.096 | 0.202 | 2.10× | 0.303 | 3.16× | ok |
| bg/revcomp/1 | 0.101 | 0.240 | 2.38× | 0.291 | 2.88× | ok |
| bg/revcomp/5 | 0.106 | 0.241 | 2.27× | 0.261 | 2.46× | ok |
| bg/spectralnorm/1 | 0.140 | 0.299 | 2.14× | 0.456 | 3.26× | ok |
| box2d | 1.869 | 4.936 | 2.64× | 6.949 | 3.72× | ok |
| fmt | 0.585 | 2.424 | 4.14× | 2.547 | 4.35× | ok |
| hexxagon | 0.322 | 0.768 | 2.39× | 1.114 | 3.46× | ok |
| lambda | 0.068 | 0.355 | 5.22× | 0.272 | 4.00× | ok |
| minisat | 0.077 | 0.327 | 4.25× | 0.281 | 3.65× | ok |
| nlohmann-json | 0.433 | 2.123 | 4.90× | 1.880 | 4.34× | ok |
| pugixml | 0.344 | 1.507 | 4.38× | 1.228 | 3.57× | ok |
| pugixml-tests | 4.738 | 16.695 | 3.52× | 16.963 | 3.58× | ok |
| rapidjson | 0.157 | 0.504 | 3.21× | 0.458 | 2.92× | ok |
| re2 | 4.358 | 11.883 | 2.73× | 8.146 | 1.87× | ok |
| re2-test-re2 | 5.706 | 16.980 | 2.98× | 19.242 | 3.37× | ok |
| re2-test-search | 5.868 | 16.842 | 2.87× | 17.467 | 2.98× | ok |
| tramp3d-v4 | 0.830 | 9.394 | 11.32× | 3.085 | 3.72× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.145 | 1.014 | 6.99× | 0.662 | 4.57× | ok |
| Adobe-C++/loop_unroll | 0.576 | 5.859 | 10.17× | 5.197 | 9.02× | ok |
| Adobe-C++/simple_types_constant_folding | 0.284 | 3.013 | 10.61× | 2.486 | 8.75× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.242 | 2.479 | 10.24× | 2.032 | 8.40× | ok |
| Adobe-C++/stepanov_abstraction | 0.127 | 1.109 | 8.73× | 0.594 | 4.68× | ok |
| Adobe-C++/stepanov_vector | 0.155 | 1.382 | 8.92× | 0.586 | 3.78× | ok |
| Bullet | 7.721 | 44.007 | 5.70× | 29.922 | 3.88× | ok |
| CLAMR | 5.374 | 25.760 | 4.79× | 21.367 | 3.98× | ok |
| CoyoteBench/almabench | 0.039 | 0.172 | 4.41× | 0.157 | 4.03× | ok |
| CoyoteBench/fftbench | 0.146 | 0.448 | 3.07× | 0.486 | 3.33× | ok |
| CoyoteBench/huffbench | 0.049 | 0.260 | 5.31× | 0.166 | 3.39× | ok |
| CoyoteBench/lpbench | 0.051 | 0.192 | 3.76× | 0.248 | 4.86× | ok |
| DOE/HACCKernels | 0.147 | 0.488 | 3.32× | 0.445 | 3.03× | ok |
| DOE/HPCCG | 0.843 | 2.527 | 3.00× | 2.699 | 3.20× | ok |
| DOE/PENNANT | 2.114 | 6.649 | 3.15× | 6.886 | 3.26× | ok |
| DOE/miniFE | 1.041 | 4.294 | 4.12× | 3.998 | 3.84× | ok |
| Misc-C++-EH/spirit | 0.854 | 3.748 | 4.39× | 4.190 | 4.91× | ok |
| Misc-C++-Large/ray | 0.147 | 0.528 | 3.59× | 0.407 | 2.77× | ok |
| Misc-C++-Large/sphereflake | 0.138 | 0.847 | 6.14× | 0.408 | 2.96× | ok |
| Misc-C++/bigfib | 0.165 | 0.563 | 3.41× | 0.535 | 3.24× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.219 | 4.76× | 0.172 | 3.74× | ok |
| Misc-C++/stepanov_container | 0.244 | 1.008 | 4.13× | 0.954 | 3.91× | ok |
| Misc-C++/stepanov_v1p2 | 0.052 | 0.243 | 4.67× | 0.237 | 4.56× | ok |
| PAQ8p | 0.348 | 4.048 | 11.63× | 1.831 | 5.26× | ok |
| Prolangs-C++/life | 0.010 | 0.108 | 10.80× | 0.073 | 7.30× | ok |
| Prolangs-C++/ocean | 0.025 | 0.216 | 8.64× | 0.128 | 5.12× | ok |
| Prolangs-C++/primes | 0.008 | 0.040 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.090 | 0.218 | 2.42× | 0.358 | 3.98× | ok |
| Shootout-C++/ackermann | 0.091 | 0.222 | 2.44× | 0.257 | 2.82× | ok |
| Shootout-C++/ary3 | 0.127 | 0.275 | 2.17× | 0.314 | 2.47× | ok |
| Shootout-C++/fibo | 0.088 | 0.225 | 2.56× | 0.255 | 2.90× | ok |
| Shootout-C++/hash | 0.126 | 0.446 | 3.54× | 0.449 | 3.56× | ok |
| Shootout-C++/hash2 | 0.141 | 0.468 | 3.32× | 0.501 | 3.55× | ok |
| Shootout-C++/heapsort | 0.106 | 0.265 | 2.50× | 0.303 | 2.86× | ok |
| Shootout-C++/lists | 0.104 | 0.266 | 2.56× | 0.317 | 3.05× | ok |
| Shootout-C++/lists1 | 0.119 | 0.310 | 2.61× | 0.359 | 3.02× | ok |
| Shootout-C++/matrix | 0.113 | 0.239 | 2.12× | 0.342 | 3.03× | ok |
| Shootout-C++/methcall | 0.089 | 0.218 | 2.45× | 0.273 | 3.07× | ok |
| Shootout-C++/moments | 0.127 | 0.350 | 2.76× | 0.381 | 3.00× | ok |
| Shootout-C++/random | 0.107 | 0.237 | 2.21× | 0.297 | 2.78× | ok |
| Shootout-C++/sieve | 0.115 | 0.305 | 2.65× | 0.347 | 3.02× | ok |
| SmallPT | 0.044 | 0.333 | 7.57× | 0.182 | 4.14× | ok |
| Stanford/Bubblesort | 0.013 | 0.061 | 4.69× | 0.054 | 4.15× | ok |
| Stanford/FloatMM | 0.014 | 0.070 | 5.00× | 0.070 | 5.00× | ok |
| Stanford/Puzzle | 0.024 | 0.124 | 5.17× | 0.121 | 5.04× | ok |
| Stanford/Treesort | 0.016 | 0.097 | 6.06× | 0.059 | 3.69× | ok |
| bg/binarytrees/2 | 0.092 | 0.443 | 4.82× | 0.277 | 3.01× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.134 | 3.05× | 0.129 | 2.93× | ok |
| bg/fasta/1 | 0.072 | 0.189 | 2.62× | 0.215 | 2.99× | ok |
| bg/fasta/2 | 0.066 | 0.182 | 2.76× | 0.201 | 3.05× | ok |
| bg/fasta/3 | 0.104 | 0.257 | 2.47× | 0.319 | 3.07× | ok |
| bg/fasta/4 | 0.096 | 0.211 | 2.20× | 0.264 | 2.75× | ok |
| bg/fasta/6 | 0.177 | 0.495 | 2.80× | 0.633 | 3.58× | ok |
| bg/mandelbrot/0 | 0.204 | 0.702 | 3.44× | 0.816 | 4.00× | ok |
| bg/mandelbrot/2 | 0.113 | 0.297 | 2.63× | 0.348 | 3.08× | ok |
| bg/mandelbrot/3 | 0.117 | 0.281 | 2.40× | 0.355 | 3.03× | ok |
| bg/mandelbrot/5 | 0.059 | 0.150 | 2.54× | 0.190 | 3.22× | ok |
| bg/mandelbrot/7 | 0.067 | 0.215 | 3.21× | 0.238 | 3.55× | ok |
| bg/mandelbrot/9 | 0.060 | 0.195 | 3.25× | 0.194 | 3.23× | ok |
| bg/nbody/1 | 0.045 | 0.170 | 3.78× | 0.204 | 4.53× | ok |
| bg/nbody/2 | 0.044 | 0.145 | 3.30× | 0.144 | 3.27× | ok |
| bg/nbody/3 | 0.037 | 0.134 | 3.62× | 0.120 | 3.24× | ok |
| bg/nbody/6 | 0.047 | 0.186 | 3.96× | 0.190 | 4.04× | ok |
| bg/pidigits/4 | 0.149 | 0.401 | 2.69× | 0.600 | 4.03× | ok |
| bg/pidigits/5 | 0.095 | 0.235 | 2.47× | 0.363 | 3.82× | ok |
| bg/revcomp/1 | 0.104 | 0.270 | 2.60× | 0.329 | 3.16× | ok |
| bg/revcomp/5 | 0.108 | 0.265 | 2.45× | 0.298 | 2.76× | ok |
| bg/spectralnorm/1 | 0.146 | 0.378 | 2.59× | 0.507 | 3.47× | ok |
| box2d | 2.267 | 8.532 | 3.76× | 7.814 | 3.45× | ok |
| fmt | 1.049 | 5.407 | 5.15× | 4.804 | 4.58× | ok |
| hexxagon | 0.415 | 1.254 | 3.02× | 1.323 | 3.19× | ok |
| lambda | 0.141 | 1.238 | 8.78× | 0.650 | 4.61× | ok |
| minisat | 0.178 | 1.094 | 6.15× | 0.729 | 4.10× | ok |
| nlohmann-json | 0.763 | 3.278 | 4.30× | 3.418 | 4.48× | ok |
| pugixml | 0.807 | 6.042 | 7.49× | 4.128 | 5.12× | ok |
| pugixml-tests | 6.750 | 38.320 | 5.68× | 28.999 | 4.30× | ok |
| rapidjson | 0.263 | 1.321 | 5.02× | 0.799 | 3.04× | ok |
| re2 | 3.716 | 19.937 | 5.37× | 11.533 | 3.10× | ok |
| re2-test-re2 | 7.028 | 29.610 | 4.21× | 26.996 | 3.84× | ok |
| re2-test-search | 6.978 | 27.153 | 3.89× | 20.673 | 2.96× | ok |
| tramp3d-v4 | 2.605 | 20.782 | 7.98× | 14.903 | 5.72× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.069 | 0.162 | 2.35× | 0.249 | 3.61× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.118 | 2.46× | 0.139 | 2.90× | ok |
| Adobe-C++/simple_types_constant_folding | 0.044 | 0.121 | 2.75× | 0.145 | 3.30× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.044 | 0.119 | 2.70× | 0.129 | 2.93× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.085 | 2.18× | 0.110 | 2.82× | ok |
| Adobe-C++/stepanov_vector | 0.074 | 0.132 | 1.78× | 0.201 | 2.72× | ok |
| Bullet | 6.297 | 13.161 | 2.09× | 16.272 | 2.58× | ok |
| CLAMR | 2.830 | 6.140 | 2.17× | 9.119 | 3.22× | ok |
| CoyoteBench/almabench | 0.033 | 0.068 | 2.06× | 0.092 | 2.79× | ok |
| CoyoteBench/fftbench | 0.121 | 0.249 | 2.06× | 0.337 | 2.79× | ok |
| CoyoteBench/huffbench | 0.034 | 0.081 | 2.38× | 0.114 | 3.35× | ok |
| CoyoteBench/lpbench | 0.041 | 0.070 | 1.71× | 0.110 | 2.68× | ok |
| DOE/HACCKernels | 0.134 | 0.322 | 2.40× | 0.371 | 2.77× | ok |
| DOE/HPCCG | 0.765 | 1.590 | 2.08× | 2.190 | 2.86× | ok |
| DOE/PENNANT | 1.626 | 3.278 | 2.02× | 4.461 | 2.74× | ok |
| DOE/miniFE | 0.680 | 1.463 | 2.15× | 2.229 | 3.28× | ok |
| Misc-C++-EH/spirit | 0.349 | 1.177 | 3.37× | 1.567 | 4.49× | ok |
| Misc-C++-Large/ray | 0.127 | 0.290 | 2.28× | 0.401 | 3.16× | ok |
| Misc-C++-Large/sphereflake | 0.121 | 0.251 | 2.07× | 0.432 | 3.57× | ok |
| Misc-C++/bigfib | 0.125 | 0.271 | 2.17× | 0.358 | 2.86× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.071 | 1.87× | 0.097 | 2.55× | ok |
| Misc-C++/stepanov_container | 0.170 | 0.359 | 2.11× | 0.479 | 2.82× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.071 | 1.87× | 0.092 | 2.42× | ok |
| PAQ8p | 0.056 | 0.138 | 2.46× | 0.164 | 2.93× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.027 | 2.45× | 0.039 | 3.55× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.088 | 0.188 | 2.14× | 0.313 | 3.56× | ok |
| Shootout-C++/ackermann | 0.088 | 0.194 | 2.20× | 0.239 | 2.72× | ok |
| Shootout-C++/ary3 | 0.095 | 0.208 | 2.19× | 0.358 | 3.77× | ok |
| Shootout-C++/fibo | 0.088 | 0.182 | 2.07× | 0.244 | 2.77× | ok |
| Shootout-C++/hash | 0.109 | 0.250 | 2.29× | 0.305 | 2.80× | ok |
| Shootout-C++/hash2 | 0.121 | 0.256 | 2.12× | 0.323 | 2.67× | ok |
| Shootout-C++/heapsort | 0.105 | 0.219 | 2.09× | 0.273 | 2.60× | ok |
| Shootout-C++/lists | 0.093 | 0.184 | 1.98× | 0.292 | 3.14× | ok |
| Shootout-C++/lists1 | 0.106 | 0.215 | 2.03× | 0.286 | 2.70× | ok |
| Shootout-C++/matrix | 0.085 | 0.182 | 2.14× | 0.233 | 2.74× | ok |
| Shootout-C++/methcall | 0.085 | 0.176 | 2.07× | 0.242 | 2.85× | ok |
| Shootout-C++/moments | 0.112 | 0.227 | 2.03× | 0.290 | 2.59× | ok |
| Shootout-C++/random | 0.103 | 0.211 | 2.05× | 0.274 | 2.66× | ok |
| Shootout-C++/sieve | 0.109 | 0.235 | 2.16× | 0.283 | 2.60× | ok |
| SmallPT | 0.035 | 0.067 | 1.91× | 0.089 | 2.54× | ok |
| Stanford/Bubblesort | 0.011 | 0.029 | 2.64× | 0.035 | 3.18× | ok |
| Stanford/FloatMM | 0.010 | 0.028 | 2.80× | 0.034 | 3.40× | ok |
| Stanford/Puzzle | 0.012 | 0.028 | 2.33× | 0.037 | 3.08× | ok |
| Stanford/Treesort | 0.011 | 0.027 | 2.45× | 0.035 | 3.18× | ok |
| bg/binarytrees/2 | 0.084 | 0.177 | 2.11× | 0.246 | 2.93× | ok |
| bg/fannkuchredux/3 | 0.040 | 0.075 | 1.88× | 0.094 | 2.35× | ok |
| bg/fasta/1 | 0.062 | 0.124 | 2.00× | 0.150 | 2.42× | ok |
| bg/fasta/2 | 0.061 | 0.133 | 2.18× | 0.147 | 2.41× | ok |
| bg/fasta/3 | 0.093 | 0.205 | 2.20× | 0.266 | 2.86× | ok |
| bg/fasta/4 | 0.088 | 0.169 | 1.92× | 0.213 | 2.42× | ok |
| bg/fasta/6 | 0.152 | 0.313 | 2.06× | 0.454 | 2.99× | ok |
| bg/mandelbrot/0 | 0.160 | 0.347 | 2.17× | 0.465 | 2.91× | ok |
| bg/mandelbrot/2 | 0.103 | 0.223 | 2.17× | 0.302 | 2.93× | ok |
| bg/mandelbrot/3 | 0.117 | 0.228 | 1.95× | 0.302 | 2.58× | ok |
| bg/mandelbrot/5 | 0.052 | 0.092 | 1.77× | 0.134 | 2.58× | ok |
| bg/mandelbrot/7 | 0.048 | 0.104 | 2.17× | 0.149 | 3.10× | ok |
| bg/mandelbrot/9 | 0.048 | 0.106 | 2.21× | 0.125 | 2.60× | ok |
| bg/nbody/1 | 0.034 | 0.078 | 2.29× | 0.096 | 2.82× | ok |
| bg/nbody/2 | 0.034 | 0.069 | 2.03× | 0.092 | 2.71× | ok |
| bg/nbody/3 | 0.033 | 0.065 | 1.97× | 0.085 | 2.58× | ok |
| bg/nbody/6 | 0.039 | 0.072 | 1.85× | 0.090 | 2.31× | ok |
| bg/pidigits/4 | 0.144 | 0.331 | 2.30× | 0.426 | 2.96× | ok |
| bg/pidigits/5 | 0.093 | 0.204 | 2.19× | 0.330 | 3.55× | ok |
| bg/revcomp/1 | 0.095 | 0.194 | 2.04× | 0.262 | 2.76× | ok |
| bg/revcomp/5 | 0.091 | 0.200 | 2.20× | 0.237 | 2.60× | ok |
| bg/spectralnorm/1 | 0.132 | 0.296 | 2.24× | 0.427 | 3.23× | ok |
| box2d | 1.782 | 3.389 | 1.90× | 6.143 | 3.45× | ok |
| fmt | 0.496 | 1.101 | 2.22× | 1.958 | 3.95× | ok |
| hexxagon | 0.344 | 0.701 | 2.04× | 1.056 | 3.07× | ok |
| lambda | 0.055 | 0.157 | 2.85× | 0.214 | 3.89× | ok |
| minisat | 0.067 | 0.159 | 2.37× | 0.208 | 3.10× | ok |
| nlohmann-json | 0.356 | 1.066 | 2.99× | 1.308 | 3.67× | ok |
| pugixml | 0.255 | 0.666 | 2.61× | 0.938 | 3.68× | ok |
| pugixml-tests | 3.874 | 8.910 | 2.30× | 13.155 | 3.40× | ok |
| rapidjson | 0.127 | 0.302 | 2.38× | 0.359 | 2.83× | ok |
| re2 | 3.825 | 7.679 | 2.01× | 7.020 | 1.84× | ok |
| re2-test-re2 | 5.163 | 11.322 | 2.19× | 16.410 | 3.18× | ok |
| re2-test-search | 5.675 | 11.840 | 2.09× | 16.922 | 2.98× | ok |
| tramp3d-v4 | 0.520 | 2.575 | 4.95× | 1.852 | 3.56× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
