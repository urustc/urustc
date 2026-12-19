//! Report environment discovery and option state.
#[path = "support/bytes.rs"]
mod bytes;
use bytes::unhex;
#[path = "support/environment.rs"]
mod environment;
use compat::byte_string::{ByteString, StringError};
use environment::{ACTIVE, COUNT, FAIL, hex, string_state};
use std::io::Read;
use std::sync::atomic::Ordering::SeqCst;
use urc_driver::compat;
fn main() {
    use urc_driver::tool_help::*;
    use urc_driver::{
        host_environment_h as host, preprocessor_h::PreprocessorOptions, target_h::host_target,
    };
    let help = [
        abimangle_help_text,
        cppgm_help_text,
        lowir_help_text,
        lowir2native_help_text,
        lowiropt_help_text,
    ];
    for f in help {
        COUNT.store(0, SeqCst);
        ACTIVE.store(true, SeqCst);
        let p = f();
        let q = f();
        ACTIVE.store(false, SeqCst);
        println!(
            "H {} {} {}",
            COUNT.load(SeqCst),
            u8::from(std::ptr::eq(p, q)),
            hex(p.to_bytes())
        );
    }
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let mut words = input.split_whitespace();
    while let Some(language) = words.next() {
        let language = unhex(language);
        let strict = words.next().unwrap() == "1";
        let exceptions = words.next().unwrap() == "1";
        let rtti = words.next().unwrap() == "1";
        let seed: u32 = words.next().unwrap().parse().unwrap();
        let n: usize = words.next().unwrap().parse().unwrap();
        let mut o = PreprocessorOptions::new();
        o.cxx_edition = match language.as_slice() {
            b"201402L" => 14,
            b"201703L" => 17,
            b"202002L" => 20,
            b"202302L" => 23,
            b"" => 0,
            _ => 11,
        };
        o.strict = strict;
        o.modes.exceptions = exceptions;
        o.modes.rtti = rtti;
        if seed != 0 {
            o.host_predefines =
                ByteString::from_bytes(&vec![b'p'; if seed == 1 { 7 } else { 200 }]).unwrap();
            o.builtin_declarations =
                ByteString::from_bytes(&vec![b'b'; if seed == 1 { 8 } else { 1000 }]).unwrap();
            compat::vector::emplace_string_bytes(
                &mut o.system_include_paths,
                b"/first/user/system/path",
            )
            .unwrap();
            compat::vector::emplace_string_bytes(
                &mut o.system_include_paths,
                b"/second/user/system/path",
            )
            .unwrap();
        }
        for _ in 0..n {
            let op: u32 = words.next().unwrap().parse().unwrap();
            let value = ByteString::from_bytes(&unhex(words.next().unwrap())).unwrap();
            let fail: isize = words.next().unwrap().parse().unwrap();
            let mut answer = ByteString::new();
            let mut scalar = -1;
            COUNT.store(0, SeqCst);
            FAIL.store(fail, SeqCst);
            ACTIVE.store(true, SeqCst);
            let result: Result<(), StringError> = (|| {
                match op {
                    0 => {
                        scalar = i32::from(host::add_host_environment(
                            &mut o,
                            host_target(),
                            if value.as_bytes() == b"1" {
                                host::StandardIncludes::None
                            } else {
                                host::StandardIncludes::All
                            },
                            &ByteString::new(),
                            &mut ByteString::new(),
                        )?);
                    }
                    1 => answer = host::host_query(&value)?,
                    _ => scalar = i32::from(host::host_stdlib_selected(&value)?),
                }
                Ok(())
            })();
            ACTIVE.store(false, SeqCst);
            FAIL.store(-1, SeqCst);
            let code = match result {
                Ok(()) => 0,
                Err(StringError::Allocation(_)) => 1,
                Err(StringError::Length(_)) => 2,
            };
            print!("O {op} {} {code} {scalar}", COUNT.load(SeqCst));
            string_state(&answer);
            print!(" {}", u8::from(o.hosted));
            string_state(&o.host_predefines);
            string_state(&o.builtin_declarations);
            print!(
                " {} {}",
                o.system_include_paths.len(),
                o.system_include_paths.capacity()
            );
            for p in &o.system_include_paths {
                string_state(p);
            }
            print!(
                " {} {} {}",
                u8::from(o.strict),
                u8::from(o.modes.exceptions),
                u8::from(o.modes.rtti)
            );
            print!(" {}", o.cxx_edition);
            println!();
        }
    }
}
