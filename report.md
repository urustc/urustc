# Public benchmarks: AMD EPYC

Measured compiler: [`5c372eace`](https://github.com/urustc/urustc/commit/5c372eace30c7aad67cdea0da93715c9bc7e1526) · [CI run](https://github.com/urustc/urustc/actions/runs/53194760150) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.24× | 78 | 2.79× | 78 |
| Compile CPU, `-O0` | 3.05× | 79 | 3.01× | 79 |
| Compile CPU, `-O3` | 4.19× | 80 | 3.70× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.07× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.19× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.11× | 81 |
| Run CPU, `-O3` | 1.05× | 80 | 1.06× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.874 to 1.028; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.065 | 0.230 | 3.54× | 0.194 | 2.98× | ok |
| Adobe-C++/loop_unroll | 0.046 | 0.489 | 10.63× | 0.154 | 3.35× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.575 | 11.06× | 0.182 | 3.50× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.402 | 8.93× | 0.244 | 5.42× | ok |
| Adobe-C++/stepanov_abstraction | 0.039 | 0.157 | 4.03× | 0.118 | 3.03× | ok |
| Adobe-C++/stepanov_vector | 0.071 | 0.256 | 3.61× | 0.174 | 2.45× | ok |
| Bullet | 4.839 | 16.409 | 3.39× | 14.793 | 3.06× | ok |
| CLAMR | 2.414 | 8.058 | 3.34× | 8.109 | 3.36× | ok |
| CoyoteBench/almabench | 0.032 | 0.079 | 2.47× | 0.129 | 4.03× | ok |
| CoyoteBench/fftbench | 0.104 | 0.255 | 2.45× | 0.295 | 2.84× | ok |
| CoyoteBench/huffbench | 0.030 | 0.072 | 2.40× | 0.091 | 3.03× | ok |
| CoyoteBench/lpbench | 0.028 | 0.069 | 2.46× | 0.072 | 2.57× | ok |
| DOE/HACCKernels | 0.104 | 0.251 | 2.41× | 0.296 | 2.85× | ok |
| DOE/HPCCG | 0.688 | 1.496 | 2.17× | 2.241 | 3.26× | ok |
| DOE/PENNANT | 1.444 | 3.866 | 2.68× | 3.926 | 2.72× | ok |
| DOE/miniFE | 0.592 | 2.040 | 3.45× | 1.823 | 3.08× | ok |
| Misc-C++-EH/spirit | 0.460 | 2.297 | 4.99× | 1.579 | 3.43× | ok |
| Misc-C++-Large/ray | 0.097 | 0.254 | 2.62× | 0.359 | 3.70× | ok |
| Misc-C++-Large/sphereflake | 0.084 | 0.204 | 2.43× | 0.260 | 3.10× | ok |
| Misc-C++/bigfib | 0.117 | 0.354 | 3.03× | 0.304 | 2.60× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.087 | 2.81× | 0.078 | 2.52× | ok |
| Misc-C++/stepanov_container | 0.153 | 0.538 | 3.52× | 0.493 | 3.22× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.138 | 4.45× | 0.100 | 3.23× | ok |
| PAQ8p | 0.066 | 0.411 | 6.23× | 0.211 | 3.20× | ok |
| Prolangs-C++/life | 0.004 | 0.031 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.065 | 5.91× | 0.047 | 4.27× | ok |
| Prolangs-C++/primes | 0.006 | 0.026 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.075 | 0.164 | 2.19× | 0.288 | 3.84× | ok |
| Shootout-C++/ackermann | 0.072 | 0.150 | 2.08× | 0.202 | 2.81× | ok |
| Shootout-C++/ary3 | 0.083 | 0.213 | 2.57× | 0.252 | 3.04× | ok |
| Shootout-C++/fibo | 0.073 | 0.152 | 2.08× | 0.214 | 2.93× | ok |
| Shootout-C++/hash | 0.096 | 0.271 | 2.82× | 0.295 | 3.07× | ok |
| Shootout-C++/hash2 | 0.106 | 0.293 | 2.76× | 0.339 | 3.20× | ok |
| Shootout-C++/heapsort | 0.087 | 0.183 | 2.10× | 0.250 | 2.87× | ok |
| Shootout-C++/lists | 0.080 | 0.230 | 2.88× | 0.231 | 2.89× | ok |
| Shootout-C++/lists1 | 0.094 | 0.230 | 2.45× | 0.254 | 2.70× | ok |
| Shootout-C++/matrix | 0.071 | 0.155 | 2.18× | 0.207 | 2.92× | ok |
| Shootout-C++/methcall | 0.073 | 0.159 | 2.18× | 0.238 | 3.26× | ok |
| Shootout-C++/moments | 0.104 | 0.265 | 2.55× | 0.251 | 2.41× | ok |
| Shootout-C++/random | 0.092 | 0.205 | 2.23× | 0.245 | 2.66× | ok |
| Shootout-C++/sieve | 0.096 | 0.235 | 2.45× | 0.293 | 3.05× | ok |
| SmallPT | 0.031 | 0.093 | 3.00× | 0.102 | 3.29× | ok |
| Stanford/Bubblesort | 0.011 | 0.032 | 2.91× | 0.038 | 3.45× | ok |
| Stanford/FloatMM | 0.011 | 0.032 | 2.91× | 0.037 | 3.36× | ok |
| Stanford/Puzzle | 0.012 | 0.039 | 3.25× | 0.041 | 3.42× | ok |
| Stanford/Treesort | 0.011 | 0.036 | 3.27× | 0.038 | 3.45× | ok |
| bg/binarytrees/2 | 0.074 | 0.171 | 2.31× | 0.212 | 2.86× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.080 | 2.16× | 0.090 | 2.43× | ok |
| bg/fasta/1 | 0.056 | 0.130 | 2.32× | 0.134 | 2.39× | ok |
| bg/fasta/2 | 0.055 | 0.127 | 2.31× | 0.136 | 2.47× | ok |
| bg/fasta/3 | 0.088 | 0.190 | 2.16× | 0.229 | 2.60× | ok |
| bg/fasta/4 | 0.078 | 0.162 | 2.08× | 0.186 | 2.38× | ok |
| bg/fasta/6 | 0.167 | 0.385 | 2.31× | 0.448 | 2.68× | ok |
| bg/mandelbrot/0 | 0.171 | 0.460 | 2.69× | 0.485 | 2.84× | ok |
| bg/mandelbrot/2 | 0.113 | 0.245 | 2.17× | 0.304 | 2.69× | ok |
| bg/mandelbrot/3 | 0.103 | 0.225 | 2.18× | 0.289 | 2.81× | ok |
| bg/mandelbrot/5 | 0.048 | 0.117 | 2.44× | 0.128 | 2.67× | ok |
| bg/mandelbrot/7 | 0.048 | 0.129 | 2.69× | 0.143 | 2.98× | ok |
| bg/mandelbrot/9 | 0.048 | 0.123 | 2.56× | 0.128 | 2.67× | ok |
| bg/nbody/1 | 0.032 | 0.102 | 3.19× | 0.091 | 2.84× | ok |
| bg/nbody/2 | 0.029 | 0.074 | 2.55× | 0.080 | 2.76× | ok |
| bg/nbody/3 | 0.029 | 0.081 | 2.79× | 0.080 | 2.76× | ok |
| bg/nbody/6 | 0.031 | 0.120 | 3.87× | 0.092 | 2.97× | ok |
| bg/pidigits/4 | 0.126 | 0.317 | 2.52× | 0.369 | 2.93× | ok |
| bg/pidigits/5 | 0.081 | 0.180 | 2.22× | 0.265 | 3.27× | ok |
| bg/revcomp/1 | 0.098 | 0.248 | 2.53× | 0.258 | 2.63× | ok |
| bg/revcomp/5 | 0.085 | 0.232 | 2.73× | 0.272 | 3.20× | ok |
| bg/spectralnorm/1 | 0.125 | 0.282 | 2.26× | 0.363 | 2.90× | ok |
| box2d | 1.648 | 4.527 | 2.75× | 4.864 | 2.95× | ok |
| fmt | 0.584 | 2.364 | 4.05× | 2.031 | 3.48× | ok |
| hexxagon | 0.290 | 0.708 | 2.44× | 0.894 | 3.08× | ok |
| lambda | 0.064 | 0.331 | 5.17× | 0.255 | 3.98× | ok |
| minisat | 0.066 | 0.322 | 4.88× | 0.239 | 3.62× | ok |
| nlohmann-json | 0.495 | 1.845 | 3.73× | 1.559 | 3.15× | ok |
| pugixml | 0.268 | 1.226 | 4.57× | 0.979 | 3.65× | ok |
| pugixml-tests | 4.018 | 15.694 | 3.91× | 12.007 | 2.99× | ok |
| rapidjson | 0.144 | 0.445 | 3.09× | 0.394 | 2.74× | ok |
| re2 | 3.187 | 11.369 | 3.57× | 6.041 | 1.90× | ok |
| re2-test-re2 | 5.098 | 15.812 | 3.10× | 15.338 | 3.01× | ok |
| re2-test-search | 4.895 | 14.008 | 2.86× | 13.957 | 2.85× | ok |
| tramp3d-v4 | 0.742 | 8.574 | 11.56× | 2.259 | 3.04× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.109 | 0.760 | 6.97× | 0.426 | 3.91× | ok |
| Adobe-C++/loop_unroll | 0.413 | 4.627 | 11.20× | 3.818 | 9.24× | ok |
| Adobe-C++/simple_types_constant_folding | 0.215 | 2.663 | 12.39× | 2.072 | 9.64× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.193 | 2.003 | 10.38× | 1.606 | 8.32× | ok |
| Adobe-C++/stepanov_abstraction | 0.102 | 0.937 | 9.19× | 0.481 | 4.72× | ok |
| Adobe-C++/stepanov_vector | 0.121 | 1.181 | 9.76× | 0.555 | 4.59× | ok |
| Bullet | 6.164 | 35.977 | 5.84× | 26.376 | 4.28× | ok |
| CLAMR | 4.134 | 20.974 | 5.07× | 15.713 | 3.80× | ok |
| CoyoteBench/almabench | 0.035 | 0.160 | 4.57× | 0.119 | 3.40× | ok |
| CoyoteBench/fftbench | 0.124 | 0.407 | 3.28× | 0.389 | 3.14× | ok |
| CoyoteBench/huffbench | 0.040 | 0.204 | 5.10× | 0.126 | 3.15× | ok |
| CoyoteBench/lpbench | 0.036 | 0.167 | 4.64× | 0.174 | 4.83× | ok |
| DOE/HACCKernels | 0.113 | 0.353 | 3.12× | 0.345 | 3.05× | ok |
| DOE/HPCCG | 0.773 | 2.085 | 2.70× | 2.333 | 3.02× | ok |
| DOE/PENNANT | 1.755 | 6.009 | 3.42× | 5.682 | 3.24× | ok |
| DOE/miniFE | 0.869 | 3.786 | 4.36× | 3.514 | 4.04× | ok |
| Misc-C++-EH/spirit | 0.637 | 3.448 | 5.41× | 2.901 | 4.55× | ok |
| Misc-C++-Large/ray | 0.112 | 0.410 | 3.66× | 0.318 | 2.84× | ok |
| Misc-C++-Large/sphereflake | 0.103 | 0.678 | 6.58× | 0.310 | 3.01× | ok |
| Misc-C++/bigfib | 0.131 | 0.486 | 3.71× | 0.438 | 3.34× | ok |
| Misc-C++/oopack_v1p8 | 0.036 | 0.166 | 4.61× | 0.144 | 4.00× | ok |
| Misc-C++/stepanov_container | 0.214 | 0.869 | 4.06× | 0.907 | 4.24× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.198 | 4.71× | 0.202 | 4.81× | ok |
| PAQ8p | 0.304 | 3.656 | 12.03× | 1.550 | 5.10× | ok |
| Prolangs-C++/life | 0.010 | 0.103 | 10.30× | 0.064 | 6.40× | ok |
| Prolangs-C++/ocean | 0.021 | 0.198 | 9.43× | 0.119 | 5.67× | ok |
| Prolangs-C++/primes | 0.008 | 0.037 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.079 | 0.193 | 2.44× | 0.287 | 3.63× | ok |
| Shootout-C++/ackermann | 0.080 | 0.187 | 2.34× | 0.240 | 3.00× | ok |
| Shootout-C++/ary3 | 0.097 | 0.239 | 2.46× | 0.280 | 2.89× | ok |
| Shootout-C++/fibo | 0.078 | 0.200 | 2.56× | 0.207 | 2.65× | ok |
| Shootout-C++/hash | 0.108 | 0.377 | 3.49× | 0.407 | 3.77× | ok |
| Shootout-C++/hash2 | 0.132 | 0.411 | 3.11× | 0.457 | 3.46× | ok |
| Shootout-C++/heapsort | 0.093 | 0.229 | 2.46× | 0.272 | 2.92× | ok |
| Shootout-C++/lists | 0.087 | 0.248 | 2.85× | 0.286 | 3.29× | ok |
| Shootout-C++/lists1 | 0.102 | 0.275 | 2.70× | 0.298 | 2.92× | ok |
| Shootout-C++/matrix | 0.080 | 0.214 | 2.67× | 0.294 | 3.67× | ok |
| Shootout-C++/methcall | 0.073 | 0.196 | 2.68× | 0.239 | 3.27× | ok |
| Shootout-C++/moments | 0.115 | 0.342 | 2.97× | 0.325 | 2.83× | ok |
| Shootout-C++/random | 0.098 | 0.224 | 2.29× | 0.274 | 2.80× | ok |
| Shootout-C++/sieve | 0.104 | 0.265 | 2.55× | 0.301 | 2.89× | ok |
| SmallPT | 0.042 | 0.276 | 6.57× | 0.162 | 3.86× | ok |
| Stanford/Bubblesort | 0.013 | 0.059 | 4.54× | 0.055 | 4.23× | ok |
| Stanford/FloatMM | 0.015 | 0.065 | 4.33× | 0.070 | 4.67× | ok |
| Stanford/Puzzle | 0.023 | 0.123 | 5.35× | 0.122 | 5.30× | ok |
| Stanford/Treesort | 0.015 | 0.090 | 6.00× | 0.057 | 3.80× | ok |
| bg/binarytrees/2 | 0.077 | 0.413 | 5.36× | 0.225 | 2.92× | ok |
| bg/fannkuchredux/3 | 0.041 | 0.134 | 3.27× | 0.120 | 2.93× | ok |
| bg/fasta/1 | 0.061 | 0.165 | 2.70× | 0.174 | 2.85× | ok |
| bg/fasta/2 | 0.062 | 0.191 | 3.08× | 0.180 | 2.90× | ok |
| bg/fasta/3 | 0.091 | 0.231 | 2.54× | 0.271 | 2.98× | ok |
| bg/fasta/4 | 0.082 | 0.193 | 2.35× | 0.261 | 3.18× | ok |
| bg/fasta/6 | 0.174 | 0.509 | 2.93× | 0.574 | 3.30× | ok |
| bg/mandelbrot/0 | 0.202 | 0.683 | 3.38× | 0.656 | 3.25× | ok |
| bg/mandelbrot/2 | 0.112 | 0.279 | 2.49× | 0.323 | 2.88× | ok |
| bg/mandelbrot/3 | 0.104 | 0.277 | 2.66× | 0.293 | 2.82× | ok |
| bg/mandelbrot/5 | 0.054 | 0.154 | 2.85× | 0.155 | 2.87× | ok |
| bg/mandelbrot/7 | 0.056 | 0.193 | 3.45× | 0.173 | 3.09× | ok |
| bg/mandelbrot/9 | 0.056 | 0.177 | 3.16× | 0.165 | 2.95× | ok |
| bg/nbody/1 | 0.038 | 0.156 | 4.11× | 0.169 | 4.45× | ok |
| bg/nbody/2 | 0.035 | 0.139 | 3.97× | 0.124 | 3.54× | ok |
| bg/nbody/3 | 0.034 | 0.123 | 3.62× | 0.109 | 3.21× | ok |
| bg/nbody/6 | 0.039 | 0.167 | 4.28× | 0.162 | 4.15× | ok |
| bg/pidigits/4 | 0.124 | 0.369 | 2.98× | 0.450 | 3.63× | ok |
| bg/pidigits/5 | 0.094 | 0.214 | 2.28× | 0.275 | 2.93× | ok |
| bg/revcomp/1 | 0.101 | 0.243 | 2.41× | 0.331 | 3.28× | ok |
| bg/revcomp/5 | 0.091 | 0.274 | 3.01× | 0.302 | 3.32× | ok |
| bg/spectralnorm/1 | 0.138 | 0.347 | 2.51× | 0.429 | 3.11× | ok |
| box2d | 1.967 | 7.902 | 4.02× | 6.323 | 3.21× | ok |
| fmt | 0.932 | 5.438 | 5.83× | 4.472 | 4.80× | ok |
| hexxagon | 0.352 | 1.157 | 3.29× | 1.160 | 3.30× | ok |
| lambda | 0.133 | 1.199 | 9.02× | 0.642 | 4.83× | ok |
| minisat | 0.157 | 1.075 | 6.85× | 0.645 | 4.11× | ok |
| nlohmann-json | 0.805 | 3.330 | 4.14× | 3.292 | 4.09× | ok |
| pugixml | 0.651 | 5.171 | 7.94× | 4.071 | 6.25× | ok |
| pugixml-tests | 5.618 | 36.227 | 6.45× | 25.291 | 4.50× | ok |
| rapidjson | 0.212 | 1.257 | 5.93× | 0.743 | 3.50× | ok |
| re2 | 3.231 | 18.968 | 5.87× | 8.879 | 2.75× | ok |
| re2-test-re2 | 6.249 | 28.040 | 4.49× | 20.788 | 3.33× | ok |
| re2-test-search | 6.156 | 24.692 | 4.01× | 13.545 | 2.20× | ok |
| tramp3d-v4 | 2.106 | 17.033 | 8.09× | 12.026 | 5.71× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.061 | 0.129 | 2.11× | 0.166 | 2.72× | ok |
| Adobe-C++/loop_unroll | 0.035 | 0.095 | 2.71× | 0.093 | 2.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.038 | 0.096 | 2.53× | 0.101 | 2.66× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.088 | 2.59× | 0.117 | 3.44× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.065 | 2.03× | 0.089 | 2.78× | ok |
| Adobe-C++/stepanov_vector | 0.064 | 0.119 | 1.86× | 0.141 | 2.20× | ok |
| Bullet | 4.403 | 10.180 | 2.31× | 12.583 | 2.86× | ok |
| CLAMR | 2.124 | 4.597 | 2.16× | 6.348 | 2.99× | ok |
| CoyoteBench/almabench | 0.030 | 0.065 | 2.17× | 0.115 | 3.83× | ok |
| CoyoteBench/fftbench | 0.105 | 0.223 | 2.12× | 0.277 | 2.64× | ok |
| CoyoteBench/huffbench | 0.029 | 0.059 | 2.03× | 0.087 | 3.00× | ok |
| CoyoteBench/lpbench | 0.029 | 0.057 | 1.97× | 0.067 | 2.31× | ok |
| DOE/HACCKernels | 0.099 | 0.224 | 2.26× | 0.259 | 2.62× | ok |
| DOE/HPCCG | 0.684 | 1.298 | 1.90× | 2.162 | 3.16× | ok |
| DOE/PENNANT | 1.357 | 2.871 | 2.12× | 3.446 | 2.54× | ok |
| DOE/miniFE | 0.554 | 1.354 | 2.44× | 1.504 | 2.71× | ok |
| Misc-C++-EH/spirit | 0.309 | 0.830 | 2.69× | 1.019 | 3.30× | ok |
| Misc-C++-Large/ray | 0.093 | 0.218 | 2.34× | 0.315 | 3.39× | ok |
| Misc-C++-Large/sphereflake | 0.081 | 0.180 | 2.22× | 0.242 | 2.99× | ok |
| Misc-C++/bigfib | 0.114 | 0.231 | 2.03× | 0.271 | 2.38× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.061 | 2.18× | 0.070 | 2.50× | ok |
| Misc-C++/stepanov_container | 0.144 | 0.289 | 2.01× | 0.420 | 2.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.069 | 2.46× | 0.082 | 2.93× | ok |
| PAQ8p | 0.045 | 0.121 | 2.69× | 0.122 | 2.71× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.022 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.029 | — | 0.033 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.017 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.076 | 0.169 | 2.22× | 0.227 | 2.99× | ok |
| Shootout-C++/ackermann | 0.072 | 0.152 | 2.11× | 0.192 | 2.67× | ok |
| Shootout-C++/ary3 | 0.081 | 0.196 | 2.42× | 0.286 | 3.53× | ok |
| Shootout-C++/fibo | 0.071 | 0.161 | 2.27× | 0.196 | 2.76× | ok |
| Shootout-C++/hash | 0.092 | 0.205 | 2.23× | 0.300 | 3.26× | ok |
| Shootout-C++/hash2 | 0.103 | 0.220 | 2.14× | 0.264 | 2.56× | ok |
| Shootout-C++/heapsort | 0.088 | 0.184 | 2.09× | 0.242 | 2.75× | ok |
| Shootout-C++/lists | 0.078 | 0.191 | 2.45× | 0.213 | 2.73× | ok |
| Shootout-C++/lists1 | 0.090 | 0.189 | 2.10× | 0.226 | 2.51× | ok |
| Shootout-C++/matrix | 0.070 | 0.154 | 2.20× | 0.195 | 2.79× | ok |
| Shootout-C++/methcall | 0.072 | 0.161 | 2.24× | 0.202 | 2.81× | ok |
| Shootout-C++/moments | 0.101 | 0.211 | 2.09× | 0.232 | 2.30× | ok |
| Shootout-C++/random | 0.091 | 0.201 | 2.21× | 0.234 | 2.57× | ok |
| Shootout-C++/sieve | 0.094 | 0.197 | 2.10× | 0.269 | 2.86× | ok |
| SmallPT | 0.029 | 0.063 | 2.17× | 0.088 | 3.03× | ok |
| Stanford/Bubblesort | 0.012 | 0.027 | 2.25× | 0.035 | 2.92× | ok |
| Stanford/FloatMM | 0.010 | 0.028 | 2.80× | 0.034 | 3.40× | ok |
| Stanford/Puzzle | 0.011 | 0.028 | 2.55× | 0.035 | 3.18× | ok |
| Stanford/Treesort | 0.010 | 0.028 | 2.80× | 0.034 | 3.40× | ok |
| bg/binarytrees/2 | 0.076 | 0.162 | 2.13× | 0.231 | 3.04× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.067 | 1.91× | 0.082 | 2.34× | ok |
| bg/fasta/1 | 0.052 | 0.105 | 2.02× | 0.125 | 2.40× | ok |
| bg/fasta/2 | 0.051 | 0.102 | 2.00× | 0.121 | 2.37× | ok |
| bg/fasta/3 | 0.086 | 0.178 | 2.07× | 0.213 | 2.48× | ok |
| bg/fasta/4 | 0.077 | 0.155 | 2.01× | 0.179 | 2.32× | ok |
| bg/fasta/6 | 0.151 | 0.281 | 1.86× | 0.396 | 2.62× | ok |
| bg/mandelbrot/0 | 0.154 | 0.300 | 1.95× | 0.426 | 2.77× | ok |
| bg/mandelbrot/2 | 0.098 | 0.223 | 2.28× | 0.255 | 2.60× | ok |
| bg/mandelbrot/3 | 0.100 | 0.215 | 2.15× | 0.271 | 2.71× | ok |
| bg/mandelbrot/5 | 0.047 | 0.092 | 1.96× | 0.116 | 2.47× | ok |
| bg/mandelbrot/7 | 0.046 | 0.093 | 2.02× | 0.128 | 2.78× | ok |
| bg/mandelbrot/9 | 0.044 | 0.090 | 2.05× | 0.109 | 2.48× | ok |
| bg/nbody/1 | 0.030 | 0.062 | 2.07× | 0.077 | 2.57× | ok |
| bg/nbody/2 | 0.028 | 0.061 | 2.18× | 0.080 | 2.86× | ok |
| bg/nbody/3 | 0.029 | 0.064 | 2.21× | 0.074 | 2.55× | ok |
| bg/nbody/6 | 0.028 | 0.064 | 2.29× | 0.077 | 2.75× | ok |
| bg/pidigits/4 | 0.127 | 0.274 | 2.16× | 0.383 | 3.02× | ok |
| bg/pidigits/5 | 0.080 | 0.175 | 2.19× | 0.220 | 2.75× | ok |
| bg/revcomp/1 | 0.094 | 0.181 | 1.93× | 0.230 | 2.45× | ok |
| bg/revcomp/5 | 0.078 | 0.175 | 2.24× | 0.229 | 2.94× | ok |
| bg/spectralnorm/1 | 0.119 | 0.254 | 2.13× | 0.346 | 2.91× | ok |
| box2d | 1.578 | 3.238 | 2.05× | 4.343 | 2.75× | ok |
| fmt | 0.465 | 1.106 | 2.38× | 1.688 | 3.63× | ok |
| hexxagon | 0.290 | 0.663 | 2.29× | 0.878 | 3.03× | ok |
| lambda | 0.055 | 0.150 | 2.73× | 0.184 | 3.35× | ok |
| minisat | 0.058 | 0.149 | 2.57× | 0.175 | 3.02× | ok |
| nlohmann-json | 0.382 | 0.846 | 2.21× | 1.217 | 3.19× | ok |
| pugixml | 0.219 | 0.503 | 2.30× | 0.711 | 3.25× | ok |
| pugixml-tests | 3.463 | 7.969 | 2.30× | 10.296 | 2.97× | ok |
| rapidjson | 0.112 | 0.236 | 2.11× | 0.285 | 2.54× | ok |
| re2 | 3.231 | 7.205 | 2.23× | 5.171 | 1.60× | ok |
| re2-test-re2 | 4.495 | 10.382 | 2.31× | 12.965 | 2.88× | ok |
| re2-test-search | 4.195 | 9.914 | 2.36× | 12.418 | 2.96× | ok |
| tramp3d-v4 | 0.428 | 2.374 | 5.55× | 1.359 | 3.18× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
