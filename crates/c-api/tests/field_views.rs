//! Optimizations must preserve every field observed on a successor path.
#![cfg(all(target_os = "linux", target_arch = "x86_64", not(miri)))]

use std::fs;
use std::process::{self, Command};

const MODULE: &str = r#"
# The high field is used only on the successful path after the second test.
declare function @touch(%p : ptr) -> void
function @write_field(%src : ptr, %out : ptr) -> void {
  block ^entry:
    %word = load i64 %src
    %tag = binary and i64 %word, 255
    %match = cmp eq i64 %tag, 3
    branch %match, ^test, ^fail
  block ^test:
    %index = binary ushr i64 %word, 32
    %kind = binary and i64 %word, 65280
    %ready = cmp eq i64 %kind, 0
    branch %ready, ^put, ^fail
  block ^put:
    %dest = index u8 %out, %index
    store u8 91, %dest
    call void @touch(%src)
    return void
  block ^fail:
    call void @touch(%out)
    return void
}

# The first byte of the payload is a flag in one variant and data in another.
declare function @payload(%bytes : ptr [object_bytes=2]) -> u8
function @variant(%src : ptr) -> u8 {
  slot $record : obj<4x1>
  slot $copy : obj<2x1>
  block ^entry:
    %r = addr $record
    copyobj 4x1 %src, %r
    %tag = load u8 $record
    %plain = cmp eq u8 %tag, 0
    branch %plain, ^flag, ^data
  block ^data:
    %bytes = index u8 %r, 1
    %out = addr $copy
    copyobj 2x1 %bytes, %out
    %v = call u8 @payload(%out)
    return u8 %v
  block ^flag:
    %p = index u8 %r, 1
    %bit = load i1 %p
    %q = index u8 %r, 2
    %fallback = load u8 %q
    %value = select u8 %bit, 7, %fallback
    return u8 %value
}

function @store_flag(%src : ptr, %out : ptr, %replace : u8, %bit : u8) -> void {
  slot $record : obj<4x1>
  block ^entry:
    %r = addr $record
    copyobj 4x1 %src, %r
    %flag = index u8 %r, 1
    %tag = load u8 $record
    %tagged = binary or u8 %tag, %replace
    branch %tagged, ^set, ^send
  block ^set:
    store i1 %bit, %flag
    %other = index u8 %r, 2
    store u8 99, %other
    jump ^send
  block ^send:
    copyobj 2x1 %flag, %out
    return void
}
"#;

const DRIVER: &str = r#"
#include <assert.h>
#include <stdint.h>
extern void write_field(uint64_t *, uint8_t *);
extern uint8_t variant(uint8_t *);
extern void store_flag(uint8_t *, uint8_t *, uint8_t, uint8_t);
void touch(uint8_t *p) { *p = 17; }
uint8_t payload(uint8_t *p) { return p[0]; }

int main(void) {
    for (unsigned i = 0; i < 256; i++) {
        uint64_t word = ((uint64_t)i << 32) | 3;
        uint8_t out[256] = {0};
        write_field(&word, out);
        assert(out[i] == 91);

        uint8_t src[4] = {1, i, 83, 0};
        assert(variant(src) == i);
        src[0] = 0;
        assert(variant(src) == (i & 1 ? 7 : 83));
        store_flag(src, out, 0, i);
        assert(out[0] == i && out[1] == 83);
        store_flag(src, out, 1, i);
        assert(out[0] == (i & 1) && out[1] == 99);
    }
    for (unsigned tag = 0; tag < 2; tag++) {
        uint64_t word = tag ? 0x103 : 2;
        uint8_t out = 0;
        write_field(&word, &out);
        assert(out == 17);
    }
}
"#;

#[test]
fn field_tests_and_byte_copies_preserve_successor_values() {
    let dir = std::env::temp_dir().join(format!("urc-field-views-{}", process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("fields.lowir"), MODULE).unwrap();
    fs::write(dir.join("driver.c"), DRIVER).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let run = |tool: &str, args: &[&str]| {
            let status = Command::new(tool)
                .args(args)
                .current_dir(&dir)
                .status()
                .unwrap();
            assert!(
                status.success(),
                "{level} {tool} {args:?} failed with {status}"
            );
        };
        run(
            env!("CARGO_BIN_EXE_urc"),
            &[level, "-c", "fields.lowir", "-o", "fields.o"],
        );
        run("cc", &["driver.c", "fields.o", "-o", "check"]);
        run("./check", &[]);
    }
    fs::remove_dir_all(dir).unwrap();
}
