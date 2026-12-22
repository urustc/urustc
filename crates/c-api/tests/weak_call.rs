//! A relocation to an optional import holds its address. The same call
//! syntax on a typed pointer cell must still use the stored pointer.
#![cfg(all(target_os = "linux", target_arch = "x86_64", not(miri)))]

use std::fs;
use std::process::{self, Command};

const MODULE: &str = r#"
global @relocation : obj<8x8> [binding=internal] = {
  ptr addr @optional
}

function @tail() -> i32 {
  block ^entry:
    %p = addr @relocation
    %f = load ptr %p
    %present = cmp ne ptr %f, nullptr
    branch %present, ^found, ^missing
  block ^found:
    %value = call i32 %f() as () -> i32
    return i32 %value
  block ^missing:
    return i32 7
}

function @ordinary() -> i32 {
  block ^entry:
    %p = addr @relocation
    %f = load ptr %p
    %present = cmp ne ptr %f, nullptr
    branch %present, ^found, ^missing
  block ^found:
    %value = call i32 %f() as () -> i32
    %adjusted = binary add i32 %value, 1
    return i32 %adjusted
  block ^missing:
    return i32 7
}

function @through_cell() -> i32 {
  block ^entry:
    %p = addr @callback
    %value = call i32 %p() as () -> i32
    return i32 %value
}

function @direct() -> i32 {
  block ^entry:
    %p = addr @optional
    %value = call i32 %p() as () -> i32
    return i32 %value
}

declare global @callback : ptr
"#;

const DRIVER: &str = r#"
extern int tail(void), ordinary(void), direct(void), through_cell(void);
static int other(void) { return 17; }
int (*callback)(void) = other;
#ifdef PRESENT
int optional(void) { return 42; }
#endif
int main(void) {
    if (through_cell() != 17) return 1;
#ifdef PRESENT
    return tail() != 42 || ordinary() != 43 || direct() != 42;
#else
    return tail() != 7 || ordinary() != 7;
#endif
}
"#;

#[test]
fn weak_relocations_call_the_resolved_address() {
    let dir = std::env::temp_dir().join(format!("urc-weak-call-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("driver.c"), DRIVER).unwrap();
    let run = |tool: &str, args: &[&str]| {
        let output = Command::new(tool)
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{tool} {args:?} failed with {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
    };
    // Text can omit the type. The library requires an explicit storage type.
    for ty in ["", " : obj<8x8>"] {
        let source = format!("{MODULE}declare global @optional{ty} [binding=weak]\n");
        fs::write(dir.join("calls.lowir"), source).unwrap();
        for level in ["-O0", "-O1", "-O2", "-O3"] {
            run(
                env!("CARGO_BIN_EXE_urc"),
                &[level, "-c", "calls.lowir", "-o", "calls.o"],
            );
            for provider in ["-UPRESENT", "-DPRESENT"] {
                run("cc", &[provider, "driver.c", "calls.o", "-o", "check"]);
                run("./check", &[]);
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
