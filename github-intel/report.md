# Public benchmarks: Intel (GitHub)

Measured compiler: [`d39ec8956`](https://github.com/urustc/urustc/commit/d39ec895698d62a10bd96a3b712f0953f80f752b) · [CI run](https://github.com/urustc/urustc/actions/runs/50993737526) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.25× | 79 | 2.85× | 79 |
| Compile CPU, `-O0` | 3.08× | 79 | 3.05× | 79 |
| Compile CPU, `-O3` | 4.23× | 80 | 3.68× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.05× | 81 |
| Compile peak RSS, `-O3` | 1.65× | 81 | 2.15× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.14× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.972 to 1.041; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.093 | 0.352 | 3.78× | 0.296 | 3.18× | ok |
| Adobe-C++/loop_unroll | 0.073 | 0.772 | 10.58× | 0.222 | 3.04× | ok |
| Adobe-C++/simple_types_constant_folding | 0.086 | 0.918 | 10.67× | 0.289 | 3.36× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.067 | 0.648 | 9.67× | 0.314 | 4.69× | ok |
| Adobe-C++/stepanov_abstraction | 0.056 | 0.257 | 4.59× | 0.176 | 3.14× | ok |
| Adobe-C++/stepanov_vector | 0.106 | 0.403 | 3.80× | 0.256 | 2.42× | ok |
| Bullet | 6.391 | 24.171 | 3.78× | 21.459 | 3.36× | ok |
| CLAMR | 3.263 | 11.349 | 3.48× | 12.334 | 3.78× | ok |
| CoyoteBench/almabench | 0.043 | 0.107 | 2.49× | 0.104 | 2.42× | ok |
| CoyoteBench/fftbench | 0.151 | 0.339 | 2.25× | 0.450 | 2.98× | ok |
| CoyoteBench/huffbench | 0.043 | 0.086 | 2.00× | 0.112 | 2.60× | ok |
| CoyoteBench/lpbench | 0.035 | 0.089 | 2.54× | 0.096 | 2.74× | ok |
| DOE/HACCKernels | 0.146 | 0.356 | 2.44× | 0.426 | 2.92× | ok |
| DOE/HPCCG | 0.998 | 2.163 | 2.17× | 3.171 | 3.18× | ok |
| DOE/PENNANT | 1.985 | 5.164 | 2.60× | 5.789 | 2.92× | ok |
| DOE/miniFE | 0.885 | 2.944 | 3.33× | 2.907 | 3.28× | ok |
| Misc-C++-EH/spirit | 0.615 | 3.488 | 5.67× | 2.262 | 3.68× | ok |
| Misc-C++-Large/ray | 0.153 | 0.372 | 2.43× | 0.424 | 2.77× | ok |
| Misc-C++-Large/sphereflake | 0.130 | 0.288 | 2.22× | 0.387 | 2.98× | ok |
| Misc-C++/bigfib | 0.169 | 0.521 | 3.08× | 0.511 | 3.02× | ok |
| Misc-C++/oopack_v1p8 | 0.044 | 0.132 | 3.00× | 0.127 | 2.89× | ok |
| Misc-C++/stepanov_container | 0.223 | 0.779 | 3.49× | 0.735 | 3.30× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.161 | 3.83× | 0.116 | 2.76× | ok |
| PAQ8p | 0.093 | 0.630 | 6.77× | 0.349 | 3.75× | ok |
| Prolangs-C++/life | 0.005 | 0.044 | — | 0.037 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.083 | 5.93× | 0.056 | 4.00× | ok |
| Prolangs-C++/primes | 0.007 | 0.031 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.094 | 0.210 | 2.23× | 0.275 | 2.93× | ok |
| Shootout-C++/ackermann | 0.096 | 0.215 | 2.24× | 0.378 | 3.94× | ok |
| Shootout-C++/ary3 | 0.125 | 0.260 | 2.08× | 0.295 | 2.36× | ok |
| Shootout-C++/fibo | 0.102 | 0.207 | 2.03× | 0.312 | 3.06× | ok |
| Shootout-C++/hash | 0.139 | 0.376 | 2.71× | 0.469 | 3.37× | ok |
| Shootout-C++/hash2 | 0.136 | 0.384 | 2.82× | 0.404 | 2.97× | ok |
| Shootout-C++/heapsort | 0.134 | 0.266 | 1.99× | 0.325 | 2.43× | ok |
| Shootout-C++/lists | 0.106 | 0.272 | 2.57× | 0.381 | 3.59× | ok |
| Shootout-C++/lists1 | 0.118 | 0.293 | 2.48× | 0.349 | 2.96× | ok |
| Shootout-C++/matrix | 0.097 | 0.204 | 2.10× | 0.268 | 2.76× | ok |
| Shootout-C++/methcall | 0.088 | 0.188 | 2.14× | 0.253 | 2.88× | ok |
| Shootout-C++/moments | 0.132 | 0.340 | 2.58× | 0.348 | 2.64× | ok |
| Shootout-C++/random | 0.115 | 0.246 | 2.14× | 0.314 | 2.73× | ok |
| Shootout-C++/sieve | 0.122 | 0.315 | 2.58× | 0.356 | 2.92× | ok |
| SmallPT | 0.039 | 0.099 | 2.54× | 0.117 | 3.00× | ok |
| Stanford/Bubblesort | 0.012 | 0.037 | 3.08× | 0.039 | 3.25× | ok |
| Stanford/FloatMM | 0.012 | 0.036 | 3.00× | 0.039 | 3.25× | ok |
| Stanford/Puzzle | 0.013 | 0.050 | 3.85× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.011 | 0.039 | 3.55× | 0.040 | 3.64× | ok |
| bg/binarytrees/2 | 0.094 | 0.209 | 2.22× | 0.270 | 2.87× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.093 | 2.07× | 0.109 | 2.42× | ok |
| bg/fasta/1 | 0.071 | 0.165 | 2.32× | 0.173 | 2.44× | ok |
| bg/fasta/2 | 0.071 | 0.179 | 2.52× | 0.221 | 3.11× | ok |
| bg/fasta/3 | 0.106 | 0.262 | 2.47× | 0.324 | 3.06× | ok |
| bg/fasta/4 | 0.106 | 0.209 | 1.97× | 0.302 | 2.85× | ok |
| bg/fasta/6 | 0.186 | 0.549 | 2.95× | 0.561 | 3.02× | ok |
| bg/mandelbrot/0 | 0.212 | 0.643 | 3.03× | 0.587 | 2.77× | ok |
| bg/mandelbrot/2 | 0.119 | 0.294 | 2.47× | 0.430 | 3.61× | ok |
| bg/mandelbrot/3 | 0.134 | 0.286 | 2.13× | 0.355 | 2.65× | ok |
| bg/mandelbrot/5 | 0.060 | 0.150 | 2.50× | 0.152 | 2.53× | ok |
| bg/mandelbrot/7 | 0.069 | 0.184 | 2.67× | 0.199 | 2.88× | ok |
| bg/mandelbrot/9 | 0.055 | 0.154 | 2.80× | 0.164 | 2.98× | ok |
| bg/nbody/1 | 0.042 | 0.139 | 3.31× | 0.119 | 2.83× | ok |
| bg/nbody/2 | 0.041 | 0.095 | 2.32× | 0.102 | 2.49× | ok |
| bg/nbody/3 | 0.038 | 0.096 | 2.53× | 0.103 | 2.71× | ok |
| bg/nbody/6 | 0.039 | 0.141 | 3.62× | 0.125 | 3.21× | ok |
| bg/pidigits/4 | 0.169 | 0.429 | 2.54× | 0.484 | 2.86× | ok |
| bg/pidigits/5 | 0.111 | 0.227 | 2.05× | 0.332 | 2.99× | ok |
| bg/revcomp/1 | 0.126 | 0.301 | 2.39× | 0.329 | 2.61× | ok |
| bg/revcomp/5 | 0.112 | 0.289 | 2.58× | 0.365 | 3.26× | ok |
| bg/spectralnorm/1 | 0.163 | 0.354 | 2.17× | 0.450 | 2.76× | ok |
| box2d | 2.099 | 5.905 | 2.81× | 5.649 | 2.69× | ok |
| fmt | 0.728 | 3.169 | 4.35× | 2.709 | 3.72× | ok |
| hexxagon | 0.357 | 0.900 | 2.52× | 1.099 | 3.08× | ok |
| lambda | 0.071 | 0.407 | 5.73× | 0.298 | 4.20× | ok |
| minisat | 0.085 | 0.406 | 4.78× | 0.297 | 3.49× | ok |
| nlohmann-json | 0.575 | 2.567 | 4.46× | 2.296 | 3.99× | ok |
| pugixml | 0.369 | 1.815 | 4.92× | 1.408 | 3.82× | ok |
| pugixml-tests | 4.828 | 20.074 | 4.16× | 16.831 | 3.49× | ok |
| rapidjson | 0.169 | 0.634 | 3.75× | 0.483 | 2.86× | ok |
| re2 | 4.013 | 14.818 | 3.69× | 8.775 | 2.19× | ok |
| re2-test-re2 | 6.230 | 20.076 | 3.22× | 21.557 | 3.46× | ok |
| re2-test-search | 6.349 | 19.055 | 3.00× | 19.651 | 3.10× | ok |
| tramp3d-v4 | 0.938 | 8.390 | 8.94× | 3.295 | 3.51× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.190 | 1.288 | 6.78× | 0.658 | 3.46× | ok |
| Adobe-C++/loop_unroll | 0.675 | 7.371 | 10.92× | 5.978 | 8.86× | ok |
| Adobe-C++/simple_types_constant_folding | 0.347 | 3.937 | 11.35× | 3.471 | 10.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.360 | 3.249 | 9.03× | 2.465 | 6.85× | ok |
| Adobe-C++/stepanov_abstraction | 0.162 | 1.492 | 9.21× | 0.607 | 3.75× | ok |
| Adobe-C++/stepanov_vector | 0.183 | 1.903 | 10.40× | 0.690 | 3.77× | ok |
| Bullet | 8.852 | 54.466 | 6.15× | 37.797 | 4.27× | ok |
| CLAMR | 6.611 | 32.673 | 4.94× | 24.507 | 3.71× | ok |
| CoyoteBench/almabench | 0.048 | 0.238 | 4.96× | 0.145 | 3.02× | ok |
| CoyoteBench/fftbench | 0.189 | 0.567 | 3.00× | 0.613 | 3.24× | ok |
| CoyoteBench/huffbench | 0.053 | 0.309 | 5.83× | 0.164 | 3.09× | ok |
| CoyoteBench/lpbench | 0.046 | 0.218 | 4.74× | 0.244 | 5.30× | ok |
| DOE/HACCKernels | 0.163 | 0.499 | 3.06× | 0.509 | 3.12× | ok |
| DOE/HPCCG | 1.087 | 3.075 | 2.83× | 3.647 | 3.36× | ok |
| DOE/PENNANT | 2.371 | 8.088 | 3.41× | 7.373 | 3.11× | ok |
| DOE/miniFE | 1.224 | 5.691 | 4.65× | 4.196 | 3.43× | ok |
| Misc-C++-EH/spirit | 0.953 | 5.037 | 5.29× | 4.659 | 4.89× | ok |
| Misc-C++-Large/ray | 0.159 | 0.597 | 3.75× | 0.500 | 3.14× | ok |
| Misc-C++-Large/sphereflake | 0.152 | 0.992 | 6.53× | 0.525 | 3.45× | ok |
| Misc-C++/bigfib | 0.208 | 0.752 | 3.62× | 0.722 | 3.47× | ok |
| Misc-C++/oopack_v1p8 | 0.055 | 0.250 | 4.55× | 0.226 | 4.11× | ok |
| Misc-C++/stepanov_container | 0.308 | 1.232 | 4.00× | 1.146 | 3.72× | ok |
| Misc-C++/stepanov_v1p2 | 0.059 | 0.292 | 4.95× | 0.249 | 4.22× | ok |
| PAQ8p | 0.472 | 5.441 | 11.53× | 2.469 | 5.23× | ok |
| Prolangs-C++/life | 0.013 | 0.133 | 10.23× | 0.088 | 6.77× | ok |
| Prolangs-C++/ocean | 0.030 | 0.267 | 8.90× | 0.146 | 4.87× | ok |
| Prolangs-C++/primes | 0.009 | 0.045 | — | 0.043 | — | ok |
| Shootout-C++-EH/except | 0.098 | 0.250 | 2.55× | 0.293 | 2.99× | ok |
| Shootout-C++/ackermann | 0.098 | 0.264 | 2.69× | 0.286 | 2.92× | ok |
| Shootout-C++/ary3 | 0.107 | 0.312 | 2.92× | 0.388 | 3.63× | ok |
| Shootout-C++/fibo | 0.104 | 0.265 | 2.55× | 0.329 | 3.16× | ok |
| Shootout-C++/hash | 0.171 | 0.504 | 2.95× | 0.601 | 3.51× | ok |
| Shootout-C++/hash2 | 0.164 | 0.556 | 3.39× | 0.568 | 3.46× | ok |
| Shootout-C++/heapsort | 0.138 | 0.329 | 2.38× | 0.355 | 2.57× | ok |
| Shootout-C++/lists | 0.122 | 0.310 | 2.54× | 0.341 | 2.80× | ok |
| Shootout-C++/lists1 | 0.129 | 0.346 | 2.68× | 0.399 | 3.09× | ok |
| Shootout-C++/matrix | 0.103 | 0.283 | 2.75× | 0.396 | 3.84× | ok |
| Shootout-C++/methcall | 0.115 | 0.234 | 2.03× | 0.261 | 2.27× | ok |
| Shootout-C++/moments | 0.148 | 0.422 | 2.85× | 0.430 | 2.91× | ok |
| Shootout-C++/random | 0.119 | 0.270 | 2.27× | 0.338 | 2.84× | ok |
| Shootout-C++/sieve | 0.130 | 0.336 | 2.58× | 0.375 | 2.88× | ok |
| SmallPT | 0.052 | 0.402 | 7.73× | 0.216 | 4.15× | ok |
| Stanford/Bubblesort | 0.015 | 0.071 | 4.73× | 0.062 | 4.13× | ok |
| Stanford/FloatMM | 0.017 | 0.081 | 4.76× | 0.097 | 5.71× | ok |
| Stanford/Puzzle | 0.028 | 0.165 | 5.89× | 0.150 | 5.36× | ok |
| Stanford/Treesort | 0.018 | 0.110 | 6.11× | 0.067 | 3.72× | ok |
| bg/binarytrees/2 | 0.100 | 0.547 | 5.47× | 0.321 | 3.21× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.152 | 2.98× | 0.147 | 2.88× | ok |
| bg/fasta/1 | 0.079 | 0.215 | 2.72× | 0.239 | 3.03× | ok |
| bg/fasta/2 | 0.091 | 0.230 | 2.53× | 0.246 | 2.70× | ok |
| bg/fasta/3 | 0.136 | 0.310 | 2.28× | 0.398 | 2.93× | ok |
| bg/fasta/4 | 0.109 | 0.254 | 2.33× | 0.333 | 3.06× | ok |
| bg/fasta/6 | 0.195 | 0.658 | 3.37× | 0.718 | 3.68× | ok |
| bg/mandelbrot/0 | 0.244 | 0.851 | 3.49× | 0.921 | 3.77× | ok |
| bg/mandelbrot/2 | 0.128 | 0.392 | 3.06× | 0.397 | 3.10× | ok |
| bg/mandelbrot/3 | 0.130 | 0.325 | 2.50× | 0.394 | 3.03× | ok |
| bg/mandelbrot/5 | 0.064 | 0.202 | 3.16× | 0.207 | 3.23× | ok |
| bg/mandelbrot/7 | 0.075 | 0.294 | 3.92× | 0.227 | 3.03× | ok |
| bg/mandelbrot/9 | 0.065 | 0.241 | 3.71× | 0.219 | 3.37× | ok |
| bg/nbody/1 | 0.050 | 0.214 | 4.28× | 0.227 | 4.54× | ok |
| bg/nbody/2 | 0.046 | 0.177 | 3.85× | 0.165 | 3.59× | ok |
| bg/nbody/3 | 0.045 | 0.177 | 3.93× | 0.139 | 3.09× | ok |
| bg/nbody/6 | 0.051 | 0.226 | 4.43× | 0.233 | 4.57× | ok |
| bg/pidigits/4 | 0.175 | 0.431 | 2.46× | 0.541 | 3.09× | ok |
| bg/pidigits/5 | 0.116 | 0.275 | 2.37× | 0.363 | 3.13× | ok |
| bg/revcomp/1 | 0.118 | 0.340 | 2.88× | 0.382 | 3.24× | ok |
| bg/revcomp/5 | 0.127 | 0.324 | 2.55× | 0.406 | 3.20× | ok |
| bg/spectralnorm/1 | 0.153 | 0.454 | 2.97× | 0.549 | 3.59× | ok |
| box2d | 2.380 | 10.357 | 4.35× | 6.186 | 2.60× | ok |
| fmt | 1.325 | 7.260 | 5.48× | 5.011 | 3.78× | ok |
| hexxagon | 0.430 | 1.427 | 3.32× | 1.450 | 3.37× | ok |
| lambda | 0.174 | 1.549 | 8.90× | 0.745 | 4.28× | ok |
| minisat | 0.202 | 1.372 | 6.79× | 0.838 | 4.15× | ok |
| nlohmann-json | 1.063 | 4.682 | 4.40× | 4.051 | 3.81× | ok |
| pugixml | 1.024 | 7.898 | 7.71× | 5.402 | 5.28× | ok |
| pugixml-tests | 6.956 | 46.495 | 6.68× | 33.705 | 4.85× | ok |
| rapidjson | 0.303 | 1.645 | 5.43× | 0.922 | 3.04× | ok |
| re2 | 3.913 | 24.576 | 6.28× | 13.023 | 3.33× | ok |
| re2-test-re2 | 8.140 | 35.463 | 4.36× | 31.018 | 3.81× | ok |
| re2-test-search | 8.467 | 31.977 | 3.78× | 29.424 | 3.48× | ok |
| tramp3d-v4 | 3.166 | 28.148 | 8.89× | 17.929 | 5.66× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.089 | 0.188 | 2.11× | 0.252 | 2.83× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.138 | 2.82× | 0.150 | 3.06× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.144 | 2.48× | 0.144 | 2.48× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.048 | 0.132 | 2.75× | 0.162 | 3.38× | ok |
| Adobe-C++/stepanov_abstraction | 0.045 | 0.097 | 2.16× | 0.135 | 3.00× | ok |
| Adobe-C++/stepanov_vector | 0.086 | 0.177 | 2.06× | 0.205 | 2.38× | ok |
| Bullet | 5.702 | 14.665 | 2.57× | 17.872 | 3.13× | ok |
| CLAMR | 2.762 | 6.571 | 2.38× | 9.778 | 3.54× | ok |
| CoyoteBench/almabench | 0.043 | 0.088 | 2.05× | 0.096 | 2.23× | ok |
| CoyoteBench/fftbench | 0.149 | 0.301 | 2.02× | 0.450 | 3.02× | ok |
| CoyoteBench/huffbench | 0.043 | 0.073 | 1.70× | 0.105 | 2.44× | ok |
| CoyoteBench/lpbench | 0.035 | 0.071 | 2.03× | 0.090 | 2.57× | ok |
| DOE/HACCKernels | 0.142 | 0.312 | 2.20× | 0.402 | 2.83× | ok |
| DOE/HPCCG | 0.967 | 1.906 | 1.97× | 2.920 | 3.02× | ok |
| DOE/PENNANT | 1.915 | 3.884 | 2.03× | 4.703 | 2.46× | ok |
| DOE/miniFE | 0.812 | 1.976 | 2.43× | 2.539 | 3.13× | ok |
| Misc-C++-EH/spirit | 0.426 | 1.166 | 2.74× | 1.503 | 3.53× | ok |
| Misc-C++-Large/ray | 0.148 | 0.304 | 2.05× | 0.387 | 2.61× | ok |
| Misc-C++-Large/sphereflake | 0.124 | 0.253 | 2.04× | 0.366 | 2.95× | ok |
| Misc-C++/bigfib | 0.153 | 0.350 | 2.29× | 0.456 | 2.98× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.091 | 2.27× | 0.111 | 2.77× | ok |
| Misc-C++/stepanov_container | 0.201 | 0.462 | 2.30× | 0.629 | 3.13× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.084 | 2.10× | 0.098 | 2.45× | ok |
| PAQ8p | 0.063 | 0.168 | 2.67× | 0.198 | 3.14× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.029 | 2.64× | 0.037 | 3.36× | ok |
| Prolangs-C++/primes | 0.007 | 0.022 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.099 | 0.210 | 2.12× | 0.260 | 2.63× | ok |
| Shootout-C++/ackermann | 0.094 | 0.220 | 2.34× | 0.385 | 4.10× | ok |
| Shootout-C++/ary3 | 0.122 | 0.238 | 1.95× | 0.277 | 2.27× | ok |
| Shootout-C++/fibo | 0.099 | 0.212 | 2.14× | 0.301 | 3.04× | ok |
| Shootout-C++/hash | 0.130 | 0.317 | 2.44× | 0.419 | 3.22× | ok |
| Shootout-C++/hash2 | 0.127 | 0.315 | 2.48× | 0.350 | 2.76× | ok |
| Shootout-C++/heapsort | 0.134 | 0.270 | 2.01× | 0.311 | 2.32× | ok |
| Shootout-C++/lists | 0.101 | 0.226 | 2.24× | 0.302 | 2.99× | ok |
| Shootout-C++/lists1 | 0.113 | 0.238 | 2.11× | 0.380 | 3.36× | ok |
| Shootout-C++/matrix | 0.095 | 0.204 | 2.15× | 0.255 | 2.68× | ok |
| Shootout-C++/methcall | 0.085 | 0.182 | 2.14× | 0.241 | 2.84× | ok |
| Shootout-C++/moments | 0.126 | 0.269 | 2.13× | 0.345 | 2.74× | ok |
| Shootout-C++/random | 0.116 | 0.248 | 2.14× | 0.299 | 2.58× | ok |
| Shootout-C++/sieve | 0.115 | 0.257 | 2.23× | 0.322 | 2.80× | ok |
| SmallPT | 0.037 | 0.064 | 1.73× | 0.099 | 2.68× | ok |
| Stanford/Bubblesort | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| Stanford/FloatMM | 0.012 | 0.030 | 2.50× | 0.038 | 3.17× | ok |
| Stanford/Puzzle | 0.012 | 0.034 | 2.83× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| bg/binarytrees/2 | 0.093 | 0.208 | 2.24× | 0.261 | 2.81× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.080 | 1.82× | 0.102 | 2.32× | ok |
| bg/fasta/1 | 0.068 | 0.131 | 1.93× | 0.161 | 2.37× | ok |
| bg/fasta/2 | 0.068 | 0.144 | 2.12× | 0.185 | 2.72× | ok |
| bg/fasta/3 | 0.105 | 0.247 | 2.35× | 0.317 | 3.02× | ok |
| bg/fasta/4 | 0.106 | 0.201 | 1.90× | 0.240 | 2.26× | ok |
| bg/fasta/6 | 0.169 | 0.368 | 2.18× | 0.484 | 2.86× | ok |
| bg/mandelbrot/0 | 0.190 | 0.409 | 2.15× | 0.638 | 3.36× | ok |
| bg/mandelbrot/2 | 0.116 | 0.265 | 2.28× | 0.385 | 3.32× | ok |
| bg/mandelbrot/3 | 0.127 | 0.282 | 2.22× | 0.339 | 2.67× | ok |
| bg/mandelbrot/5 | 0.057 | 0.121 | 2.12× | 0.141 | 2.47× | ok |
| bg/mandelbrot/7 | 0.063 | 0.123 | 1.95× | 0.147 | 2.33× | ok |
| bg/mandelbrot/9 | 0.050 | 0.112 | 2.24× | 0.142 | 2.84× | ok |
| bg/nbody/1 | 0.040 | 0.085 | 2.12× | 0.101 | 2.53× | ok |
| bg/nbody/2 | 0.041 | 0.079 | 1.93× | 0.096 | 2.34× | ok |
| bg/nbody/3 | 0.038 | 0.077 | 2.03× | 0.096 | 2.53× | ok |
| bg/nbody/6 | 0.037 | 0.084 | 2.27× | 0.105 | 2.84× | ok |
| bg/pidigits/4 | 0.164 | 0.386 | 2.35× | 0.449 | 2.74× | ok |
| bg/pidigits/5 | 0.114 | 0.220 | 1.93× | 0.309 | 2.71× | ok |
| bg/revcomp/1 | 0.123 | 0.243 | 1.98× | 0.298 | 2.42× | ok |
| bg/revcomp/5 | 0.106 | 0.211 | 1.99× | 0.338 | 3.19× | ok |
| bg/spectralnorm/1 | 0.144 | 0.325 | 2.26× | 0.398 | 2.76× | ok |
| box2d | 1.871 | 3.979 | 2.13× | 4.274 | 2.28× | ok |
| fmt | 0.566 | 1.442 | 2.55× | 2.131 | 3.77× | ok |
| hexxagon | 0.348 | 0.816 | 2.34× | 1.025 | 2.95× | ok |
| lambda | 0.056 | 0.169 | 3.02× | 0.208 | 3.71× | ok |
| minisat | 0.072 | 0.180 | 2.50× | 0.212 | 2.94× | ok |
| nlohmann-json | 0.446 | 1.143 | 2.56× | 1.728 | 3.87× | ok |
| pugixml | 0.278 | 0.702 | 2.53× | 1.027 | 3.69× | ok |
| pugixml-tests | 4.088 | 10.145 | 2.48× | 11.736 | 2.87× | ok |
| rapidjson | 0.138 | 0.335 | 2.43× | 0.374 | 2.71× | ok |
| re2 | 3.643 | 9.303 | 2.55× | 7.409 | 2.03× | ok |
| re2-test-re2 | 5.632 | 12.870 | 2.29× | 17.976 | 3.19× | ok |
| re2-test-search | 5.600 | 12.882 | 2.30× | 18.230 | 3.26× | ok |
| tramp3d-v4 | 0.833 | 2.913 | 3.50× | 1.914 | 2.30× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
