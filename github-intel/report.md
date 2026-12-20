# Public benchmarks: Intel (GitHub)

Measured compiler: [`001fa1df8`](https://github.com/urustc/urustc/commit/001fa1df897a3652c297f031fffcb0b67cc8f60c) · [CI run](https://github.com/urustc/urustc/actions/runs/50562709296) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.29× | 74 | 2.93× | 74 |
| Compile CPU, `-O0` | 3.19× | 75 | 3.13× | 75 |
| Compile CPU, `-O3` | 4.26× | 80 | 3.81× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.780 to 1.022; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.060 | 0.245 | 4.08× | 0.178 | 2.97× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.556 | 11.35× | 0.173 | 3.53× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.652 | 12.54× | 0.205 | 3.94× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.471 | 10.47× | 0.190 | 4.22× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.187 | 4.92× | 0.109 | 2.87× | ok |
| Adobe-C++/stepanov_vector | 0.075 | 0.268 | 3.57× | 0.235 | 3.13× | ok |
| Bullet | 4.351 | 16.746 | 3.85× | 15.853 | 3.64× | ok |
| CLAMR | 2.170 | 9.470 | 4.36× | 8.956 | 4.13× | ok |
| CoyoteBench/almabench | 0.025 | 0.075 | 3.00× | 0.076 | 3.04× | ok |
| CoyoteBench/fftbench | 0.097 | 0.249 | 2.57× | 0.337 | 3.47× | ok |
| CoyoteBench/huffbench | 0.026 | 0.066 | 2.54× | 0.075 | 2.88× | ok |
| CoyoteBench/lpbench | 0.025 | 0.075 | 3.00× | 0.068 | 2.72× | ok |
| DOE/HACCKernels | 0.101 | 0.287 | 2.84× | 0.303 | 3.00× | ok |
| DOE/HPCCG | 0.703 | 1.563 | 2.22× | 2.233 | 3.18× | ok |
| DOE/PENNANT | 1.452 | 3.966 | 2.73× | 4.015 | 2.77× | ok |
| DOE/miniFE | 0.582 | 1.893 | 3.25× | 1.851 | 3.18× | ok |
| Misc-C++-EH/spirit | 0.460 | 2.827 | 6.15× | 1.993 | 4.33× | ok |
| Misc-C++-Large/ray | 0.097 | 0.253 | 2.61× | 0.337 | 3.47× | ok |
| Misc-C++-Large/sphereflake | 0.100 | 0.202 | 2.02× | 0.258 | 2.58× | ok |
| Misc-C++/bigfib | 0.115 | 0.390 | 3.39× | 0.424 | 3.69× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.090 | 2.90× | 0.098 | 3.16× | ok |
| Misc-C++/stepanov_container | 0.164 | 0.576 | 3.51× | 0.440 | 2.68× | ok |
| Misc-C++/stepanov_v1p2 | 0.030 | 0.105 | 3.50× | 0.088 | 2.93× | ok |
| PAQ8p | 0.061 | 0.414 | 6.79× | 0.206 | 3.38× | ok |
| Prolangs-C++/life | 0.003 | 0.029 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.064 | 6.40× | 0.051 | 5.10× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.026 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.152 | 2.20× | 0.206 | 2.99× | ok |
| Shootout-C++/ackermann | 0.065 | 0.156 | 2.40× | 0.200 | 3.08× | ok |
| Shootout-C++/ary3 | 0.083 | 0.196 | 2.36× | 0.235 | 2.83× | ok |
| Shootout-C++/fibo | 0.066 | 0.148 | 2.24× | 0.199 | 3.02× | ok |
| Shootout-C++/hash | 0.094 | 0.258 | 2.74× | 0.279 | 2.97× | ok |
| Shootout-C++/hash2 | 0.111 | 0.306 | 2.76× | 0.347 | 3.13× | ok |
| Shootout-C++/heapsort | 0.087 | 0.169 | 1.94× | 0.242 | 2.78× | ok |
| Shootout-C++/lists | 0.072 | 0.206 | 2.86× | 0.226 | 3.14× | ok |
| Shootout-C++/lists1 | 0.103 | 0.262 | 2.54× | 0.235 | 2.28× | ok |
| Shootout-C++/matrix | 0.068 | 0.158 | 2.32× | 0.206 | 3.03× | ok |
| Shootout-C++/methcall | 0.065 | 0.146 | 2.25× | 0.198 | 3.05× | ok |
| Shootout-C++/moments | 0.090 | 0.237 | 2.63× | 0.248 | 2.76× | ok |
| Shootout-C++/random | 0.080 | 0.169 | 2.11× | 0.242 | 3.02× | ok |
| Shootout-C++/sieve | 0.083 | 0.215 | 2.59× | 0.276 | 3.33× | ok |
| SmallPT | 0.027 | 0.084 | 3.11× | 0.080 | 2.96× | ok |
| Stanford/Bubblesort | 0.009 | 0.026 | — | 0.032 | — | ok |
| Stanford/FloatMM | 0.009 | 0.027 | — | 0.032 | — | ok |
| Stanford/Puzzle | 0.009 | 0.034 | — | 0.034 | — | ok |
| Stanford/Treesort | 0.009 | 0.028 | — | 0.039 | — | ok |
| bg/binarytrees/2 | 0.070 | 0.154 | 2.20× | 0.208 | 2.97× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.072 | 2.18× | 0.086 | 2.61× | ok |
| bg/fasta/1 | 0.049 | 0.126 | 2.57× | 0.126 | 2.57× | ok |
| bg/fasta/2 | 0.049 | 0.127 | 2.59× | 0.136 | 2.78× | ok |
| bg/fasta/3 | 0.089 | 0.185 | 2.08× | 0.220 | 2.47× | ok |
| bg/fasta/4 | 0.073 | 0.168 | 2.30× | 0.170 | 2.33× | ok |
| bg/fasta/6 | 0.129 | 0.379 | 2.94× | 0.438 | 3.40× | ok |
| bg/mandelbrot/0 | 0.153 | 0.472 | 3.08× | 0.495 | 3.24× | ok |
| bg/mandelbrot/2 | 0.089 | 0.216 | 2.43× | 0.276 | 3.10× | ok |
| bg/mandelbrot/3 | 0.093 | 0.205 | 2.20× | 0.280 | 3.01× | ok |
| bg/mandelbrot/5 | 0.044 | 0.105 | 2.39× | 0.123 | 2.80× | ok |
| bg/mandelbrot/7 | 0.044 | 0.126 | 2.86× | 0.132 | 3.00× | ok |
| bg/mandelbrot/9 | 0.043 | 0.109 | 2.53× | 0.112 | 2.60× | ok |
| bg/nbody/1 | 0.027 | 0.100 | 3.70× | 0.090 | 3.33× | ok |
| bg/nbody/2 | 0.026 | 0.063 | 2.42× | 0.077 | 2.96× | ok |
| bg/nbody/3 | 0.026 | 0.068 | 2.62× | 0.075 | 2.88× | ok |
| bg/nbody/6 | 0.028 | 0.107 | 3.82× | 0.090 | 3.21× | ok |
| bg/pidigits/4 | 0.120 | 0.289 | 2.41× | 0.387 | 3.23× | ok |
| bg/pidigits/5 | 0.071 | 0.163 | 2.30× | 0.217 | 3.06× | ok |
| bg/revcomp/1 | 0.091 | 0.213 | 2.34× | 0.229 | 2.52× | ok |
| bg/revcomp/5 | 0.080 | 0.194 | 2.43× | 0.275 | 3.44× | ok |
| bg/spectralnorm/1 | 0.119 | 0.263 | 2.21× | 0.360 | 3.03× | ok |
| box2d | 1.437 | 4.268 | 2.97× | 4.952 | 3.45× | ok |
| fmt | 0.470 | 2.322 | 4.94× | 1.765 | 3.76× | ok |
| hexxagon | 0.259 | 0.546 | 2.11× | 0.884 | 3.41× | ok |
| lambda | 0.050 | 0.308 | 6.16× | 0.231 | 4.62× | ok |
| minisat | 0.061 | 0.298 | 4.89× | 0.234 | 3.84× | ok |
| nlohmann-json | 0.411 | 1.921 | 4.67× | 1.730 | 4.21× | ok |
| pugixml | 0.286 | 1.282 | 4.48× | 0.957 | 3.35× | ok |
| pugixml-tests | 3.114 | 15.013 | 4.82× | 11.939 | 3.83× | ok |
| rapidjson | 0.120 | 0.480 | 4.00× | 0.380 | 3.17× | ok |
| re2 | 2.939 | 10.262 | 3.49× | 6.592 | 2.24× | ok |
| re2-test-re2 | 4.607 | 15.101 | 3.28× | 15.215 | 3.30× | ok |
| re2-test-search | 4.566 | 13.952 | 3.06× | 14.543 | 3.19× | ok |
| tramp3d-v4 | 1.045 | 8.566 | 8.20× | 2.572 | 2.46× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.129 | 0.893 | 6.92× | 0.471 | 3.65× | ok |
| Adobe-C++/loop_unroll | 0.528 | 5.382 | 10.19× | 4.093 | 7.75× | ok |
| Adobe-C++/simple_types_constant_folding | 0.262 | 3.117 | 11.90× | 2.541 | 9.70× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.232 | 2.339 | 10.08× | 1.810 | 7.80× | ok |
| Adobe-C++/stepanov_abstraction | 0.113 | 1.100 | 9.73× | 0.455 | 4.03× | ok |
| Adobe-C++/stepanov_vector | 0.145 | 1.193 | 8.23× | 0.637 | 4.39× | ok |
| Bullet | 6.276 | 37.418 | 5.96× | 25.440 | 4.05× | ok |
| CLAMR | 4.185 | 22.127 | 5.29× | 17.926 | 4.28× | ok |
| CoyoteBench/almabench | 0.030 | 0.171 | 5.70× | 0.108 | 3.60× | ok |
| CoyoteBench/fftbench | 0.131 | 0.406 | 3.10× | 0.441 | 3.37× | ok |
| CoyoteBench/huffbench | 0.037 | 0.200 | 5.41× | 0.129 | 3.49× | ok |
| CoyoteBench/lpbench | 0.034 | 0.157 | 4.62× | 0.202 | 5.94× | ok |
| DOE/HACCKernels | 0.114 | 0.365 | 3.20× | 0.365 | 3.20× | ok |
| DOE/HPCCG | 0.698 | 2.481 | 3.55× | 2.640 | 3.78× | ok |
| DOE/PENNANT | 1.756 | 5.875 | 3.35× | 5.593 | 3.19× | ok |
| DOE/miniFE | 0.824 | 3.863 | 4.69× | 3.018 | 3.66× | ok |
| Misc-C++-EH/spirit | 0.624 | 3.900 | 6.25× | 3.446 | 5.52× | ok |
| Misc-C++-Large/ray | 0.103 | 0.442 | 4.29× | 0.394 | 3.83× | ok |
| Misc-C++-Large/sphereflake | 0.104 | 0.695 | 6.68× | 0.382 | 3.67× | ok |
| Misc-C++/bigfib | 0.143 | 0.558 | 3.90× | 0.559 | 3.91× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.174 | 4.24× | 0.182 | 4.44× | ok |
| Misc-C++/stepanov_container | 0.203 | 0.918 | 4.52× | 0.796 | 3.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.212 | 5.30× | 0.216 | 5.40× | ok |
| PAQ8p | 0.326 | 3.568 | 10.94× | 1.514 | 4.64× | ok |
| Prolangs-C++/life | 0.010 | 0.094 | 9.40× | 0.067 | 6.70× | ok |
| Prolangs-C++/ocean | 0.019 | 0.207 | 10.89× | 0.128 | 6.74× | ok |
| Prolangs-C++/primes | 0.007 | 0.033 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.073 | 0.182 | 2.49× | 0.223 | 3.05× | ok |
| Shootout-C++/ackermann | 0.071 | 0.196 | 2.76× | 0.209 | 2.94× | ok |
| Shootout-C++/ary3 | 0.084 | 0.236 | 2.81× | 0.294 | 3.50× | ok |
| Shootout-C++/fibo | 0.069 | 0.187 | 2.71× | 0.198 | 2.87× | ok |
| Shootout-C++/hash | 0.111 | 0.351 | 3.16× | 0.371 | 3.34× | ok |
| Shootout-C++/hash2 | 0.134 | 0.460 | 3.43× | 0.450 | 3.36× | ok |
| Shootout-C++/heapsort | 0.099 | 0.206 | 2.08× | 0.261 | 2.64× | ok |
| Shootout-C++/lists | 0.078 | 0.218 | 2.79× | 0.256 | 3.28× | ok |
| Shootout-C++/lists1 | 0.112 | 0.284 | 2.54× | 0.282 | 2.52× | ok |
| Shootout-C++/matrix | 0.075 | 0.205 | 2.73× | 0.274 | 3.65× | ok |
| Shootout-C++/methcall | 0.070 | 0.176 | 2.51× | 0.211 | 3.01× | ok |
| Shootout-C++/moments | 0.101 | 0.297 | 2.94× | 0.305 | 3.02× | ok |
| Shootout-C++/random | 0.084 | 0.216 | 2.57× | 0.256 | 3.05× | ok |
| Shootout-C++/sieve | 0.099 | 0.244 | 2.46× | 0.306 | 3.09× | ok |
| SmallPT | 0.038 | 0.284 | 7.47× | 0.166 | 4.37× | ok |
| Stanford/Bubblesort | 0.012 | 0.054 | 4.50× | 0.050 | 4.17× | ok |
| Stanford/FloatMM | 0.013 | 0.058 | 4.46× | 0.070 | 5.38× | ok |
| Stanford/Puzzle | 0.022 | 0.120 | 5.45× | 0.115 | 5.23× | ok |
| Stanford/Treesort | 0.014 | 0.083 | 5.93× | 0.054 | 3.86× | ok |
| bg/binarytrees/2 | 0.071 | 0.408 | 5.75× | 0.242 | 3.41× | ok |
| bg/fannkuchredux/3 | 0.039 | 0.122 | 3.13× | 0.117 | 3.00× | ok |
| bg/fasta/1 | 0.056 | 0.162 | 2.89× | 0.165 | 2.95× | ok |
| bg/fasta/2 | 0.059 | 0.154 | 2.61× | 0.189 | 3.20× | ok |
| bg/fasta/3 | 0.098 | 0.226 | 2.31× | 0.255 | 2.60× | ok |
| bg/fasta/4 | 0.077 | 0.195 | 2.53× | 0.211 | 2.74× | ok |
| bg/fasta/6 | 0.150 | 0.399 | 2.66× | 0.509 | 3.39× | ok |
| bg/mandelbrot/0 | 0.178 | 0.597 | 3.35× | 0.628 | 3.53× | ok |
| bg/mandelbrot/2 | 0.095 | 0.264 | 2.78× | 0.366 | 3.85× | ok |
| bg/mandelbrot/3 | 0.099 | 0.219 | 2.21× | 0.283 | 2.86× | ok |
| bg/mandelbrot/5 | 0.050 | 0.143 | 2.86× | 0.152 | 3.04× | ok |
| bg/mandelbrot/7 | 0.053 | 0.184 | 3.47× | 0.174 | 3.28× | ok |
| bg/mandelbrot/9 | 0.053 | 0.172 | 3.25× | 0.166 | 3.13× | ok |
| bg/nbody/1 | 0.036 | 0.169 | 4.69× | 0.167 | 4.64× | ok |
| bg/nbody/2 | 0.034 | 0.123 | 3.62× | 0.122 | 3.59× | ok |
| bg/nbody/3 | 0.032 | 0.117 | 3.66× | 0.104 | 3.25× | ok |
| bg/nbody/6 | 0.037 | 0.161 | 4.35× | 0.166 | 4.49× | ok |
| bg/pidigits/4 | 0.125 | 0.330 | 2.64× | 0.414 | 3.31× | ok |
| bg/pidigits/5 | 0.092 | 0.197 | 2.14× | 0.240 | 2.61× | ok |
| bg/revcomp/1 | 0.082 | 0.282 | 3.44× | 0.305 | 3.72× | ok |
| bg/revcomp/5 | 0.089 | 0.239 | 2.69× | 0.241 | 2.71× | ok |
| bg/spectralnorm/1 | 0.109 | 0.333 | 3.06× | 0.428 | 3.93× | ok |
| box2d | 1.718 | 6.828 | 3.97× | 5.956 | 3.47× | ok |
| fmt | 0.961 | 5.462 | 5.68× | 3.730 | 3.88× | ok |
| hexxagon | 0.306 | 1.055 | 3.45× | 1.136 | 3.71× | ok |
| lambda | 0.124 | 1.147 | 9.25× | 0.559 | 4.51× | ok |
| minisat | 0.151 | 1.003 | 6.64× | 0.637 | 4.22× | ok |
| nlohmann-json | 0.820 | 3.588 | 4.38× | 3.018 | 3.68× | ok |
| pugixml | 0.782 | 5.334 | 6.82× | 3.789 | 4.85× | ok |
| pugixml-tests | 4.992 | 34.450 | 6.90× | 23.988 | 4.81× | ok |
| rapidjson | 0.226 | 1.227 | 5.43× | 0.726 | 3.21× | ok |
| re2 | 2.977 | 18.589 | 6.24× | 9.878 | 3.32× | ok |
| re2-test-re2 | 5.945 | 26.133 | 4.40× | 22.322 | 3.75× | ok |
| re2-test-search | 5.740 | 23.728 | 4.13× | 20.780 | 3.62× | ok |
| tramp3d-v4 | 2.519 | 23.429 | 9.30× | 13.878 | 5.51× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.057 | 0.133 | 2.33× | 0.152 | 2.67× | ok |
| Adobe-C++/loop_unroll | 0.034 | 0.097 | 2.85× | 0.106 | 3.12× | ok |
| Adobe-C++/simple_types_constant_folding | 0.036 | 0.098 | 2.72× | 0.106 | 2.94× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.039 | 0.091 | 2.33× | 0.103 | 2.64× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.074 | 2.31× | 0.084 | 2.62× | ok |
| Adobe-C++/stepanov_vector | 0.055 | 0.121 | 2.20× | 0.190 | 3.45× | ok |
| Bullet | 3.814 | 11.033 | 2.89× | 12.660 | 3.32× | ok |
| CLAMR | 1.942 | 5.240 | 2.70× | 5.876 | 3.03× | ok |
| CoyoteBench/almabench | 0.026 | 0.061 | 2.35× | 0.072 | 2.77× | ok |
| CoyoteBench/fftbench | 0.097 | 0.221 | 2.28× | 0.313 | 3.23× | ok |
| CoyoteBench/huffbench | 0.026 | 0.056 | 2.15× | 0.071 | 2.73× | ok |
| CoyoteBench/lpbench | 0.025 | 0.061 | 2.44× | 0.065 | 2.60× | ok |
| DOE/HACCKernels | 0.101 | 0.257 | 2.54× | 0.283 | 2.80× | ok |
| DOE/HPCCG | 0.676 | 1.237 | 1.83× | 2.064 | 3.05× | ok |
| DOE/PENNANT | 1.369 | 3.123 | 2.28× | 4.251 | 3.11× | ok |
| DOE/miniFE | 0.521 | 1.221 | 2.34× | 1.575 | 3.02× | ok |
| Misc-C++-EH/spirit | 0.328 | 0.984 | 3.00× | 1.303 | 3.97× | ok |
| Misc-C++-Large/ray | 0.093 | 0.207 | 2.23× | 0.304 | 3.27× | ok |
| Misc-C++-Large/sphereflake | 0.098 | 0.177 | 1.81× | 0.243 | 2.48× | ok |
| Misc-C++/bigfib | 0.108 | 0.259 | 2.40× | 0.369 | 3.42× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.065 | 2.17× | 0.087 | 2.90× | ok |
| Misc-C++/stepanov_container | 0.144 | 0.336 | 2.33× | 0.374 | 2.60× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.057 | 1.97× | 0.074 | 2.55× | ok |
| PAQ8p | 0.040 | 0.106 | 2.65× | 0.117 | 2.92× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.022 | — | 0.028 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.014 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.155 | 2.25× | 0.196 | 2.84× | ok |
| Shootout-C++/ackermann | 0.065 | 0.160 | 2.46× | 0.193 | 2.97× | ok |
| Shootout-C++/ary3 | 0.079 | 0.173 | 2.19× | 0.220 | 2.78× | ok |
| Shootout-C++/fibo | 0.066 | 0.149 | 2.26× | 0.193 | 2.92× | ok |
| Shootout-C++/hash | 0.088 | 0.196 | 2.23× | 0.250 | 2.84× | ok |
| Shootout-C++/hash2 | 0.106 | 0.225 | 2.12× | 0.306 | 2.89× | ok |
| Shootout-C++/heapsort | 0.088 | 0.169 | 1.92× | 0.283 | 3.22× | ok |
| Shootout-C++/lists | 0.069 | 0.170 | 2.46× | 0.202 | 2.93× | ok |
| Shootout-C++/lists1 | 0.099 | 0.181 | 1.83× | 0.215 | 2.17× | ok |
| Shootout-C++/matrix | 0.067 | 0.158 | 2.36× | 0.197 | 2.94× | ok |
| Shootout-C++/methcall | 0.065 | 0.144 | 2.22× | 0.189 | 2.91× | ok |
| Shootout-C++/moments | 0.085 | 0.187 | 2.20× | 0.224 | 2.64× | ok |
| Shootout-C++/random | 0.082 | 0.169 | 2.06× | 0.234 | 2.85× | ok |
| Shootout-C++/sieve | 0.078 | 0.206 | 2.64× | 0.253 | 3.24× | ok |
| SmallPT | 0.025 | 0.054 | 2.16× | 0.072 | 2.88× | ok |
| Stanford/Bubblesort | 0.009 | 0.023 | — | 0.031 | — | ok |
| Stanford/FloatMM | 0.009 | 0.022 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.009 | 0.024 | — | 0.032 | — | ok |
| Stanford/Treesort | 0.009 | 0.022 | — | 0.034 | — | ok |
| bg/binarytrees/2 | 0.069 | 0.151 | 2.19× | 0.200 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.063 | 1.91× | 0.082 | 2.48× | ok |
| bg/fasta/1 | 0.047 | 0.100 | 2.13× | 0.115 | 2.45× | ok |
| bg/fasta/2 | 0.047 | 0.101 | 2.15× | 0.124 | 2.64× | ok |
| bg/fasta/3 | 0.080 | 0.174 | 2.17× | 0.208 | 2.60× | ok |
| bg/fasta/4 | 0.071 | 0.145 | 2.04× | 0.169 | 2.38× | ok |
| bg/fasta/6 | 0.119 | 0.303 | 2.55× | 0.388 | 3.26× | ok |
| bg/mandelbrot/0 | 0.136 | 0.305 | 2.24× | 0.424 | 3.12× | ok |
| bg/mandelbrot/2 | 0.085 | 0.215 | 2.53× | 0.257 | 3.02× | ok |
| bg/mandelbrot/3 | 0.093 | 0.204 | 2.19× | 0.271 | 2.91× | ok |
| bg/mandelbrot/5 | 0.043 | 0.084 | 1.95× | 0.112 | 2.60× | ok |
| bg/mandelbrot/7 | 0.043 | 0.102 | 2.37× | 0.116 | 2.70× | ok |
| bg/mandelbrot/9 | 0.041 | 0.078 | 1.90× | 0.103 | 2.51× | ok |
| bg/nbody/1 | 0.025 | 0.058 | 2.32× | 0.075 | 3.00× | ok |
| bg/nbody/2 | 0.026 | 0.054 | 2.08× | 0.072 | 2.77× | ok |
| bg/nbody/3 | 0.026 | 0.054 | 2.08× | 0.071 | 2.73× | ok |
| bg/nbody/6 | 0.027 | 0.059 | 2.19× | 0.077 | 2.85× | ok |
| bg/pidigits/4 | 0.116 | 0.263 | 2.27× | 0.397 | 3.42× | ok |
| bg/pidigits/5 | 0.071 | 0.160 | 2.25× | 0.205 | 2.89× | ok |
| bg/revcomp/1 | 0.087 | 0.169 | 1.94× | 0.208 | 2.39× | ok |
| bg/revcomp/5 | 0.077 | 0.156 | 2.03× | 0.244 | 3.17× | ok |
| bg/spectralnorm/1 | 0.114 | 0.241 | 2.11× | 0.334 | 2.93× | ok |
| box2d | 1.348 | 2.916 | 2.16× | 4.162 | 3.09× | ok |
| fmt | 0.420 | 0.976 | 2.32× | 1.498 | 3.57× | ok |
| hexxagon | 0.258 | 0.488 | 1.89× | 0.806 | 3.12× | ok |
| lambda | 0.040 | 0.127 | 3.17× | 0.168 | 4.20× | ok |
| minisat | 0.051 | 0.129 | 2.53× | 0.166 | 3.25× | ok |
| nlohmann-json | 0.330 | 0.848 | 2.57× | 1.359 | 4.12× | ok |
| pugixml | 0.217 | 0.483 | 2.23× | 0.702 | 3.24× | ok |
| pugixml-tests | 2.736 | 7.085 | 2.59× | 9.410 | 3.44× | ok |
| rapidjson | 0.100 | 0.238 | 2.38× | 0.298 | 2.98× | ok |
| re2 | 2.844 | 6.085 | 2.14× | 5.561 | 1.96× | ok |
| re2-test-re2 | 4.113 | 9.711 | 2.36× | 12.950 | 3.15× | ok |
| re2-test-search | 4.162 | 9.206 | 2.21× | 12.492 | 3.00× | ok |
| tramp3d-v4 | 0.435 | 2.363 | 5.43× | 1.504 | 3.46× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
