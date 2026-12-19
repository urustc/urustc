# Public benchmarks: Intel (GitHub)

Measured compiler: [`f66f2a25a`](https://github.com/urustc/urustc/commit/f66f2a25a0f239d3be4e85bf7c66a3b4530133f1) · [CI run](https://github.com/urustc/urustc/actions/runs/50464197108) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.29× | 79 | 3.02× | 79 |
| Compile CPU, `-O0` | 3.08× | 79 | 3.22× | 79 |
| Compile CPU, `-O3` | 4.46× | 80 | 3.95× | 80 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.12× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.24× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.26× | 81 | 1.19× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.02× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.972 to 1.031; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.101 | 0.368 | 3.64× | 0.278 | 2.75× | ok |
| Adobe-C++/loop_unroll | 0.080 | 0.782 | 9.78× | 0.475 | 5.94× | ok |
| Adobe-C++/simple_types_constant_folding | 0.105 | 0.917 | 8.73× | 0.357 | 3.40× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.074 | 0.666 | 9.00× | 0.294 | 3.97× | ok |
| Adobe-C++/stepanov_abstraction | 0.059 | 0.258 | 4.37× | 0.222 | 3.76× | ok |
| Adobe-C++/stepanov_vector | 0.102 | 0.371 | 3.64× | 0.367 | 3.60× | ok |
| Bullet | 7.300 | 26.539 | 3.64× | 25.591 | 3.51× | ok |
| CLAMR | 3.404 | 12.780 | 3.75× | 11.443 | 3.36× | ok |
| CoyoteBench/almabench | 0.040 | 0.116 | 2.90× | 0.116 | 2.90× | ok |
| CoyoteBench/fftbench | 0.149 | 0.361 | 2.42× | 0.526 | 3.53× | ok |
| CoyoteBench/huffbench | 0.042 | 0.099 | 2.36× | 0.143 | 3.40× | ok |
| CoyoteBench/lpbench | 0.049 | 0.116 | 2.37× | 0.142 | 2.90× | ok |
| DOE/HACCKernels | 0.184 | 0.443 | 2.41× | 0.503 | 2.73× | ok |
| DOE/HPCCG | 1.072 | 2.334 | 2.18× | 2.987 | 2.79× | ok |
| DOE/PENNANT | 2.231 | 5.953 | 2.67× | 6.142 | 2.75× | ok |
| DOE/miniFE | 0.961 | 2.867 | 2.98× | 3.491 | 3.63× | ok |
| Misc-C++-EH/spirit | 0.687 | 3.471 | 5.05× | 3.079 | 4.48× | ok |
| Misc-C++-Large/ray | 0.146 | 0.403 | 2.76× | 0.443 | 3.03× | ok |
| Misc-C++-Large/sphereflake | 0.131 | 0.342 | 2.61× | 0.385 | 2.94× | ok |
| Misc-C++/bigfib | 0.182 | 0.511 | 2.81× | 0.633 | 3.48× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.134 | 2.79× | 0.154 | 3.21× | ok |
| Misc-C++/stepanov_container | 0.239 | 0.852 | 3.56× | 0.858 | 3.59× | ok |
| Misc-C++/stepanov_v1p2 | 0.043 | 0.174 | 4.05× | 0.134 | 3.12× | ok |
| PAQ8p | 0.099 | 0.619 | 6.25× | 0.359 | 3.63× | ok |
| Prolangs-C++/life | 0.005 | 0.043 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.088 | 5.87× | 0.064 | 4.27× | ok |
| Prolangs-C++/primes | 0.007 | 0.033 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.101 | 0.219 | 2.17× | 0.309 | 3.06× | ok |
| Shootout-C++/ackermann | 0.100 | 0.247 | 2.47× | 0.303 | 3.03× | ok |
| Shootout-C++/ary3 | 0.125 | 0.272 | 2.18× | 0.445 | 3.56× | ok |
| Shootout-C++/fibo | 0.089 | 0.216 | 2.43× | 0.281 | 3.16× | ok |
| Shootout-C++/hash | 0.149 | 0.385 | 2.58× | 0.454 | 3.05× | ok |
| Shootout-C++/hash2 | 0.161 | 0.409 | 2.54× | 0.527 | 3.27× | ok |
| Shootout-C++/heapsort | 0.123 | 0.259 | 2.11× | 0.382 | 3.11× | ok |
| Shootout-C++/lists | 0.113 | 0.298 | 2.64× | 0.352 | 3.12× | ok |
| Shootout-C++/lists1 | 0.128 | 0.347 | 2.71× | 0.387 | 3.02× | ok |
| Shootout-C++/matrix | 0.102 | 0.223 | 2.19× | 0.307 | 3.01× | ok |
| Shootout-C++/methcall | 0.105 | 0.222 | 2.11× | 0.317 | 3.02× | ok |
| Shootout-C++/moments | 0.142 | 0.364 | 2.56× | 0.378 | 2.66× | ok |
| Shootout-C++/random | 0.110 | 0.234 | 2.13× | 0.362 | 3.29× | ok |
| Shootout-C++/sieve | 0.127 | 0.338 | 2.66× | 0.391 | 3.08× | ok |
| SmallPT | 0.042 | 0.124 | 2.95× | 0.131 | 3.12× | ok |
| Stanford/Bubblesort | 0.013 | 0.040 | 3.08× | 0.044 | 3.38× | ok |
| Stanford/FloatMM | 0.013 | 0.040 | 3.08× | 0.045 | 3.46× | ok |
| Stanford/Puzzle | 0.014 | 0.051 | 3.64× | 0.048 | 3.43× | ok |
| Stanford/Treesort | 0.013 | 0.044 | 3.38× | 0.045 | 3.46× | ok |
| bg/binarytrees/2 | 0.099 | 0.241 | 2.43× | 0.301 | 3.04× | ok |
| bg/fannkuchredux/3 | 0.049 | 0.102 | 2.08× | 0.125 | 2.55× | ok |
| bg/fasta/1 | 0.077 | 0.181 | 2.35× | 0.210 | 2.73× | ok |
| bg/fasta/2 | 0.075 | 0.176 | 2.35× | 0.205 | 2.73× | ok |
| bg/fasta/3 | 0.130 | 0.258 | 1.98× | 0.337 | 2.59× | ok |
| bg/fasta/4 | 0.111 | 0.232 | 2.09× | 0.289 | 2.60× | ok |
| bg/fasta/6 | 0.224 | 0.572 | 2.55× | 0.698 | 3.12× | ok |
| bg/mandelbrot/0 | 0.237 | 0.698 | 2.95× | 0.666 | 2.81× | ok |
| bg/mandelbrot/2 | 0.134 | 0.306 | 2.28× | 0.484 | 3.61× | ok |
| bg/mandelbrot/3 | 0.134 | 0.283 | 2.11× | 0.432 | 3.22× | ok |
| bg/mandelbrot/5 | 0.074 | 0.156 | 2.11× | 0.176 | 2.38× | ok |
| bg/mandelbrot/7 | 0.065 | 0.172 | 2.65× | 0.207 | 3.18× | ok |
| bg/mandelbrot/9 | 0.062 | 0.172 | 2.77× | 0.170 | 2.74× | ok |
| bg/nbody/1 | 0.041 | 0.139 | 3.39× | 0.135 | 3.29× | ok |
| bg/nbody/2 | 0.041 | 0.102 | 2.49× | 0.123 | 3.00× | ok |
| bg/nbody/3 | 0.038 | 0.095 | 2.50× | 0.113 | 2.97× | ok |
| bg/nbody/6 | 0.041 | 0.138 | 3.37× | 0.159 | 3.88× | ok |
| bg/pidigits/4 | 0.176 | 0.478 | 2.72× | 0.584 | 3.32× | ok |
| bg/pidigits/5 | 0.124 | 0.250 | 2.02× | 0.343 | 2.77× | ok |
| bg/revcomp/1 | 0.139 | 0.332 | 2.39× | 0.357 | 2.57× | ok |
| bg/revcomp/5 | 0.114 | 0.304 | 2.67× | 0.335 | 2.94× | ok |
| bg/spectralnorm/1 | 0.160 | 0.368 | 2.30× | 0.475 | 2.97× | ok |
| box2d | 2.332 | 6.575 | 2.82× | 5.471 | 2.35× | ok |
| fmt | 0.727 | 3.492 | 4.80× | 3.199 | 4.40× | ok |
| hexxagon | 0.381 | 0.847 | 2.22× | 1.280 | 3.36× | ok |
| lambda | 0.079 | 0.432 | 5.47× | 0.328 | 4.15× | ok |
| minisat | 0.094 | 0.425 | 4.52× | 0.330 | 3.51× | ok |
| nlohmann-json | 0.522 | 2.704 | 5.18× | 2.327 | 4.46× | ok |
| pugixml | 0.401 | 1.917 | 4.78× | 1.507 | 3.76× | ok |
| pugixml-tests | 5.404 | 21.225 | 3.93× | 19.401 | 3.59× | ok |
| rapidjson | 0.182 | 0.661 | 3.63× | 0.591 | 3.25× | ok |
| re2 | 4.523 | 15.212 | 3.36× | 9.866 | 2.18× | ok |
| re2-test-re2 | 6.832 | 22.159 | 3.24× | 23.905 | 3.50× | ok |
| re2-test-search | 6.822 | 20.362 | 2.98× | 22.851 | 3.35× | ok |
| tramp3d-v4 | 0.943 | 11.309 | 11.99× | 3.788 | 4.02× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.159 | 1.330 | 8.36× | 0.818 | 5.14× | ok |
| Adobe-C++/loop_unroll | 0.615 | 7.812 | 12.70× | 6.831 | 11.11× | ok |
| Adobe-C++/simple_types_constant_folding | 0.352 | 3.944 | 11.20× | 3.006 | 8.54× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.300 | 3.401 | 11.34× | 2.493 | 8.31× | ok |
| Adobe-C++/stepanov_abstraction | 0.142 | 1.631 | 11.49× | 0.644 | 4.54× | ok |
| Adobe-C++/stepanov_vector | 0.181 | 2.116 | 11.69× | 0.915 | 5.06× | ok |
| Bullet | 8.859 | 52.569 | 5.93× | 39.912 | 4.51× | ok |
| CLAMR | 5.725 | 34.738 | 6.07× | 24.908 | 4.35× | ok |
| CoyoteBench/almabench | 0.046 | 0.232 | 5.04× | 0.167 | 3.63× | ok |
| CoyoteBench/fftbench | 0.197 | 0.622 | 3.16× | 0.719 | 3.65× | ok |
| CoyoteBench/huffbench | 0.057 | 0.308 | 5.40× | 0.206 | 3.61× | ok |
| CoyoteBench/lpbench | 0.057 | 0.280 | 4.91× | 0.305 | 5.35× | ok |
| DOE/HACCKernels | 0.175 | 0.621 | 3.55× | 0.562 | 3.21× | ok |
| DOE/HPCCG | 1.132 | 3.307 | 2.92× | 3.415 | 3.02× | ok |
| DOE/PENNANT | 2.432 | 9.573 | 3.94× | 8.461 | 3.48× | ok |
| DOE/miniFE | 1.243 | 6.174 | 4.97× | 5.477 | 4.41× | ok |
| Misc-C++-EH/spirit | 0.859 | 5.447 | 6.34× | 5.136 | 5.98× | ok |
| Misc-C++-Large/ray | 0.154 | 0.638 | 4.14× | 0.511 | 3.32× | ok |
| Misc-C++-Large/sphereflake | 0.148 | 0.980 | 6.62× | 0.547 | 3.70× | ok |
| Misc-C++/bigfib | 0.214 | 0.798 | 3.73× | 0.832 | 3.89× | ok |
| Misc-C++/oopack_v1p8 | 0.057 | 0.257 | 4.51× | 0.247 | 4.33× | ok |
| Misc-C++/stepanov_container | 0.312 | 1.282 | 4.11× | 1.406 | 4.51× | ok |
| Misc-C++/stepanov_v1p2 | 0.059 | 0.287 | 4.86× | 0.257 | 4.36× | ok |
| PAQ8p | 0.393 | 5.712 | 14.53× | 2.471 | 6.29× | ok |
| Prolangs-C++/life | 0.012 | 0.140 | 11.67× | 0.087 | 7.25× | ok |
| Prolangs-C++/ocean | 0.028 | 0.279 | 9.96× | 0.155 | 5.54× | ok |
| Prolangs-C++/primes | 0.009 | 0.047 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.103 | 0.259 | 2.51× | 0.320 | 3.11× | ok |
| Shootout-C++/ackermann | 0.103 | 0.305 | 2.96× | 0.316 | 3.07× | ok |
| Shootout-C++/ary3 | 0.142 | 0.362 | 2.55× | 0.391 | 2.75× | ok |
| Shootout-C++/fibo | 0.092 | 0.275 | 2.99× | 0.304 | 3.30× | ok |
| Shootout-C++/hash | 0.169 | 0.518 | 3.07× | 0.584 | 3.46× | ok |
| Shootout-C++/hash2 | 0.190 | 0.634 | 3.34× | 0.669 | 3.52× | ok |
| Shootout-C++/heapsort | 0.134 | 0.327 | 2.44× | 0.380 | 2.84× | ok |
| Shootout-C++/lists | 0.122 | 0.327 | 2.68× | 0.390 | 3.20× | ok |
| Shootout-C++/lists1 | 0.137 | 0.404 | 2.95× | 0.441 | 3.22× | ok |
| Shootout-C++/matrix | 0.109 | 0.314 | 2.88× | 0.443 | 4.06× | ok |
| Shootout-C++/methcall | 0.108 | 0.279 | 2.58× | 0.330 | 3.06× | ok |
| Shootout-C++/moments | 0.155 | 0.444 | 2.86× | 0.433 | 2.79× | ok |
| Shootout-C++/random | 0.131 | 0.263 | 2.01× | 0.368 | 2.81× | ok |
| Shootout-C++/sieve | 0.134 | 0.361 | 2.69× | 0.418 | 3.12× | ok |
| SmallPT | 0.058 | 0.434 | 7.48× | 0.246 | 4.24× | ok |
| Stanford/Bubblesort | 0.016 | 0.078 | 4.88× | 0.066 | 4.12× | ok |
| Stanford/FloatMM | 0.017 | 0.088 | 5.18× | 0.094 | 5.53× | ok |
| Stanford/Puzzle | 0.029 | 0.183 | 6.31× | 0.163 | 5.62× | ok |
| Stanford/Treesort | 0.019 | 0.124 | 6.53× | 0.070 | 3.68× | ok |
| bg/binarytrees/2 | 0.105 | 0.620 | 5.90× | 0.320 | 3.05× | ok |
| bg/fannkuchredux/3 | 0.055 | 0.162 | 2.95× | 0.162 | 2.95× | ok |
| bg/fasta/1 | 0.084 | 0.234 | 2.79× | 0.250 | 2.98× | ok |
| bg/fasta/2 | 0.080 | 0.235 | 2.94× | 0.302 | 3.77× | ok |
| bg/fasta/3 | 0.130 | 0.323 | 2.48× | 0.388 | 2.98× | ok |
| bg/fasta/4 | 0.127 | 0.287 | 2.26× | 0.334 | 2.63× | ok |
| bg/fasta/6 | 0.213 | 0.646 | 3.03× | 0.838 | 3.93× | ok |
| bg/mandelbrot/0 | 0.266 | 0.903 | 3.39× | 0.932 | 3.50× | ok |
| bg/mandelbrot/2 | 0.143 | 0.447 | 3.13× | 0.430 | 3.01× | ok |
| bg/mandelbrot/3 | 0.150 | 0.326 | 2.17× | 0.460 | 3.07× | ok |
| bg/mandelbrot/5 | 0.067 | 0.190 | 2.84× | 0.210 | 3.13× | ok |
| bg/mandelbrot/7 | 0.076 | 0.265 | 3.49× | 0.263 | 3.46× | ok |
| bg/mandelbrot/9 | 0.066 | 0.272 | 4.12× | 0.253 | 3.83× | ok |
| bg/nbody/1 | 0.053 | 0.220 | 4.15× | 0.225 | 4.25× | ok |
| bg/nbody/2 | 0.047 | 0.182 | 3.87× | 0.167 | 3.55× | ok |
| bg/nbody/3 | 0.045 | 0.185 | 4.11× | 0.176 | 3.91× | ok |
| bg/nbody/6 | 0.060 | 0.226 | 3.77× | 0.286 | 4.77× | ok |
| bg/pidigits/4 | 0.181 | 0.553 | 3.06× | 0.648 | 3.58× | ok |
| bg/pidigits/5 | 0.115 | 0.298 | 2.59× | 0.369 | 3.21× | ok |
| bg/revcomp/1 | 0.128 | 0.380 | 2.97× | 0.455 | 3.55× | ok |
| bg/revcomp/5 | 0.123 | 0.372 | 3.02× | 0.378 | 3.07× | ok |
| bg/spectralnorm/1 | 0.194 | 0.505 | 2.60× | 0.627 | 3.23× | ok |
| box2d | 2.681 | 11.138 | 4.15× | 6.336 | 2.36× | ok |
| fmt | 1.234 | 7.592 | 6.15× | 6.123 | 4.96× | ok |
| hexxagon | 0.441 | 1.576 | 3.57× | 1.603 | 3.63× | ok |
| lambda | 0.162 | 1.597 | 9.86× | 0.781 | 4.82× | ok |
| minisat | 0.188 | 1.481 | 7.88× | 0.923 | 4.91× | ok |
| nlohmann-json | 0.954 | 4.942 | 5.18× | 4.323 | 4.53× | ok |
| pugixml | 0.892 | 7.861 | 8.81× | 5.401 | 6.05× | ok |
| pugixml-tests | 7.537 | 50.483 | 6.70× | 35.655 | 4.73× | ok |
| rapidjson | 0.331 | 1.752 | 5.29× | 1.064 | 3.21× | ok |
| re2 | 3.833 | 26.037 | 6.79× | 14.077 | 3.67× | ok |
| re2-test-re2 | 8.413 | 38.225 | 4.54× | 32.806 | 3.90× | ok |
| re2-test-search | 8.199 | 35.832 | 4.37× | 30.103 | 3.67× | ok |
| tramp3d-v4 | 2.964 | 27.106 | 9.15× | 18.188 | 6.14× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.093 | 0.210 | 2.26× | 0.232 | 2.49× | ok |
| Adobe-C++/loop_unroll | 0.054 | 0.154 | 2.85× | 0.352 | 6.52× | ok |
| Adobe-C++/simple_types_constant_folding | 0.066 | 0.165 | 2.50× | 0.181 | 2.74× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.053 | 0.149 | 2.81× | 0.158 | 2.98× | ok |
| Adobe-C++/stepanov_abstraction | 0.048 | 0.107 | 2.23× | 0.165 | 3.44× | ok |
| Adobe-C++/stepanov_vector | 0.100 | 0.171 | 1.71× | 0.298 | 2.98× | ok |
| Bullet | 6.463 | 17.326 | 2.68× | 21.506 | 3.33× | ok |
| CLAMR | 3.104 | 7.966 | 2.57× | 9.202 | 2.96× | ok |
| CoyoteBench/almabench | 0.042 | 0.097 | 2.31× | 0.108 | 2.57× | ok |
| CoyoteBench/fftbench | 0.163 | 0.323 | 1.98× | 0.517 | 3.17× | ok |
| CoyoteBench/huffbench | 0.042 | 0.083 | 1.98× | 0.139 | 3.31× | ok |
| CoyoteBench/lpbench | 0.045 | 0.097 | 2.16× | 0.137 | 3.04× | ok |
| DOE/HACCKernels | 0.180 | 0.404 | 2.24× | 0.473 | 2.63× | ok |
| DOE/HPCCG | 1.048 | 2.064 | 1.97× | 2.770 | 2.64× | ok |
| DOE/PENNANT | 2.115 | 4.640 | 2.19× | 5.927 | 2.80× | ok |
| DOE/miniFE | 0.879 | 1.896 | 2.16× | 2.945 | 3.35× | ok |
| Misc-C++-EH/spirit | 0.470 | 1.310 | 2.79× | 1.920 | 4.09× | ok |
| Misc-C++-Large/ray | 0.140 | 0.343 | 2.45× | 0.402 | 2.87× | ok |
| Misc-C++-Large/sphereflake | 0.128 | 0.306 | 2.39× | 0.364 | 2.84× | ok |
| Misc-C++/bigfib | 0.163 | 0.343 | 2.10× | 0.524 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.099 | 2.15× | 0.138 | 3.00× | ok |
| Misc-C++/stepanov_container | 0.219 | 0.516 | 2.36× | 0.723 | 3.30× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.094 | 2.35× | 0.112 | 2.80× | ok |
| PAQ8p | 0.072 | 0.167 | 2.32× | 0.214 | 2.97× | ok |
| Prolangs-C++/life | 0.003 | 0.013 | — | 0.025 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.032 | 2.67× | 0.043 | 3.58× | ok |
| Prolangs-C++/primes | 0.007 | 0.022 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.100 | 0.220 | 2.20× | 0.293 | 2.93× | ok |
| Shootout-C++/ackermann | 0.098 | 0.254 | 2.59× | 0.289 | 2.95× | ok |
| Shootout-C++/ary3 | 0.122 | 0.252 | 2.07× | 0.417 | 3.42× | ok |
| Shootout-C++/fibo | 0.091 | 0.219 | 2.41× | 0.271 | 2.98× | ok |
| Shootout-C++/hash | 0.141 | 0.297 | 2.11× | 0.408 | 2.89× | ok |
| Shootout-C++/hash2 | 0.152 | 0.308 | 2.03× | 0.470 | 3.09× | ok |
| Shootout-C++/heapsort | 0.125 | 0.262 | 2.10× | 0.366 | 2.93× | ok |
| Shootout-C++/lists | 0.109 | 0.250 | 2.29× | 0.323 | 2.96× | ok |
| Shootout-C++/lists1 | 0.124 | 0.289 | 2.33× | 0.349 | 2.81× | ok |
| Shootout-C++/matrix | 0.100 | 0.221 | 2.21× | 0.292 | 2.92× | ok |
| Shootout-C++/methcall | 0.103 | 0.222 | 2.16× | 0.306 | 2.97× | ok |
| Shootout-C++/moments | 0.135 | 0.289 | 2.14× | 0.350 | 2.59× | ok |
| Shootout-C++/random | 0.110 | 0.233 | 2.12× | 0.344 | 3.13× | ok |
| Shootout-C++/sieve | 0.123 | 0.278 | 2.26× | 0.356 | 2.89× | ok |
| SmallPT | 0.040 | 0.080 | 2.00× | 0.117 | 2.92× | ok |
| Stanford/Bubblesort | 0.013 | 0.036 | 2.77× | 0.042 | 3.23× | ok |
| Stanford/FloatMM | 0.013 | 0.034 | 2.62× | 0.042 | 3.23× | ok |
| Stanford/Puzzle | 0.013 | 0.036 | 2.77× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.013 | 0.037 | 2.85× | 0.041 | 3.15× | ok |
| bg/binarytrees/2 | 0.098 | 0.238 | 2.43× | 0.292 | 2.98× | ok |
| bg/fannkuchredux/3 | 0.048 | 0.087 | 1.81× | 0.118 | 2.46× | ok |
| bg/fasta/1 | 0.074 | 0.148 | 2.00× | 0.191 | 2.58× | ok |
| bg/fasta/2 | 0.072 | 0.142 | 1.97× | 0.194 | 2.69× | ok |
| bg/fasta/3 | 0.121 | 0.245 | 2.02× | 0.322 | 2.66× | ok |
| bg/fasta/4 | 0.109 | 0.225 | 2.06× | 0.277 | 2.54× | ok |
| bg/fasta/6 | 0.209 | 0.429 | 2.05× | 0.576 | 2.76× | ok |
| bg/mandelbrot/0 | 0.211 | 0.442 | 2.09× | 0.724 | 3.43× | ok |
| bg/mandelbrot/2 | 0.131 | 0.318 | 2.43× | 0.430 | 3.28× | ok |
| bg/mandelbrot/3 | 0.131 | 0.279 | 2.13× | 0.438 | 3.34× | ok |
| bg/mandelbrot/5 | 0.072 | 0.125 | 1.74× | 0.160 | 2.22× | ok |
| bg/mandelbrot/7 | 0.061 | 0.128 | 2.10× | 0.183 | 3.00× | ok |
| bg/mandelbrot/9 | 0.057 | 0.128 | 2.25× | 0.152 | 2.67× | ok |
| bg/nbody/1 | 0.039 | 0.082 | 2.10× | 0.108 | 2.77× | ok |
| bg/nbody/2 | 0.041 | 0.086 | 2.10× | 0.116 | 2.83× | ok |
| bg/nbody/3 | 0.038 | 0.075 | 1.97× | 0.106 | 2.79× | ok |
| bg/nbody/6 | 0.038 | 0.082 | 2.16× | 0.118 | 3.11× | ok |
| bg/pidigits/4 | 0.193 | 0.396 | 2.05× | 0.562 | 2.91× | ok |
| bg/pidigits/5 | 0.104 | 0.252 | 2.42× | 0.322 | 3.10× | ok |
| bg/revcomp/1 | 0.132 | 0.261 | 1.98× | 0.320 | 2.42× | ok |
| bg/revcomp/5 | 0.109 | 0.246 | 2.26× | 0.304 | 2.79× | ok |
| bg/spectralnorm/1 | 0.166 | 0.354 | 2.13× | 0.449 | 2.70× | ok |
| box2d | 2.046 | 4.604 | 2.25× | 5.862 | 2.87× | ok |
| fmt | 0.633 | 1.544 | 2.44× | 2.385 | 3.77× | ok |
| hexxagon | 0.379 | 0.780 | 2.06× | 1.229 | 3.24× | ok |
| lambda | 0.061 | 0.189 | 3.10× | 0.235 | 3.85× | ok |
| minisat | 0.080 | 0.200 | 2.50× | 0.245 | 3.06× | ok |
| nlohmann-json | 0.529 | 1.289 | 2.44× | 1.765 | 3.34× | ok |
| pugixml | 0.290 | 0.782 | 2.70× | 1.134 | 3.91× | ok |
| pugixml-tests | 4.547 | 10.960 | 2.41× | 15.501 | 3.41× | ok |
| rapidjson | 0.148 | 0.364 | 2.46× | 0.461 | 3.11× | ok |
| re2 | 4.334 | 10.056 | 2.32× | 8.429 | 1.94× | ok |
| re2-test-re2 | 6.165 | 15.197 | 2.47× | 20.918 | 3.39× | ok |
| re2-test-search | 6.218 | 14.448 | 2.32× | 19.861 | 3.19× | ok |
| tramp3d-v4 | 0.576 | 3.161 | 5.49× | 2.219 | 3.85× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
