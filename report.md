# Public benchmarks: AMD EPYC

Measured compiler: [`292905280`](https://github.com/urustc/urustc/commit/2929052809dd249474aef091b7b8956edd5c3ac0) · [CI run](https://github.com/urustc/urustc/actions/runs/53255742887) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 77 | 2.71× | 77 |
| Compile CPU, `-O0` | 3.08× | 79 | 2.96× | 79 |
| Compile CPU, `-O3` | 4.15× | 80 | 3.65× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.10× | 81 |
| Compile peak RSS, `-O3` | 1.65× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.10× | 81 |
| Run CPU, `-O3` | 1.05× | 80 | 1.06× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.896 to 1.040; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| bg/nbody/2 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.071 | 0.242 | 3.41× | 0.214 | 3.01× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.512 | 10.04× | 0.168 | 3.29× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.599 | 10.33× | 0.201 | 3.47× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.050 | 0.446 | 8.92× | 0.231 | 4.62× | ok |
| Adobe-C++/stepanov_abstraction | 0.044 | 0.166 | 3.77× | 0.118 | 2.68× | ok |
| Adobe-C++/stepanov_vector | 0.071 | 0.273 | 3.85× | 0.204 | 2.87× | ok |
| Bullet | 5.266 | 18.418 | 3.50× | 16.250 | 3.09× | ok |
| CLAMR | 2.435 | 9.144 | 3.76× | 8.324 | 3.42× | ok |
| CoyoteBench/almabench | 0.032 | 0.086 | 2.69× | 0.097 | 3.03× | ok |
| CoyoteBench/fftbench | 0.111 | 0.280 | 2.52× | 0.316 | 2.85× | ok |
| CoyoteBench/huffbench | 0.034 | 0.077 | 2.26× | 0.081 | 2.38× | ok |
| CoyoteBench/lpbench | 0.030 | 0.083 | 2.77× | 0.080 | 2.67× | ok |
| DOE/HACCKernels | 0.110 | 0.286 | 2.60× | 0.323 | 2.94× | ok |
| DOE/HPCCG | 0.697 | 1.657 | 2.38× | 2.248 | 3.23× | ok |
| DOE/PENNANT | 1.324 | 4.207 | 3.18× | 3.995 | 3.02× | ok |
| DOE/miniFE | 0.649 | 2.014 | 3.10× | 2.013 | 3.10× | ok |
| Misc-C++-EH/spirit | 0.406 | 2.395 | 5.90× | 1.948 | 4.80× | ok |
| Misc-C++-Large/ray | 0.117 | 0.284 | 2.43× | 0.313 | 2.68× | ok |
| Misc-C++-Large/sphereflake | 0.087 | 0.215 | 2.47× | 0.248 | 2.85× | ok |
| Misc-C++/bigfib | 0.122 | 0.375 | 3.07× | 0.322 | 2.64× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.092 | 2.97× | 0.083 | 2.68× | ok |
| Misc-C++/stepanov_container | 0.173 | 0.515 | 2.98× | 0.456 | 2.64× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.124 | 4.28× | 0.085 | 2.93× | ok |
| PAQ8p | 0.068 | 0.427 | 6.28× | 0.209 | 3.07× | ok |
| Prolangs-C++/life | 0.004 | 0.033 | — | 0.030 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.064 | 6.40× | 0.045 | 4.50× | ok |
| Prolangs-C++/primes | 0.006 | 0.026 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.070 | 0.148 | 2.11× | 0.211 | 3.01× | ok |
| Shootout-C++/ackermann | 0.072 | 0.148 | 2.06× | 0.209 | 2.90× | ok |
| Shootout-C++/ary3 | 0.082 | 0.177 | 2.16× | 0.233 | 2.84× | ok |
| Shootout-C++/fibo | 0.066 | 0.159 | 2.41× | 0.195 | 2.95× | ok |
| Shootout-C++/hash | 0.116 | 0.314 | 2.71× | 0.297 | 2.56× | ok |
| Shootout-C++/hash2 | 0.101 | 0.276 | 2.73× | 0.292 | 2.89× | ok |
| Shootout-C++/heapsort | 0.087 | 0.187 | 2.15× | 0.248 | 2.85× | ok |
| Shootout-C++/lists | 0.081 | 0.194 | 2.40× | 0.226 | 2.79× | ok |
| Shootout-C++/lists1 | 0.087 | 0.223 | 2.56× | 0.241 | 2.77× | ok |
| Shootout-C++/matrix | 0.070 | 0.153 | 2.19× | 0.198 | 2.83× | ok |
| Shootout-C++/methcall | 0.075 | 0.153 | 2.04× | 0.189 | 2.52× | ok |
| Shootout-C++/moments | 0.132 | 0.249 | 1.89× | 0.251 | 1.90× | ok |
| Shootout-C++/random | 0.082 | 0.174 | 2.12× | 0.237 | 2.89× | ok |
| Shootout-C++/sieve | 0.093 | 0.228 | 2.45× | 0.288 | 3.10× | ok |
| SmallPT | 0.029 | 0.086 | 2.97× | 0.082 | 2.83× | ok |
| Stanford/Bubblesort | 0.010 | 0.031 | 3.10× | 0.036 | 3.60× | ok |
| Stanford/FloatMM | 0.010 | 0.031 | 3.10× | 0.036 | 3.60× | ok |
| Stanford/Puzzle | 0.011 | 0.037 | 3.36× | 0.041 | 3.73× | ok |
| Stanford/Treesort | 0.010 | 0.036 | 3.60× | 0.037 | 3.70× | ok |
| bg/binarytrees/2 | 0.067 | 0.154 | 2.30× | 0.199 | 2.97× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.081 | 2.25× | 0.085 | 2.36× | ok |
| bg/fasta/1 | 0.052 | 0.120 | 2.31× | 0.140 | 2.69× | ok |
| bg/fasta/2 | 0.051 | 0.136 | 2.67× | 0.147 | 2.88× | ok |
| bg/fasta/3 | 0.079 | 0.208 | 2.63× | 0.220 | 2.78× | ok |
| bg/fasta/4 | 0.078 | 0.149 | 1.91× | 0.199 | 2.55× | ok |
| bg/fasta/6 | 0.137 | 0.381 | 2.78× | 0.424 | 3.09× | ok |
| bg/mandelbrot/0 | 0.151 | 0.439 | 2.91× | 0.429 | 2.84× | ok |
| bg/mandelbrot/2 | 0.096 | 0.218 | 2.27× | 0.249 | 2.59× | ok |
| bg/mandelbrot/3 | 0.095 | 0.215 | 2.26× | 0.255 | 2.68× | ok |
| bg/mandelbrot/5 | 0.045 | 0.110 | 2.44× | 0.118 | 2.62× | ok |
| bg/mandelbrot/7 | 0.047 | 0.123 | 2.62× | 0.129 | 2.74× | ok |
| bg/mandelbrot/9 | 0.045 | 0.113 | 2.51× | 0.112 | 2.49× | ok |
| bg/nbody/1 | 0.030 | 0.100 | 3.33× | 0.089 | 2.97× | ok |
| bg/nbody/2 | 0.026 | 0.069 | 2.65× | 0.073 | 2.81× | ok |
| bg/nbody/3 | 0.026 | 0.072 | 2.77× | 0.074 | 2.85× | ok |
| bg/nbody/6 | 0.029 | 0.097 | 3.34× | 0.086 | 2.97× | ok |
| bg/pidigits/4 | 0.120 | 0.304 | 2.53× | 0.330 | 2.75× | ok |
| bg/pidigits/5 | 0.082 | 0.174 | 2.12× | 0.243 | 2.96× | ok |
| bg/revcomp/1 | 0.086 | 0.209 | 2.43× | 0.234 | 2.72× | ok |
| bg/revcomp/5 | 0.080 | 0.213 | 2.66× | 0.219 | 2.74× | ok |
| bg/spectralnorm/1 | 0.109 | 0.255 | 2.34× | 0.285 | 2.61× | ok |
| box2d | 1.389 | 4.301 | 3.10× | 4.738 | 3.41× | ok |
| fmt | 0.470 | 2.245 | 4.78× | 1.650 | 3.51× | ok |
| hexxagon | 0.259 | 0.649 | 2.51× | 0.852 | 3.29× | ok |
| lambda | 0.064 | 0.295 | 4.61× | 0.255 | 3.98× | ok |
| minisat | 0.063 | 0.278 | 4.41× | 0.203 | 3.22× | ok |
| nlohmann-json | 0.439 | 1.826 | 4.16× | 1.709 | 3.89× | ok |
| pugixml | 0.269 | 1.229 | 4.57× | 0.781 | 2.90× | ok |
| pugixml-tests | 3.462 | 13.750 | 3.97× | 10.577 | 3.06× | ok |
| rapidjson | 0.124 | 0.404 | 3.26× | 0.325 | 2.62× | ok |
| re2 | 3.309 | 9.933 | 3.00× | 6.288 | 1.90× | ok |
| re2-test-re2 | 4.791 | 14.377 | 3.00× | 14.569 | 3.04× | ok |
| re2-test-search | 4.398 | 13.323 | 3.03× | 14.084 | 3.20× | ok |
| tramp3d-v4 | 0.713 | 8.522 | 11.95× | 2.461 | 3.45× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.114 | 0.818 | 7.18× | 0.460 | 4.04× | ok |
| Adobe-C++/loop_unroll | 0.442 | 5.084 | 11.50× | 4.563 | 10.32× | ok |
| Adobe-C++/simple_types_constant_folding | 0.226 | 2.890 | 12.79× | 2.181 | 9.65× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.204 | 2.217 | 10.87× | 1.881 | 9.22× | ok |
| Adobe-C++/stepanov_abstraction | 0.107 | 0.916 | 8.56× | 0.512 | 4.79× | ok |
| Adobe-C++/stepanov_vector | 0.118 | 1.197 | 10.14× | 0.630 | 5.34× | ok |
| Bullet | 6.702 | 37.517 | 5.60× | 27.120 | 4.05× | ok |
| CLAMR | 4.229 | 23.151 | 5.47× | 17.957 | 4.25× | ok |
| CoyoteBench/almabench | 0.040 | 0.174 | 4.35× | 0.129 | 3.23× | ok |
| CoyoteBench/fftbench | 0.136 | 0.440 | 3.24× | 0.432 | 3.18× | ok |
| CoyoteBench/huffbench | 0.039 | 0.216 | 5.54× | 0.142 | 3.64× | ok |
| CoyoteBench/lpbench | 0.044 | 0.179 | 4.07× | 0.199 | 4.52× | ok |
| DOE/HACCKernels | 0.126 | 0.398 | 3.16× | 0.395 | 3.13× | ok |
| DOE/HPCCG | 0.799 | 2.313 | 2.89× | 2.513 | 3.15× | ok |
| DOE/PENNANT | 1.741 | 5.825 | 3.35× | 5.650 | 3.25× | ok |
| DOE/miniFE | 0.827 | 3.909 | 4.73× | 3.488 | 4.22× | ok |
| Misc-C++-EH/spirit | 0.658 | 3.398 | 5.16× | 3.153 | 4.79× | ok |
| Misc-C++-Large/ray | 0.118 | 0.493 | 4.18× | 0.364 | 3.08× | ok |
| Misc-C++-Large/sphereflake | 0.103 | 0.682 | 6.62× | 0.306 | 2.97× | ok |
| Misc-C++/bigfib | 0.133 | 0.578 | 4.35× | 0.441 | 3.32× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.173 | 4.32× | 0.152 | 3.80× | ok |
| Misc-C++/stepanov_container | 0.230 | 0.862 | 3.75× | 0.785 | 3.41× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.200 | 4.76× | 0.180 | 4.29× | ok |
| PAQ8p | 0.292 | 3.632 | 12.44× | 1.541 | 5.28× | ok |
| Prolangs-C++/life | 0.010 | 0.103 | 10.30× | 0.066 | 6.60× | ok |
| Prolangs-C++/ocean | 0.021 | 0.188 | 8.95× | 0.111 | 5.29× | ok |
| Prolangs-C++/primes | 0.008 | 0.037 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.178 | 2.58× | 0.210 | 3.04× | ok |
| Shootout-C++/ackermann | 0.081 | 0.193 | 2.38× | 0.217 | 2.68× | ok |
| Shootout-C++/ary3 | 0.088 | 0.240 | 2.73× | 0.240 | 2.73× | ok |
| Shootout-C++/fibo | 0.072 | 0.185 | 2.57× | 0.190 | 2.64× | ok |
| Shootout-C++/hash | 0.132 | 0.360 | 2.73× | 0.405 | 3.07× | ok |
| Shootout-C++/hash2 | 0.122 | 0.391 | 3.20× | 0.416 | 3.41× | ok |
| Shootout-C++/heapsort | 0.093 | 0.221 | 2.38× | 0.256 | 2.75× | ok |
| Shootout-C++/lists | 0.083 | 0.221 | 2.66× | 0.255 | 3.07× | ok |
| Shootout-C++/lists1 | 0.097 | 0.260 | 2.68× | 0.282 | 2.91× | ok |
| Shootout-C++/matrix | 0.076 | 0.209 | 2.75× | 0.275 | 3.62× | ok |
| Shootout-C++/methcall | 0.069 | 0.190 | 2.75× | 0.216 | 3.13× | ok |
| Shootout-C++/moments | 0.108 | 0.302 | 2.80× | 0.306 | 2.83× | ok |
| Shootout-C++/random | 0.089 | 0.201 | 2.26× | 0.240 | 2.70× | ok |
| Shootout-C++/sieve | 0.098 | 0.237 | 2.42× | 0.333 | 3.40× | ok |
| SmallPT | 0.037 | 0.267 | 7.22× | 0.149 | 4.03× | ok |
| Stanford/Bubblesort | 0.013 | 0.056 | 4.31× | 0.052 | 4.00× | ok |
| Stanford/FloatMM | 0.013 | 0.059 | 4.54× | 0.066 | 5.08× | ok |
| Stanford/Puzzle | 0.022 | 0.113 | 5.14× | 0.125 | 5.68× | ok |
| Stanford/Treesort | 0.015 | 0.086 | 5.73× | 0.056 | 3.73× | ok |
| bg/binarytrees/2 | 0.071 | 0.381 | 5.37× | 0.224 | 3.15× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.123 | 3.00× | 0.112 | 2.73× | ok |
| bg/fasta/1 | 0.059 | 0.156 | 2.64× | 0.172 | 2.92× | ok |
| bg/fasta/2 | 0.057 | 0.166 | 2.91× | 0.167 | 2.93× | ok |
| bg/fasta/3 | 0.084 | 0.229 | 2.73× | 0.254 | 3.02× | ok |
| bg/fasta/4 | 0.080 | 0.202 | 2.53× | 0.224 | 2.80× | ok |
| bg/fasta/6 | 0.162 | 0.468 | 2.89× | 0.463 | 2.86× | ok |
| bg/mandelbrot/0 | 0.176 | 0.621 | 3.53× | 0.625 | 3.55× | ok |
| bg/mandelbrot/2 | 0.108 | 0.259 | 2.40× | 0.284 | 2.63× | ok |
| bg/mandelbrot/3 | 0.103 | 0.228 | 2.21× | 0.270 | 2.62× | ok |
| bg/mandelbrot/5 | 0.049 | 0.139 | 2.84× | 0.145 | 2.96× | ok |
| bg/mandelbrot/7 | 0.054 | 0.185 | 3.43× | 0.163 | 3.02× | ok |
| bg/mandelbrot/9 | 0.052 | 0.174 | 3.35× | 0.162 | 3.12× | ok |
| bg/nbody/1 | 0.038 | 0.149 | 3.92× | 0.162 | 4.26× | ok |
| bg/nbody/2 | 0.034 | 0.124 | 3.65× | 0.125 | 3.68× | ok |
| bg/nbody/3 | 0.032 | 0.116 | 3.62× | 0.106 | 3.31× | ok |
| bg/nbody/6 | 0.037 | 0.151 | 4.08× | 0.153 | 4.14× | ok |
| bg/pidigits/4 | 0.126 | 0.341 | 2.71× | 0.381 | 3.02× | ok |
| bg/pidigits/5 | 0.079 | 0.202 | 2.56× | 0.232 | 2.94× | ok |
| bg/revcomp/1 | 0.091 | 0.236 | 2.59× | 0.269 | 2.96× | ok |
| bg/revcomp/5 | 0.090 | 0.236 | 2.62× | 0.261 | 2.90× | ok |
| bg/spectralnorm/1 | 0.127 | 0.330 | 2.60× | 0.367 | 2.89× | ok |
| box2d | 1.852 | 7.119 | 3.84× | 6.355 | 3.43× | ok |
| fmt | 0.865 | 5.066 | 5.86× | 3.763 | 4.35× | ok |
| hexxagon | 0.308 | 1.015 | 3.30× | 1.027 | 3.33× | ok |
| lambda | 0.126 | 1.074 | 8.52× | 0.522 | 4.14× | ok |
| minisat | 0.140 | 0.920 | 6.57× | 0.620 | 4.43× | ok |
| nlohmann-json | 0.722 | 3.306 | 4.58× | 2.725 | 3.77× | ok |
| pugixml | 0.674 | 5.150 | 7.64× | 3.386 | 5.02× | ok |
| pugixml-tests | 5.012 | 32.097 | 6.40× | 22.794 | 4.55× | ok |
| rapidjson | 0.212 | 1.045 | 4.93× | 0.654 | 3.08× | ok |
| re2 | 3.170 | 16.654 | 5.25× | 9.233 | 2.91× | ok |
| re2-test-re2 | 5.876 | 25.505 | 4.34× | 20.921 | 3.56× | ok |
| re2-test-search | 6.028 | 23.760 | 3.94× | 16.553 | 2.75× | ok |
| tramp3d-v4 | 2.165 | 16.472 | 7.61× | 12.748 | 5.89× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.066 | 0.136 | 2.06× | 0.181 | 2.74× | ok |
| Adobe-C++/loop_unroll | 0.038 | 0.096 | 2.53× | 0.101 | 2.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.041 | 0.100 | 2.44× | 0.106 | 2.59× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.091 | 2.46× | 0.112 | 3.03× | ok |
| Adobe-C++/stepanov_abstraction | 0.035 | 0.070 | 2.00× | 0.092 | 2.63× | ok |
| Adobe-C++/stepanov_vector | 0.071 | 0.124 | 1.75× | 0.167 | 2.35× | ok |
| Bullet | 4.831 | 11.006 | 2.28× | 13.416 | 2.78× | ok |
| CLAMR | 2.063 | 4.820 | 2.34× | 6.473 | 3.14× | ok |
| CoyoteBench/almabench | 0.031 | 0.070 | 2.26× | 0.085 | 2.74× | ok |
| CoyoteBench/fftbench | 0.110 | 0.255 | 2.32× | 0.283 | 2.57× | ok |
| CoyoteBench/huffbench | 0.033 | 0.065 | 1.97× | 0.080 | 2.42× | ok |
| CoyoteBench/lpbench | 0.030 | 0.066 | 2.20× | 0.081 | 2.70× | ok |
| DOE/HACCKernels | 0.107 | 0.257 | 2.40× | 0.304 | 2.84× | ok |
| DOE/HPCCG | 0.659 | 1.472 | 2.23× | 1.965 | 2.98× | ok |
| DOE/PENNANT | 1.395 | 3.248 | 2.33× | 3.593 | 2.58× | ok |
| DOE/miniFE | 0.637 | 1.389 | 2.18× | 1.626 | 2.55× | ok |
| Misc-C++-EH/spirit | 0.310 | 0.848 | 2.74× | 1.219 | 3.93× | ok |
| Misc-C++-Large/ray | 0.119 | 0.236 | 1.98× | 0.267 | 2.24× | ok |
| Misc-C++-Large/sphereflake | 0.085 | 0.191 | 2.25× | 0.236 | 2.78× | ok |
| Misc-C++/bigfib | 0.108 | 0.246 | 2.28× | 0.278 | 2.57× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.063 | 2.17× | 0.073 | 2.52× | ok |
| Misc-C++/stepanov_container | 0.160 | 0.298 | 1.86× | 0.426 | 2.66× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.065 | 2.41× | 0.074 | 2.74× | ok |
| PAQ8p | 0.045 | 0.118 | 2.62× | 0.120 | 2.67× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.022 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.026 | — | 0.031 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.018 | — | 0.028 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.159 | 2.34× | 0.194 | 2.85× | ok |
| Shootout-C++/ackermann | 0.073 | 0.148 | 2.03× | 0.202 | 2.77× | ok |
| Shootout-C++/ary3 | 0.079 | 0.162 | 2.05× | 0.219 | 2.77× | ok |
| Shootout-C++/fibo | 0.066 | 0.157 | 2.38× | 0.188 | 2.85× | ok |
| Shootout-C++/hash | 0.111 | 0.199 | 1.79× | 0.269 | 2.42× | ok |
| Shootout-C++/hash2 | 0.096 | 0.231 | 2.41× | 0.252 | 2.62× | ok |
| Shootout-C++/heapsort | 0.093 | 0.190 | 2.04× | 0.226 | 2.43× | ok |
| Shootout-C++/lists | 0.078 | 0.170 | 2.18× | 0.210 | 2.69× | ok |
| Shootout-C++/lists1 | 0.083 | 0.182 | 2.19× | 0.219 | 2.64× | ok |
| Shootout-C++/matrix | 0.068 | 0.150 | 2.21× | 0.186 | 2.74× | ok |
| Shootout-C++/methcall | 0.095 | 0.151 | 1.59× | 0.177 | 1.86× | ok |
| Shootout-C++/moments | 0.092 | 0.194 | 2.11× | 0.229 | 2.49× | ok |
| Shootout-C++/random | 0.083 | 0.173 | 2.08× | 0.211 | 2.54× | ok |
| Shootout-C++/sieve | 0.090 | 0.186 | 2.07× | 0.249 | 2.77× | ok |
| SmallPT | 0.027 | 0.059 | 2.19× | 0.073 | 2.70× | ok |
| Stanford/Bubblesort | 0.010 | 0.026 | 2.60× | 0.033 | 3.30× | ok |
| Stanford/FloatMM | 0.009 | 0.026 | — | 0.033 | — | ok |
| Stanford/Puzzle | 0.010 | 0.026 | 2.60× | 0.035 | 3.50× | ok |
| Stanford/Treesort | 0.010 | 0.029 | 2.90× | 0.033 | 3.30× | ok |
| bg/binarytrees/2 | 0.066 | 0.153 | 2.32× | 0.216 | 3.27× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.069 | 1.97× | 0.080 | 2.29× | ok |
| bg/fasta/1 | 0.050 | 0.095 | 1.90× | 0.126 | 2.52× | ok |
| bg/fasta/2 | 0.048 | 0.100 | 2.08× | 0.124 | 2.58× | ok |
| bg/fasta/3 | 0.078 | 0.168 | 2.15× | 0.203 | 2.60× | ok |
| bg/fasta/4 | 0.080 | 0.142 | 1.77× | 0.180 | 2.25× | ok |
| bg/fasta/6 | 0.130 | 0.268 | 2.06× | 0.348 | 2.68× | ok |
| bg/mandelbrot/0 | 0.145 | 0.306 | 2.11× | 0.389 | 2.68× | ok |
| bg/mandelbrot/2 | 0.093 | 0.182 | 1.96× | 0.231 | 2.48× | ok |
| bg/mandelbrot/3 | 0.092 | 0.203 | 2.21× | 0.240 | 2.61× | ok |
| bg/mandelbrot/5 | 0.042 | 0.120 | 2.86× | 0.118 | 2.81× | ok |
| bg/mandelbrot/7 | 0.045 | 0.091 | 2.02× | 0.140 | 3.11× | ok |
| bg/mandelbrot/9 | 0.043 | 0.080 | 1.86× | 0.101 | 2.35× | ok |
| bg/nbody/1 | 0.028 | 0.060 | 2.14× | 0.070 | 2.50× | ok |
| bg/nbody/2 | 0.026 | 0.058 | 2.23× | 0.067 | 2.58× | ok |
| bg/nbody/3 | 0.027 | 0.058 | 2.15× | 0.068 | 2.52× | ok |
| bg/nbody/6 | 0.028 | 0.059 | 2.11× | 0.071 | 2.54× | ok |
| bg/pidigits/4 | 0.130 | 0.272 | 2.09× | 0.309 | 2.38× | ok |
| bg/pidigits/5 | 0.085 | 0.165 | 1.94× | 0.214 | 2.52× | ok |
| bg/revcomp/1 | 0.078 | 0.167 | 2.14× | 0.206 | 2.64× | ok |
| bg/revcomp/5 | 0.075 | 0.174 | 2.32× | 0.201 | 2.68× | ok |
| bg/spectralnorm/1 | 0.103 | 0.233 | 2.26× | 0.299 | 2.90× | ok |
| box2d | 1.351 | 2.813 | 2.08× | 4.196 | 3.11× | ok |
| fmt | 0.452 | 1.034 | 2.29× | 1.309 | 2.90× | ok |
| hexxagon | 0.252 | 0.544 | 2.16× | 0.720 | 2.86× | ok |
| lambda | 0.053 | 0.135 | 2.55× | 0.170 | 3.21× | ok |
| minisat | 0.057 | 0.135 | 2.37× | 0.152 | 2.67× | ok |
| nlohmann-json | 0.340 | 0.834 | 2.45× | 1.374 | 4.04× | ok |
| pugixml | 0.223 | 0.467 | 2.09× | 0.574 | 2.57× | ok |
| pugixml-tests | 3.064 | 7.106 | 2.32× | 8.910 | 2.91× | ok |
| rapidjson | 0.093 | 0.251 | 2.70× | 0.272 | 2.92× | ok |
| re2 | 2.892 | 6.498 | 2.25× | 5.524 | 1.91× | ok |
| re2-test-re2 | 4.234 | 9.084 | 2.15× | 12.565 | 2.97× | ok |
| re2-test-search | 4.138 | 9.312 | 2.25× | 12.481 | 3.02× | ok |
| tramp3d-v4 | 0.448 | 2.508 | 5.60× | 1.440 | 3.21× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
