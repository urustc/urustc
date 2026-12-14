# Public benchmarks: AMD EPYC

Measured compiler: [`3b71d8107`](https://github.com/urustc/urustc/commit/3b71d8107985c128f1ca293f179417a0be0dde18) · [CI run](https://github.com/urustc/urustc/actions/runs/49231396938) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V45 96-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.18× | 75 | 2.66× | 75 |
| Compile CPU, `-O0` | 3.05× | 78 | 2.92× | 78 |
| Compile CPU, `-O3` | 4.24× | 79 | 3.71× | 79 |
| Compile peak RSS, `-O0` | 1.41× | 81 | 2.14× | 81 |
| Compile peak RSS, `-O3` | 1.68× | 81 | 2.26× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.15× | 81 | 1.11× | 81 |
| Run CPU, `-O3` | 1.04× | 80 | 1.05× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.850 to 1.159; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.069 | 0.232 | 3.36× | 0.206 | 2.99× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.485 | 9.51× | 0.179 | 3.51× | ok |
| Adobe-C++/simple_types_constant_folding | 0.061 | 0.575 | 9.43× | 0.217 | 3.56× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.049 | 0.420 | 8.57× | 0.172 | 3.51× | ok |
| Adobe-C++/stepanov_abstraction | 0.044 | 0.184 | 4.18× | 0.100 | 2.27× | ok |
| Adobe-C++/stepanov_vector | 0.073 | 0.282 | 3.86× | 0.191 | 2.62× | ok |
| Bullet | 4.829 | 18.335 | 3.80× | 14.531 | 3.01× | ok |
| CLAMR | 2.495 | 9.450 | 3.79× | 6.977 | 2.80× | ok |
| CoyoteBench/almabench | 0.028 | 0.082 | 2.93× | 0.077 | 2.75× | ok |
| CoyoteBench/fftbench | 0.104 | 0.245 | 2.36× | 0.266 | 2.56× | ok |
| CoyoteBench/huffbench | 0.028 | 0.068 | 2.43× | 0.089 | 3.18× | ok |
| CoyoteBench/lpbench | 0.029 | 0.078 | 2.69× | 0.075 | 2.59× | ok |
| DOE/HACCKernels | 0.104 | 0.249 | 2.39× | 0.302 | 2.90× | ok |
| DOE/HPCCG | 0.641 | 1.502 | 2.34× | 2.022 | 3.15× | ok |
| DOE/PENNANT | 1.439 | 3.988 | 2.77× | 4.113 | 2.86× | ok |
| DOE/miniFE | 0.707 | 1.948 | 2.76× | 1.994 | 2.82× | ok |
| Misc-C++-EH/spirit | 0.420 | 2.451 | 5.84× | 1.577 | 3.75× | ok |
| Misc-C++-Large/ray | 0.118 | 0.286 | 2.42× | 0.331 | 2.81× | ok |
| Misc-C++-Large/sphereflake | 0.095 | 0.238 | 2.51× | 0.252 | 2.65× | ok |
| Misc-C++/bigfib | 0.118 | 0.462 | 3.92× | 0.353 | 2.99× | ok |
| Misc-C++/oopack_v1p8 | 0.032 | 0.090 | 2.81× | 0.088 | 2.75× | ok |
| Misc-C++/stepanov_container | 0.156 | 0.554 | 3.55× | 0.492 | 3.15× | ok |
| Misc-C++/stepanov_v1p2 | 0.033 | 0.133 | 4.03× | 0.094 | 2.85× | ok |
| PAQ8p | 0.067 | 0.430 | 6.42× | 0.207 | 3.09× | ok |
| Prolangs-C++/life | 0.004 | 0.030 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.060 | 6.00× | 0.044 | 4.40× | ok |
| Prolangs-C++/primes | 0.006 | 0.026 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.159 | 2.30× | 0.191 | 2.77× | ok |
| Shootout-C++/ackermann | 0.071 | 0.150 | 2.11× | 0.234 | 3.30× | ok |
| Shootout-C++/ary3 | 0.089 | 0.190 | 2.13× | 0.243 | 2.73× | ok |
| Shootout-C++/fibo | 0.075 | 0.162 | 2.16× | 0.206 | 2.75× | ok |
| Shootout-C++/hash | 0.100 | 0.287 | 2.87× | 0.310 | 3.10× | ok |
| Shootout-C++/hash2 | 0.119 | 0.302 | 2.54× | 0.294 | 2.47× | ok |
| Shootout-C++/heapsort | 0.088 | 0.183 | 2.08× | 0.232 | 2.64× | ok |
| Shootout-C++/lists | 0.080 | 0.214 | 2.67× | 0.232 | 2.90× | ok |
| Shootout-C++/lists1 | 0.091 | 0.223 | 2.45× | 0.253 | 2.78× | ok |
| Shootout-C++/matrix | 0.073 | 0.158 | 2.16× | 0.209 | 2.86× | ok |
| Shootout-C++/methcall | 0.075 | 0.154 | 2.05× | 0.211 | 2.81× | ok |
| Shootout-C++/moments | 0.100 | 0.249 | 2.49× | 0.261 | 2.61× | ok |
| Shootout-C++/random | 0.090 | 0.197 | 2.19× | 0.223 | 2.48× | ok |
| Shootout-C++/sieve | 0.088 | 0.221 | 2.51× | 0.263 | 2.99× | ok |
| SmallPT | 0.030 | 0.089 | 2.97× | 0.083 | 2.77× | ok |
| Stanford/Bubblesort | 0.010 | 0.031 | 3.10× | 0.035 | 3.50× | ok |
| Stanford/FloatMM | 0.010 | 0.030 | 3.00× | 0.036 | 3.60× | ok |
| Stanford/Puzzle | 0.010 | 0.036 | 3.60× | 0.036 | 3.60× | ok |
| Stanford/Treesort | 0.009 | 0.034 | — | 0.035 | — | ok |
| bg/binarytrees/2 | 0.073 | 0.156 | 2.14× | 0.184 | 2.52× | ok |
| bg/fannkuchredux/3 | 0.034 | 0.071 | 2.09× | 0.079 | 2.32× | ok |
| bg/fasta/1 | 0.055 | 0.127 | 2.31× | 0.140 | 2.55× | ok |
| bg/fasta/2 | 0.055 | 0.136 | 2.47× | 0.142 | 2.58× | ok |
| bg/fasta/3 | 0.080 | 0.171 | 2.14× | 0.223 | 2.79× | ok |
| bg/fasta/4 | 0.076 | 0.163 | 2.14× | 0.193 | 2.54× | ok |
| bg/fasta/6 | 0.137 | 0.386 | 2.82× | 0.419 | 3.06× | ok |
| bg/mandelbrot/0 | 0.153 | 0.443 | 2.90× | 0.419 | 2.74× | ok |
| bg/mandelbrot/2 | 0.095 | 0.244 | 2.57× | 0.276 | 2.91× | ok |
| bg/mandelbrot/3 | 0.104 | 0.208 | 2.00× | 0.290 | 2.79× | ok |
| bg/mandelbrot/5 | 0.046 | 0.103 | 2.24× | 0.182 | 3.96× | ok |
| bg/mandelbrot/7 | 0.047 | 0.119 | 2.53× | 0.130 | 2.77× | ok |
| bg/mandelbrot/9 | 0.047 | 0.117 | 2.49× | 0.122 | 2.60× | ok |
| bg/nbody/1 | 0.031 | 0.102 | 3.29× | 0.091 | 2.94× | ok |
| bg/nbody/2 | 0.029 | 0.072 | 2.48× | 0.081 | 2.79× | ok |
| bg/nbody/3 | 0.031 | 0.075 | 2.42× | 0.081 | 2.61× | ok |
| bg/nbody/6 | 0.033 | 0.107 | 3.24× | 0.095 | 2.88× | ok |
| bg/pidigits/4 | 0.147 | 0.341 | 2.32× | 0.372 | 2.53× | ok |
| bg/pidigits/5 | 0.087 | 0.189 | 2.17× | 0.242 | 2.78× | ok |
| bg/revcomp/1 | 0.100 | 0.235 | 2.35× | 0.248 | 2.48× | ok |
| bg/revcomp/5 | 0.083 | 0.206 | 2.48× | 0.242 | 2.92× | ok |
| bg/spectralnorm/1 | 0.117 | 0.254 | 2.17× | 0.343 | 2.93× | ok |
| box2d | 1.662 | 4.540 | 2.73× | 4.799 | 2.89× | ok |
| fmt | 0.627 | 2.315 | 3.69× | 1.772 | 2.83× | ok |
| hexxagon | 0.274 | 0.633 | 2.31× | 0.894 | 3.26× | ok |
| lambda | 0.060 | 0.304 | 5.07× | 0.218 | 3.63× | ok |
| minisat | 0.068 | 0.318 | 4.68× | 0.207 | 3.04× | ok |
| nlohmann-json | 0.438 | 1.993 | 4.55× | 1.783 | 4.07× | ok |
| pugixml | 0.250 | 1.165 | 4.66× | 0.940 | 3.76× | ok |
| pugixml-tests | 4.099 | 14.694 | 3.58× | 12.402 | 3.03× | ok |
| rapidjson | 0.126 | 0.444 | 3.52× | 0.370 | 2.94× | ok |
| re2 | 3.379 | 10.583 | 3.13× | 6.505 | 1.93× | ok |
| re2-test-re2 | 4.726 | 15.680 | 3.32× | 14.234 | 3.01× | ok |
| re2-test-search | 4.622 | 13.928 | 3.01× | 12.572 | 2.72× | ok |
| tramp3d-v4 | 0.653 | 7.834 | 12.00× | 2.504 | 3.83× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.113 | 0.887 | 7.85× | 0.465 | 4.12× | ok |
| Adobe-C++/loop_unroll | 0.373 | 4.968 | 13.32× | 4.117 | 11.04× | ok |
| Adobe-C++/simple_types_constant_folding | 0.206 | 2.736 | 13.28× | 2.249 | 10.92× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.171 | 2.175 | 12.72× | 1.702 | 9.95× | ok |
| Adobe-C++/stepanov_abstraction | 0.080 | 1.082 | 13.53× | 0.506 | 6.33× | ok |
| Adobe-C++/stepanov_vector | 0.115 | 1.234 | 10.73× | 0.552 | 4.80× | ok |
| Bullet | 6.054 | 36.011 | 5.95× | 25.479 | 4.21× | ok |
| CLAMR | 3.769 | 23.872 | 6.33× | 15.653 | 4.15× | ok |
| CoyoteBench/almabench | 0.034 | 0.158 | 4.65× | 0.118 | 3.47× | ok |
| CoyoteBench/fftbench | 0.114 | 0.382 | 3.35× | 0.380 | 3.33× | ok |
| CoyoteBench/huffbench | 0.042 | 0.220 | 5.24× | 0.144 | 3.43× | ok |
| CoyoteBench/lpbench | 0.034 | 0.162 | 4.76× | 0.165 | 4.85× | ok |
| DOE/HACCKernels | 0.116 | 0.353 | 3.04× | 0.353 | 3.04× | ok |
| DOE/HPCCG | 0.730 | 2.119 | 2.90× | 2.583 | 3.54× | ok |
| DOE/PENNANT | 1.782 | 5.796 | 3.25× | 5.595 | 3.14× | ok |
| DOE/miniFE | 0.875 | 3.696 | 4.22× | 3.508 | 4.01× | ok |
| Misc-C++-EH/spirit | 0.666 | 3.522 | 5.29× | 3.363 | 5.05× | ok |
| Misc-C++-Large/ray | 0.121 | 0.512 | 4.23× | 0.424 | 3.50× | ok |
| Misc-C++-Large/sphereflake | 0.119 | 0.733 | 6.16× | 0.337 | 2.83× | ok |
| Misc-C++/bigfib | 0.137 | 0.559 | 4.08× | 0.479 | 3.50× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.168 | 4.42× | 0.156 | 4.11× | ok |
| Misc-C++/stepanov_container | 0.212 | 0.933 | 4.40× | 0.748 | 3.53× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.193 | 4.83× | 0.193 | 4.83× | ok |
| PAQ8p | 0.254 | 3.498 | 13.77× | 1.514 | 5.96× | ok |
| Prolangs-C++/life | 0.009 | 0.093 | — | 0.061 | — | ok |
| Prolangs-C++/ocean | 0.019 | 0.187 | 9.84× | 0.110 | 5.79× | ok |
| Prolangs-C++/primes | 0.007 | 0.036 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.072 | 0.193 | 2.68× | 0.205 | 2.85× | ok |
| Shootout-C++/ackermann | 0.077 | 0.190 | 2.47× | 0.231 | 3.00× | ok |
| Shootout-C++/ary3 | 0.093 | 0.249 | 2.68× | 0.272 | 2.92× | ok |
| Shootout-C++/fibo | 0.079 | 0.199 | 2.52× | 0.214 | 2.71× | ok |
| Shootout-C++/hash | 0.114 | 0.361 | 3.17× | 0.390 | 3.42× | ok |
| Shootout-C++/hash2 | 0.125 | 0.457 | 3.66× | 0.422 | 3.38× | ok |
| Shootout-C++/heapsort | 0.095 | 0.220 | 2.32× | 0.247 | 2.60× | ok |
| Shootout-C++/lists | 0.092 | 0.224 | 2.43× | 0.249 | 2.71× | ok |
| Shootout-C++/lists1 | 0.099 | 0.272 | 2.75× | 0.287 | 2.90× | ok |
| Shootout-C++/matrix | 0.082 | 0.216 | 2.63× | 0.287 | 3.50× | ok |
| Shootout-C++/methcall | 0.073 | 0.192 | 2.63× | 0.218 | 2.99× | ok |
| Shootout-C++/moments | 0.115 | 0.303 | 2.63× | 0.316 | 2.75× | ok |
| Shootout-C++/random | 0.093 | 0.217 | 2.33× | 0.278 | 2.99× | ok |
| Shootout-C++/sieve | 0.093 | 0.235 | 2.53× | 0.285 | 3.06× | ok |
| SmallPT | 0.041 | 0.280 | 6.83× | 0.141 | 3.44× | ok |
| Stanford/Bubblesort | 0.012 | 0.056 | 4.67× | 0.049 | 4.08× | ok |
| Stanford/FloatMM | 0.012 | 0.060 | 5.00× | 0.066 | 5.50× | ok |
| Stanford/Puzzle | 0.018 | 0.106 | 5.89× | 0.107 | 5.94× | ok |
| Stanford/Treesort | 0.014 | 0.080 | 5.71× | 0.052 | 3.71× | ok |
| bg/binarytrees/2 | 0.076 | 0.392 | 5.16× | 0.208 | 2.74× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.115 | 3.11× | 0.107 | 2.89× | ok |
| bg/fasta/1 | 0.061 | 0.166 | 2.72× | 0.172 | 2.82× | ok |
| bg/fasta/2 | 0.055 | 0.164 | 2.98× | 0.175 | 3.18× | ok |
| bg/fasta/3 | 0.085 | 0.217 | 2.55× | 0.258 | 3.04× | ok |
| bg/fasta/4 | 0.079 | 0.189 | 2.39× | 0.209 | 2.65× | ok |
| bg/fasta/6 | 0.157 | 0.446 | 2.84× | 0.487 | 3.10× | ok |
| bg/mandelbrot/0 | 0.174 | 0.638 | 3.67× | 0.605 | 3.48× | ok |
| bg/mandelbrot/2 | 0.098 | 0.267 | 2.72× | 0.296 | 3.02× | ok |
| bg/mandelbrot/3 | 0.097 | 0.234 | 2.41× | 0.275 | 2.84× | ok |
| bg/mandelbrot/5 | 0.051 | 0.141 | 2.76× | 0.179 | 3.51× | ok |
| bg/mandelbrot/7 | 0.055 | 0.177 | 3.22× | 0.166 | 3.02× | ok |
| bg/mandelbrot/9 | 0.058 | 0.177 | 3.05× | 0.176 | 3.03× | ok |
| bg/nbody/1 | 0.041 | 0.146 | 3.56× | 0.163 | 3.98× | ok |
| bg/nbody/2 | 0.037 | 0.131 | 3.54× | 0.127 | 3.43× | ok |
| bg/nbody/3 | 0.035 | 0.138 | 3.94× | 0.116 | 3.31× | ok |
| bg/nbody/6 | 0.041 | 0.171 | 4.17× | 0.164 | 4.00× | ok |
| bg/pidigits/4 | 0.143 | 0.348 | 2.43× | 0.434 | 3.03× | ok |
| bg/pidigits/5 | 0.094 | 0.233 | 2.48× | 0.253 | 2.69× | ok |
| bg/revcomp/1 | 0.102 | 0.259 | 2.54× | 0.284 | 2.78× | ok |
| bg/revcomp/5 | 0.091 | 0.259 | 2.85× | 0.258 | 2.84× | ok |
| bg/spectralnorm/1 | 0.125 | 0.333 | 2.66× | 0.352 | 2.82× | ok |
| box2d | 1.922 | 7.635 | 3.97× | 6.638 | 3.45× | ok |
| fmt | 0.921 | 5.348 | 5.81× | 4.160 | 4.52× | ok |
| hexxagon | 0.310 | 1.058 | 3.41× | 0.990 | 3.19× | ok |
| lambda | 0.108 | 1.043 | 9.66× | 0.544 | 5.04× | ok |
| minisat | 0.133 | 1.052 | 7.91× | 0.644 | 4.84× | ok |
| nlohmann-json | 0.737 | 3.394 | 4.61× | 2.699 | 3.66× | ok |
| pugixml | 0.577 | 4.652 | 8.06× | 3.708 | 6.43× | ok |
| pugixml-tests | 5.347 | 34.323 | 6.42× | 24.005 | 4.49× | ok |
| rapidjson | 0.233 | 1.233 | 5.29× | 0.689 | 2.96× | ok |
| re2 | 3.037 | 17.079 | 5.62× | 9.583 | 3.16× | ok |
| re2-test-re2 | 5.732 | 26.562 | 4.63× | 20.594 | 3.59× | ok |
| re2-test-search | 5.950 | 22.400 | 3.76× | 19.139 | 3.22× | ok |
| tramp3d-v4 | 2.122 | 20.029 | 9.44× | 13.046 | 6.15× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.063 | 0.128 | 2.03× | 0.170 | 2.70× | ok |
| Adobe-C++/loop_unroll | 0.039 | 0.094 | 2.41× | 0.103 | 2.64× | ok |
| Adobe-C++/simple_types_constant_folding | 0.042 | 0.097 | 2.31× | 0.107 | 2.55× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.037 | 0.087 | 2.35× | 0.097 | 2.62× | ok |
| Adobe-C++/stepanov_abstraction | 0.035 | 0.077 | 2.20× | 0.086 | 2.46× | ok |
| Adobe-C++/stepanov_vector | 0.067 | 0.124 | 1.85× | 0.149 | 2.22× | ok |
| Bullet | 4.541 | 10.743 | 2.37× | 12.518 | 2.76× | ok |
| CLAMR | 2.343 | 4.666 | 1.99× | 5.707 | 2.44× | ok |
| CoyoteBench/almabench | 0.028 | 0.067 | 2.39× | 0.071 | 2.54× | ok |
| CoyoteBench/fftbench | 0.104 | 0.210 | 2.02× | 0.247 | 2.38× | ok |
| CoyoteBench/huffbench | 0.027 | 0.062 | 2.30× | 0.081 | 3.00× | ok |
| CoyoteBench/lpbench | 0.028 | 0.060 | 2.14× | 0.067 | 2.39× | ok |
| DOE/HACCKernels | 0.105 | 0.225 | 2.14× | 0.281 | 2.68× | ok |
| DOE/HPCCG | 0.626 | 1.361 | 2.17× | 1.772 | 2.83× | ok |
| DOE/PENNANT | 1.416 | 2.977 | 2.10× | 3.625 | 2.56× | ok |
| DOE/miniFE | 0.643 | 1.266 | 1.97× | 1.748 | 2.72× | ok |
| Misc-C++-EH/spirit | 0.298 | 0.803 | 2.69× | 0.982 | 3.30× | ok |
| Misc-C++-Large/ray | 0.112 | 0.240 | 2.14× | 0.302 | 2.70× | ok |
| Misc-C++-Large/sphereflake | 0.092 | 0.204 | 2.22× | 0.254 | 2.76× | ok |
| Misc-C++/bigfib | 0.108 | 0.269 | 2.49× | 0.301 | 2.79× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.066 | 2.20× | 0.079 | 2.63× | ok |
| Misc-C++/stepanov_container | 0.164 | 0.315 | 1.92× | 0.391 | 2.38× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.069 | 2.23× | 0.078 | 2.52× | ok |
| PAQ8p | 0.048 | 0.122 | 2.54× | 0.119 | 2.48× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.021 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.023 | — | 0.030 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.018 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.156 | 2.26× | 0.178 | 2.58× | ok |
| Shootout-C++/ackermann | 0.072 | 0.148 | 2.06× | 0.247 | 3.43× | ok |
| Shootout-C++/ary3 | 0.087 | 0.172 | 1.98× | 0.222 | 2.55× | ok |
| Shootout-C++/fibo | 0.076 | 0.157 | 2.07× | 0.194 | 2.55× | ok |
| Shootout-C++/hash | 0.099 | 0.217 | 2.19× | 0.268 | 2.71× | ok |
| Shootout-C++/hash2 | 0.112 | 0.225 | 2.01× | 0.252 | 2.25× | ok |
| Shootout-C++/heapsort | 0.087 | 0.183 | 2.10× | 0.221 | 2.54× | ok |
| Shootout-C++/lists | 0.076 | 0.173 | 2.28× | 0.209 | 2.75× | ok |
| Shootout-C++/lists1 | 0.086 | 0.187 | 2.17× | 0.218 | 2.53× | ok |
| Shootout-C++/matrix | 0.072 | 0.152 | 2.11× | 0.197 | 2.74× | ok |
| Shootout-C++/methcall | 0.071 | 0.150 | 2.11× | 0.215 | 3.03× | ok |
| Shootout-C++/moments | 0.098 | 0.198 | 2.02× | 0.240 | 2.45× | ok |
| Shootout-C++/random | 0.093 | 0.194 | 2.09× | 0.217 | 2.33× | ok |
| Shootout-C++/sieve | 0.085 | 0.201 | 2.36× | 0.241 | 2.84× | ok |
| SmallPT | 0.029 | 0.058 | 2.00× | 0.077 | 2.66× | ok |
| Stanford/Bubblesort | 0.010 | 0.026 | 2.60× | 0.033 | 3.30× | ok |
| Stanford/FloatMM | 0.009 | 0.024 | — | 0.033 | — | ok |
| Stanford/Puzzle | 0.009 | 0.027 | — | 0.032 | — | ok |
| Stanford/Treesort | 0.009 | 0.029 | — | 0.032 | — | ok |
| bg/binarytrees/2 | 0.073 | 0.153 | 2.10× | 0.177 | 2.42× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.059 | 1.84× | 0.074 | 2.31× | ok |
| bg/fasta/1 | 0.052 | 0.103 | 1.98× | 0.125 | 2.40× | ok |
| bg/fasta/2 | 0.051 | 0.101 | 1.98× | 0.131 | 2.57× | ok |
| bg/fasta/3 | 0.078 | 0.160 | 2.05× | 0.206 | 2.64× | ok |
| bg/fasta/4 | 0.075 | 0.148 | 1.97× | 0.193 | 2.57× | ok |
| bg/fasta/6 | 0.127 | 0.275 | 2.17× | 0.405 | 3.19× | ok |
| bg/mandelbrot/0 | 0.141 | 0.294 | 2.09× | 0.391 | 2.77× | ok |
| bg/mandelbrot/2 | 0.091 | 0.206 | 2.26× | 0.246 | 2.70× | ok |
| bg/mandelbrot/3 | 0.102 | 0.194 | 1.90× | 0.406 | 3.98× | ok |
| bg/mandelbrot/5 | 0.043 | 0.093 | 2.16× | 0.118 | 2.74× | ok |
| bg/mandelbrot/7 | 0.044 | 0.091 | 2.07× | 0.115 | 2.61× | ok |
| bg/mandelbrot/9 | 0.053 | 0.086 | 1.62× | 0.109 | 2.06× | ok |
| bg/nbody/1 | 0.029 | 0.063 | 2.17× | 0.074 | 2.55× | ok |
| bg/nbody/2 | 0.028 | 0.061 | 2.18× | 0.075 | 2.68× | ok |
| bg/nbody/3 | 0.031 | 0.062 | 2.00× | 0.074 | 2.39× | ok |
| bg/nbody/6 | 0.031 | 0.066 | 2.13× | 0.078 | 2.52× | ok |
| bg/pidigits/4 | 0.146 | 0.274 | 1.88× | 0.338 | 2.32× | ok |
| bg/pidigits/5 | 0.084 | 0.186 | 2.21× | 0.216 | 2.57× | ok |
| bg/revcomp/1 | 0.095 | 0.185 | 1.95× | 0.227 | 2.39× | ok |
| bg/revcomp/5 | 0.081 | 0.175 | 2.16× | 0.199 | 2.46× | ok |
| bg/spectralnorm/1 | 0.109 | 0.247 | 2.27× | 0.325 | 2.98× | ok |
| box2d | 1.512 | 3.088 | 2.04× | 4.135 | 2.73× | ok |
| fmt | 0.494 | 1.002 | 2.03× | 1.390 | 2.81× | ok |
| hexxagon | 0.267 | 0.613 | 2.30× | 0.877 | 3.28× | ok |
| lambda | 0.051 | 0.132 | 2.59× | 0.156 | 3.06× | ok |
| minisat | 0.057 | 0.153 | 2.68× | 0.159 | 2.79× | ok |
| nlohmann-json | 0.372 | 0.990 | 2.66× | 1.293 | 3.48× | ok |
| pugixml | 0.222 | 0.532 | 2.40× | 0.701 | 3.16× | ok |
| pugixml-tests | 3.512 | 7.053 | 2.01× | 8.722 | 2.48× | ok |
| rapidjson | 0.118 | 0.229 | 1.94× | 0.295 | 2.50× | ok |
| re2 | 3.063 | 6.759 | 2.21× | 5.364 | 1.75× | ok |
| re2-test-re2 | 4.339 | 9.965 | 2.30× | 12.083 | 2.78× | ok |
| re2-test-search | 4.374 | 9.012 | 2.06× | 10.824 | 2.47× | ok |
| tramp3d-v4 | 0.440 | 2.134 | 4.85× | 1.517 | 3.45× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
