# Public benchmarks: AMD EPYC

Measured compiler: [`3620f5602`](https://github.com/urustc/urustc/commit/3620f5602cc1878f3d8050d00ed368bd560b607a) · [CI run](https://github.com/urustc/urustc/actions/runs/49331661399) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 76 | 2.74× | 76 |
| Compile CPU, `-O0` | 2.99× | 76 | 2.92× | 76 |
| Compile CPU, `-O3` | 4.17× | 79 | 3.66× | 79 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.13× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.23× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.11× | 81 |
| Run CPU, `-O3` | 1.03× | 80 | 1.05× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.895 to 1.128; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.78× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/2 | 0.86× |
| bg/nbody/3 | 0.87× |
| bg/mandelbrot/7 | 0.88× |
| bg/mandelbrot/9 | 0.89× |
| bg/mandelbrot/5 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| DOE/PENNANT | 0.90× |
| bg/mandelbrot/2 | 0.93× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.064 | 0.216 | 3.38× | 0.184 | 2.88× | ok |
| Adobe-C++/loop_unroll | 0.052 | 0.459 | 8.83× | 0.150 | 2.88× | ok |
| Adobe-C++/simple_types_constant_folding | 0.061 | 0.548 | 8.98× | 0.181 | 2.97× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.392 | 8.71× | 0.215 | 4.78× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.150 | 3.95× | 0.112 | 2.95× | ok |
| Adobe-C++/stepanov_vector | 0.068 | 0.237 | 3.49× | 0.179 | 2.63× | ok |
| Bullet | 4.956 | 16.416 | 3.31× | 14.060 | 2.84× | ok |
| CLAMR | 2.402 | 8.261 | 3.44× | 6.536 | 2.72× | ok |
| CoyoteBench/almabench | 0.026 | 0.075 | 2.88× | 0.072 | 2.77× | ok |
| CoyoteBench/fftbench | 0.107 | 0.232 | 2.17× | 0.307 | 2.87× | ok |
| CoyoteBench/huffbench | 0.029 | 0.064 | 2.21× | 0.071 | 2.45× | ok |
| CoyoteBench/lpbench | 0.027 | 0.070 | 2.59× | 0.072 | 2.67× | ok |
| DOE/HACCKernels | 0.104 | 0.237 | 2.28× | 0.285 | 2.74× | ok |
| DOE/HPCCG | 0.657 | 1.558 | 2.37× | 2.040 | 3.11× | ok |
| DOE/PENNANT | 1.407 | 3.409 | 2.42× | 3.725 | 2.65× | ok |
| DOE/miniFE | 0.591 | 1.925 | 3.26× | 1.812 | 3.07× | ok |
| Misc-C++-EH/spirit | 0.412 | 2.127 | 5.16× | 1.764 | 4.28× | ok |
| Misc-C++-Large/ray | 0.113 | 0.235 | 2.08× | 0.301 | 2.66× | ok |
| Misc-C++-Large/sphereflake | 0.083 | 0.227 | 2.73× | 0.241 | 2.90× | ok |
| Misc-C++/bigfib | 0.134 | 0.355 | 2.65× | 0.331 | 2.47× | ok |
| Misc-C++/oopack_v1p8 | 0.039 | 0.089 | 2.28× | 0.079 | 2.03× | ok |
| Misc-C++/stepanov_container | 0.144 | 0.473 | 3.28× | 0.483 | 3.35× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.118 | 4.07× | 0.083 | 2.86× | ok |
| PAQ8p | 0.061 | 0.377 | 6.18× | 0.196 | 3.21× | ok |
| Prolangs-C++/life | 0.003 | 0.028 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.057 | 5.70× | 0.041 | 4.10× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.073 | 0.162 | 2.22× | 0.238 | 3.26× | ok |
| Shootout-C++/ackermann | 0.070 | 0.139 | 1.99× | 0.193 | 2.76× | ok |
| Shootout-C++/ary3 | 0.080 | 0.185 | 2.31× | 0.283 | 3.54× | ok |
| Shootout-C++/fibo | 0.066 | 0.142 | 2.15× | 0.209 | 3.17× | ok |
| Shootout-C++/hash | 0.095 | 0.283 | 2.98× | 0.309 | 3.25× | ok |
| Shootout-C++/hash2 | 0.091 | 0.290 | 3.19× | 0.332 | 3.65× | ok |
| Shootout-C++/heapsort | 0.080 | 0.165 | 2.06× | 0.206 | 2.57× | ok |
| Shootout-C++/lists | 0.074 | 0.190 | 2.57× | 0.218 | 2.95× | ok |
| Shootout-C++/lists1 | 0.079 | 0.192 | 2.43× | 0.214 | 2.71× | ok |
| Shootout-C++/matrix | 0.065 | 0.145 | 2.23× | 0.182 | 2.80× | ok |
| Shootout-C++/methcall | 0.063 | 0.143 | 2.27× | 0.179 | 2.84× | ok |
| Shootout-C++/moments | 0.092 | 0.230 | 2.50× | 0.227 | 2.47× | ok |
| Shootout-C++/random | 0.079 | 0.176 | 2.23× | 0.206 | 2.61× | ok |
| Shootout-C++/sieve | 0.082 | 0.205 | 2.50× | 0.236 | 2.88× | ok |
| SmallPT | 0.025 | 0.079 | 3.16× | 0.079 | 3.16× | ok |
| Stanford/Bubblesort | 0.009 | 0.028 | — | 0.032 | — | ok |
| Stanford/FloatMM | 0.009 | 0.028 | — | 0.031 | — | ok |
| Stanford/Puzzle | 0.010 | 0.036 | 3.60× | 0.035 | 3.50× | ok |
| Stanford/Treesort | 0.009 | 0.030 | — | 0.029 | — | ok |
| bg/binarytrees/2 | 0.062 | 0.134 | 2.16× | 0.188 | 3.03× | ok |
| bg/fannkuchredux/3 | 0.029 | 0.064 | 2.21× | 0.075 | 2.59× | ok |
| bg/fasta/1 | 0.049 | 0.112 | 2.29× | 0.121 | 2.47× | ok |
| bg/fasta/2 | 0.048 | 0.116 | 2.42× | 0.119 | 2.48× | ok |
| bg/fasta/3 | 0.073 | 0.165 | 2.26× | 0.222 | 3.04× | ok |
| bg/fasta/4 | 0.067 | 0.132 | 1.97× | 0.160 | 2.39× | ok |
| bg/fasta/6 | 0.124 | 0.343 | 2.77× | 0.346 | 2.79× | ok |
| bg/mandelbrot/0 | 0.132 | 0.388 | 2.94× | 0.369 | 2.80× | ok |
| bg/mandelbrot/2 | 0.082 | 0.197 | 2.40× | 0.228 | 2.78× | ok |
| bg/mandelbrot/3 | 0.082 | 0.177 | 2.16× | 0.226 | 2.76× | ok |
| bg/mandelbrot/5 | 0.041 | 0.096 | 2.34× | 0.101 | 2.46× | ok |
| bg/mandelbrot/7 | 0.039 | 0.107 | 2.74× | 0.121 | 3.10× | ok |
| bg/mandelbrot/9 | 0.038 | 0.098 | 2.58× | 0.100 | 2.63× | ok |
| bg/nbody/1 | 0.027 | 0.084 | 3.11× | 0.073 | 2.70× | ok |
| bg/nbody/2 | 0.023 | 0.061 | 2.65× | 0.071 | 3.09× | ok |
| bg/nbody/3 | 0.024 | 0.062 | 2.58× | 0.065 | 2.71× | ok |
| bg/nbody/6 | 0.025 | 0.085 | 3.40× | 0.077 | 3.08× | ok |
| bg/pidigits/4 | 0.109 | 0.247 | 2.27× | 0.290 | 2.66× | ok |
| bg/pidigits/5 | 0.070 | 0.150 | 2.14× | 0.203 | 2.90× | ok |
| bg/revcomp/1 | 0.074 | 0.186 | 2.51× | 0.208 | 2.81× | ok |
| bg/revcomp/5 | 0.071 | 0.179 | 2.52× | 0.205 | 2.89× | ok |
| bg/spectralnorm/1 | 0.104 | 0.216 | 2.08× | 0.297 | 2.86× | ok |
| box2d | 1.554 | 3.818 | 2.46× | 4.547 | 2.93× | ok |
| fmt | 0.513 | 2.000 | 3.90× | 1.767 | 3.44× | ok |
| hexxagon | 0.275 | 0.567 | 2.06× | 0.657 | 2.39× | ok |
| lambda | 0.050 | 0.296 | 5.92× | 0.222 | 4.44× | ok |
| minisat | 0.055 | 0.259 | 4.71× | 0.203 | 3.69× | ok |
| nlohmann-json | 0.445 | 1.596 | 3.59× | 1.389 | 3.12× | ok |
| pugixml | 0.256 | 1.192 | 4.66× | 0.893 | 3.49× | ok |
| pugixml-tests | 3.417 | 13.885 | 4.06× | 11.795 | 3.45× | ok |
| rapidjson | 0.115 | 0.428 | 3.72× | 0.335 | 2.91× | ok |
| re2 | 2.837 | 10.079 | 3.55× | 5.652 | 1.99× | ok |
| re2-test-re2 | 4.777 | 13.538 | 2.83× | 13.370 | 2.80× | ok |
| re2-test-search | 4.365 | 12.507 | 2.87× | 11.744 | 2.69× | ok |
| tramp3d-v4 | 0.663 | 6.716 | 10.13× | 2.061 | 3.11× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.097 | 0.735 | 7.58× | 0.429 | 4.42× | ok |
| Adobe-C++/loop_unroll | 0.343 | 4.447 | 12.97× | 3.950 | 11.52× | ok |
| Adobe-C++/simple_types_constant_folding | 0.197 | 2.534 | 12.86× | 2.049 | 10.40× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.158 | 1.932 | 12.23× | 1.521 | 9.63× | ok |
| Adobe-C++/stepanov_abstraction | 0.108 | 0.912 | 8.44× | 0.420 | 3.89× | ok |
| Adobe-C++/stepanov_vector | 0.121 | 1.267 | 10.47× | 0.503 | 4.16× | ok |
| Bullet | 6.677 | 34.032 | 5.10× | 24.642 | 3.69× | ok |
| CLAMR | 3.911 | 20.538 | 5.25× | 16.000 | 4.09× | ok |
| CoyoteBench/almabench | 0.030 | 0.139 | 4.63× | 0.102 | 3.40× | ok |
| CoyoteBench/fftbench | 0.124 | 0.368 | 2.97× | 0.372 | 3.00× | ok |
| CoyoteBench/huffbench | 0.036 | 0.207 | 5.75× | 0.116 | 3.22× | ok |
| CoyoteBench/lpbench | 0.034 | 0.157 | 4.62× | 0.162 | 4.76× | ok |
| DOE/HACCKernels | 0.108 | 0.329 | 3.05× | 0.362 | 3.35× | ok |
| DOE/HPCCG | 0.711 | 2.167 | 3.05× | 2.367 | 3.33× | ok |
| DOE/PENNANT | 1.602 | 5.426 | 3.39× | 4.914 | 3.07× | ok |
| DOE/miniFE | 0.772 | 3.554 | 4.60× | 2.946 | 3.82× | ok |
| Misc-C++-EH/spirit | 0.519 | 3.531 | 6.80× | 2.721 | 5.24× | ok |
| Misc-C++-Large/ray | 0.108 | 0.439 | 4.06× | 0.368 | 3.41× | ok |
| Misc-C++-Large/sphereflake | 0.112 | 0.693 | 6.19× | 0.320 | 2.86× | ok |
| Misc-C++/bigfib | 0.135 | 0.510 | 3.78× | 0.451 | 3.34× | ok |
| Misc-C++/oopack_v1p8 | 0.036 | 0.171 | 4.75× | 0.145 | 4.03× | ok |
| Misc-C++/stepanov_container | 0.207 | 0.790 | 3.82× | 0.731 | 3.53× | ok |
| Misc-C++/stepanov_v1p2 | 0.036 | 0.194 | 5.39× | 0.184 | 5.11× | ok |
| PAQ8p | 0.233 | 3.194 | 13.71× | 1.330 | 5.71× | ok |
| Prolangs-C++/life | 0.008 | 0.087 | — | 0.059 | — | ok |
| Prolangs-C++/ocean | 0.018 | 0.175 | 9.72× | 0.100 | 5.56× | ok |
| Prolangs-C++/primes | 0.007 | 0.032 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.074 | 0.192 | 2.59× | 0.249 | 3.36× | ok |
| Shootout-C++/ackermann | 0.075 | 0.180 | 2.40× | 0.190 | 2.53× | ok |
| Shootout-C++/ary3 | 0.093 | 0.223 | 2.40× | 0.243 | 2.61× | ok |
| Shootout-C++/fibo | 0.075 | 0.172 | 2.29× | 0.225 | 3.00× | ok |
| Shootout-C++/hash | 0.117 | 0.351 | 3.00× | 0.372 | 3.18× | ok |
| Shootout-C++/hash2 | 0.127 | 0.420 | 3.31× | 0.394 | 3.10× | ok |
| Shootout-C++/heapsort | 0.080 | 0.205 | 2.56× | 0.217 | 2.71× | ok |
| Shootout-C++/lists | 0.082 | 0.204 | 2.49× | 0.219 | 2.67× | ok |
| Shootout-C++/lists1 | 0.091 | 0.262 | 2.88× | 0.263 | 2.89× | ok |
| Shootout-C++/matrix | 0.069 | 0.182 | 2.64× | 0.279 | 4.04× | ok |
| Shootout-C++/methcall | 0.064 | 0.171 | 2.67× | 0.191 | 2.98× | ok |
| Shootout-C++/moments | 0.101 | 0.293 | 2.90× | 0.293 | 2.90× | ok |
| Shootout-C++/random | 0.080 | 0.170 | 2.12× | 0.209 | 2.61× | ok |
| Shootout-C++/sieve | 0.088 | 0.224 | 2.55× | 0.248 | 2.82× | ok |
| SmallPT | 0.033 | 0.251 | 7.61× | 0.148 | 4.48× | ok |
| Stanford/Bubblesort | 0.012 | 0.054 | 4.50× | 0.048 | 4.00× | ok |
| Stanford/FloatMM | 0.012 | 0.057 | 4.75× | 0.064 | 5.33× | ok |
| Stanford/Puzzle | 0.019 | 0.112 | 5.89× | 0.102 | 5.37× | ok |
| Stanford/Treesort | 0.013 | 0.074 | 5.69× | 0.047 | 3.62× | ok |
| bg/binarytrees/2 | 0.067 | 0.340 | 5.07× | 0.229 | 3.42× | ok |
| bg/fannkuchredux/3 | 0.033 | 0.106 | 3.21× | 0.102 | 3.09× | ok |
| bg/fasta/1 | 0.056 | 0.147 | 2.62× | 0.153 | 2.73× | ok |
| bg/fasta/2 | 0.052 | 0.143 | 2.75× | 0.173 | 3.33× | ok |
| bg/fasta/3 | 0.079 | 0.198 | 2.51× | 0.241 | 3.05× | ok |
| bg/fasta/4 | 0.071 | 0.170 | 2.39× | 0.182 | 2.56× | ok |
| bg/fasta/6 | 0.138 | 0.427 | 3.09× | 0.432 | 3.13× | ok |
| bg/mandelbrot/0 | 0.164 | 0.548 | 3.34× | 0.528 | 3.22× | ok |
| bg/mandelbrot/2 | 0.086 | 0.242 | 2.81× | 0.239 | 2.78× | ok |
| bg/mandelbrot/3 | 0.099 | 0.222 | 2.24× | 0.233 | 2.35× | ok |
| bg/mandelbrot/5 | 0.044 | 0.130 | 2.95× | 0.127 | 2.89× | ok |
| bg/mandelbrot/7 | 0.047 | 0.164 | 3.49× | 0.154 | 3.28× | ok |
| bg/mandelbrot/9 | 0.046 | 0.158 | 3.43× | 0.135 | 2.93× | ok |
| bg/nbody/1 | 0.034 | 0.130 | 3.82× | 0.130 | 3.82× | ok |
| bg/nbody/2 | 0.028 | 0.109 | 3.89× | 0.103 | 3.68× | ok |
| bg/nbody/3 | 0.028 | 0.105 | 3.75× | 0.095 | 3.39× | ok |
| bg/nbody/6 | 0.033 | 0.137 | 4.15× | 0.149 | 4.52× | ok |
| bg/pidigits/4 | 0.111 | 0.279 | 2.51× | 0.334 | 3.01× | ok |
| bg/pidigits/5 | 0.070 | 0.179 | 2.56× | 0.204 | 2.91× | ok |
| bg/revcomp/1 | 0.085 | 0.209 | 2.46× | 0.278 | 3.27× | ok |
| bg/revcomp/5 | 0.079 | 0.195 | 2.47× | 0.246 | 3.11× | ok |
| bg/spectralnorm/1 | 0.115 | 0.302 | 2.63× | 0.356 | 3.10× | ok |
| box2d | 1.770 | 6.386 | 3.61× | 6.055 | 3.42× | ok |
| fmt | 0.908 | 4.478 | 4.93× | 3.662 | 4.03× | ok |
| hexxagon | 0.284 | 0.972 | 3.42× | 0.989 | 3.48× | ok |
| lambda | 0.108 | 0.993 | 9.19× | 0.559 | 5.18× | ok |
| minisat | 0.126 | 0.847 | 6.72× | 0.619 | 4.91× | ok |
| nlohmann-json | 0.704 | 2.663 | 3.78× | 2.826 | 4.01× | ok |
| pugixml | 0.586 | 5.173 | 8.83× | 3.590 | 6.13× | ok |
| pugixml-tests | 4.758 | 32.847 | 6.90× | 21.964 | 4.62× | ok |
| rapidjson | 0.211 | 1.103 | 5.23× | 0.634 | 3.00× | ok |
| re2 | 2.907 | 16.929 | 5.82× | 8.194 | 2.82× | ok |
| re2-test-re2 | 5.453 | 24.536 | 4.50× | 18.663 | 3.42× | ok |
| re2-test-search | 5.374 | 21.212 | 3.95× | 14.948 | 2.78× | ok |
| tramp3d-v4 | 1.937 | 17.104 | 8.83× | 11.385 | 5.88× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.060 | 0.118 | 1.97× | 0.156 | 2.60× | ok |
| Adobe-C++/loop_unroll | 0.038 | 0.087 | 2.29× | 0.092 | 2.42× | ok |
| Adobe-C++/simple_types_constant_folding | 0.042 | 0.086 | 2.05× | 0.098 | 2.33× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.036 | 0.081 | 2.25× | 0.111 | 3.08× | ok |
| Adobe-C++/stepanov_abstraction | 0.031 | 0.062 | 2.00× | 0.089 | 2.87× | ok |
| Adobe-C++/stepanov_vector | 0.057 | 0.110 | 1.93× | 0.154 | 2.70× | ok |
| Bullet | 4.551 | 10.018 | 2.20× | 11.928 | 2.62× | ok |
| CLAMR | 2.112 | 4.594 | 2.18× | 5.679 | 2.69× | ok |
| CoyoteBench/almabench | 0.025 | 0.063 | 2.52× | 0.066 | 2.64× | ok |
| CoyoteBench/fftbench | 0.106 | 0.208 | 1.96× | 0.463 | 4.37× | ok |
| CoyoteBench/huffbench | 0.028 | 0.057 | 2.04× | 0.068 | 2.43× | ok |
| CoyoteBench/lpbench | 0.026 | 0.059 | 2.27× | 0.065 | 2.50× | ok |
| DOE/HACCKernels | 0.098 | 0.211 | 2.15× | 0.262 | 2.67× | ok |
| DOE/HPCCG | 0.639 | 1.314 | 2.06× | 1.886 | 2.95× | ok |
| DOE/PENNANT | 1.291 | 2.650 | 2.05× | 3.186 | 2.47× | ok |
| DOE/miniFE | 0.548 | 1.267 | 2.31× | 1.545 | 2.82× | ok |
| Misc-C++-EH/spirit | 0.332 | 0.743 | 2.24× | 1.181 | 3.56× | ok |
| Misc-C++-Large/ray | 0.109 | 0.200 | 1.83× | 0.280 | 2.57× | ok |
| Misc-C++-Large/sphereflake | 0.082 | 0.203 | 2.48× | 0.235 | 2.87× | ok |
| Misc-C++/bigfib | 0.118 | 0.255 | 2.16× | 0.280 | 2.37× | ok |
| Misc-C++/oopack_v1p8 | 0.027 | 0.064 | 2.37× | 0.070 | 2.59× | ok |
| Misc-C++/stepanov_container | 0.131 | 0.284 | 2.17× | 0.383 | 2.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.065 | 2.41× | 0.069 | 2.56× | ok |
| PAQ8p | 0.040 | 0.109 | 2.72× | 0.109 | 2.72× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.020 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.022 | — | 0.029 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.016 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.155 | 2.28× | 0.203 | 2.99× | ok |
| Shootout-C++/ackermann | 0.072 | 0.145 | 2.01× | 0.186 | 2.58× | ok |
| Shootout-C++/ary3 | 0.077 | 0.163 | 2.12× | 0.257 | 3.34× | ok |
| Shootout-C++/fibo | 0.067 | 0.143 | 2.13× | 0.196 | 2.93× | ok |
| Shootout-C++/hash | 0.091 | 0.196 | 2.15× | 0.292 | 3.21× | ok |
| Shootout-C++/hash2 | 0.086 | 0.216 | 2.51× | 0.281 | 3.27× | ok |
| Shootout-C++/heapsort | 0.082 | 0.160 | 1.95× | 0.198 | 2.41× | ok |
| Shootout-C++/lists | 0.073 | 0.168 | 2.30× | 0.203 | 2.78× | ok |
| Shootout-C++/lists1 | 0.078 | 0.160 | 2.05× | 0.192 | 2.46× | ok |
| Shootout-C++/matrix | 0.066 | 0.137 | 2.08× | 0.180 | 2.73× | ok |
| Shootout-C++/methcall | 0.061 | 0.141 | 2.31× | 0.179 | 2.93× | ok |
| Shootout-C++/moments | 0.091 | 0.183 | 2.01× | 0.206 | 2.26× | ok |
| Shootout-C++/random | 0.079 | 0.182 | 2.30× | 0.195 | 2.47× | ok |
| Shootout-C++/sieve | 0.076 | 0.166 | 2.18× | 0.218 | 2.87× | ok |
| SmallPT | 0.025 | 0.055 | 2.20× | 0.064 | 2.56× | ok |
| Stanford/Bubblesort | 0.010 | 0.024 | 2.40× | 0.030 | 3.00× | ok |
| Stanford/FloatMM | 0.009 | 0.024 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.010 | 0.026 | 2.60× | 0.032 | 3.20× | ok |
| Stanford/Treesort | 0.009 | 0.024 | — | 0.029 | — | ok |
| bg/binarytrees/2 | 0.063 | 0.128 | 2.03× | 0.182 | 2.89× | ok |
| bg/fannkuchredux/3 | 0.029 | 0.055 | 1.90× | 0.068 | 2.34× | ok |
| bg/fasta/1 | 0.048 | 0.095 | 1.98× | 0.108 | 2.25× | ok |
| bg/fasta/2 | 0.046 | 0.093 | 2.02× | 0.109 | 2.37× | ok |
| bg/fasta/3 | 0.072 | 0.154 | 2.14× | 0.192 | 2.67× | ok |
| bg/fasta/4 | 0.066 | 0.128 | 1.94× | 0.150 | 2.27× | ok |
| bg/fasta/6 | 0.113 | 0.251 | 2.22× | 0.296 | 2.62× | ok |
| bg/mandelbrot/0 | 0.111 | 0.266 | 2.40× | 0.326 | 2.94× | ok |
| bg/mandelbrot/2 | 0.085 | 0.184 | 2.16× | 0.208 | 2.45× | ok |
| bg/mandelbrot/3 | 0.082 | 0.171 | 2.09× | 0.216 | 2.63× | ok |
| bg/mandelbrot/5 | 0.039 | 0.077 | 1.97× | 0.092 | 2.36× | ok |
| bg/mandelbrot/7 | 0.037 | 0.084 | 2.27× | 0.097 | 2.62× | ok |
| bg/mandelbrot/9 | 0.036 | 0.073 | 2.03× | 0.089 | 2.47× | ok |
| bg/nbody/1 | 0.026 | 0.050 | 1.92× | 0.065 | 2.50× | ok |
| bg/nbody/2 | 0.023 | 0.047 | 2.04× | 0.065 | 2.83× | ok |
| bg/nbody/3 | 0.025 | 0.051 | 2.04× | 0.062 | 2.48× | ok |
| bg/nbody/6 | 0.024 | 0.051 | 2.12× | 0.067 | 2.79× | ok |
| bg/pidigits/4 | 0.108 | 0.222 | 2.06× | 0.268 | 2.48× | ok |
| bg/pidigits/5 | 0.069 | 0.145 | 2.10× | 0.212 | 3.07× | ok |
| bg/revcomp/1 | 0.074 | 0.149 | 2.01× | 0.187 | 2.53× | ok |
| bg/revcomp/5 | 0.067 | 0.142 | 2.12× | 0.197 | 2.94× | ok |
| bg/spectralnorm/1 | 0.101 | 0.213 | 2.11× | 0.284 | 2.81× | ok |
| box2d | 1.434 | 2.599 | 1.81× | 3.889 | 2.71× | ok |
| fmt | 0.390 | 0.917 | 2.35× | 1.444 | 3.70× | ok |
| hexxagon | 0.274 | 0.536 | 1.96× | 0.595 | 2.17× | ok |
| lambda | 0.041 | 0.138 | 3.37× | 0.165 | 4.02× | ok |
| minisat | 0.049 | 0.121 | 2.47× | 0.143 | 2.92× | ok |
| nlohmann-json | 0.308 | 0.711 | 2.31× | 1.074 | 3.49× | ok |
| pugixml | 0.214 | 0.495 | 2.31× | 0.659 | 3.08× | ok |
| pugixml-tests | 3.144 | 7.176 | 2.28× | 9.128 | 2.90× | ok |
| rapidjson | 0.099 | 0.220 | 2.22× | 0.256 | 2.59× | ok |
| re2 | 2.856 | 6.380 | 2.23× | 4.842 | 1.70× | ok |
| re2-test-re2 | 4.046 | 8.911 | 2.20× | 11.279 | 2.79× | ok |
| re2-test-search | 3.634 | 8.487 | 2.34× | 11.009 | 3.03× | ok |
| tramp3d-v4 | 0.379 | 2.135 | 5.63× | 1.251 | 3.30× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
