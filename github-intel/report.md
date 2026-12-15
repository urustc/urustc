# Public benchmarks: Intel (GitHub)

Measured compiler: [`78fa4725f`](https://github.com/urustc/urustc/commit/78fa4725f9475ce43cbd307f43c1eb7885dc605e) · [CI run](https://github.com/urustc/urustc/actions/runs/49605817601) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.27× | 74 | 2.91× | 74 |
| Compile CPU, `-O0` | 3.20× | 75 | 3.19× | 75 |
| Compile CPU, `-O3` | 4.32× | 80 | 3.87× | 80 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.09× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.20× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.01× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.884 to 1.093; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.78× |
| bg/nbody/1 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/2 | 0.86× |
| bg/nbody/3 | 0.87× |
| bg/mandelbrot/7 | 0.88× |
| bg/mandelbrot/9 | 0.89× |
| bg/mandelbrot/5 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| DOE/PENNANT | 0.90× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.066 | 0.257 | 3.89× | 0.220 | 3.33× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.572 | 11.92× | 0.172 | 3.58× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.649 | 12.48× | 0.208 | 4.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.481 | 10.46× | 0.229 | 4.98× | ok |
| Adobe-C++/stepanov_abstraction | 0.042 | 0.172 | 4.10× | 0.109 | 2.60× | ok |
| Adobe-C++/stepanov_vector | 0.073 | 0.304 | 4.16× | 0.246 | 3.37× | ok |
| Bullet | 5.104 | 17.297 | 3.39× | 16.825 | 3.30× | ok |
| CLAMR | 2.290 | 8.891 | 3.88× | 8.186 | 3.57× | ok |
| CoyoteBench/almabench | 0.026 | 0.067 | 2.58× | 0.075 | 2.88× | ok |
| CoyoteBench/fftbench | 0.104 | 0.252 | 2.42× | 0.305 | 2.93× | ok |
| CoyoteBench/huffbench | 0.024 | 0.061 | 2.54× | 0.081 | 3.38× | ok |
| CoyoteBench/lpbench | 0.029 | 0.076 | 2.62× | 0.085 | 2.93× | ok |
| DOE/HACCKernels | 0.119 | 0.292 | 2.45× | 0.315 | 2.65× | ok |
| DOE/HPCCG | 0.704 | 1.749 | 2.48× | 2.277 | 3.23× | ok |
| DOE/PENNANT | 1.330 | 3.873 | 2.91× | 3.832 | 2.88× | ok |
| DOE/miniFE | 0.611 | 1.882 | 3.08× | 2.286 | 3.74× | ok |
| Misc-C++-EH/spirit | 0.420 | 2.303 | 5.48× | 1.547 | 3.68× | ok |
| Misc-C++-Large/ray | 0.108 | 0.279 | 2.58× | 0.330 | 3.06× | ok |
| Misc-C++-Large/sphereflake | 0.087 | 0.227 | 2.61× | 0.284 | 3.26× | ok |
| Misc-C++/bigfib | 0.129 | 0.393 | 3.05× | 0.390 | 3.02× | ok |
| Misc-C++/oopack_v1p8 | 0.032 | 0.094 | 2.94× | 0.093 | 2.91× | ok |
| Misc-C++/stepanov_container | 0.163 | 0.585 | 3.59× | 0.522 | 3.20× | ok |
| Misc-C++/stepanov_v1p2 | 0.030 | 0.107 | 3.57× | 0.082 | 2.73× | ok |
| PAQ8p | 0.063 | 0.440 | 6.98× | 0.230 | 3.65× | ok |
| Prolangs-C++/life | 0.004 | 0.032 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.067 | 6.09× | 0.042 | 3.82× | ok |
| Prolangs-C++/primes | 0.005 | 0.023 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.155 | 2.42× | 0.202 | 3.16× | ok |
| Shootout-C++/ackermann | 0.065 | 0.154 | 2.37× | 0.197 | 3.03× | ok |
| Shootout-C++/ary3 | 0.075 | 0.187 | 2.49× | 0.223 | 2.97× | ok |
| Shootout-C++/fibo | 0.063 | 0.142 | 2.25× | 0.200 | 3.17× | ok |
| Shootout-C++/hash | 0.098 | 0.273 | 2.79× | 0.297 | 3.03× | ok |
| Shootout-C++/hash2 | 0.108 | 0.302 | 2.80× | 0.317 | 2.94× | ok |
| Shootout-C++/heapsort | 0.082 | 0.184 | 2.24× | 0.235 | 2.87× | ok |
| Shootout-C++/lists | 0.074 | 0.190 | 2.57× | 0.294 | 3.97× | ok |
| Shootout-C++/lists1 | 0.079 | 0.213 | 2.70× | 0.242 | 3.06× | ok |
| Shootout-C++/matrix | 0.063 | 0.144 | 2.29× | 0.188 | 2.98× | ok |
| Shootout-C++/methcall | 0.074 | 0.146 | 1.97× | 0.193 | 2.61× | ok |
| Shootout-C++/moments | 0.088 | 0.236 | 2.68× | 0.273 | 3.10× | ok |
| Shootout-C++/random | 0.077 | 0.167 | 2.17× | 0.252 | 3.27× | ok |
| Shootout-C++/sieve | 0.085 | 0.226 | 2.66× | 0.264 | 3.11× | ok |
| SmallPT | 0.027 | 0.086 | 3.19× | 0.085 | 3.15× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.008 | 0.026 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.149 | 2.26× | 0.223 | 3.38× | ok |
| bg/fannkuchredux/3 | 0.034 | 0.070 | 2.06× | 0.078 | 2.29× | ok |
| bg/fasta/1 | 0.049 | 0.118 | 2.41× | 0.127 | 2.59× | ok |
| bg/fasta/2 | 0.048 | 0.118 | 2.46× | 0.126 | 2.62× | ok |
| bg/fasta/3 | 0.078 | 0.181 | 2.32× | 0.232 | 2.97× | ok |
| bg/fasta/4 | 0.071 | 0.149 | 2.10× | 0.180 | 2.54× | ok |
| bg/fasta/6 | 0.141 | 0.414 | 2.94× | 0.392 | 2.78× | ok |
| bg/mandelbrot/0 | 0.132 | 0.427 | 3.23× | 0.449 | 3.40× | ok |
| bg/mandelbrot/2 | 0.079 | 0.206 | 2.61× | 0.254 | 3.22× | ok |
| bg/mandelbrot/3 | 0.099 | 0.199 | 2.01× | 0.265 | 2.68× | ok |
| bg/mandelbrot/5 | 0.042 | 0.105 | 2.50× | 0.118 | 2.81× | ok |
| bg/mandelbrot/7 | 0.046 | 0.121 | 2.63× | 0.147 | 3.20× | ok |
| bg/mandelbrot/9 | 0.042 | 0.113 | 2.69× | 0.122 | 2.90× | ok |
| bg/nbody/1 | 0.029 | 0.099 | 3.41× | 0.082 | 2.83× | ok |
| bg/nbody/2 | 0.026 | 0.062 | 2.38× | 0.088 | 3.38× | ok |
| bg/nbody/3 | 0.024 | 0.066 | 2.75× | 0.074 | 3.08× | ok |
| bg/nbody/6 | 0.028 | 0.098 | 3.50× | 0.090 | 3.21× | ok |
| bg/pidigits/4 | 0.118 | 0.297 | 2.52× | 0.363 | 3.08× | ok |
| bg/pidigits/5 | 0.081 | 0.163 | 2.01× | 0.234 | 2.89× | ok |
| bg/revcomp/1 | 0.079 | 0.217 | 2.75× | 0.236 | 2.99× | ok |
| bg/revcomp/5 | 0.083 | 0.200 | 2.41× | 0.213 | 2.57× | ok |
| bg/spectralnorm/1 | 0.112 | 0.257 | 2.29× | 0.353 | 3.15× | ok |
| box2d | 1.536 | 4.314 | 2.81× | 4.912 | 3.20× | ok |
| fmt | 0.449 | 2.328 | 5.18× | 2.133 | 4.75× | ok |
| hexxagon | 0.233 | 0.552 | 2.37× | 0.828 | 3.55× | ok |
| lambda | 0.045 | 0.310 | 6.89× | 0.239 | 5.31× | ok |
| minisat | 0.058 | 0.294 | 5.07× | 0.215 | 3.71× | ok |
| nlohmann-json | 0.414 | 1.945 | 4.70× | 1.781 | 4.30× | ok |
| pugixml | 0.266 | 1.352 | 5.08× | 1.046 | 3.93× | ok |
| pugixml-tests | 3.494 | 15.015 | 4.30× | 11.899 | 3.41× | ok |
| rapidjson | 0.115 | 0.455 | 3.96× | 0.388 | 3.37× | ok |
| re2 | 2.239 | 10.416 | 4.65× | 6.747 | 3.01× | ok |
| re2-test-re2 | 4.637 | 15.393 | 3.32× | 15.478 | 3.34× | ok |
| re2-test-search | 4.490 | 13.976 | 3.11× | 14.109 | 3.14× | ok |
| tramp3d-v4 | 0.725 | 6.763 | 9.33× | 2.594 | 3.58× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.111 | 0.812 | 7.32× | 0.488 | 4.40× | ok |
| Adobe-C++/loop_unroll | 0.429 | 5.332 | 12.43× | 4.055 | 9.45× | ok |
| Adobe-C++/simple_types_constant_folding | 0.246 | 2.930 | 11.91× | 2.260 | 9.19× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.245 | 2.169 | 8.85× | 1.786 | 7.29× | ok |
| Adobe-C++/stepanov_abstraction | 0.091 | 1.115 | 12.25× | 0.454 | 4.99× | ok |
| Adobe-C++/stepanov_vector | 0.115 | 1.423 | 12.37× | 0.520 | 4.52× | ok |
| Bullet | 5.794 | 37.884 | 6.54× | 26.778 | 4.62× | ok |
| CLAMR | 4.160 | 22.572 | 5.43× | 19.488 | 4.68× | ok |
| CoyoteBench/almabench | 0.032 | 0.149 | 4.66× | 0.113 | 3.53× | ok |
| CoyoteBench/fftbench | 0.121 | 0.415 | 3.43× | 0.410 | 3.39× | ok |
| CoyoteBench/huffbench | 0.038 | 0.195 | 5.13× | 0.141 | 3.71× | ok |
| CoyoteBench/lpbench | 0.038 | 0.191 | 5.03× | 0.205 | 5.39× | ok |
| DOE/HACCKernels | 0.115 | 0.409 | 3.56× | 0.391 | 3.40× | ok |
| DOE/HPCCG | 0.738 | 2.379 | 3.22× | 2.561 | 3.47× | ok |
| DOE/PENNANT | 1.659 | 5.817 | 3.51× | 5.395 | 3.25× | ok |
| DOE/miniFE | 0.878 | 4.258 | 4.85× | 3.667 | 4.18× | ok |
| Misc-C++-EH/spirit | 0.585 | 3.417 | 5.84× | 3.442 | 5.88× | ok |
| Misc-C++-Large/ray | 0.119 | 0.483 | 4.06× | 0.390 | 3.28× | ok |
| Misc-C++-Large/sphereflake | 0.101 | 0.719 | 7.12× | 0.394 | 3.90× | ok |
| Misc-C++/bigfib | 0.152 | 0.563 | 3.70× | 0.558 | 3.67× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.188 | 4.70× | 0.154 | 3.85× | ok |
| Misc-C++/stepanov_container | 0.217 | 0.911 | 4.20× | 0.855 | 3.94× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.216 | 5.68× | 0.175 | 4.61× | ok |
| PAQ8p | 0.293 | 3.764 | 12.85× | 1.630 | 5.56× | ok |
| Prolangs-C++/life | 0.010 | 0.103 | 10.30× | 0.066 | 6.60× | ok |
| Prolangs-C++/ocean | 0.021 | 0.190 | 9.05× | 0.117 | 5.57× | ok |
| Prolangs-C++/primes | 0.007 | 0.035 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.181 | 2.66× | 0.218 | 3.21× | ok |
| Shootout-C++/ackermann | 0.070 | 0.195 | 2.79× | 0.209 | 2.99× | ok |
| Shootout-C++/ary3 | 0.077 | 0.224 | 2.91× | 0.281 | 3.65× | ok |
| Shootout-C++/fibo | 0.082 | 0.186 | 2.27× | 0.212 | 2.59× | ok |
| Shootout-C++/hash | 0.115 | 0.369 | 3.21× | 0.408 | 3.55× | ok |
| Shootout-C++/hash2 | 0.141 | 0.428 | 3.04× | 0.416 | 2.95× | ok |
| Shootout-C++/heapsort | 0.083 | 0.211 | 2.54× | 0.257 | 3.10× | ok |
| Shootout-C++/lists | 0.090 | 0.237 | 2.63× | 0.274 | 3.04× | ok |
| Shootout-C++/lists1 | 0.089 | 0.254 | 2.85× | 0.282 | 3.17× | ok |
| Shootout-C++/matrix | 0.069 | 0.192 | 2.78× | 0.276 | 4.00× | ok |
| Shootout-C++/methcall | 0.081 | 0.183 | 2.26× | 0.209 | 2.58× | ok |
| Shootout-C++/moments | 0.100 | 0.295 | 2.95× | 0.317 | 3.17× | ok |
| Shootout-C++/random | 0.083 | 0.192 | 2.31× | 0.255 | 3.07× | ok |
| Shootout-C++/sieve | 0.092 | 0.243 | 2.64× | 0.289 | 3.14× | ok |
| SmallPT | 0.039 | 0.291 | 7.46× | 0.164 | 4.21× | ok |
| Stanford/Bubblesort | 0.011 | 0.050 | 4.55× | 0.047 | 4.27× | ok |
| Stanford/FloatMM | 0.012 | 0.058 | 4.83× | 0.065 | 5.42× | ok |
| Stanford/Puzzle | 0.020 | 0.117 | 5.85× | 0.109 | 5.45× | ok |
| Stanford/Treesort | 0.013 | 0.080 | 6.15× | 0.051 | 3.92× | ok |
| bg/binarytrees/2 | 0.072 | 0.398 | 5.53× | 0.225 | 3.13× | ok |
| bg/fannkuchredux/3 | 0.038 | 0.116 | 3.05× | 0.109 | 2.87× | ok |
| bg/fasta/1 | 0.056 | 0.153 | 2.73× | 0.164 | 2.93× | ok |
| bg/fasta/2 | 0.056 | 0.158 | 2.82× | 0.181 | 3.23× | ok |
| bg/fasta/3 | 0.087 | 0.224 | 2.57× | 0.267 | 3.07× | ok |
| bg/fasta/4 | 0.077 | 0.183 | 2.38× | 0.246 | 3.19× | ok |
| bg/fasta/6 | 0.149 | 0.434 | 2.91× | 0.465 | 3.12× | ok |
| bg/mandelbrot/0 | 0.178 | 0.584 | 3.28× | 0.650 | 3.65× | ok |
| bg/mandelbrot/2 | 0.086 | 0.253 | 2.94× | 0.293 | 3.41× | ok |
| bg/mandelbrot/3 | 0.098 | 0.236 | 2.41× | 0.283 | 2.89× | ok |
| bg/mandelbrot/5 | 0.048 | 0.133 | 2.77× | 0.145 | 3.02× | ok |
| bg/mandelbrot/7 | 0.057 | 0.179 | 3.14× | 0.161 | 2.82× | ok |
| bg/mandelbrot/9 | 0.055 | 0.176 | 3.20× | 0.162 | 2.95× | ok |
| bg/nbody/1 | 0.039 | 0.158 | 4.05× | 0.160 | 4.10× | ok |
| bg/nbody/2 | 0.033 | 0.118 | 3.58× | 0.124 | 3.76× | ok |
| bg/nbody/3 | 0.029 | 0.116 | 4.00× | 0.107 | 3.69× | ok |
| bg/nbody/6 | 0.038 | 0.152 | 4.00× | 0.185 | 4.87× | ok |
| bg/pidigits/4 | 0.123 | 0.339 | 2.76× | 0.432 | 3.51× | ok |
| bg/pidigits/5 | 0.085 | 0.198 | 2.33× | 0.268 | 3.15× | ok |
| bg/revcomp/1 | 0.092 | 0.244 | 2.65× | 0.277 | 3.01× | ok |
| bg/revcomp/5 | 0.090 | 0.233 | 2.59× | 0.244 | 2.71× | ok |
| bg/spectralnorm/1 | 0.135 | 0.334 | 2.47× | 0.418 | 3.10× | ok |
| box2d | 1.715 | 6.861 | 4.00× | 6.888 | 4.02× | ok |
| fmt | 0.888 | 5.537 | 6.24× | 3.690 | 4.16× | ok |
| hexxagon | 0.292 | 1.051 | 3.60× | 1.123 | 3.85× | ok |
| lambda | 0.118 | 1.034 | 8.76× | 0.563 | 4.77× | ok |
| minisat | 0.140 | 1.017 | 7.26× | 0.669 | 4.78× | ok |
| nlohmann-json | 0.827 | 3.567 | 4.31× | 3.029 | 3.66× | ok |
| pugixml | 0.654 | 5.611 | 8.58× | 4.009 | 6.13× | ok |
| pugixml-tests | 5.097 | 34.893 | 6.85× | 24.435 | 4.79× | ok |
| rapidjson | 0.233 | 1.172 | 5.03× | 0.748 | 3.21× | ok |
| re2 | 2.859 | 18.862 | 6.60× | 10.049 | 3.51× | ok |
| re2-test-re2 | 5.865 | 26.579 | 4.53× | 22.282 | 3.80× | ok |
| re2-test-search | 5.607 | 23.602 | 4.21× | 20.591 | 3.67× | ok |
| tramp3d-v4 | 2.357 | 23.527 | 9.98× | 14.115 | 5.99× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.060 | 0.138 | 2.30× | 0.186 | 3.10× | ok |
| Adobe-C++/loop_unroll | 0.036 | 0.096 | 2.67× | 0.101 | 2.81× | ok |
| Adobe-C++/simple_types_constant_folding | 0.035 | 0.104 | 2.97× | 0.106 | 3.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.093 | 2.74× | 0.118 | 3.47× | ok |
| Adobe-C++/stepanov_abstraction | 0.033 | 0.067 | 2.03× | 0.082 | 2.48× | ok |
| Adobe-C++/stepanov_vector | 0.066 | 0.137 | 2.08× | 0.192 | 2.91× | ok |
| Bullet | 4.676 | 10.939 | 2.34× | 13.899 | 2.97× | ok |
| CLAMR | 2.038 | 5.330 | 2.62× | 7.221 | 3.54× | ok |
| CoyoteBench/almabench | 0.027 | 0.054 | 2.00× | 0.070 | 2.59× | ok |
| CoyoteBench/fftbench | 0.100 | 0.222 | 2.22× | 0.281 | 2.81× | ok |
| CoyoteBench/huffbench | 0.024 | 0.052 | 2.17× | 0.077 | 3.21× | ok |
| CoyoteBench/lpbench | 0.029 | 0.063 | 2.17× | 0.081 | 2.79× | ok |
| DOE/HACCKernels | 0.114 | 0.258 | 2.26× | 0.298 | 2.61× | ok |
| DOE/HPCCG | 0.678 | 1.310 | 1.93× | 2.142 | 3.16× | ok |
| DOE/PENNANT | 1.295 | 3.126 | 2.41× | 3.445 | 2.66× | ok |
| DOE/miniFE | 0.558 | 1.204 | 2.16× | 1.905 | 3.41× | ok |
| Misc-C++-EH/spirit | 0.270 | 0.804 | 2.98× | 1.001 | 3.71× | ok |
| Misc-C++-Large/ray | 0.103 | 0.233 | 2.26× | 0.313 | 3.04× | ok |
| Misc-C++-Large/sphereflake | 0.084 | 0.202 | 2.40× | 0.260 | 3.10× | ok |
| Misc-C++/bigfib | 0.115 | 0.260 | 2.26× | 0.353 | 3.07× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.066 | 2.20× | 0.083 | 2.77× | ok |
| Misc-C++/stepanov_container | 0.149 | 0.339 | 2.28× | 0.446 | 2.99× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.057 | 2.04× | 0.071 | 2.54× | ok |
| PAQ8p | 0.042 | 0.116 | 2.76× | 0.118 | 2.81× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.023 | — | 0.032 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.016 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.076 | 0.160 | 2.11× | 0.192 | 2.53× | ok |
| Shootout-C++/ackermann | 0.066 | 0.157 | 2.38× | 0.188 | 2.85× | ok |
| Shootout-C++/ary3 | 0.074 | 0.171 | 2.31× | 0.237 | 3.20× | ok |
| Shootout-C++/fibo | 0.065 | 0.146 | 2.25× | 0.192 | 2.95× | ok |
| Shootout-C++/hash | 0.094 | 0.204 | 2.17× | 0.260 | 2.77× | ok |
| Shootout-C++/hash2 | 0.101 | 0.221 | 2.19× | 0.298 | 2.95× | ok |
| Shootout-C++/heapsort | 0.082 | 0.185 | 2.26× | 0.225 | 2.74× | ok |
| Shootout-C++/lists | 0.072 | 0.158 | 2.19× | 0.250 | 3.47× | ok |
| Shootout-C++/lists1 | 0.077 | 0.173 | 2.25× | 0.218 | 2.83× | ok |
| Shootout-C++/matrix | 0.063 | 0.142 | 2.25× | 0.178 | 2.83× | ok |
| Shootout-C++/methcall | 0.067 | 0.146 | 2.18× | 0.186 | 2.78× | ok |
| Shootout-C++/moments | 0.085 | 0.185 | 2.18× | 0.225 | 2.65× | ok |
| Shootout-C++/random | 0.079 | 0.169 | 2.14× | 0.251 | 3.18× | ok |
| Shootout-C++/sieve | 0.081 | 0.182 | 2.25× | 0.236 | 2.91× | ok |
| SmallPT | 0.025 | 0.055 | 2.20× | 0.076 | 3.04× | ok |
| Stanford/Bubblesort | 0.008 | 0.021 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.021 | — | 0.028 | — | ok |
| Stanford/Puzzle | 0.008 | 0.023 | — | 0.029 | — | ok |
| Stanford/Treesort | 0.008 | 0.021 | — | 0.029 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.146 | 2.25× | 0.208 | 3.20× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.059 | 1.84× | 0.075 | 2.34× | ok |
| bg/fasta/1 | 0.048 | 0.093 | 1.94× | 0.116 | 2.42× | ok |
| bg/fasta/2 | 0.047 | 0.093 | 1.98× | 0.116 | 2.47× | ok |
| bg/fasta/3 | 0.077 | 0.173 | 2.25× | 0.220 | 2.86× | ok |
| bg/fasta/4 | 0.071 | 0.145 | 2.04× | 0.169 | 2.38× | ok |
| bg/fasta/6 | 0.126 | 0.293 | 2.33× | 0.315 | 2.50× | ok |
| bg/mandelbrot/0 | 0.127 | 0.333 | 2.62× | 0.379 | 2.98× | ok |
| bg/mandelbrot/2 | 0.079 | 0.181 | 2.29× | 0.238 | 3.01× | ok |
| bg/mandelbrot/3 | 0.098 | 0.193 | 1.97× | 0.273 | 2.79× | ok |
| bg/mandelbrot/5 | 0.041 | 0.081 | 1.98× | 0.107 | 2.61× | ok |
| bg/mandelbrot/7 | 0.044 | 0.088 | 2.00× | 0.117 | 2.66× | ok |
| bg/mandelbrot/9 | 0.040 | 0.082 | 2.05× | 0.109 | 2.72× | ok |
| bg/nbody/1 | 0.028 | 0.061 | 2.18× | 0.074 | 2.64× | ok |
| bg/nbody/2 | 0.026 | 0.050 | 1.92× | 0.071 | 2.73× | ok |
| bg/nbody/3 | 0.024 | 0.053 | 2.21× | 0.071 | 2.96× | ok |
| bg/nbody/6 | 0.026 | 0.057 | 2.19× | 0.076 | 2.92× | ok |
| bg/pidigits/4 | 0.115 | 0.269 | 2.34× | 0.336 | 2.92× | ok |
| bg/pidigits/5 | 0.081 | 0.177 | 2.19× | 0.230 | 2.84× | ok |
| bg/revcomp/1 | 0.087 | 0.174 | 2.00× | 0.216 | 2.48× | ok |
| bg/revcomp/5 | 0.079 | 0.161 | 2.04× | 0.192 | 2.43× | ok |
| bg/spectralnorm/1 | 0.117 | 0.237 | 2.03× | 0.326 | 2.79× | ok |
| box2d | 1.359 | 2.868 | 2.11× | 4.149 | 3.05× | ok |
| fmt | 0.443 | 0.979 | 2.21× | 1.641 | 3.70× | ok |
| hexxagon | 0.227 | 0.494 | 2.18× | 0.756 | 3.33× | ok |
| lambda | 0.036 | 0.126 | 3.50× | 0.167 | 4.64× | ok |
| minisat | 0.049 | 0.126 | 2.57× | 0.155 | 3.16× | ok |
| nlohmann-json | 0.346 | 0.866 | 2.50× | 1.350 | 3.90× | ok |
| pugixml | 0.208 | 0.462 | 2.22× | 0.750 | 3.61× | ok |
| pugixml-tests | 2.962 | 7.491 | 2.53× | 9.342 | 3.15× | ok |
| rapidjson | 0.097 | 0.232 | 2.39× | 0.307 | 3.16× | ok |
| re2 | 2.787 | 6.081 | 2.18× | 5.663 | 2.03× | ok |
| re2-test-re2 | 4.140 | 9.993 | 2.41× | 13.121 | 3.17× | ok |
| re2-test-search | 4.141 | 9.230 | 2.23× | 13.025 | 3.15× | ok |
| tramp3d-v4 | 0.601 | 2.392 | 3.98× | 1.511 | 2.51× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
