# Public benchmarks: AMD EPYC

Measured compiler: [`6d448031f`](https://github.com/urustc/urustc/commit/6d448031fa3a478a6fb0a0231d61e738939b31b7) · [CI run](https://github.com/urustc/urustc/actions/runs/50595318597) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 79 | 2.68× | 79 |
| Compile CPU, `-O0` | 3.02× | 78 | 2.87× | 78 |
| Compile CPU, `-O3` | 4.13× | 80 | 3.61× | 80 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.12× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.10× | 81 |
| Run CPU, `-O3` | 1.04× | 80 | 1.05× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.957 to 1.207; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.071 | 0.266 | 3.75× | 0.172 | 2.42× | ok |
| Adobe-C++/loop_unroll | 0.059 | 0.535 | 9.07× | 0.175 | 2.97× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.627 | 10.81× | 0.257 | 4.43× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.049 | 0.445 | 9.08× | 0.226 | 4.61× | ok |
| Adobe-C++/stepanov_abstraction | 0.042 | 0.166 | 3.95× | 0.109 | 2.60× | ok |
| Adobe-C++/stepanov_vector | 0.074 | 0.269 | 3.64× | 0.219 | 2.96× | ok |
| Bullet | 5.074 | 17.248 | 3.40× | 15.001 | 2.96× | ok |
| CLAMR | 2.460 | 9.006 | 3.66× | 7.507 | 3.05× | ok |
| CoyoteBench/almabench | 0.031 | 0.081 | 2.61× | 0.081 | 2.61× | ok |
| CoyoteBench/fftbench | 0.111 | 0.231 | 2.08× | 0.253 | 2.28× | ok |
| CoyoteBench/huffbench | 0.030 | 0.074 | 2.47× | 0.080 | 2.67× | ok |
| CoyoteBench/lpbench | 0.028 | 0.079 | 2.82× | 0.074 | 2.64× | ok |
| DOE/HACCKernels | 0.105 | 0.262 | 2.50× | 0.294 | 2.80× | ok |
| DOE/HPCCG | 0.642 | 1.573 | 2.45× | 2.342 | 3.65× | ok |
| DOE/PENNANT | 1.368 | 3.788 | 2.77× | 4.048 | 2.96× | ok |
| DOE/miniFE | 0.674 | 1.960 | 2.91× | 1.876 | 2.78× | ok |
| Misc-C++-EH/spirit | 0.440 | 2.249 | 5.11× | 1.891 | 4.30× | ok |
| Misc-C++-Large/ray | 0.109 | 0.316 | 2.90× | 0.278 | 2.55× | ok |
| Misc-C++-Large/sphereflake | 0.108 | 0.235 | 2.18× | 0.234 | 2.17× | ok |
| Misc-C++/bigfib | 0.124 | 0.368 | 2.97× | 0.333 | 2.69× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.097 | 3.13× | 0.079 | 2.55× | ok |
| Misc-C++/stepanov_container | 0.164 | 0.557 | 3.40× | 0.541 | 3.30× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.124 | 4.28× | 0.083 | 2.86× | ok |
| PAQ8p | 0.066 | 0.413 | 6.26× | 0.218 | 3.30× | ok |
| Prolangs-C++/life | 0.004 | 0.032 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.066 | 5.08× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.006 | 0.029 | — | 0.032 | — | ok |
| Shootout-C++-EH/except | 0.084 | 0.164 | 1.95× | 0.214 | 2.55× | ok |
| Shootout-C++/ackermann | 0.075 | 0.163 | 2.17× | 0.212 | 2.83× | ok |
| Shootout-C++/ary3 | 0.080 | 0.213 | 2.66× | 0.219 | 2.74× | ok |
| Shootout-C++/fibo | 0.078 | 0.173 | 2.22× | 0.205 | 2.63× | ok |
| Shootout-C++/hash | 0.098 | 0.264 | 2.69× | 0.283 | 2.89× | ok |
| Shootout-C++/hash2 | 0.113 | 0.321 | 2.84× | 0.300 | 2.65× | ok |
| Shootout-C++/heapsort | 0.083 | 0.169 | 2.04× | 0.228 | 2.75× | ok |
| Shootout-C++/lists | 0.084 | 0.192 | 2.29× | 0.216 | 2.57× | ok |
| Shootout-C++/lists1 | 0.082 | 0.214 | 2.61× | 0.227 | 2.77× | ok |
| Shootout-C++/matrix | 0.067 | 0.144 | 2.15× | 0.184 | 2.75× | ok |
| Shootout-C++/methcall | 0.065 | 0.146 | 2.25× | 0.191 | 2.94× | ok |
| Shootout-C++/moments | 0.099 | 0.235 | 2.37× | 0.240 | 2.42× | ok |
| Shootout-C++/random | 0.082 | 0.174 | 2.12× | 0.215 | 2.62× | ok |
| Shootout-C++/sieve | 0.088 | 0.214 | 2.43× | 0.252 | 2.86× | ok |
| SmallPT | 0.027 | 0.083 | 3.07× | 0.085 | 3.15× | ok |
| Stanford/Bubblesort | 0.010 | 0.030 | 3.00× | 0.033 | 3.30× | ok |
| Stanford/FloatMM | 0.010 | 0.030 | 3.00× | 0.035 | 3.50× | ok |
| Stanford/Puzzle | 0.010 | 0.035 | 3.50× | 0.033 | 3.30× | ok |
| Stanford/Treesort | 0.009 | 0.031 | — | 0.031 | — | ok |
| bg/binarytrees/2 | 0.069 | 0.149 | 2.16× | 0.207 | 3.00× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.067 | 2.16× | 0.078 | 2.52× | ok |
| bg/fasta/1 | 0.055 | 0.127 | 2.31× | 0.132 | 2.40× | ok |
| bg/fasta/2 | 0.054 | 0.121 | 2.24× | 0.125 | 2.31× | ok |
| bg/fasta/3 | 0.083 | 0.174 | 2.10× | 0.219 | 2.64× | ok |
| bg/fasta/4 | 0.076 | 0.159 | 2.09× | 0.172 | 2.26× | ok |
| bg/fasta/6 | 0.151 | 0.376 | 2.49× | 0.432 | 2.86× | ok |
| bg/mandelbrot/0 | 0.168 | 0.424 | 2.52× | 0.390 | 2.32× | ok |
| bg/mandelbrot/2 | 0.090 | 0.206 | 2.29× | 0.258 | 2.87× | ok |
| bg/mandelbrot/3 | 0.101 | 0.196 | 1.94× | 0.247 | 2.45× | ok |
| bg/mandelbrot/5 | 0.049 | 0.107 | 2.18× | 0.120 | 2.45× | ok |
| bg/mandelbrot/7 | 0.051 | 0.133 | 2.61× | 0.131 | 2.57× | ok |
| bg/mandelbrot/9 | 0.041 | 0.118 | 2.88× | 0.115 | 2.80× | ok |
| bg/nbody/1 | 0.028 | 0.105 | 3.75× | 0.062 | 2.21× | ok |
| bg/nbody/2 | 0.028 | 0.073 | 2.61× | 0.082 | 2.93× | ok |
| bg/nbody/3 | 0.028 | 0.067 | 2.39× | 0.074 | 2.64× | ok |
| bg/nbody/6 | 0.029 | 0.100 | 3.45× | 0.097 | 3.34× | ok |
| bg/pidigits/4 | 0.123 | 0.282 | 2.29× | 0.332 | 2.70× | ok |
| bg/pidigits/5 | 0.079 | 0.158 | 2.00× | 0.235 | 2.97× | ok |
| bg/revcomp/1 | 0.082 | 0.200 | 2.44× | 0.279 | 3.40× | ok |
| bg/revcomp/5 | 0.074 | 0.190 | 2.57× | 0.201 | 2.72× | ok |
| bg/spectralnorm/1 | 0.115 | 0.265 | 2.30× | 0.303 | 2.63× | ok |
| box2d | 1.623 | 4.424 | 2.73× | 4.628 | 2.85× | ok |
| fmt | 0.584 | 2.257 | 3.86× | 2.049 | 3.51× | ok |
| hexxagon | 0.270 | 0.636 | 2.36× | 0.896 | 3.32× | ok |
| lambda | 0.064 | 0.301 | 4.70× | 0.215 | 3.36× | ok |
| minisat | 0.068 | 0.294 | 4.32× | 0.247 | 3.63× | ok |
| nlohmann-json | 0.425 | 2.144 | 5.04× | 1.680 | 3.95× | ok |
| pugixml | 0.313 | 1.394 | 4.45× | 0.907 | 2.90× | ok |
| pugixml-tests | 3.449 | 14.026 | 4.07× | 10.803 | 3.13× | ok |
| rapidjson | 0.129 | 0.443 | 3.43× | 0.339 | 2.63× | ok |
| re2 | 3.235 | 9.469 | 2.93× | 6.188 | 1.91× | ok |
| re2-test-re2 | 4.894 | 13.887 | 2.84× | 14.708 | 3.01× | ok |
| re2-test-search | 4.344 | 12.947 | 2.98× | 10.823 | 2.49× | ok |
| tramp3d-v4 | 0.651 | 7.917 | 12.16× | 2.282 | 3.51× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.146 | 0.827 | 5.66× | 0.455 | 3.12× | ok |
| Adobe-C++/loop_unroll | 0.414 | 5.120 | 12.37× | 4.289 | 10.36× | ok |
| Adobe-C++/simple_types_constant_folding | 0.221 | 2.776 | 12.56× | 2.175 | 9.84× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.180 | 2.212 | 12.29× | 1.889 | 10.49× | ok |
| Adobe-C++/stepanov_abstraction | 0.091 | 0.887 | 9.75× | 0.433 | 4.76× | ok |
| Adobe-C++/stepanov_vector | 0.140 | 1.314 | 9.39× | 0.540 | 3.86× | ok |
| Bullet | 6.477 | 35.903 | 5.54× | 25.852 | 3.99× | ok |
| CLAMR | 3.965 | 22.309 | 5.63× | 15.804 | 3.99× | ok |
| CoyoteBench/almabench | 0.039 | 0.159 | 4.08× | 0.117 | 3.00× | ok |
| CoyoteBench/fftbench | 0.113 | 0.392 | 3.47× | 0.453 | 4.01× | ok |
| CoyoteBench/huffbench | 0.038 | 0.222 | 5.84× | 0.127 | 3.34× | ok |
| CoyoteBench/lpbench | 0.038 | 0.164 | 4.32× | 0.170 | 4.47× | ok |
| DOE/HACCKernels | 0.114 | 0.338 | 2.96× | 0.358 | 3.14× | ok |
| DOE/HPCCG | 0.696 | 2.152 | 3.09× | 2.544 | 3.66× | ok |
| DOE/PENNANT | 1.793 | 5.463 | 3.05× | 5.282 | 2.95× | ok |
| DOE/miniFE | 0.854 | 4.103 | 4.80× | 3.108 | 3.64× | ok |
| Misc-C++-EH/spirit | 0.602 | 4.084 | 6.78× | 3.013 | 5.00× | ok |
| Misc-C++-Large/ray | 0.113 | 0.458 | 4.05× | 0.398 | 3.52× | ok |
| Misc-C++-Large/sphereflake | 0.097 | 0.681 | 7.02× | 0.388 | 4.00× | ok |
| Misc-C++/bigfib | 0.152 | 0.517 | 3.40× | 0.470 | 3.09× | ok |
| Misc-C++/oopack_v1p8 | 0.036 | 0.165 | 4.58× | 0.155 | 4.31× | ok |
| Misc-C++/stepanov_container | 0.243 | 0.863 | 3.55× | 0.850 | 3.50× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.194 | 4.85× | 0.167 | 4.17× | ok |
| PAQ8p | 0.284 | 3.551 | 12.50× | 1.561 | 5.50× | ok |
| Prolangs-C++/life | 0.011 | 0.097 | 8.82× | 0.067 | 6.09× | ok |
| Prolangs-C++/ocean | 0.024 | 0.223 | 9.29× | 0.121 | 5.04× | ok |
| Prolangs-C++/primes | 0.008 | 0.037 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.087 | 0.196 | 2.25× | 0.227 | 2.61× | ok |
| Shootout-C++/ackermann | 0.084 | 0.218 | 2.60× | 0.208 | 2.48× | ok |
| Shootout-C++/ary3 | 0.088 | 0.224 | 2.55× | 0.292 | 3.32× | ok |
| Shootout-C++/fibo | 0.080 | 0.201 | 2.51× | 0.192 | 2.40× | ok |
| Shootout-C++/hash | 0.107 | 0.344 | 3.21× | 0.368 | 3.44× | ok |
| Shootout-C++/hash2 | 0.125 | 0.433 | 3.46× | 0.394 | 3.15× | ok |
| Shootout-C++/heapsort | 0.087 | 0.209 | 2.40× | 0.234 | 2.69× | ok |
| Shootout-C++/lists | 0.081 | 0.216 | 2.67× | 0.240 | 2.96× | ok |
| Shootout-C++/lists1 | 0.090 | 0.265 | 2.94× | 0.266 | 2.96× | ok |
| Shootout-C++/matrix | 0.073 | 0.187 | 2.56× | 0.276 | 3.78× | ok |
| Shootout-C++/methcall | 0.068 | 0.179 | 2.63× | 0.200 | 2.94× | ok |
| Shootout-C++/moments | 0.104 | 0.291 | 2.80× | 0.298 | 2.87× | ok |
| Shootout-C++/random | 0.086 | 0.202 | 2.35× | 0.223 | 2.59× | ok |
| Shootout-C++/sieve | 0.101 | 0.225 | 2.23× | 0.267 | 2.64× | ok |
| SmallPT | 0.039 | 0.252 | 6.46× | 0.160 | 4.10× | ok |
| Stanford/Bubblesort | 0.012 | 0.054 | 4.50× | 0.049 | 4.08× | ok |
| Stanford/FloatMM | 0.014 | 0.062 | 4.43× | 0.064 | 4.57× | ok |
| Stanford/Puzzle | 0.020 | 0.102 | 5.10× | 0.103 | 5.15× | ok |
| Stanford/Treesort | 0.014 | 0.078 | 5.57× | 0.053 | 3.79× | ok |
| bg/binarytrees/2 | 0.083 | 0.364 | 4.39× | 0.222 | 2.67× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.121 | 3.36× | 0.111 | 3.08× | ok |
| bg/fasta/1 | 0.062 | 0.154 | 2.48× | 0.160 | 2.58× | ok |
| bg/fasta/2 | 0.069 | 0.167 | 2.42× | 0.164 | 2.38× | ok |
| bg/fasta/3 | 0.086 | 0.215 | 2.50× | 0.260 | 3.02× | ok |
| bg/fasta/4 | 0.079 | 0.182 | 2.30× | 0.204 | 2.58× | ok |
| bg/fasta/6 | 0.150 | 0.417 | 2.78× | 0.499 | 3.33× | ok |
| bg/mandelbrot/0 | 0.177 | 0.615 | 3.47× | 0.621 | 3.51× | ok |
| bg/mandelbrot/2 | 0.103 | 0.263 | 2.55× | 0.299 | 2.90× | ok |
| bg/mandelbrot/3 | 0.112 | 0.238 | 2.12× | 0.282 | 2.52× | ok |
| bg/mandelbrot/5 | 0.058 | 0.154 | 2.66× | 0.141 | 2.43× | ok |
| bg/mandelbrot/7 | 0.058 | 0.185 | 3.19× | 0.158 | 2.72× | ok |
| bg/mandelbrot/9 | 0.049 | 0.179 | 3.65× | 0.152 | 3.10× | ok |
| bg/nbody/1 | 0.034 | 0.160 | 4.71× | 0.151 | 4.44× | ok |
| bg/nbody/2 | 0.034 | 0.120 | 3.53× | 0.109 | 3.21× | ok |
| bg/nbody/3 | 0.032 | 0.122 | 3.81× | 0.101 | 3.16× | ok |
| bg/nbody/6 | 0.037 | 0.156 | 4.22× | 0.159 | 4.30× | ok |
| bg/pidigits/4 | 0.125 | 0.341 | 2.73× | 0.372 | 2.98× | ok |
| bg/pidigits/5 | 0.082 | 0.188 | 2.29× | 0.267 | 3.26× | ok |
| bg/revcomp/1 | 0.088 | 0.257 | 2.92× | 0.306 | 3.48× | ok |
| bg/revcomp/5 | 0.082 | 0.219 | 2.67× | 0.233 | 2.84× | ok |
| bg/spectralnorm/1 | 0.127 | 0.327 | 2.57× | 0.362 | 2.85× | ok |
| box2d | 1.869 | 6.999 | 3.74× | 6.455 | 3.45× | ok |
| fmt | 1.018 | 4.797 | 4.71× | 4.420 | 4.34× | ok |
| hexxagon | 0.315 | 1.017 | 3.23× | 1.198 | 3.80× | ok |
| lambda | 0.119 | 1.118 | 9.39× | 0.526 | 4.42× | ok |
| minisat | 0.157 | 1.075 | 6.85× | 0.674 | 4.29× | ok |
| nlohmann-json | 0.725 | 3.235 | 4.46× | 2.735 | 3.77× | ok |
| pugixml | 0.721 | 5.731 | 7.95× | 3.613 | 5.01× | ok |
| pugixml-tests | 4.867 | 32.016 | 6.58× | 22.042 | 4.53× | ok |
| rapidjson | 0.207 | 1.100 | 5.31× | 0.634 | 3.06× | ok |
| re2 | 3.085 | 16.668 | 5.40× | 8.987 | 2.91× | ok |
| re2-test-re2 | 5.745 | 25.499 | 4.44× | 20.826 | 3.63× | ok |
| re2-test-search | 5.866 | 24.104 | 4.11× | 15.136 | 2.58× | ok |
| tramp3d-v4 | 2.048 | 15.407 | 7.52× | 12.358 | 6.03× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.065 | 0.139 | 2.14× | 0.149 | 2.29× | ok |
| Adobe-C++/loop_unroll | 0.042 | 0.099 | 2.36× | 0.099 | 2.36× | ok |
| Adobe-C++/simple_types_constant_folding | 0.039 | 0.101 | 2.59× | 0.114 | 2.92× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.092 | 2.49× | 0.110 | 2.97× | ok |
| Adobe-C++/stepanov_abstraction | 0.033 | 0.074 | 2.24× | 0.084 | 2.55× | ok |
| Adobe-C++/stepanov_vector | 0.070 | 0.125 | 1.79× | 0.205 | 2.93× | ok |
| Bullet | 4.516 | 10.617 | 2.35× | 13.095 | 2.90× | ok |
| CLAMR | 2.081 | 4.758 | 2.29× | 5.882 | 2.83× | ok |
| CoyoteBench/almabench | 0.030 | 0.068 | 2.27× | 0.073 | 2.43× | ok |
| CoyoteBench/fftbench | 0.118 | 0.212 | 1.80× | 0.271 | 2.30× | ok |
| CoyoteBench/huffbench | 0.030 | 0.061 | 2.03× | 0.073 | 2.43× | ok |
| CoyoteBench/lpbench | 0.027 | 0.065 | 2.41× | 0.070 | 2.59× | ok |
| DOE/HACCKernels | 0.103 | 0.227 | 2.20× | 0.266 | 2.58× | ok |
| DOE/HPCCG | 0.605 | 1.365 | 2.26× | 2.008 | 3.32× | ok |
| DOE/PENNANT | 1.444 | 2.932 | 2.03× | 3.605 | 2.50× | ok |
| DOE/miniFE | 0.630 | 1.339 | 2.13× | 1.666 | 2.64× | ok |
| Misc-C++-EH/spirit | 0.345 | 0.809 | 2.34× | 1.363 | 3.95× | ok |
| Misc-C++-Large/ray | 0.104 | 0.231 | 2.22× | 0.247 | 2.38× | ok |
| Misc-C++-Large/sphereflake | 0.090 | 0.177 | 1.97× | 0.220 | 2.44× | ok |
| Misc-C++/bigfib | 0.116 | 0.245 | 2.11× | 0.298 | 2.57× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.070 | 2.33× | 0.070 | 2.33× | ok |
| Misc-C++/stepanov_container | 0.142 | 0.331 | 2.33× | 0.453 | 3.19× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.074 | 2.74× | 0.073 | 2.70× | ok |
| PAQ8p | 0.044 | 0.116 | 2.64× | 0.125 | 2.84× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.023 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.026 | 2.36× | 0.040 | 3.64× | ok |
| Prolangs-C++/primes | 0.006 | 0.019 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.083 | 0.161 | 1.94× | 0.202 | 2.43× | ok |
| Shootout-C++/ackermann | 0.075 | 0.163 | 2.17× | 0.200 | 2.67× | ok |
| Shootout-C++/ary3 | 0.076 | 0.186 | 2.45× | 0.224 | 2.95× | ok |
| Shootout-C++/fibo | 0.079 | 0.168 | 2.13× | 0.189 | 2.39× | ok |
| Shootout-C++/hash | 0.091 | 0.199 | 2.19× | 0.256 | 2.81× | ok |
| Shootout-C++/hash2 | 0.107 | 0.232 | 2.17× | 0.258 | 2.41× | ok |
| Shootout-C++/heapsort | 0.084 | 0.172 | 2.05× | 0.216 | 2.57× | ok |
| Shootout-C++/lists | 0.081 | 0.156 | 1.93× | 0.199 | 2.46× | ok |
| Shootout-C++/lists1 | 0.080 | 0.173 | 2.16× | 0.201 | 2.51× | ok |
| Shootout-C++/matrix | 0.066 | 0.142 | 2.15× | 0.176 | 2.67× | ok |
| Shootout-C++/methcall | 0.064 | 0.143 | 2.23× | 0.178 | 2.78× | ok |
| Shootout-C++/moments | 0.095 | 0.185 | 1.95× | 0.220 | 2.32× | ok |
| Shootout-C++/random | 0.084 | 0.180 | 2.14× | 0.208 | 2.48× | ok |
| Shootout-C++/sieve | 0.084 | 0.173 | 2.06× | 0.241 | 2.87× | ok |
| SmallPT | 0.025 | 0.057 | 2.28× | 0.075 | 3.00× | ok |
| Stanford/Bubblesort | 0.010 | 0.025 | 2.50× | 0.032 | 3.20× | ok |
| Stanford/FloatMM | 0.012 | 0.025 | 2.08× | 0.032 | 2.67× | ok |
| Stanford/Puzzle | 0.010 | 0.026 | 2.60× | 0.031 | 3.10× | ok |
| Stanford/Treesort | 0.010 | 0.024 | 2.40× | 0.030 | 3.00× | ok |
| bg/binarytrees/2 | 0.069 | 0.142 | 2.06× | 0.205 | 2.97× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.056 | 1.81× | 0.073 | 2.35× | ok |
| bg/fasta/1 | 0.053 | 0.099 | 1.87× | 0.121 | 2.28× | ok |
| bg/fasta/2 | 0.050 | 0.096 | 1.92× | 0.114 | 2.28× | ok |
| bg/fasta/3 | 0.080 | 0.164 | 2.05× | 0.207 | 2.59× | ok |
| bg/fasta/4 | 0.073 | 0.165 | 2.26× | 0.168 | 2.30× | ok |
| bg/fasta/6 | 0.130 | 0.266 | 2.05× | 0.369 | 2.84× | ok |
| bg/mandelbrot/0 | 0.145 | 0.291 | 2.01× | 0.355 | 2.45× | ok |
| bg/mandelbrot/2 | 0.086 | 0.186 | 2.16× | 0.233 | 2.71× | ok |
| bg/mandelbrot/3 | 0.098 | 0.189 | 1.93× | 0.235 | 2.40× | ok |
| bg/mandelbrot/5 | 0.045 | 0.095 | 2.11× | 0.121 | 2.69× | ok |
| bg/mandelbrot/7 | 0.047 | 0.096 | 2.04× | 0.111 | 2.36× | ok |
| bg/mandelbrot/9 | 0.039 | 0.080 | 2.05× | 0.097 | 2.49× | ok |
| bg/nbody/1 | 0.027 | 0.064 | 2.37× | 0.056 | 2.07× | ok |
| bg/nbody/2 | 0.028 | 0.057 | 2.04× | 0.076 | 2.71× | ok |
| bg/nbody/3 | 0.027 | 0.060 | 2.22× | 0.069 | 2.56× | ok |
| bg/nbody/6 | 0.028 | 0.060 | 2.14× | 0.072 | 2.57× | ok |
| bg/pidigits/4 | 0.121 | 0.257 | 2.12× | 0.302 | 2.50× | ok |
| bg/pidigits/5 | 0.075 | 0.152 | 2.03× | 0.194 | 2.59× | ok |
| bg/revcomp/1 | 0.079 | 0.167 | 2.11× | 0.223 | 2.82× | ok |
| bg/revcomp/5 | 0.072 | 0.149 | 2.07× | 0.186 | 2.58× | ok |
| bg/spectralnorm/1 | 0.109 | 0.236 | 2.17× | 0.301 | 2.76× | ok |
| box2d | 1.555 | 2.996 | 1.93× | 4.189 | 2.69× | ok |
| fmt | 0.502 | 0.906 | 1.80× | 1.605 | 3.20× | ok |
| hexxagon | 0.267 | 0.569 | 2.13× | 0.758 | 2.84× | ok |
| lambda | 0.050 | 0.137 | 2.74× | 0.160 | 3.20× | ok |
| minisat | 0.057 | 0.133 | 2.33× | 0.179 | 3.14× | ok |
| nlohmann-json | 0.337 | 0.941 | 2.79× | 1.465 | 4.35× | ok |
| pugixml | 0.238 | 0.569 | 2.39× | 0.659 | 2.77× | ok |
| pugixml-tests | 2.937 | 7.534 | 2.57× | 9.202 | 3.13× | ok |
| rapidjson | 0.101 | 0.234 | 2.32× | 0.261 | 2.58× | ok |
| re2 | 2.928 | 6.404 | 2.19× | 5.180 | 1.77× | ok |
| re2-test-re2 | 4.361 | 8.627 | 1.98× | 12.766 | 2.93× | ok |
| re2-test-search | 4.339 | 9.439 | 2.18× | 11.803 | 2.72× | ok |
| tramp3d-v4 | 0.432 | 2.146 | 4.97× | 1.295 | 3.00× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
