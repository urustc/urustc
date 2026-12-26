# Public benchmarks: Intel (GitHub)

Measured compiler: [`e37f23a84`](https://github.com/urustc/urustc/commit/e37f23a84bda9bf303ca9a628720869e79cecc42) · [CI run](https://github.com/urustc/urustc/actions/runs/51965126388) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 74 | 2.92× | 74 |
| Compile CPU, `-O0` | 3.17× | 74 | 3.14× | 74 |
| Compile CPU, `-O3` | 4.26× | 79 | 3.79× | 79 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.10× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.12× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.831 to 1.025; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.72× |
| bg/nbody/2 | 0.82× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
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
| Adobe-C++/functionobjects | 0.063 | 0.247 | 3.92× | 0.212 | 3.37× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.549 | 10.76× | 0.175 | 3.43× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.636 | 12.23× | 0.209 | 4.02× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.044 | 0.473 | 10.75× | 0.227 | 5.16× | ok |
| Adobe-C++/stepanov_abstraction | 0.041 | 0.167 | 4.07× | 0.104 | 2.54× | ok |
| Adobe-C++/stepanov_vector | 0.065 | 0.299 | 4.60× | 0.235 | 3.62× | ok |
| Bullet | 4.291 | 17.329 | 4.04× | 16.033 | 3.74× | ok |
| CLAMR | 2.464 | 9.684 | 3.93× | 6.975 | 2.83× | ok |
| CoyoteBench/almabench | 0.027 | 0.074 | 2.74× | 0.076 | 2.81× | ok |
| CoyoteBench/fftbench | 0.097 | 0.228 | 2.35× | 0.306 | 3.15× | ok |
| CoyoteBench/huffbench | 0.025 | 0.072 | 2.88× | 0.075 | 3.00× | ok |
| CoyoteBench/lpbench | 0.029 | 0.061 | 2.10× | 0.080 | 2.76× | ok |
| DOE/HACCKernels | 0.113 | 0.282 | 2.50× | 0.310 | 2.74× | ok |
| DOE/HPCCG | 0.604 | 1.487 | 2.46× | 1.809 | 3.00× | ok |
| DOE/PENNANT | 1.319 | 3.622 | 2.75× | 3.992 | 3.03× | ok |
| DOE/miniFE | 0.576 | 1.797 | 3.12× | 1.956 | 3.40× | ok |
| Misc-C++-EH/spirit | 0.367 | 2.773 | 7.56× | 1.531 | 4.17× | ok |
| Misc-C++-Large/ray | 0.090 | 0.261 | 2.90× | 0.266 | 2.96× | ok |
| Misc-C++-Large/sphereflake | 0.078 | 0.212 | 2.72× | 0.275 | 3.53× | ok |
| Misc-C++/bigfib | 0.104 | 0.330 | 3.17× | 0.405 | 3.89× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.089 | 2.87× | 0.095 | 3.06× | ok |
| Misc-C++/stepanov_container | 0.159 | 0.562 | 3.53× | 0.532 | 3.35× | ok |
| Misc-C++/stepanov_v1p2 | 0.031 | 0.120 | 3.87× | 0.090 | 2.90× | ok |
| PAQ8p | 0.066 | 0.450 | 6.82× | 0.236 | 3.58× | ok |
| Prolangs-C++/life | 0.003 | 0.029 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.009 | 0.058 | — | 0.040 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.069 | 0.154 | 2.23× | 0.203 | 2.94× | ok |
| Shootout-C++/ackermann | 0.065 | 0.155 | 2.38× | 0.272 | 4.18× | ok |
| Shootout-C++/ary3 | 0.088 | 0.186 | 2.11× | 0.283 | 3.22× | ok |
| Shootout-C++/fibo | 0.067 | 0.145 | 2.16× | 0.246 | 3.67× | ok |
| Shootout-C++/hash | 0.100 | 0.277 | 2.77× | 0.344 | 3.44× | ok |
| Shootout-C++/hash2 | 0.095 | 0.271 | 2.85× | 0.284 | 2.99× | ok |
| Shootout-C++/heapsort | 0.075 | 0.195 | 2.60× | 0.224 | 2.99× | ok |
| Shootout-C++/lists | 0.090 | 0.191 | 2.12× | 0.215 | 2.39× | ok |
| Shootout-C++/lists1 | 0.084 | 0.216 | 2.57× | 0.261 | 3.11× | ok |
| Shootout-C++/matrix | 0.064 | 0.153 | 2.39× | 0.194 | 3.03× | ok |
| Shootout-C++/methcall | 0.066 | 0.143 | 2.17× | 0.189 | 2.86× | ok |
| Shootout-C++/moments | 0.092 | 0.238 | 2.59× | 0.252 | 2.74× | ok |
| Shootout-C++/random | 0.080 | 0.171 | 2.14× | 0.229 | 2.86× | ok |
| Shootout-C++/sieve | 0.088 | 0.221 | 2.51× | 0.280 | 3.18× | ok |
| SmallPT | 0.026 | 0.084 | 3.23× | 0.079 | 3.04× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.032 | — | ok |
| Stanford/Treesort | 0.009 | 0.027 | — | 0.034 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.163 | 2.47× | 0.207 | 3.14× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.072 | 2.40× | 0.079 | 2.63× | ok |
| bg/fasta/1 | 0.049 | 0.116 | 2.37× | 0.127 | 2.59× | ok |
| bg/fasta/2 | 0.049 | 0.125 | 2.55× | 0.131 | 2.67× | ok |
| bg/fasta/3 | 0.076 | 0.179 | 2.36× | 0.219 | 2.88× | ok |
| bg/fasta/4 | 0.068 | 0.143 | 2.10× | 0.165 | 2.43× | ok |
| bg/fasta/6 | 0.121 | 0.395 | 3.26× | 0.394 | 3.26× | ok |
| bg/mandelbrot/0 | 0.144 | 0.416 | 2.89× | 0.443 | 3.08× | ok |
| bg/mandelbrot/2 | 0.088 | 0.193 | 2.19× | 0.243 | 2.76× | ok |
| bg/mandelbrot/3 | 0.090 | 0.188 | 2.09× | 0.247 | 2.74× | ok |
| bg/mandelbrot/5 | 0.047 | 0.105 | 2.23× | 0.114 | 2.43× | ok |
| bg/mandelbrot/7 | 0.050 | 0.114 | 2.28× | 0.135 | 2.70× | ok |
| bg/mandelbrot/9 | 0.038 | 0.111 | 2.92× | 0.118 | 3.11× | ok |
| bg/nbody/1 | 0.028 | 0.098 | 3.50× | 0.094 | 3.36× | ok |
| bg/nbody/2 | 0.024 | 0.063 | 2.62× | 0.069 | 2.88× | ok |
| bg/nbody/3 | 0.025 | 0.064 | 2.56× | 0.067 | 2.68× | ok |
| bg/nbody/6 | 0.027 | 0.094 | 3.48× | 0.088 | 3.26× | ok |
| bg/pidigits/4 | 0.109 | 0.290 | 2.66× | 0.388 | 3.56× | ok |
| bg/pidigits/5 | 0.082 | 0.173 | 2.11× | 0.226 | 2.76× | ok |
| bg/revcomp/1 | 0.078 | 0.204 | 2.62× | 0.248 | 3.18× | ok |
| bg/revcomp/5 | 0.077 | 0.198 | 2.57× | 0.264 | 3.43× | ok |
| bg/spectralnorm/1 | 0.099 | 0.256 | 2.59× | 0.345 | 3.48× | ok |
| box2d | 1.424 | 4.031 | 2.83× | 3.116 | 2.19× | ok |
| fmt | 0.457 | 2.344 | 5.13× | 1.818 | 3.98× | ok |
| hexxagon | 0.252 | 0.644 | 2.56× | 0.838 | 3.33× | ok |
| lambda | 0.049 | 0.293 | 5.98× | 0.214 | 4.37× | ok |
| minisat | 0.060 | 0.285 | 4.75× | 0.230 | 3.83× | ok |
| nlohmann-json | 0.418 | 1.908 | 4.56× | 1.618 | 3.87× | ok |
| pugixml | 0.277 | 1.216 | 4.39× | 0.930 | 3.36× | ok |
| pugixml-tests | 3.243 | 14.815 | 4.57× | 12.263 | 3.78× | ok |
| rapidjson | 0.113 | 0.457 | 4.04× | 0.372 | 3.29× | ok |
| re2 | 2.946 | 9.648 | 3.27× | 6.608 | 2.24× | ok |
| re2-test-re2 | 4.547 | 15.102 | 3.32× | 14.538 | 3.20× | ok |
| re2-test-search | 4.423 | 13.540 | 3.06× | 14.456 | 3.27× | ok |
| tramp3d-v4 | 0.838 | 7.293 | 8.70× | 2.529 | 3.02× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.124 | 0.808 | 6.52× | 0.481 | 3.88× | ok |
| Adobe-C++/loop_unroll | 0.543 | 5.274 | 9.71× | 4.007 | 7.38× | ok |
| Adobe-C++/simple_types_constant_folding | 0.253 | 2.792 | 11.04× | 2.551 | 10.08× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.267 | 2.154 | 8.07× | 1.763 | 6.60× | ok |
| Adobe-C++/stepanov_abstraction | 0.102 | 1.098 | 10.76× | 0.440 | 4.31× | ok |
| Adobe-C++/stepanov_vector | 0.130 | 1.200 | 9.23× | 0.624 | 4.80× | ok |
| Bullet | 6.184 | 35.599 | 5.76× | 27.418 | 4.43× | ok |
| CLAMR | 4.148 | 22.915 | 5.52× | 16.172 | 3.90× | ok |
| CoyoteBench/almabench | 0.032 | 0.169 | 5.28× | 0.117 | 3.66× | ok |
| CoyoteBench/fftbench | 0.118 | 0.376 | 3.19× | 0.388 | 3.29× | ok |
| CoyoteBench/huffbench | 0.041 | 0.188 | 4.59× | 0.135 | 3.29× | ok |
| CoyoteBench/lpbench | 0.039 | 0.189 | 4.85× | 0.202 | 5.18× | ok |
| DOE/HACCKernels | 0.115 | 0.402 | 3.50× | 0.372 | 3.23× | ok |
| DOE/HPCCG | 0.633 | 2.205 | 3.48× | 2.159 | 3.41× | ok |
| DOE/PENNANT | 1.710 | 6.482 | 3.79× | 5.788 | 3.38× | ok |
| DOE/miniFE | 0.836 | 3.807 | 4.55× | 3.560 | 4.26× | ok |
| Misc-C++-EH/spirit | 0.611 | 3.293 | 5.39× | 2.922 | 4.78× | ok |
| Misc-C++-Large/ray | 0.100 | 0.437 | 4.37× | 0.320 | 3.20× | ok |
| Misc-C++-Large/sphereflake | 0.100 | 0.683 | 6.83× | 0.378 | 3.78× | ok |
| Misc-C++/bigfib | 0.136 | 0.519 | 3.82× | 0.522 | 3.84× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.182 | 4.55× | 0.178 | 4.45× | ok |
| Misc-C++/stepanov_container | 0.219 | 0.898 | 4.10× | 0.907 | 4.14× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.212 | 5.30× | 0.183 | 4.57× | ok |
| PAQ8p | 0.343 | 3.899 | 11.37× | 1.699 | 4.95× | ok |
| Prolangs-C++/life | 0.009 | 0.094 | — | 0.061 | — | ok |
| Prolangs-C++/ocean | 0.020 | 0.187 | 9.35× | 0.107 | 5.35× | ok |
| Prolangs-C++/primes | 0.007 | 0.035 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.071 | 0.184 | 2.59× | 0.217 | 3.06× | ok |
| Shootout-C++/ackermann | 0.071 | 0.194 | 2.73× | 0.210 | 2.96× | ok |
| Shootout-C++/ary3 | 0.078 | 0.225 | 2.88× | 0.249 | 3.19× | ok |
| Shootout-C++/fibo | 0.071 | 0.187 | 2.63× | 0.212 | 2.99× | ok |
| Shootout-C++/hash | 0.116 | 0.376 | 3.24× | 0.454 | 3.91× | ok |
| Shootout-C++/hash2 | 0.119 | 0.395 | 3.32× | 0.410 | 3.45× | ok |
| Shootout-C++/heapsort | 0.080 | 0.231 | 2.89× | 0.241 | 3.01× | ok |
| Shootout-C++/lists | 0.086 | 0.265 | 3.08× | 0.255 | 2.97× | ok |
| Shootout-C++/lists1 | 0.094 | 0.255 | 2.71× | 0.303 | 3.22× | ok |
| Shootout-C++/matrix | 0.072 | 0.198 | 2.75× | 0.288 | 4.00× | ok |
| Shootout-C++/methcall | 0.072 | 0.176 | 2.44× | 0.221 | 3.07× | ok |
| Shootout-C++/moments | 0.103 | 0.296 | 2.87× | 0.312 | 3.03× | ok |
| Shootout-C++/random | 0.083 | 0.193 | 2.33× | 0.241 | 2.90× | ok |
| Shootout-C++/sieve | 0.097 | 0.243 | 2.51× | 0.304 | 3.13× | ok |
| SmallPT | 0.037 | 0.281 | 7.59× | 0.162 | 4.38× | ok |
| Stanford/Bubblesort | 0.011 | 0.050 | 4.55× | 0.047 | 4.27× | ok |
| Stanford/FloatMM | 0.013 | 0.058 | 4.46× | 0.065 | 5.00× | ok |
| Stanford/Puzzle | 0.021 | 0.121 | 5.76× | 0.109 | 5.19× | ok |
| Stanford/Treesort | 0.014 | 0.079 | 5.64× | 0.055 | 3.93× | ok |
| bg/binarytrees/2 | 0.070 | 0.412 | 5.89× | 0.228 | 3.26× | ok |
| bg/fannkuchredux/3 | 0.036 | 0.113 | 3.14× | 0.108 | 3.00× | ok |
| bg/fasta/1 | 0.055 | 0.154 | 2.80× | 0.163 | 2.96× | ok |
| bg/fasta/2 | 0.057 | 0.163 | 2.86× | 0.166 | 2.91× | ok |
| bg/fasta/3 | 0.084 | 0.218 | 2.60× | 0.289 | 3.44× | ok |
| bg/fasta/4 | 0.073 | 0.174 | 2.38× | 0.194 | 2.66× | ok |
| bg/fasta/6 | 0.136 | 0.406 | 2.99× | 0.511 | 3.76× | ok |
| bg/mandelbrot/0 | 0.171 | 0.613 | 3.58× | 0.642 | 3.75× | ok |
| bg/mandelbrot/2 | 0.093 | 0.246 | 2.65× | 0.278 | 2.99× | ok |
| bg/mandelbrot/3 | 0.087 | 0.208 | 2.39× | 0.276 | 3.17× | ok |
| bg/mandelbrot/5 | 0.046 | 0.144 | 3.13× | 0.161 | 3.50× | ok |
| bg/mandelbrot/7 | 0.054 | 0.195 | 3.61× | 0.168 | 3.11× | ok |
| bg/mandelbrot/9 | 0.046 | 0.181 | 3.93× | 0.159 | 3.46× | ok |
| bg/nbody/1 | 0.038 | 0.155 | 4.08× | 0.149 | 3.92× | ok |
| bg/nbody/2 | 0.032 | 0.124 | 3.88× | 0.107 | 3.34× | ok |
| bg/nbody/3 | 0.031 | 0.126 | 4.06× | 0.099 | 3.19× | ok |
| bg/nbody/6 | 0.037 | 0.155 | 4.19× | 0.188 | 5.08× | ok |
| bg/pidigits/4 | 0.113 | 0.326 | 2.88× | 0.436 | 3.86× | ok |
| bg/pidigits/5 | 0.074 | 0.192 | 2.59× | 0.258 | 3.49× | ok |
| bg/revcomp/1 | 0.086 | 0.249 | 2.90× | 0.274 | 3.19× | ok |
| bg/revcomp/5 | 0.086 | 0.216 | 2.51× | 0.298 | 3.47× | ok |
| bg/spectralnorm/1 | 0.108 | 0.325 | 3.01× | 0.393 | 3.64× | ok |
| box2d | 1.716 | 7.333 | 4.27× | 4.565 | 2.66× | ok |
| fmt | 0.919 | 5.205 | 5.66× | 3.642 | 3.96× | ok |
| hexxagon | 0.285 | 1.060 | 3.72× | 1.077 | 3.78× | ok |
| lambda | 0.120 | 1.119 | 9.32× | 0.557 | 4.64× | ok |
| minisat | 0.149 | 1.000 | 6.71× | 0.628 | 4.21× | ok |
| nlohmann-json | 0.815 | 3.444 | 4.23× | 2.842 | 3.49× | ok |
| pugixml | 0.737 | 5.523 | 7.49× | 3.688 | 5.00× | ok |
| pugixml-tests | 5.090 | 34.084 | 6.70× | 24.650 | 4.84× | ok |
| rapidjson | 0.217 | 1.134 | 5.23× | 0.716 | 3.30× | ok |
| re2 | 2.903 | 17.391 | 5.99× | 9.761 | 3.36× | ok |
| re2-test-re2 | 5.696 | 25.563 | 4.49× | 20.835 | 3.66× | ok |
| re2-test-search | 5.694 | 23.324 | 4.10× | 19.895 | 3.49× | ok |
| tramp3d-v4 | 2.372 | 20.665 | 8.71× | 13.531 | 5.70× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.060 | 0.133 | 2.22× | 0.180 | 3.00× | ok |
| Adobe-C++/loop_unroll | 0.035 | 0.096 | 2.74× | 0.102 | 2.91× | ok |
| Adobe-C++/simple_types_constant_folding | 0.036 | 0.102 | 2.83× | 0.107 | 2.97× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.033 | 0.090 | 2.73× | 0.116 | 3.52× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.065 | 2.03× | 0.083 | 2.59× | ok |
| Adobe-C++/stepanov_vector | 0.055 | 0.137 | 2.49× | 0.193 | 3.51× | ok |
| Bullet | 3.882 | 11.166 | 2.88× | 13.611 | 3.51× | ok |
| CLAMR | 2.268 | 5.243 | 2.31× | 5.653 | 2.49× | ok |
| CoyoteBench/almabench | 0.029 | 0.062 | 2.14× | 0.073 | 2.52× | ok |
| CoyoteBench/fftbench | 0.094 | 0.202 | 2.15× | 0.281 | 2.99× | ok |
| CoyoteBench/huffbench | 0.025 | 0.062 | 2.48× | 0.073 | 2.92× | ok |
| CoyoteBench/lpbench | 0.028 | 0.050 | 1.79× | 0.075 | 2.68× | ok |
| DOE/HACCKernels | 0.114 | 0.250 | 2.19× | 0.292 | 2.56× | ok |
| DOE/HPCCG | 0.648 | 1.310 | 2.02× | 1.680 | 2.59× | ok |
| DOE/PENNANT | 1.267 | 2.701 | 2.13× | 3.459 | 2.73× | ok |
| DOE/miniFE | 0.525 | 1.159 | 2.21× | 1.663 | 3.17× | ok |
| Misc-C++-EH/spirit | 0.263 | 0.931 | 3.54× | 1.000 | 3.80× | ok |
| Misc-C++-Large/ray | 0.090 | 0.214 | 2.38× | 0.254 | 2.82× | ok |
| Misc-C++-Large/sphereflake | 0.078 | 0.192 | 2.46× | 0.248 | 3.18× | ok |
| Misc-C++/bigfib | 0.096 | 0.220 | 2.29× | 0.323 | 3.36× | ok |
| Misc-C++/oopack_v1p8 | 0.029 | 0.062 | 2.14× | 0.086 | 2.97× | ok |
| Misc-C++/stepanov_container | 0.139 | 0.322 | 2.32× | 0.442 | 3.18× | ok |
| Misc-C++/stepanov_v1p2 | 0.029 | 0.061 | 2.10× | 0.075 | 2.59× | ok |
| PAQ8p | 0.043 | 0.118 | 2.74× | 0.134 | 3.12× | ok |
| Prolangs-C++/life | 0.003 | 0.009 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.020 | — | 0.028 | — | ok |
| Prolangs-C++/primes | 0.006 | 0.015 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.068 | 0.150 | 2.21× | 0.192 | 2.82× | ok |
| Shootout-C++/ackermann | 0.066 | 0.159 | 2.41× | 0.362 | 5.48× | ok |
| Shootout-C++/ary3 | 0.085 | 0.170 | 2.00× | 0.267 | 3.14× | ok |
| Shootout-C++/fibo | 0.066 | 0.149 | 2.26× | 0.240 | 3.64× | ok |
| Shootout-C++/hash | 0.094 | 0.209 | 2.22× | 0.316 | 3.36× | ok |
| Shootout-C++/hash2 | 0.089 | 0.197 | 2.21× | 0.251 | 2.82× | ok |
| Shootout-C++/heapsort | 0.077 | 0.194 | 2.52× | 0.215 | 2.79× | ok |
| Shootout-C++/lists | 0.086 | 0.157 | 1.83× | 0.197 | 2.29× | ok |
| Shootout-C++/lists1 | 0.081 | 0.174 | 2.15× | 0.233 | 2.88× | ok |
| Shootout-C++/matrix | 0.064 | 0.152 | 2.38× | 0.185 | 2.89× | ok |
| Shootout-C++/methcall | 0.068 | 0.141 | 2.07× | 0.181 | 2.66× | ok |
| Shootout-C++/moments | 0.089 | 0.186 | 2.09× | 0.227 | 2.55× | ok |
| Shootout-C++/random | 0.080 | 0.169 | 2.11× | 0.220 | 2.75× | ok |
| Shootout-C++/sieve | 0.084 | 0.181 | 2.15× | 0.257 | 3.06× | ok |
| SmallPT | 0.025 | 0.054 | 2.16× | 0.071 | 2.84× | ok |
| Stanford/Bubblesort | 0.008 | 0.021 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.009 | 0.021 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.023 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.009 | 0.021 | — | 0.032 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.158 | 2.39× | 0.198 | 3.00× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.062 | 2.07× | 0.075 | 2.50× | ok |
| bg/fasta/1 | 0.047 | 0.092 | 1.96× | 0.116 | 2.47× | ok |
| bg/fasta/2 | 0.048 | 0.099 | 2.06× | 0.120 | 2.50× | ok |
| bg/fasta/3 | 0.076 | 0.167 | 2.20× | 0.207 | 2.72× | ok |
| bg/fasta/4 | 0.068 | 0.138 | 2.03× | 0.158 | 2.32× | ok |
| bg/fasta/6 | 0.112 | 0.262 | 2.34× | 0.345 | 3.08× | ok |
| bg/mandelbrot/0 | 0.132 | 0.266 | 2.02× | 0.373 | 2.83× | ok |
| bg/mandelbrot/2 | 0.076 | 0.177 | 2.33× | 0.229 | 3.01× | ok |
| bg/mandelbrot/3 | 0.090 | 0.182 | 2.02× | 0.258 | 2.87× | ok |
| bg/mandelbrot/5 | 0.046 | 0.085 | 1.85× | 0.104 | 2.26× | ok |
| bg/mandelbrot/7 | 0.045 | 0.082 | 1.82× | 0.109 | 2.42× | ok |
| bg/mandelbrot/9 | 0.037 | 0.081 | 2.19× | 0.105 | 2.84× | ok |
| bg/nbody/1 | 0.027 | 0.057 | 2.11× | 0.068 | 2.52× | ok |
| bg/nbody/2 | 0.025 | 0.052 | 2.08× | 0.067 | 2.68× | ok |
| bg/nbody/3 | 0.025 | 0.052 | 2.08× | 0.061 | 2.44× | ok |
| bg/nbody/6 | 0.026 | 0.062 | 2.38× | 0.076 | 2.92× | ok |
| bg/pidigits/4 | 0.110 | 0.258 | 2.35× | 0.318 | 2.89× | ok |
| bg/pidigits/5 | 0.083 | 0.149 | 1.80× | 0.220 | 2.65× | ok |
| bg/revcomp/1 | 0.075 | 0.177 | 2.36× | 0.206 | 2.75× | ok |
| bg/revcomp/5 | 0.073 | 0.174 | 2.38× | 0.247 | 3.38× | ok |
| bg/spectralnorm/1 | 0.114 | 0.226 | 1.98× | 0.318 | 2.79× | ok |
| box2d | 1.337 | 2.603 | 1.95× | 3.070 | 2.30× | ok |
| fmt | 0.385 | 1.050 | 2.73× | 1.619 | 4.21× | ok |
| hexxagon | 0.247 | 0.579 | 2.34× | 0.789 | 3.19× | ok |
| lambda | 0.039 | 0.117 | 3.00× | 0.146 | 3.74× | ok |
| minisat | 0.050 | 0.126 | 2.52× | 0.162 | 3.24× | ok |
| nlohmann-json | 0.340 | 0.816 | 2.40× | 1.312 | 3.86× | ok |
| pugixml | 0.200 | 0.466 | 2.33× | 0.696 | 3.48× | ok |
| pugixml-tests | 2.745 | 7.343 | 2.68× | 9.111 | 3.32× | ok |
| rapidjson | 0.087 | 0.235 | 2.70× | 0.296 | 3.40× | ok |
| re2 | 2.668 | 5.985 | 2.24× | 5.651 | 2.12× | ok |
| re2-test-re2 | 4.008 | 9.585 | 2.39× | 12.496 | 3.12× | ok |
| re2-test-search | 3.987 | 8.918 | 2.24× | 12.701 | 3.19× | ok |
| tramp3d-v4 | 0.583 | 2.123 | 3.64× | 1.487 | 2.55× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
