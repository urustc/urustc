# Public benchmarks: Intel (GitHub)

Measured compiler: [`c3803b826`](https://github.com/urustc/urustc/commit/c3803b826e8be30ec5ad3727dcca95cb74699e07) · [CI run](https://github.com/urustc/urustc/actions/runs/50957530582) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 74 | 2.92× | 74 |
| Compile CPU, `-O0` | 3.13× | 74 | 3.12× | 74 |
| Compile CPU, `-O3` | 4.19× | 79 | 3.76× | 79 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.12× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.967 to 1.077; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.063 | 0.253 | 4.02× | 0.182 | 2.89× | ok |
| Adobe-C++/loop_unroll | 0.055 | 0.557 | 10.13× | 0.170 | 3.09× | ok |
| Adobe-C++/simple_types_constant_folding | 0.060 | 0.653 | 10.88× | 0.202 | 3.37× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.047 | 0.470 | 10.00× | 0.230 | 4.89× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.173 | 4.55× | 0.109 | 2.87× | ok |
| Adobe-C++/stepanov_vector | 0.065 | 0.268 | 4.12× | 0.189 | 2.91× | ok |
| Bullet | 4.127 | 16.593 | 4.02× | 16.770 | 4.06× | ok |
| CLAMR | 2.551 | 9.578 | 3.75× | 8.671 | 3.40× | ok |
| CoyoteBench/almabench | 0.030 | 0.073 | 2.43× | 0.071 | 2.37× | ok |
| CoyoteBench/fftbench | 0.097 | 0.244 | 2.52× | 0.338 | 3.48× | ok |
| CoyoteBench/huffbench | 0.025 | 0.060 | 2.40× | 0.080 | 3.20× | ok |
| CoyoteBench/lpbench | 0.029 | 0.074 | 2.55× | 0.085 | 2.93× | ok |
| DOE/HACCKernels | 0.113 | 0.285 | 2.52× | 0.311 | 2.75× | ok |
| DOE/HPCCG | 0.648 | 1.510 | 2.33× | 2.133 | 3.29× | ok |
| DOE/PENNANT | 1.363 | 4.054 | 2.97× | 3.795 | 2.78× | ok |
| DOE/miniFE | 0.573 | 2.054 | 3.58× | 1.832 | 3.20× | ok |
| Misc-C++-EH/spirit | 0.457 | 2.289 | 5.01× | 1.566 | 3.43× | ok |
| Misc-C++-Large/ray | 0.108 | 0.241 | 2.23× | 0.301 | 2.79× | ok |
| Misc-C++-Large/sphereflake | 0.095 | 0.201 | 2.12× | 0.283 | 2.98× | ok |
| Misc-C++/bigfib | 0.124 | 0.359 | 2.90× | 0.394 | 3.18× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.092 | 3.07× | 0.098 | 3.27× | ok |
| Misc-C++/stepanov_container | 0.160 | 0.573 | 3.58× | 0.533 | 3.33× | ok |
| Misc-C++/stepanov_v1p2 | 0.026 | 0.116 | 4.46× | 0.085 | 3.27× | ok |
| PAQ8p | 0.067 | 0.454 | 6.78× | 0.232 | 3.46× | ok |
| Prolangs-C++/life | 0.003 | 0.029 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.059 | — | 0.041 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.023 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.065 | 0.148 | 2.28× | 0.198 | 3.05× | ok |
| Shootout-C++/ackermann | 0.072 | 0.165 | 2.29× | 0.243 | 3.38× | ok |
| Shootout-C++/ary3 | 0.075 | 0.182 | 2.43× | 0.237 | 3.16× | ok |
| Shootout-C++/fibo | 0.073 | 0.162 | 2.22× | 0.234 | 3.21× | ok |
| Shootout-C++/hash | 0.096 | 0.311 | 3.24× | 0.282 | 2.94× | ok |
| Shootout-C++/hash2 | 0.112 | 0.308 | 2.75× | 0.288 | 2.57× | ok |
| Shootout-C++/heapsort | 0.080 | 0.175 | 2.19× | 0.236 | 2.95× | ok |
| Shootout-C++/lists | 0.072 | 0.191 | 2.65× | 0.224 | 3.11× | ok |
| Shootout-C++/lists1 | 0.080 | 0.213 | 2.66× | 0.239 | 2.99× | ok |
| Shootout-C++/matrix | 0.067 | 0.145 | 2.16× | 0.197 | 2.94× | ok |
| Shootout-C++/methcall | 0.063 | 0.154 | 2.44× | 0.191 | 3.03× | ok |
| Shootout-C++/moments | 0.094 | 0.248 | 2.64× | 0.254 | 2.70× | ok |
| Shootout-C++/random | 0.080 | 0.171 | 2.14× | 0.229 | 2.86× | ok |
| Shootout-C++/sieve | 0.083 | 0.222 | 2.67× | 0.248 | 2.99× | ok |
| SmallPT | 0.026 | 0.084 | 3.23× | 0.085 | 3.27× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.037 | — | 0.034 | — | ok |
| Stanford/Treesort | 0.008 | 0.028 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.067 | 0.151 | 2.25× | 0.197 | 2.94× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.068 | 2.27× | 0.085 | 2.83× | ok |
| bg/fasta/1 | 0.050 | 0.135 | 2.70× | 0.136 | 2.72× | ok |
| bg/fasta/2 | 0.053 | 0.127 | 2.40× | 0.131 | 2.47× | ok |
| bg/fasta/3 | 0.078 | 0.174 | 2.23× | 0.217 | 2.78× | ok |
| bg/fasta/4 | 0.068 | 0.144 | 2.12× | 0.172 | 2.53× | ok |
| bg/fasta/6 | 0.127 | 0.411 | 3.24× | 0.434 | 3.42× | ok |
| bg/mandelbrot/0 | 0.162 | 0.404 | 2.49× | 0.504 | 3.11× | ok |
| bg/mandelbrot/2 | 0.081 | 0.231 | 2.85× | 0.271 | 3.35× | ok |
| bg/mandelbrot/3 | 0.090 | 0.195 | 2.17× | 0.263 | 2.92× | ok |
| bg/mandelbrot/5 | 0.043 | 0.111 | 2.58× | 0.123 | 2.86× | ok |
| bg/mandelbrot/7 | 0.045 | 0.118 | 2.62× | 0.123 | 2.73× | ok |
| bg/mandelbrot/9 | 0.043 | 0.105 | 2.44× | 0.118 | 2.74× | ok |
| bg/nbody/1 | 0.029 | 0.099 | 3.41× | 0.097 | 3.34× | ok |
| bg/nbody/2 | 0.025 | 0.062 | 2.48× | 0.075 | 3.00× | ok |
| bg/nbody/3 | 0.026 | 0.062 | 2.38× | 0.074 | 2.85× | ok |
| bg/nbody/6 | 0.027 | 0.108 | 4.00× | 0.088 | 3.26× | ok |
| bg/pidigits/4 | 0.118 | 0.293 | 2.48× | 0.438 | 3.71× | ok |
| bg/pidigits/5 | 0.070 | 0.165 | 2.36× | 0.211 | 3.01× | ok |
| bg/revcomp/1 | 0.094 | 0.240 | 2.55× | 0.262 | 2.79× | ok |
| bg/revcomp/5 | 0.075 | 0.189 | 2.52× | 0.259 | 3.45× | ok |
| bg/spectralnorm/1 | 0.105 | 0.247 | 2.35× | 0.348 | 3.31× | ok |
| box2d | 1.433 | 4.180 | 2.92× | 4.705 | 3.28× | ok |
| fmt | 0.515 | 2.469 | 4.79× | 2.120 | 4.12× | ok |
| hexxagon | 0.255 | 0.616 | 2.42× | 0.848 | 3.33× | ok |
| lambda | 0.048 | 0.276 | 5.75× | 0.211 | 4.40× | ok |
| minisat | 0.059 | 0.288 | 4.88× | 0.209 | 3.54× | ok |
| nlohmann-json | 0.405 | 1.898 | 4.69× | 1.686 | 4.16× | ok |
| pugixml | 0.285 | 1.273 | 4.47× | 0.989 | 3.47× | ok |
| pugixml-tests | 3.530 | 14.866 | 4.21× | 11.360 | 3.22× | ok |
| rapidjson | 0.120 | 0.475 | 3.96× | 0.382 | 3.18× | ok |
| re2 | 2.680 | 10.734 | 4.01× | 6.601 | 2.46× | ok |
| re2-test-re2 | 4.528 | 14.691 | 3.24× | 14.667 | 3.24× | ok |
| re2-test-search | 4.629 | 13.603 | 2.94× | 14.811 | 3.20× | ok |
| tramp3d-v4 | 0.986 | 6.504 | 6.60× | 2.549 | 2.59× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.134 | 0.814 | 6.07× | 0.481 | 3.59× | ok |
| Adobe-C++/loop_unroll | 0.474 | 5.224 | 11.02× | 4.023 | 8.49× | ok |
| Adobe-C++/simple_types_constant_folding | 0.246 | 2.781 | 11.30× | 2.517 | 10.23× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.208 | 2.148 | 10.33× | 1.770 | 8.51× | ok |
| Adobe-C++/stepanov_abstraction | 0.106 | 0.903 | 8.52× | 0.440 | 4.15× | ok |
| Adobe-C++/stepanov_vector | 0.118 | 1.177 | 9.97× | 0.510 | 4.32× | ok |
| Bullet | 6.223 | 38.499 | 6.19× | 25.260 | 4.06× | ok |
| CLAMR | 4.718 | 22.129 | 4.69× | 17.305 | 3.67× | ok |
| CoyoteBench/almabench | 0.035 | 0.167 | 4.77× | 0.110 | 3.14× | ok |
| CoyoteBench/fftbench | 0.130 | 0.399 | 3.07× | 0.489 | 3.76× | ok |
| CoyoteBench/huffbench | 0.041 | 0.197 | 4.80× | 0.125 | 3.05× | ok |
| CoyoteBench/lpbench | 0.039 | 0.190 | 4.87× | 0.206 | 5.28× | ok |
| DOE/HACCKernels | 0.114 | 0.413 | 3.62× | 0.379 | 3.32× | ok |
| DOE/HPCCG | 0.702 | 2.438 | 3.47× | 2.177 | 3.10× | ok |
| DOE/PENNANT | 1.781 | 5.704 | 3.20× | 5.354 | 3.01× | ok |
| DOE/miniFE | 0.831 | 3.942 | 4.74× | 3.012 | 3.62× | ok |
| Misc-C++-EH/spirit | 0.703 | 3.775 | 5.37× | 2.892 | 4.11× | ok |
| Misc-C++-Large/ray | 0.107 | 0.471 | 4.40× | 0.360 | 3.36× | ok |
| Misc-C++-Large/sphereflake | 0.118 | 0.761 | 6.45× | 0.370 | 3.14× | ok |
| Misc-C++/bigfib | 0.155 | 0.542 | 3.50× | 0.553 | 3.57× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.186 | 4.65× | 0.175 | 4.38× | ok |
| Misc-C++/stepanov_container | 0.224 | 0.902 | 4.03× | 0.950 | 4.24× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.209 | 5.36× | 0.199 | 5.10× | ok |
| PAQ8p | 0.350 | 3.931 | 11.23× | 1.739 | 4.97× | ok |
| Prolangs-C++/life | 0.009 | 0.094 | — | 0.061 | — | ok |
| Prolangs-C++/ocean | 0.021 | 0.188 | 8.95× | 0.107 | 5.10× | ok |
| Prolangs-C++/primes | 0.008 | 0.036 | — | 0.038 | — | ok |
| Shootout-C++-EH/except | 0.067 | 0.175 | 2.61× | 0.209 | 3.12× | ok |
| Shootout-C++/ackermann | 0.079 | 0.206 | 2.61× | 0.254 | 3.22× | ok |
| Shootout-C++/ary3 | 0.080 | 0.220 | 2.75× | 0.293 | 3.66× | ok |
| Shootout-C++/fibo | 0.076 | 0.205 | 2.70× | 0.237 | 3.12× | ok |
| Shootout-C++/hash | 0.110 | 0.347 | 3.15× | 0.373 | 3.39× | ok |
| Shootout-C++/hash2 | 0.128 | 0.446 | 3.48× | 0.416 | 3.25× | ok |
| Shootout-C++/heapsort | 0.086 | 0.212 | 2.47× | 0.249 | 2.90× | ok |
| Shootout-C++/lists | 0.090 | 0.220 | 2.44× | 0.255 | 2.83× | ok |
| Shootout-C++/lists1 | 0.090 | 0.254 | 2.82× | 0.278 | 3.09× | ok |
| Shootout-C++/matrix | 0.075 | 0.195 | 2.60× | 0.288 | 3.84× | ok |
| Shootout-C++/methcall | 0.069 | 0.175 | 2.54× | 0.231 | 3.35× | ok |
| Shootout-C++/moments | 0.106 | 0.299 | 2.82× | 0.315 | 2.97× | ok |
| Shootout-C++/random | 0.083 | 0.193 | 2.33× | 0.240 | 2.89× | ok |
| Shootout-C++/sieve | 0.090 | 0.246 | 2.73× | 0.279 | 3.10× | ok |
| SmallPT | 0.039 | 0.276 | 7.08× | 0.164 | 4.21× | ok |
| Stanford/Bubblesort | 0.010 | 0.050 | 5.00× | 0.046 | 4.60× | ok |
| Stanford/FloatMM | 0.012 | 0.058 | 4.83× | 0.065 | 5.42× | ok |
| Stanford/Puzzle | 0.022 | 0.130 | 5.91× | 0.115 | 5.23× | ok |
| Stanford/Treesort | 0.013 | 0.084 | 6.46× | 0.053 | 4.08× | ok |
| bg/binarytrees/2 | 0.083 | 0.402 | 4.84× | 0.212 | 2.55× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.114 | 3.17× | 0.110 | 3.06× | ok |
| bg/fasta/1 | 0.056 | 0.155 | 2.77× | 0.164 | 2.93× | ok |
| bg/fasta/2 | 0.060 | 0.157 | 2.62× | 0.175 | 2.92× | ok |
| bg/fasta/3 | 0.080 | 0.225 | 2.81× | 0.253 | 3.16× | ok |
| bg/fasta/4 | 0.073 | 0.175 | 2.40× | 0.233 | 3.19× | ok |
| bg/fasta/6 | 0.153 | 0.461 | 3.01× | 0.523 | 3.42× | ok |
| bg/mandelbrot/0 | 0.177 | 0.568 | 3.21× | 0.661 | 3.73× | ok |
| bg/mandelbrot/2 | 0.096 | 0.246 | 2.56× | 0.295 | 3.07× | ok |
| bg/mandelbrot/3 | 0.093 | 0.219 | 2.35× | 0.275 | 2.96× | ok |
| bg/mandelbrot/5 | 0.049 | 0.142 | 2.90× | 0.150 | 3.06× | ok |
| bg/mandelbrot/7 | 0.050 | 0.195 | 3.90× | 0.153 | 3.06× | ok |
| bg/mandelbrot/9 | 0.052 | 0.168 | 3.23× | 0.161 | 3.10× | ok |
| bg/nbody/1 | 0.038 | 0.161 | 4.24× | 0.175 | 4.61× | ok |
| bg/nbody/2 | 0.033 | 0.128 | 3.88× | 0.121 | 3.67× | ok |
| bg/nbody/3 | 0.032 | 0.123 | 3.84× | 0.105 | 3.28× | ok |
| bg/nbody/6 | 0.038 | 0.169 | 4.45× | 0.191 | 5.03× | ok |
| bg/pidigits/4 | 0.122 | 0.334 | 2.74× | 0.468 | 3.84× | ok |
| bg/pidigits/5 | 0.081 | 0.196 | 2.42× | 0.231 | 2.85× | ok |
| bg/revcomp/1 | 0.086 | 0.277 | 3.22× | 0.316 | 3.67× | ok |
| bg/revcomp/5 | 0.085 | 0.226 | 2.66× | 0.294 | 3.46× | ok |
| bg/spectralnorm/1 | 0.114 | 0.351 | 3.08× | 0.414 | 3.63× | ok |
| box2d | 1.708 | 6.793 | 3.98× | 5.807 | 3.40× | ok |
| fmt | 0.948 | 4.865 | 5.13× | 3.680 | 3.88× | ok |
| hexxagon | 0.303 | 0.992 | 3.27× | 1.111 | 3.67× | ok |
| lambda | 0.124 | 1.129 | 9.10× | 0.573 | 4.62× | ok |
| minisat | 0.149 | 0.993 | 6.66× | 0.668 | 4.48× | ok |
| nlohmann-json | 0.807 | 3.477 | 4.31× | 2.988 | 3.70× | ok |
| pugixml | 0.805 | 5.517 | 6.85× | 3.712 | 4.61× | ok |
| pugixml-tests | 5.171 | 34.501 | 6.67× | 24.440 | 4.73× | ok |
| rapidjson | 0.234 | 1.153 | 4.93× | 0.725 | 3.10× | ok |
| re2 | 2.990 | 18.214 | 6.09× | 9.891 | 3.31× | ok |
| re2-test-re2 | 5.927 | 25.846 | 4.36× | 21.490 | 3.63× | ok |
| re2-test-search | 5.802 | 23.631 | 4.07× | 20.826 | 3.59× | ok |
| tramp3d-v4 | 2.457 | 20.599 | 8.38× | 14.019 | 5.71× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.059 | 0.135 | 2.29× | 0.183 | 3.10× | ok |
| Adobe-C++/loop_unroll | 0.037 | 0.101 | 2.73× | 0.101 | 2.73× | ok |
| Adobe-C++/simple_types_constant_folding | 0.042 | 0.101 | 2.40× | 0.105 | 2.50× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.091 | 2.68× | 0.118 | 3.47× | ok |
| Adobe-C++/stepanov_abstraction | 0.031 | 0.069 | 2.23× | 0.086 | 2.77× | ok |
| Adobe-C++/stepanov_vector | 0.055 | 0.120 | 2.18× | 0.155 | 2.82× | ok |
| Bullet | 3.829 | 11.118 | 2.90× | 13.985 | 3.65× | ok |
| CLAMR | 2.130 | 5.258 | 2.47× | 7.049 | 3.31× | ok |
| CoyoteBench/almabench | 0.030 | 0.060 | 2.00× | 0.068 | 2.27× | ok |
| CoyoteBench/fftbench | 0.099 | 0.217 | 2.19× | 0.330 | 3.33× | ok |
| CoyoteBench/huffbench | 0.026 | 0.051 | 1.96× | 0.077 | 2.96× | ok |
| CoyoteBench/lpbench | 0.029 | 0.061 | 2.10× | 0.081 | 2.79× | ok |
| DOE/HACCKernels | 0.111 | 0.254 | 2.29× | 0.292 | 2.63× | ok |
| DOE/HPCCG | 0.655 | 1.315 | 2.01× | 2.030 | 3.10× | ok |
| DOE/PENNANT | 1.327 | 2.700 | 2.03× | 3.336 | 2.51× | ok |
| DOE/miniFE | 0.525 | 1.226 | 2.34× | 1.576 | 3.00× | ok |
| Misc-C++-EH/spirit | 0.322 | 0.799 | 2.48× | 1.013 | 3.15× | ok |
| Misc-C++-Large/ray | 0.103 | 0.197 | 1.91× | 0.276 | 2.68× | ok |
| Misc-C++-Large/sphereflake | 0.093 | 0.177 | 1.90× | 0.235 | 2.53× | ok |
| Misc-C++/bigfib | 0.113 | 0.237 | 2.10× | 0.363 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.064 | 2.13× | 0.087 | 2.90× | ok |
| Misc-C++/stepanov_container | 0.143 | 0.326 | 2.28× | 0.437 | 3.06× | ok |
| Misc-C++/stepanov_v1p2 | 0.025 | 0.063 | 2.52× | 0.072 | 2.88× | ok |
| PAQ8p | 0.043 | 0.119 | 2.77× | 0.129 | 3.00× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.020 | — | 0.029 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.015 | — | 0.026 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.144 | 2.25× | 0.187 | 2.92× | ok |
| Shootout-C++/ackermann | 0.071 | 0.167 | 2.35× | 0.232 | 3.27× | ok |
| Shootout-C++/ary3 | 0.072 | 0.164 | 2.28× | 0.209 | 2.90× | ok |
| Shootout-C++/fibo | 0.074 | 0.166 | 2.24× | 0.222 | 3.00× | ok |
| Shootout-C++/hash | 0.091 | 0.237 | 2.60× | 0.251 | 2.76× | ok |
| Shootout-C++/hash2 | 0.105 | 0.228 | 2.17× | 0.255 | 2.43× | ok |
| Shootout-C++/heapsort | 0.082 | 0.176 | 2.15× | 0.224 | 2.73× | ok |
| Shootout-C++/lists | 0.069 | 0.158 | 2.29× | 0.206 | 2.99× | ok |
| Shootout-C++/lists1 | 0.077 | 0.175 | 2.27× | 0.216 | 2.81× | ok |
| Shootout-C++/matrix | 0.067 | 0.143 | 2.13× | 0.187 | 2.79× | ok |
| Shootout-C++/methcall | 0.063 | 0.151 | 2.40× | 0.183 | 2.90× | ok |
| Shootout-C++/moments | 0.089 | 0.195 | 2.19× | 0.228 | 2.56× | ok |
| Shootout-C++/random | 0.080 | 0.170 | 2.12× | 0.221 | 2.76× | ok |
| Shootout-C++/sieve | 0.079 | 0.207 | 2.62× | 0.228 | 2.89× | ok |
| SmallPT | 0.025 | 0.054 | 2.16× | 0.077 | 3.08× | ok |
| Stanford/Bubblesort | 0.008 | 0.021 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.020 | — | 0.028 | — | ok |
| Stanford/Puzzle | 0.009 | 0.025 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.009 | 0.022 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.148 | 2.28× | 0.189 | 2.91× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.058 | 1.93× | 0.081 | 2.70× | ok |
| bg/fasta/1 | 0.048 | 0.104 | 2.17× | 0.126 | 2.62× | ok |
| bg/fasta/2 | 0.051 | 0.103 | 2.02× | 0.121 | 2.37× | ok |
| bg/fasta/3 | 0.077 | 0.164 | 2.13× | 0.209 | 2.71× | ok |
| bg/fasta/4 | 0.068 | 0.138 | 2.03× | 0.207 | 3.04× | ok |
| bg/fasta/6 | 0.119 | 0.272 | 2.29× | 0.379 | 3.18× | ok |
| bg/mandelbrot/0 | 0.123 | 0.275 | 2.24× | 0.385 | 3.13× | ok |
| bg/mandelbrot/2 | 0.078 | 0.184 | 2.36× | 0.297 | 3.81× | ok |
| bg/mandelbrot/3 | 0.089 | 0.190 | 2.13× | 0.251 | 2.82× | ok |
| bg/mandelbrot/5 | 0.042 | 0.095 | 2.26× | 0.108 | 2.57× | ok |
| bg/mandelbrot/7 | 0.042 | 0.099 | 2.36× | 0.108 | 2.57× | ok |
| bg/mandelbrot/9 | 0.041 | 0.076 | 1.85× | 0.105 | 2.56× | ok |
| bg/nbody/1 | 0.028 | 0.058 | 2.07× | 0.083 | 2.96× | ok |
| bg/nbody/2 | 0.026 | 0.056 | 2.15× | 0.071 | 2.73× | ok |
| bg/nbody/3 | 0.026 | 0.051 | 1.96× | 0.070 | 2.69× | ok |
| bg/nbody/6 | 0.027 | 0.061 | 2.26× | 0.075 | 2.78× | ok |
| bg/pidigits/4 | 0.114 | 0.269 | 2.36× | 0.368 | 3.23× | ok |
| bg/pidigits/5 | 0.068 | 0.161 | 2.37× | 0.199 | 2.93× | ok |
| bg/revcomp/1 | 0.083 | 0.191 | 2.30× | 0.226 | 2.72× | ok |
| bg/revcomp/5 | 0.072 | 0.156 | 2.17× | 0.229 | 3.18× | ok |
| bg/spectralnorm/1 | 0.102 | 0.236 | 2.31× | 0.325 | 3.19× | ok |
| box2d | 1.324 | 2.863 | 2.16× | 4.094 | 3.09× | ok |
| fmt | 0.411 | 1.017 | 2.47× | 1.645 | 4.00× | ok |
| hexxagon | 0.244 | 0.561 | 2.30× | 0.790 | 3.24× | ok |
| lambda | 0.039 | 0.106 | 2.72× | 0.146 | 3.74× | ok |
| minisat | 0.049 | 0.128 | 2.61× | 0.151 | 3.08× | ok |
| nlohmann-json | 0.326 | 0.835 | 2.56× | 1.317 | 4.04× | ok |
| pugixml | 0.206 | 0.471 | 2.29× | 0.676 | 3.28× | ok |
| pugixml-tests | 2.980 | 7.160 | 2.40× | 9.478 | 3.18× | ok |
| rapidjson | 0.094 | 0.243 | 2.59× | 0.298 | 3.17× | ok |
| re2 | 2.896 | 6.514 | 2.25× | 5.573 | 1.92× | ok |
| re2-test-re2 | 4.055 | 9.395 | 2.32× | 12.624 | 3.11× | ok |
| re2-test-search | 4.179 | 9.228 | 2.21× | 12.842 | 3.07× | ok |
| tramp3d-v4 | 0.627 | 2.314 | 3.69× | 1.467 | 2.34× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
