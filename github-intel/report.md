# Public benchmarks: Intel (GitHub)

Measured compiler: [`af0499db3`](https://github.com/urustc/urustc/commit/af0499db322ce6ed4f8746ae337c0563a44952c1) · [CI run](https://github.com/urustc/urustc/actions/runs/50497786039) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.31× | 79 | 2.86× | 79 |
| Compile CPU, `-O0` | 3.16× | 79 | 3.09× | 79 |
| Compile CPU, `-O3` | 4.38× | 80 | 3.82× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.04× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.14× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.14× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.940 to 1.057; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.097 | 0.361 | 3.72× | 0.303 | 3.12× | ok |
| Adobe-C++/loop_unroll | 0.074 | 0.790 | 10.68× | 0.248 | 3.35× | ok |
| Adobe-C++/simple_types_constant_folding | 0.077 | 0.945 | 12.27× | 0.296 | 3.84× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.067 | 0.665 | 9.93× | 0.331 | 4.94× | ok |
| Adobe-C++/stepanov_abstraction | 0.053 | 0.260 | 4.91× | 0.159 | 3.00× | ok |
| Adobe-C++/stepanov_vector | 0.108 | 0.394 | 3.65× | 0.290 | 2.69× | ok |
| Bullet | 7.561 | 23.140 | 3.06× | 22.076 | 2.92× | ok |
| CLAMR | 3.519 | 12.176 | 3.46× | 12.367 | 3.51× | ok |
| CoyoteBench/almabench | 0.038 | 0.113 | 2.97× | 0.097 | 2.55× | ok |
| CoyoteBench/fftbench | 0.149 | 0.349 | 2.34× | 0.477 | 3.20× | ok |
| CoyoteBench/huffbench | 0.041 | 0.087 | 2.12× | 0.114 | 2.78× | ok |
| CoyoteBench/lpbench | 0.037 | 0.092 | 2.49× | 0.102 | 2.76× | ok |
| DOE/HACCKernels | 0.157 | 0.367 | 2.34× | 0.474 | 3.02× | ok |
| DOE/HPCCG | 0.870 | 2.223 | 2.56× | 2.616 | 3.01× | ok |
| DOE/PENNANT | 2.146 | 5.397 | 2.51× | 5.848 | 2.73× | ok |
| DOE/miniFE | 0.902 | 2.659 | 2.95× | 2.842 | 3.15× | ok |
| Misc-C++-EH/spirit | 0.577 | 3.611 | 6.26× | 2.220 | 3.85× | ok |
| Misc-C++-Large/ray | 0.148 | 0.376 | 2.54× | 0.453 | 3.06× | ok |
| Misc-C++-Large/sphereflake | 0.137 | 0.310 | 2.26× | 0.372 | 2.72× | ok |
| Misc-C++/bigfib | 0.170 | 0.532 | 3.13× | 0.569 | 3.35× | ok |
| Misc-C++/oopack_v1p8 | 0.044 | 0.130 | 2.95× | 0.128 | 2.91× | ok |
| Misc-C++/stepanov_container | 0.232 | 0.832 | 3.59× | 0.740 | 3.19× | ok |
| Misc-C++/stepanov_v1p2 | 0.041 | 0.163 | 3.98× | 0.123 | 3.00× | ok |
| PAQ8p | 0.092 | 0.642 | 6.98× | 0.332 | 3.61× | ok |
| Prolangs-C++/life | 0.004 | 0.040 | — | 0.033 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.088 | 6.29× | 0.064 | 4.57× | ok |
| Prolangs-C++/primes | 0.007 | 0.031 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.096 | 0.232 | 2.42× | 0.330 | 3.44× | ok |
| Shootout-C++/ackermann | 0.097 | 0.228 | 2.35× | 0.320 | 3.30× | ok |
| Shootout-C++/ary3 | 0.109 | 0.291 | 2.67× | 0.313 | 2.87× | ok |
| Shootout-C++/fibo | 0.102 | 0.228 | 2.24× | 0.319 | 3.13× | ok |
| Shootout-C++/hash | 0.153 | 0.415 | 2.71× | 0.469 | 3.07× | ok |
| Shootout-C++/hash2 | 0.139 | 0.389 | 2.80× | 0.401 | 2.88× | ok |
| Shootout-C++/heapsort | 0.134 | 0.274 | 2.04× | 0.354 | 2.64× | ok |
| Shootout-C++/lists | 0.107 | 0.274 | 2.56× | 0.308 | 2.88× | ok |
| Shootout-C++/lists1 | 0.134 | 0.303 | 2.26× | 0.337 | 2.51× | ok |
| Shootout-C++/matrix | 0.090 | 0.219 | 2.43× | 0.259 | 2.88× | ok |
| Shootout-C++/methcall | 0.094 | 0.208 | 2.21× | 0.275 | 2.93× | ok |
| Shootout-C++/moments | 0.134 | 0.344 | 2.57× | 0.355 | 2.65× | ok |
| Shootout-C++/random | 0.113 | 0.249 | 2.20× | 0.384 | 3.40× | ok |
| Shootout-C++/sieve | 0.121 | 0.320 | 2.64× | 0.356 | 2.94× | ok |
| SmallPT | 0.040 | 0.119 | 2.97× | 0.118 | 2.95× | ok |
| Stanford/Bubblesort | 0.012 | 0.036 | 3.00× | 0.041 | 3.42× | ok |
| Stanford/FloatMM | 0.012 | 0.037 | 3.08× | 0.041 | 3.42× | ok |
| Stanford/Puzzle | 0.013 | 0.047 | 3.62× | 0.047 | 3.62× | ok |
| Stanford/Treesort | 0.012 | 0.040 | 3.33× | 0.042 | 3.50× | ok |
| bg/binarytrees/2 | 0.096 | 0.218 | 2.27× | 0.286 | 2.98× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.098 | 2.13× | 0.111 | 2.41× | ok |
| bg/fasta/1 | 0.072 | 0.180 | 2.50× | 0.188 | 2.61× | ok |
| bg/fasta/2 | 0.071 | 0.182 | 2.56× | 0.182 | 2.56× | ok |
| bg/fasta/3 | 0.115 | 0.237 | 2.06× | 0.305 | 2.65× | ok |
| bg/fasta/4 | 0.101 | 0.212 | 2.10× | 0.239 | 2.37× | ok |
| bg/fasta/6 | 0.185 | 0.535 | 2.89× | 0.572 | 3.09× | ok |
| bg/mandelbrot/0 | 0.214 | 0.620 | 2.90× | 0.591 | 2.76× | ok |
| bg/mandelbrot/2 | 0.135 | 0.306 | 2.27× | 0.433 | 3.21× | ok |
| bg/mandelbrot/3 | 0.134 | 0.292 | 2.18× | 0.363 | 2.71× | ok |
| bg/mandelbrot/5 | 0.061 | 0.166 | 2.72× | 0.193 | 3.16× | ok |
| bg/mandelbrot/7 | 0.064 | 0.192 | 3.00× | 0.166 | 2.59× | ok |
| bg/mandelbrot/9 | 0.063 | 0.142 | 2.25× | 0.194 | 3.08× | ok |
| bg/nbody/1 | 0.041 | 0.143 | 3.49× | 0.122 | 2.98× | ok |
| bg/nbody/2 | 0.038 | 0.094 | 2.47× | 0.103 | 2.71× | ok |
| bg/nbody/3 | 0.034 | 0.100 | 2.94× | 0.106 | 3.12× | ok |
| bg/nbody/6 | 0.040 | 0.141 | 3.52× | 0.120 | 3.00× | ok |
| bg/pidigits/4 | 0.173 | 0.439 | 2.54× | 0.507 | 2.93× | ok |
| bg/pidigits/5 | 0.109 | 0.239 | 2.19× | 0.316 | 2.90× | ok |
| bg/revcomp/1 | 0.110 | 0.338 | 3.07× | 0.359 | 3.26× | ok |
| bg/revcomp/5 | 0.111 | 0.268 | 2.41× | 0.327 | 2.95× | ok |
| bg/spectralnorm/1 | 0.165 | 0.356 | 2.16× | 0.499 | 3.02× | ok |
| box2d | 2.125 | 5.962 | 2.81× | 6.305 | 2.97× | ok |
| fmt | 0.676 | 3.201 | 4.74× | 2.708 | 4.01× | ok |
| hexxagon | 0.363 | 0.921 | 2.54× | 1.117 | 3.08× | ok |
| lambda | 0.070 | 0.426 | 6.09× | 0.300 | 4.29× | ok |
| minisat | 0.087 | 0.408 | 4.69× | 0.290 | 3.33× | ok |
| nlohmann-json | 0.536 | 2.624 | 4.90× | 2.447 | 4.57× | ok |
| pugixml | 0.371 | 1.863 | 5.02× | 1.428 | 3.85× | ok |
| pugixml-tests | 4.942 | 20.383 | 4.12× | 17.776 | 3.60× | ok |
| rapidjson | 0.159 | 0.628 | 3.95× | 0.492 | 3.09× | ok |
| re2 | 3.776 | 14.439 | 3.82× | 8.857 | 2.35× | ok |
| re2-test-re2 | 6.325 | 20.783 | 3.29× | 20.605 | 3.26× | ok |
| re2-test-search | 6.529 | 19.538 | 2.99× | 19.562 | 3.00× | ok |
| tramp3d-v4 | 1.012 | 11.261 | 11.13× | 3.441 | 3.40× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.163 | 1.330 | 8.16× | 0.665 | 4.08× | ok |
| Adobe-C++/loop_unroll | 0.603 | 7.650 | 12.69× | 6.198 | 10.28× | ok |
| Adobe-C++/simple_types_constant_folding | 0.358 | 4.120 | 11.51× | 3.430 | 9.58× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.365 | 3.322 | 9.10× | 2.560 | 7.01× | ok |
| Adobe-C++/stepanov_abstraction | 0.132 | 1.567 | 11.87× | 0.599 | 4.54× | ok |
| Adobe-C++/stepanov_vector | 0.163 | 1.974 | 12.11× | 0.833 | 5.11× | ok |
| Bullet | 8.719 | 52.868 | 6.06× | 38.652 | 4.43× | ok |
| CLAMR | 5.627 | 32.800 | 5.83× | 26.326 | 4.68× | ok |
| CoyoteBench/almabench | 0.041 | 0.219 | 5.34× | 0.156 | 3.80× | ok |
| CoyoteBench/fftbench | 0.193 | 0.579 | 3.00× | 0.650 | 3.37× | ok |
| CoyoteBench/huffbench | 0.051 | 0.321 | 6.29× | 0.184 | 3.61× | ok |
| CoyoteBench/lpbench | 0.047 | 0.220 | 4.68× | 0.249 | 5.30× | ok |
| DOE/HACCKernels | 0.186 | 0.506 | 2.72× | 0.509 | 2.74× | ok |
| DOE/HPCCG | 0.936 | 3.054 | 3.26× | 3.031 | 3.24× | ok |
| DOE/PENNANT | 2.383 | 9.319 | 3.91× | 7.523 | 3.16× | ok |
| DOE/miniFE | 1.210 | 5.908 | 4.88× | 4.709 | 3.89× | ok |
| Misc-C++-EH/spirit | 0.835 | 5.066 | 6.07× | 4.710 | 5.64× | ok |
| Misc-C++-Large/ray | 0.160 | 0.674 | 4.21× | 0.536 | 3.35× | ok |
| Misc-C++-Large/sphereflake | 0.151 | 1.043 | 6.91× | 0.479 | 3.17× | ok |
| Misc-C++/bigfib | 0.208 | 0.758 | 3.64× | 0.760 | 3.65× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.252 | 4.75× | 0.231 | 4.36× | ok |
| Misc-C++/stepanov_container | 0.296 | 1.263 | 4.27× | 1.266 | 4.28× | ok |
| Misc-C++/stepanov_v1p2 | 0.055 | 0.281 | 5.11× | 0.251 | 4.56× | ok |
| PAQ8p | 0.411 | 5.505 | 13.39× | 2.175 | 5.29× | ok |
| Prolangs-C++/life | 0.012 | 0.132 | 11.00× | 0.083 | 6.92× | ok |
| Prolangs-C++/ocean | 0.029 | 0.278 | 9.59× | 0.162 | 5.59× | ok |
| Prolangs-C++/primes | 0.009 | 0.046 | — | 0.046 | — | ok |
| Shootout-C++-EH/except | 0.100 | 0.271 | 2.71× | 0.341 | 3.41× | ok |
| Shootout-C++/ackermann | 0.101 | 0.280 | 2.77× | 0.337 | 3.34× | ok |
| Shootout-C++/ary3 | 0.124 | 0.343 | 2.77× | 0.349 | 2.81× | ok |
| Shootout-C++/fibo | 0.108 | 0.281 | 2.60× | 0.328 | 3.04× | ok |
| Shootout-C++/hash | 0.173 | 0.558 | 3.23× | 0.611 | 3.53× | ok |
| Shootout-C++/hash2 | 0.167 | 0.559 | 3.35× | 0.581 | 3.48× | ok |
| Shootout-C++/heapsort | 0.138 | 0.317 | 2.30× | 0.367 | 2.66× | ok |
| Shootout-C++/lists | 0.113 | 0.316 | 2.80× | 0.334 | 2.96× | ok |
| Shootout-C++/lists1 | 0.146 | 0.367 | 2.51× | 0.389 | 2.66× | ok |
| Shootout-C++/matrix | 0.096 | 0.278 | 2.90× | 0.486 | 5.06× | ok |
| Shootout-C++/methcall | 0.100 | 0.258 | 2.58× | 0.300 | 3.00× | ok |
| Shootout-C++/moments | 0.150 | 0.429 | 2.86× | 0.438 | 2.92× | ok |
| Shootout-C++/random | 0.116 | 0.274 | 2.36× | 0.336 | 2.90× | ok |
| Shootout-C++/sieve | 0.129 | 0.341 | 2.64× | 0.389 | 3.02× | ok |
| SmallPT | 0.056 | 0.391 | 6.98× | 0.216 | 3.86× | ok |
| Stanford/Bubblesort | 0.015 | 0.072 | 4.80× | 0.062 | 4.13× | ok |
| Stanford/FloatMM | 0.017 | 0.082 | 4.82× | 0.089 | 5.24× | ok |
| Stanford/Puzzle | 0.028 | 0.168 | 6.00× | 0.155 | 5.54× | ok |
| Stanford/Treesort | 0.019 | 0.116 | 6.11× | 0.069 | 3.63× | ok |
| bg/binarytrees/2 | 0.102 | 0.569 | 5.58× | 0.328 | 3.22× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.159 | 3.12× | 0.159 | 3.12× | ok |
| bg/fasta/1 | 0.079 | 0.234 | 2.96× | 0.232 | 2.94× | ok |
| bg/fasta/2 | 0.087 | 0.236 | 2.71× | 0.252 | 2.90× | ok |
| bg/fasta/3 | 0.115 | 0.301 | 2.62× | 0.371 | 3.23× | ok |
| bg/fasta/4 | 0.101 | 0.257 | 2.54× | 0.294 | 2.91× | ok |
| bg/fasta/6 | 0.209 | 0.603 | 2.89× | 0.743 | 3.56× | ok |
| bg/mandelbrot/0 | 0.242 | 0.875 | 3.62× | 0.848 | 3.50× | ok |
| bg/mandelbrot/2 | 0.139 | 0.358 | 2.58× | 0.405 | 2.91× | ok |
| bg/mandelbrot/3 | 0.135 | 0.335 | 2.48× | 0.404 | 2.99× | ok |
| bg/mandelbrot/5 | 0.068 | 0.206 | 3.03× | 0.185 | 2.72× | ok |
| bg/mandelbrot/7 | 0.077 | 0.302 | 3.92× | 0.257 | 3.34× | ok |
| bg/mandelbrot/9 | 0.074 | 0.225 | 3.04× | 0.227 | 3.07× | ok |
| bg/nbody/1 | 0.053 | 0.224 | 4.23× | 0.232 | 4.38× | ok |
| bg/nbody/2 | 0.046 | 0.181 | 3.93× | 0.164 | 3.57× | ok |
| bg/nbody/3 | 0.040 | 0.173 | 4.32× | 0.146 | 3.65× | ok |
| bg/nbody/6 | 0.052 | 0.233 | 4.48× | 0.227 | 4.37× | ok |
| bg/pidigits/4 | 0.180 | 0.498 | 2.77× | 0.606 | 3.37× | ok |
| bg/pidigits/5 | 0.111 | 0.279 | 2.51× | 0.373 | 3.36× | ok |
| bg/revcomp/1 | 0.138 | 0.348 | 2.52× | 0.423 | 3.07× | ok |
| bg/revcomp/5 | 0.127 | 0.312 | 2.46× | 0.428 | 3.37× | ok |
| bg/spectralnorm/1 | 0.176 | 0.481 | 2.73× | 0.529 | 3.01× | ok |
| box2d | 2.394 | 10.549 | 4.41× | 6.002 | 2.51× | ok |
| fmt | 1.256 | 7.306 | 5.82× | 5.491 | 4.37× | ok |
| hexxagon | 0.411 | 1.450 | 3.53× | 1.467 | 3.57× | ok |
| lambda | 0.165 | 1.412 | 8.56× | 0.756 | 4.58× | ok |
| minisat | 0.188 | 1.398 | 7.44× | 0.860 | 4.57× | ok |
| nlohmann-json | 1.017 | 4.441 | 4.37× | 3.945 | 3.88× | ok |
| pugixml | 0.910 | 7.544 | 8.29× | 5.467 | 6.01× | ok |
| pugixml-tests | 6.828 | 47.169 | 6.91× | 32.353 | 4.74× | ok |
| rapidjson | 0.330 | 1.616 | 4.90× | 0.982 | 2.98× | ok |
| re2 | 3.794 | 25.403 | 6.70× | 13.209 | 3.48× | ok |
| re2-test-re2 | 8.162 | 36.839 | 4.51× | 29.372 | 3.60× | ok |
| re2-test-search | 7.805 | 33.190 | 4.25× | 27.791 | 3.56× | ok |
| tramp3d-v4 | 3.178 | 27.103 | 8.53× | 18.570 | 5.84× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.088 | 0.196 | 2.23× | 0.259 | 2.94× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.145 | 2.84× | 0.142 | 2.78× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.151 | 2.90× | 0.149 | 2.87× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.050 | 0.135 | 2.70× | 0.168 | 3.36× | ok |
| Adobe-C++/stepanov_abstraction | 0.043 | 0.104 | 2.42× | 0.121 | 2.81× | ok |
| Adobe-C++/stepanov_vector | 0.087 | 0.179 | 2.06× | 0.232 | 2.67× | ok |
| Bullet | 6.871 | 15.266 | 2.22× | 18.017 | 2.62× | ok |
| CLAMR | 3.101 | 7.318 | 2.36× | 10.149 | 3.27× | ok |
| CoyoteBench/almabench | 0.037 | 0.093 | 2.51× | 0.090 | 2.43× | ok |
| CoyoteBench/fftbench | 0.145 | 0.309 | 2.13× | 0.442 | 3.05× | ok |
| CoyoteBench/huffbench | 0.040 | 0.073 | 1.82× | 0.108 | 2.70× | ok |
| CoyoteBench/lpbench | 0.036 | 0.073 | 2.03× | 0.095 | 2.64× | ok |
| DOE/HACCKernels | 0.143 | 0.328 | 2.29× | 0.442 | 3.09× | ok |
| DOE/HPCCG | 0.846 | 1.942 | 2.30× | 2.443 | 2.89× | ok |
| DOE/PENNANT | 1.822 | 3.839 | 2.11× | 5.239 | 2.88× | ok |
| DOE/miniFE | 0.826 | 1.724 | 2.09× | 2.454 | 2.97× | ok |
| Misc-C++-EH/spirit | 0.418 | 1.297 | 3.10× | 1.442 | 3.45× | ok |
| Misc-C++-Large/ray | 0.141 | 0.310 | 2.20× | 0.411 | 2.91× | ok |
| Misc-C++-Large/sphereflake | 0.134 | 0.277 | 2.07× | 0.346 | 2.58× | ok |
| Misc-C++/bigfib | 0.150 | 0.353 | 2.35× | 0.482 | 3.21× | ok |
| Misc-C++/oopack_v1p8 | 0.043 | 0.093 | 2.16× | 0.113 | 2.63× | ok |
| Misc-C++/stepanov_container | 0.206 | 0.488 | 2.37× | 0.624 | 3.03× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.086 | 2.26× | 0.102 | 2.68× | ok |
| PAQ8p | 0.064 | 0.170 | 2.66× | 0.187 | 2.92× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.012 | 0.030 | 2.50× | 0.041 | 3.42× | ok |
| Prolangs-C++/primes | 0.007 | 0.021 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.095 | 0.233 | 2.45× | 0.308 | 3.24× | ok |
| Shootout-C++/ackermann | 0.098 | 0.231 | 2.36× | 0.306 | 3.12× | ok |
| Shootout-C++/ary3 | 0.106 | 0.265 | 2.50× | 0.288 | 2.72× | ok |
| Shootout-C++/fibo | 0.100 | 0.235 | 2.35× | 0.307 | 3.07× | ok |
| Shootout-C++/hash | 0.140 | 0.319 | 2.28× | 0.419 | 2.99× | ok |
| Shootout-C++/hash2 | 0.130 | 0.293 | 2.25× | 0.357 | 2.75× | ok |
| Shootout-C++/heapsort | 0.136 | 0.274 | 2.01× | 0.343 | 2.52× | ok |
| Shootout-C++/lists | 0.103 | 0.230 | 2.23× | 0.282 | 2.74× | ok |
| Shootout-C++/lists1 | 0.128 | 0.248 | 1.94× | 0.307 | 2.40× | ok |
| Shootout-C++/matrix | 0.088 | 0.223 | 2.53× | 0.249 | 2.83× | ok |
| Shootout-C++/methcall | 0.092 | 0.205 | 2.23× | 0.261 | 2.84× | ok |
| Shootout-C++/moments | 0.126 | 0.275 | 2.18× | 0.317 | 2.52× | ok |
| Shootout-C++/random | 0.114 | 0.249 | 2.18× | 0.356 | 3.12× | ok |
| Shootout-C++/sieve | 0.116 | 0.230 | 1.98× | 0.322 | 2.78× | ok |
| SmallPT | 0.038 | 0.077 | 2.03× | 0.106 | 2.79× | ok |
| Stanford/Bubblesort | 0.012 | 0.031 | 2.58× | 0.039 | 3.25× | ok |
| Stanford/FloatMM | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| Stanford/Puzzle | 0.013 | 0.033 | 2.54× | 0.044 | 3.38× | ok |
| Stanford/Treesort | 0.012 | 0.032 | 2.67× | 0.039 | 3.25× | ok |
| bg/binarytrees/2 | 0.095 | 0.216 | 2.27× | 0.269 | 2.83× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.083 | 1.84× | 0.104 | 2.31× | ok |
| bg/fasta/1 | 0.069 | 0.145 | 2.10× | 0.169 | 2.45× | ok |
| bg/fasta/2 | 0.067 | 0.146 | 2.18× | 0.168 | 2.51× | ok |
| bg/fasta/3 | 0.112 | 0.210 | 1.88× | 0.297 | 2.65× | ok |
| bg/fasta/4 | 0.099 | 0.205 | 2.07× | 0.231 | 2.33× | ok |
| bg/fasta/6 | 0.168 | 0.389 | 2.32× | 0.487 | 2.90× | ok |
| bg/mandelbrot/0 | 0.193 | 0.412 | 2.13× | 0.598 | 3.10× | ok |
| bg/mandelbrot/2 | 0.116 | 0.275 | 2.37× | 0.359 | 3.09× | ok |
| bg/mandelbrot/3 | 0.132 | 0.301 | 2.28× | 0.349 | 2.64× | ok |
| bg/mandelbrot/5 | 0.058 | 0.134 | 2.31× | 0.146 | 2.52× | ok |
| bg/mandelbrot/7 | 0.060 | 0.124 | 2.07× | 0.148 | 2.47× | ok |
| bg/mandelbrot/9 | 0.060 | 0.102 | 1.70× | 0.137 | 2.28× | ok |
| bg/nbody/1 | 0.038 | 0.082 | 2.16× | 0.102 | 2.68× | ok |
| bg/nbody/2 | 0.037 | 0.079 | 2.14× | 0.095 | 2.57× | ok |
| bg/nbody/3 | 0.034 | 0.075 | 2.21× | 0.097 | 2.85× | ok |
| bg/nbody/6 | 0.037 | 0.087 | 2.35× | 0.101 | 2.73× | ok |
| bg/pidigits/4 | 0.169 | 0.398 | 2.36× | 0.561 | 3.32× | ok |
| bg/pidigits/5 | 0.106 | 0.237 | 2.24× | 0.284 | 2.68× | ok |
| bg/revcomp/1 | 0.105 | 0.272 | 2.59× | 0.315 | 3.00× | ok |
| bg/revcomp/5 | 0.110 | 0.222 | 2.02× | 0.293 | 2.66× | ok |
| bg/spectralnorm/1 | 0.156 | 0.323 | 2.07× | 0.476 | 3.05× | ok |
| box2d | 1.925 | 4.169 | 2.17× | 5.486 | 2.85× | ok |
| fmt | 0.585 | 1.492 | 2.55× | 2.155 | 3.68× | ok |
| hexxagon | 0.347 | 0.829 | 2.39× | 1.043 | 3.01× | ok |
| lambda | 0.056 | 0.177 | 3.16× | 0.213 | 3.80× | ok |
| minisat | 0.073 | 0.178 | 2.44× | 0.212 | 2.90× | ok |
| nlohmann-json | 0.427 | 1.176 | 2.75× | 1.813 | 4.25× | ok |
| pugixml | 0.298 | 0.716 | 2.40× | 1.045 | 3.51× | ok |
| pugixml-tests | 4.139 | 10.103 | 2.44× | 12.034 | 2.91× | ok |
| rapidjson | 0.131 | 0.331 | 2.53× | 0.378 | 2.89× | ok |
| re2 | 3.996 | 9.469 | 2.37× | 7.575 | 1.90× | ok |
| re2-test-re2 | 5.950 | 13.491 | 2.27× | 17.408 | 2.93× | ok |
| re2-test-search | 5.437 | 13.410 | 2.47× | 17.060 | 3.14× | ok |
| tramp3d-v4 | 0.866 | 2.992 | 3.45× | 2.027 | 2.34× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
