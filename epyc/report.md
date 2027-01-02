# Public benchmarks: AMD EPYC

Measured compiler: [`8b8e6589a`](https://github.com/urustc/urustc/commit/8b8e6589a3fe8eaead29fdce0417304328537a32) · [CI run](https://github.com/urustc/urustc/actions/runs/53243962393) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.26× | 79 | 3.28× | 79 |
| Compile CPU, `-O0` | 3.02× | 79 | 3.52× | 79 |
| Compile CPU, `-O3` | 4.14× | 81 | 4.15× | 81 |
| Compile peak RSS, `-O0` | 1.42× | 81 | 2.27× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.41× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.19× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.981 to 1.025; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.105 | 0.398 | 3.79× | 0.332 | 3.16× | ok |
| Adobe-C++/loop_unroll | 0.084 | 0.812 | 9.67× | 0.356 | 4.24× | ok |
| Adobe-C++/simple_types_constant_folding | 0.098 | 0.932 | 9.51× | 0.445 | 4.54× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.080 | 0.679 | 8.49× | 0.495 | 6.19× | ok |
| Adobe-C++/stepanov_abstraction | 0.070 | 0.280 | 4.00× | 0.205 | 2.93× | ok |
| Adobe-C++/stepanov_vector | 0.103 | 0.399 | 3.87× | 0.365 | 3.54× | ok |
| Bullet | 7.181 | 27.301 | 3.80× | 28.431 | 3.96× | ok |
| CLAMR | 3.507 | 13.588 | 3.87× | 13.555 | 3.87× | ok |
| CoyoteBench/almabench | 0.046 | 0.121 | 2.63× | 0.134 | 2.91× | ok |
| CoyoteBench/fftbench | 0.191 | 0.371 | 1.94× | 0.769 | 4.03× | ok |
| CoyoteBench/huffbench | 0.043 | 0.104 | 2.42× | 0.177 | 4.12× | ok |
| CoyoteBench/lpbench | 0.058 | 0.131 | 2.26× | 0.131 | 2.26× | ok |
| DOE/HACCKernels | 0.178 | 0.387 | 2.17× | 0.585 | 3.29× | ok |
| DOE/HPCCG | 0.973 | 2.375 | 2.44× | 3.322 | 3.41× | ok |
| DOE/PENNANT | 2.335 | 5.773 | 2.47× | 6.876 | 2.94× | ok |
| DOE/miniFE | 1.069 | 3.020 | 2.83× | 3.905 | 3.65× | ok |
| Misc-C++-EH/spirit | 0.684 | 3.498 | 5.11× | 3.578 | 5.23× | ok |
| Misc-C++-Large/ray | 0.168 | 0.465 | 2.77× | 0.579 | 3.45× | ok |
| Misc-C++-Large/sphereflake | 0.163 | 0.391 | 2.40× | 0.546 | 3.35× | ok |
| Misc-C++/bigfib | 0.175 | 0.581 | 3.32× | 0.775 | 4.43× | ok |
| Misc-C++/oopack_v1p8 | 0.056 | 0.157 | 2.80× | 0.150 | 2.68× | ok |
| Misc-C++/stepanov_container | 0.250 | 0.767 | 3.07× | 0.956 | 3.82× | ok |
| Misc-C++/stepanov_v1p2 | 0.061 | 0.193 | 3.16× | 0.165 | 2.70× | ok |
| PAQ8p | 0.109 | 0.722 | 6.62× | 0.449 | 4.12× | ok |
| Prolangs-C++/life | 0.005 | 0.045 | — | 0.041 | — | ok |
| Prolangs-C++/ocean | 0.018 | 0.094 | 5.22× | 0.076 | 4.22× | ok |
| Prolangs-C++/primes | 0.008 | 0.034 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.117 | 0.256 | 2.19× | 0.406 | 3.47× | ok |
| Shootout-C++/ackermann | 0.105 | 0.252 | 2.40× | 0.347 | 3.30× | ok |
| Shootout-C++/ary3 | 0.125 | 0.284 | 2.27× | 0.406 | 3.25× | ok |
| Shootout-C++/fibo | 0.103 | 0.230 | 2.23× | 0.373 | 3.62× | ok |
| Shootout-C++/hash | 0.158 | 0.392 | 2.48× | 0.709 | 4.49× | ok |
| Shootout-C++/hash2 | 0.150 | 0.554 | 3.69× | 0.511 | 3.41× | ok |
| Shootout-C++/heapsort | 0.131 | 0.270 | 2.06× | 0.429 | 3.27× | ok |
| Shootout-C++/lists | 0.116 | 0.316 | 2.72× | 0.399 | 3.44× | ok |
| Shootout-C++/lists1 | 0.132 | 0.330 | 2.50× | 0.442 | 3.35× | ok |
| Shootout-C++/matrix | 0.107 | 0.231 | 2.16× | 0.342 | 3.20× | ok |
| Shootout-C++/methcall | 0.105 | 0.236 | 2.25× | 0.350 | 3.33× | ok |
| Shootout-C++/moments | 0.142 | 0.362 | 2.55× | 0.447 | 3.15× | ok |
| Shootout-C++/random | 0.130 | 0.268 | 2.06× | 0.431 | 3.32× | ok |
| Shootout-C++/sieve | 0.139 | 0.311 | 2.24× | 0.456 | 3.28× | ok |
| SmallPT | 0.041 | 0.132 | 3.22× | 0.151 | 3.68× | ok |
| Stanford/Bubblesort | 0.013 | 0.039 | 3.00× | 0.046 | 3.54× | ok |
| Stanford/FloatMM | 0.013 | 0.040 | 3.08× | 0.047 | 3.62× | ok |
| Stanford/Puzzle | 0.015 | 0.052 | 3.47× | 0.052 | 3.47× | ok |
| Stanford/Treesort | 0.014 | 0.043 | 3.07× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.110 | 0.239 | 2.17× | 0.370 | 3.36× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.115 | 2.35× | 0.140 | 2.86× | ok |
| bg/fasta/1 | 0.077 | 0.185 | 2.40× | 0.251 | 3.26× | ok |
| bg/fasta/2 | 0.087 | 0.188 | 2.16× | 0.240 | 2.76× | ok |
| bg/fasta/3 | 0.127 | 0.279 | 2.20× | 0.418 | 3.29× | ok |
| bg/fasta/4 | 0.123 | 0.240 | 1.95× | 0.330 | 2.68× | ok |
| bg/fasta/6 | 0.203 | 0.600 | 2.96× | 0.841 | 4.14× | ok |
| bg/mandelbrot/0 | 0.229 | 0.682 | 2.98× | 0.829 | 3.62× | ok |
| bg/mandelbrot/2 | 0.144 | 0.344 | 2.39× | 0.467 | 3.24× | ok |
| bg/mandelbrot/3 | 0.138 | 0.300 | 2.17× | 0.448 | 3.25× | ok |
| bg/mandelbrot/5 | 0.070 | 0.161 | 2.30× | 0.211 | 3.01× | ok |
| bg/mandelbrot/7 | 0.071 | 0.186 | 2.62× | 0.226 | 3.18× | ok |
| bg/mandelbrot/9 | 0.066 | 0.167 | 2.53× | 0.208 | 3.15× | ok |
| bg/nbody/1 | 0.043 | 0.150 | 3.49× | 0.153 | 3.56× | ok |
| bg/nbody/2 | 0.040 | 0.101 | 2.53× | 0.149 | 3.73× | ok |
| bg/nbody/3 | 0.039 | 0.100 | 2.56× | 0.120 | 3.08× | ok |
| bg/nbody/6 | 0.057 | 0.154 | 2.70× | 0.209 | 3.67× | ok |
| bg/pidigits/4 | 0.195 | 0.491 | 2.52× | 0.727 | 3.73× | ok |
| bg/pidigits/5 | 0.108 | 0.237 | 2.19× | 0.452 | 4.19× | ok |
| bg/revcomp/1 | 0.175 | 0.315 | 1.80× | 0.426 | 2.43× | ok |
| bg/revcomp/5 | 0.133 | 0.291 | 2.19× | 0.453 | 3.41× | ok |
| bg/spectralnorm/1 | 0.197 | 0.477 | 2.42× | 0.690 | 3.50× | ok |
| box2d | 2.406 | 6.681 | 2.78× | 7.831 | 3.25× | ok |
| fmt | 0.734 | 3.688 | 5.02× | 3.613 | 4.92× | ok |
| hexxagon | 0.435 | 1.125 | 2.59× | 1.419 | 3.26× | ok |
| lambda | 0.091 | 0.438 | 4.81× | 0.318 | 3.49× | ok |
| minisat | 0.105 | 0.427 | 4.07× | 0.384 | 3.66× | ok |
| nlohmann-json | 0.564 | 2.596 | 4.60× | 3.213 | 5.70× | ok |
| pugixml | 0.387 | 1.984 | 5.13× | 1.794 | 4.64× | ok |
| pugixml-tests | 5.885 | 22.442 | 3.81× | 23.631 | 4.02× | ok |
| rapidjson | 0.192 | 0.712 | 3.71× | 0.651 | 3.39× | ok |
| re2 | 5.273 | 15.658 | 2.97× | 11.965 | 2.27× | ok |
| re2-test-re2 | 8.041 | 22.566 | 2.81× | 29.436 | 3.66× | ok |
| re2-test-search | 7.147 | 21.325 | 2.98× | 27.039 | 3.78× | ok |
| tramp3d-v4 | 1.011 | 12.668 | 12.53× | 4.752 | 4.70× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.168 | 1.295 | 7.71× | 0.989 | 5.89× | ok |
| Adobe-C++/loop_unroll | 0.713 | 7.745 | 10.86× | 6.233 | 8.74× | ok |
| Adobe-C++/simple_types_constant_folding | 0.404 | 4.125 | 10.21× | 3.409 | 8.44× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.339 | 3.183 | 9.39× | 2.754 | 8.12× | ok |
| Adobe-C++/stepanov_abstraction | 0.159 | 1.662 | 10.45× | 0.808 | 5.08× | ok |
| Adobe-C++/stepanov_vector | 0.185 | 1.833 | 9.91× | 1.169 | 6.32× | ok |
| Bullet | 9.779 | 52.179 | 5.34× | 41.320 | 4.23× | ok |
| CLAMR | 5.882 | 33.445 | 5.69× | 27.855 | 4.74× | ok |
| CoyoteBench/almabench | 0.051 | 0.226 | 4.43× | 0.186 | 3.65× | ok |
| CoyoteBench/fftbench | 0.201 | 0.708 | 3.52× | 0.972 | 4.84× | ok |
| CoyoteBench/huffbench | 0.054 | 0.315 | 5.83× | 0.210 | 3.89× | ok |
| CoyoteBench/lpbench | 0.073 | 0.309 | 4.23× | 0.276 | 3.78× | ok |
| DOE/HACCKernels | 0.188 | 0.682 | 3.63× | 0.678 | 3.61× | ok |
| DOE/HPCCG | 1.036 | 3.313 | 3.20× | 3.811 | 3.68× | ok |
| DOE/PENNANT | 2.514 | 8.534 | 3.39× | 9.331 | 3.71× | ok |
| DOE/miniFE | 1.359 | 5.952 | 4.38× | 6.578 | 4.84× | ok |
| Misc-C++-EH/spirit | 0.912 | 5.523 | 6.06× | 4.725 | 5.18× | ok |
| Misc-C++-Large/ray | 0.194 | 0.708 | 3.65× | 0.705 | 3.63× | ok |
| Misc-C++-Large/sphereflake | 0.172 | 1.163 | 6.76× | 0.772 | 4.49× | ok |
| Misc-C++/bigfib | 0.210 | 0.770 | 3.67× | 0.963 | 4.59× | ok |
| Misc-C++/oopack_v1p8 | 0.056 | 0.294 | 5.25× | 0.245 | 4.38× | ok |
| Misc-C++/stepanov_container | 0.323 | 1.278 | 3.96× | 1.702 | 5.27× | ok |
| Misc-C++/stepanov_v1p2 | 0.064 | 0.288 | 4.50× | 0.287 | 4.48× | ok |
| PAQ8p | 0.459 | 6.106 | 13.30× | 2.776 | 6.05× | ok |
| Prolangs-C++/life | 0.015 | 0.141 | 9.40× | 0.096 | 6.40× | ok |
| Prolangs-C++/ocean | 0.035 | 0.288 | 8.23× | 0.178 | 5.09× | ok |
| Prolangs-C++/primes | 0.011 | 0.051 | 4.64× | 0.049 | 4.45× | ok |
| Shootout-C++-EH/except | 0.120 | 0.299 | 2.49× | 0.421 | 3.51× | ok |
| Shootout-C++/ackermann | 0.109 | 0.309 | 2.83× | 0.362 | 3.32× | ok |
| Shootout-C++/ary3 | 0.162 | 0.355 | 2.19× | 0.464 | 2.86× | ok |
| Shootout-C++/fibo | 0.106 | 0.283 | 2.67× | 0.366 | 3.45× | ok |
| Shootout-C++/hash | 0.177 | 0.563 | 3.18× | 0.681 | 3.85× | ok |
| Shootout-C++/hash2 | 0.176 | 0.613 | 3.48× | 0.708 | 4.02× | ok |
| Shootout-C++/heapsort | 0.139 | 0.316 | 2.27× | 0.447 | 3.22× | ok |
| Shootout-C++/lists | 0.136 | 0.347 | 2.55× | 0.434 | 3.19× | ok |
| Shootout-C++/lists1 | 0.143 | 0.386 | 2.70× | 0.497 | 3.48× | ok |
| Shootout-C++/matrix | 0.115 | 0.304 | 2.64× | 0.493 | 4.29× | ok |
| Shootout-C++/methcall | 0.112 | 0.268 | 2.39× | 0.367 | 3.28× | ok |
| Shootout-C++/moments | 0.155 | 0.444 | 2.86× | 0.665 | 4.29× | ok |
| Shootout-C++/random | 0.134 | 0.404 | 3.01× | 0.468 | 3.49× | ok |
| Shootout-C++/sieve | 0.138 | 0.351 | 2.54× | 0.551 | 3.99× | ok |
| SmallPT | 0.061 | 0.458 | 7.51× | 0.247 | 4.05× | ok |
| Stanford/Bubblesort | 0.016 | 0.075 | 4.69× | 0.068 | 4.25× | ok |
| Stanford/FloatMM | 0.019 | 0.086 | 4.53× | 0.096 | 5.05× | ok |
| Stanford/Puzzle | 0.031 | 0.177 | 5.71× | 0.171 | 5.52× | ok |
| Stanford/Treesort | 0.020 | 0.118 | 5.90× | 0.075 | 3.75× | ok |
| bg/binarytrees/2 | 0.115 | 0.630 | 5.48× | 0.391 | 3.40× | ok |
| bg/fannkuchredux/3 | 0.055 | 0.182 | 3.31× | 0.183 | 3.33× | ok |
| bg/fasta/1 | 0.086 | 0.233 | 2.71× | 0.279 | 3.24× | ok |
| bg/fasta/2 | 0.090 | 0.234 | 2.60× | 0.301 | 3.34× | ok |
| bg/fasta/3 | 0.148 | 0.335 | 2.26× | 0.478 | 3.23× | ok |
| bg/fasta/4 | 0.151 | 0.280 | 1.85× | 0.472 | 3.13× | ok |
| bg/fasta/6 | 0.218 | 0.647 | 2.97× | 0.831 | 3.81× | ok |
| bg/mandelbrot/0 | 0.256 | 0.993 | 3.88× | 1.054 | 4.12× | ok |
| bg/mandelbrot/2 | 0.183 | 0.516 | 2.82× | 0.514 | 2.81× | ok |
| bg/mandelbrot/3 | 0.140 | 0.345 | 2.46× | 0.484 | 3.46× | ok |
| bg/mandelbrot/5 | 0.073 | 0.218 | 2.99× | 0.246 | 3.37× | ok |
| bg/mandelbrot/7 | 0.081 | 0.283 | 3.49× | 0.280 | 3.46× | ok |
| bg/mandelbrot/9 | 0.074 | 0.262 | 3.54× | 0.261 | 3.53× | ok |
| bg/nbody/1 | 0.054 | 0.224 | 4.15× | 0.281 | 5.20× | ok |
| bg/nbody/2 | 0.052 | 0.185 | 3.56× | 0.214 | 4.12× | ok |
| bg/nbody/3 | 0.046 | 0.170 | 3.70× | 0.158 | 3.43× | ok |
| bg/nbody/6 | 0.070 | 0.247 | 3.53× | 0.280 | 4.00× | ok |
| bg/pidigits/4 | 0.249 | 0.509 | 2.04× | 0.745 | 2.99× | ok |
| bg/pidigits/5 | 0.128 | 0.280 | 2.19× | 0.409 | 3.20× | ok |
| bg/revcomp/1 | 0.179 | 0.358 | 2.00× | 0.554 | 3.09× | ok |
| bg/revcomp/5 | 0.140 | 0.336 | 2.40× | 0.562 | 4.01× | ok |
| bg/spectralnorm/1 | 0.235 | 0.496 | 2.11× | 0.774 | 3.29× | ok |
| box2d | 3.008 | 11.499 | 3.82× | 11.893 | 3.95× | ok |
| fmt | 1.449 | 7.468 | 5.15× | 6.582 | 4.54× | ok |
| hexxagon | 0.418 | 1.758 | 4.21× | 1.618 | 3.87× | ok |
| lambda | 0.195 | 1.671 | 8.57× | 0.749 | 3.84× | ok |
| minisat | 0.231 | 1.287 | 5.57× | 1.061 | 4.59× | ok |
| nlohmann-json | 0.956 | 4.258 | 4.45× | 4.936 | 5.16× | ok |
| pugixml | 0.971 | 7.924 | 8.16× | 6.042 | 6.22× | ok |
| pugixml-tests | 8.095 | 50.761 | 6.27× | 41.459 | 5.12× | ok |
| rapidjson | 0.336 | 1.702 | 5.07× | 1.226 | 3.65× | ok |
| re2 | 4.833 | 25.191 | 5.21× | 16.421 | 3.40× | ok |
| re2-test-re2 | 9.423 | 40.897 | 4.34× | 40.810 | 4.33× | ok |
| re2-test-search | 10.000 | 37.466 | 3.75× | 35.631 | 3.56× | ok |
| tramp3d-v4 | 2.991 | 26.036 | 8.70× | 19.957 | 6.67× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.099 | 0.225 | 2.27× | 0.285 | 2.88× | ok |
| Adobe-C++/loop_unroll | 0.055 | 0.169 | 3.07× | 0.206 | 3.75× | ok |
| Adobe-C++/simple_types_constant_folding | 0.064 | 0.177 | 2.77× | 0.222 | 3.47× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.057 | 0.164 | 2.88× | 0.281 | 4.93× | ok |
| Adobe-C++/stepanov_abstraction | 0.056 | 0.109 | 1.95× | 0.154 | 2.75× | ok |
| Adobe-C++/stepanov_vector | 0.107 | 0.190 | 1.78× | 0.295 | 2.76× | ok |
| Bullet | 6.582 | 17.183 | 2.61× | 25.428 | 3.86× | ok |
| CLAMR | 3.691 | 8.101 | 2.19× | 10.907 | 2.96× | ok |
| CoyoteBench/almabench | 0.045 | 0.113 | 2.51× | 0.124 | 2.76× | ok |
| CoyoteBench/fftbench | 0.185 | 0.336 | 1.82× | 0.724 | 3.91× | ok |
| CoyoteBench/huffbench | 0.042 | 0.090 | 2.14× | 0.196 | 4.67× | ok |
| CoyoteBench/lpbench | 0.056 | 0.122 | 2.18× | 0.150 | 2.68× | ok |
| DOE/HACCKernels | 0.180 | 0.347 | 1.93× | 0.548 | 3.04× | ok |
| DOE/HPCCG | 0.937 | 2.216 | 2.36× | 3.110 | 3.32× | ok |
| DOE/PENNANT | 2.231 | 4.340 | 1.95× | 6.282 | 2.82× | ok |
| DOE/miniFE | 1.006 | 1.903 | 1.89× | 3.382 | 3.36× | ok |
| Misc-C++-EH/spirit | 0.623 | 1.289 | 2.07× | 2.322 | 3.73× | ok |
| Misc-C++-Large/ray | 0.162 | 0.381 | 2.35× | 0.613 | 3.78× | ok |
| Misc-C++-Large/sphereflake | 0.165 | 0.366 | 2.22× | 0.515 | 3.12× | ok |
| Misc-C++/bigfib | 0.158 | 0.406 | 2.57× | 0.551 | 3.49× | ok |
| Misc-C++/oopack_v1p8 | 0.056 | 0.118 | 2.11× | 0.137 | 2.45× | ok |
| Misc-C++/stepanov_container | 0.228 | 0.471 | 2.07× | 0.818 | 3.59× | ok |
| Misc-C++/stepanov_v1p2 | 0.058 | 0.113 | 1.95× | 0.138 | 2.38× | ok |
| PAQ8p | 0.083 | 0.222 | 2.67× | 0.296 | 3.57× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.036 | 2.40× | 0.052 | 3.47× | ok |
| Prolangs-C++/primes | 0.008 | 0.025 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.117 | 0.258 | 2.21× | 0.392 | 3.35× | ok |
| Shootout-C++/ackermann | 0.105 | 0.257 | 2.45× | 0.341 | 3.25× | ok |
| Shootout-C++/ary3 | 0.123 | 0.265 | 2.15× | 0.387 | 3.15× | ok |
| Shootout-C++/fibo | 0.103 | 0.233 | 2.26× | 0.341 | 3.31× | ok |
| Shootout-C++/hash | 0.150 | 0.303 | 2.02× | 0.626 | 4.17× | ok |
| Shootout-C++/hash2 | 0.146 | 0.434 | 2.97× | 0.457 | 3.13× | ok |
| Shootout-C++/heapsort | 0.131 | 0.270 | 2.06× | 0.415 | 3.17× | ok |
| Shootout-C++/lists | 0.114 | 0.267 | 2.34× | 0.366 | 3.21× | ok |
| Shootout-C++/lists1 | 0.125 | 0.274 | 2.19× | 0.405 | 3.24× | ok |
| Shootout-C++/matrix | 0.104 | 0.229 | 2.20× | 0.332 | 3.19× | ok |
| Shootout-C++/methcall | 0.104 | 0.236 | 2.27× | 0.337 | 3.24× | ok |
| Shootout-C++/moments | 0.136 | 0.293 | 2.15× | 0.410 | 3.01× | ok |
| Shootout-C++/random | 0.129 | 0.275 | 2.13× | 0.406 | 3.15× | ok |
| Shootout-C++/sieve | 0.131 | 0.260 | 1.98× | 0.423 | 3.23× | ok |
| SmallPT | 0.040 | 0.089 | 2.22× | 0.139 | 3.48× | ok |
| Stanford/Bubblesort | 0.014 | 0.036 | 2.57× | 0.044 | 3.14× | ok |
| Stanford/FloatMM | 0.013 | 0.035 | 2.69× | 0.045 | 3.46× | ok |
| Stanford/Puzzle | 0.014 | 0.038 | 2.71× | 0.048 | 3.43× | ok |
| Stanford/Treesort | 0.014 | 0.037 | 2.64× | 0.046 | 3.29× | ok |
| bg/binarytrees/2 | 0.108 | 0.238 | 2.20× | 0.352 | 3.26× | ok |
| bg/fannkuchredux/3 | 0.048 | 0.102 | 2.12× | 0.136 | 2.83× | ok |
| bg/fasta/1 | 0.074 | 0.150 | 2.03× | 0.231 | 3.12× | ok |
| bg/fasta/2 | 0.075 | 0.151 | 2.01× | 0.226 | 3.01× | ok |
| bg/fasta/3 | 0.124 | 0.256 | 2.06× | 0.400 | 3.23× | ok |
| bg/fasta/4 | 0.114 | 0.232 | 2.04× | 0.318 | 2.79× | ok |
| bg/fasta/6 | 0.187 | 0.435 | 2.33× | 0.641 | 3.43× | ok |
| bg/mandelbrot/0 | 0.204 | 0.453 | 2.22× | 0.712 | 3.49× | ok |
| bg/mandelbrot/2 | 0.139 | 0.318 | 2.29× | 0.465 | 3.35× | ok |
| bg/mandelbrot/3 | 0.136 | 0.293 | 2.15× | 0.439 | 3.23× | ok |
| bg/mandelbrot/5 | 0.067 | 0.134 | 2.00× | 0.196 | 2.93× | ok |
| bg/mandelbrot/7 | 0.067 | 0.140 | 2.09× | 0.198 | 2.96× | ok |
| bg/mandelbrot/9 | 0.063 | 0.124 | 1.97× | 0.184 | 2.92× | ok |
| bg/nbody/1 | 0.041 | 0.092 | 2.24× | 0.131 | 3.20× | ok |
| bg/nbody/2 | 0.040 | 0.085 | 2.12× | 0.141 | 3.52× | ok |
| bg/nbody/3 | 0.039 | 0.083 | 2.13× | 0.111 | 2.85× | ok |
| bg/nbody/6 | 0.053 | 0.094 | 1.77× | 0.156 | 2.94× | ok |
| bg/pidigits/4 | 0.192 | 0.454 | 2.36× | 0.723 | 3.77× | ok |
| bg/pidigits/5 | 0.119 | 0.229 | 1.92× | 0.467 | 3.92× | ok |
| bg/revcomp/1 | 0.166 | 0.265 | 1.60× | 0.386 | 2.33× | ok |
| bg/revcomp/5 | 0.131 | 0.244 | 1.86× | 0.348 | 2.66× | ok |
| bg/spectralnorm/1 | 0.160 | 0.400 | 2.50× | 0.655 | 4.09× | ok |
| box2d | 2.375 | 4.866 | 2.05× | 6.945 | 2.92× | ok |
| fmt | 0.688 | 1.706 | 2.48× | 2.963 | 4.31× | ok |
| hexxagon | 0.426 | 1.041 | 2.44× | 1.215 | 2.85× | ok |
| lambda | 0.074 | 0.196 | 2.65× | 0.233 | 3.15× | ok |
| minisat | 0.088 | 0.207 | 2.35× | 0.304 | 3.45× | ok |
| nlohmann-json | 0.444 | 1.231 | 2.77× | 2.376 | 5.35× | ok |
| pugixml | 0.310 | 0.851 | 2.75× | 1.234 | 3.98× | ok |
| pugixml-tests | 4.981 | 12.284 | 2.47× | 17.828 | 3.58× | ok |
| rapidjson | 0.188 | 0.420 | 2.23× | 0.592 | 3.15× | ok |
| re2 | 4.822 | 9.971 | 2.07× | 10.206 | 2.12× | ok |
| re2-test-re2 | 7.160 | 15.943 | 2.23× | 25.372 | 3.54× | ok |
| re2-test-search | 8.089 | 15.798 | 1.95× | 26.520 | 3.28× | ok |
| tramp3d-v4 | 0.595 | 3.728 | 6.27× | 2.717 | 4.57× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
