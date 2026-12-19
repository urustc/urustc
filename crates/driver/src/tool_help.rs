// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
use std::ffi::CStr;

pub fn abimangle_help_text() -> &'static CStr {
    c"usage: abimangle -o <outfile> <abi-facts-file>...\n\nquery flags:\n  --help, -h\n"
}

pub fn cppgm_help_text() -> &'static CStr {
    cr"usage: cppgm --emit-ast -o <outfile> <srcfile>...
   or: cppgm --emit-types -o <outfile> <srcfile>...
   or: cppgm --emit-semantics -o <outfile> <srcfile>...
   or: cppgm --emit-lowir -o <outfile> <srcfile>...
   or: cppgm -c [options] <srcfile-or-lowirfile>...
   or: cppgm -E [options] <srcfile>...
   or: cppgm [options] <input>...

emit-mode flags (every --emit-* mode):
  -x c++ / -x c      input language (optional C assignment)
  -std=c++23 / -std=gnu++23  experimental partial C++23 support
  -std=c17 / -std=gnu17  C input profile
  -I <dir> / -I<dir>  user include search path
  -D <macro> / -D<macro>
  -U <macro> / -U<macro>
  --hosted            the host compiler's include paths and predefined macros, as -c uses
  -O0 / -O1 / -O2 / -O3  (--emit-lowir) the LowIR optimizer
  -g0 / -gline-tables-only  (--emit-lowir) debug locations

query flags:
  --help, -h
  --version
  -v
  -dumpmachine
  -dumpversion
  -print-search-dirs

driver flags:
  -E                  preprocess only
  -E -dM              dump active macro definitions
  -E -H               show included headers on standard error
  -c                  compile only
  --internal-link     use cppgm's internal linker for a native executable
  -o <outfile>        explicit output path
  -I <dir> / -I<dir>  user include search path
  -iquote <dir>       quoted include search path
  -isystem <dir>      system include search path
  -nostdinc           no standard include search paths
  -nostdinc++         omit the standard C++ include paths
  --gcc-install-dir=<dir>  GCC installation that has the standard headers
  -D <macro> / -D<macro>
  -U <macro> / -U<macro>
  -include <file>
  -L <dir> / -L<dir>
  -l <name> / -l<name>
  -O0 / -O1 / -O2 / -O3 (default: -O0)
  -mpopcnt / -mno-popcnt  enable/disable the population-count ISA
  -g0 / -gline-tables-only
  -stdlib <name> / -stdlib=<name>
  --target <target>   linux, macos, wasm32-unknown-unknown, wasm32-wasip1,
                      wasm64-unknown-unknown (experimental)
  --sysroot <dir>    Wasm target headers and runtime libraries
  -resource-dir <dir>  supplied target builtin headers and compiler runtime
  --export <name>    export a Wasm function
"
}

pub fn lowir_help_text() -> &'static CStr {
    c"usage: lowir -o <outfile> <lowirfile>...\n   or: lowir --exercise <sum|swap|call> -o <outfile>\n\nquery flags:\n  --help, -h\n\nrequired flags:\n  -o <outfile>\n"
}

pub fn lowir2native_help_text() -> &'static CStr {
    c"usage: lowir2native -o <outfile> <lowirfile>...\n   or: lowir2native -O0 -o <outfile> <lowirfile>...\n   or: lowir2native -O1 -o <outfile> <lowirfile>...\n   or: lowir2native -O2 -o <outfile> <lowirfile>...\n   or: lowir2native -O3 -o <outfile> <lowirfile>...\n   or: lowir2native --dump-machine-ir <mirfile> <lowirfile>...\n   or: lowir2native -o <outfile> --dump-machine-ir <mirfile> <lowirfile>...\n\nquery flags:\n  --help, -h\n\ndriver flags:\n  -O0 / -O1 / -O2 / -O3\n  -o <outfile>\n  Wasm inputs may also include relocatable objects and archives.\n  --target <target>   native target or wasm32 profile\n  --sysroot <dir>    Wasm runtime libraries and WASI command startup\n  -resource-dir <dir>  supplied compiler runtime\n  --export <name>    export a Wasm function\n  --stats\n  --dump-machine-ir <mirfile>\n"
}

pub fn lowiropt_help_text() -> &'static CStr {
    c"usage: lowiropt -O0 -o <outfile> <lowirfile>...\n   or: lowiropt -O1 -o <outfile> <lowirfile>...\n   or: lowiropt -O2 -o <outfile> <lowirfile>...\n   or: lowiropt -O3 -o <outfile> <lowirfile>...\n\nquery flags:\n  --help, -h\n\nrequired flags:\n  -O0 / -O1 / -O2 / -O3\n  -o <outfile>\n"
}
