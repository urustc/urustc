//! Compile an in-memory module tree through the public frontend.
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use urc_frontend_rust::{Request, SourceFiles};

struct Memory;

impl SourceFiles for Memory {
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        Ok(path.to_owned())
    }

    fn is_file(&self, path: &Path) -> io::Result<bool> {
        Ok(matches!(
            path.to_str(),
            Some("/book/main.rs" | "/book/math.rs" | "/book/facts.rs")
        ))
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match path.to_str() {
            Some("/book/main.rs") => {
                Ok(b"mod math; fn main() { let _n = math::double(21); }".to_vec())
            }
            Some("/book/math.rs") => Ok(b"
                fn split(n: u32) -> (u32, u32) { (n, n) }
                pub fn double(n: u32) -> u32 { let (a, b) = split(n); a + b }
            "
            .to_vec()),
            Some("/book/facts.rs") => Ok(b"
                struct Pair { a: u64, b: u64 }
                #[inline(never)]
                fn read_ref(p: &Pair) -> &u64 { &p.b }
                #[inline(never)]
                fn read_raw(p: *const Pair) -> *const u64 { p as *const u64 }
                fn main() {
                    let p = Pair { a: 1, b: 2 };
                    let _r = read_ref(&p);
                    let _q = read_raw(&p as *const Pair);
                }
            "
            .to_vec()),
            _ => Err(io::ErrorKind::NotFound.into()),
        }
    }
}

#[test]
fn source_provider_and_backend_handoff() {
    let output = std::env::temp_dir().join(format!("rustgm-provider-{}", std::process::id()));
    for mode in ["--emit-types", "--emit-object"] {
        let mut args = vec![OsString::from(mode)];
        if mode == "--emit-object" {
            args.push("--object-opt-level=2".into());
        }
        args.extend([
            "-o".into(),
            output.clone().into_os_string(),
            "/book/main.rs".into(),
        ]);
        let mut handoff = None;
        let result = Request::parse(args.into_iter()).and_then(|request| {
            if mode == "--emit-types" {
                request.run(&Memory, |_, _, _| {
                    panic!("analysis invoked code generation")
                })
            } else {
                request.run(&Memory, |program, level, path| {
                    assert_eq!(path, Some(output.as_path()));
                    handoff = Some((program, level));
                    Ok(())
                })
            }
        });
        if let Err(error) = result {
            error.report();
            panic!("frontend failed {mode}");
        }
        if mode == "--emit-object" {
            let (program, level) = handoff.unwrap();
            assert_eq!(level, 2);
            assert_eq!(program.target, Request::TARGET);
            assert!(program.functions.len() >= 3);
            use urc_lowir::ir_symbol_model_h::{PALM_EXCLUSIVE_RESULT, PPM_INDIRECT_RESULT};
            let outputs = program
                .parameters
                .iter()
                .filter(|p| p.metadata.alias == PALM_EXCLUSIVE_RESULT)
                .collect::<Vec<_>>();
            assert_eq!(outputs.len(), 1);
            assert_eq!(outputs[0].metadata.pass, PPM_INDIRECT_RESULT);
            assert_eq!(outputs[0].metadata.object_bytes, 8);
            assert!(!output.exists());
        } else {
            assert!(!std::fs::read(&output).unwrap().is_empty());
            std::fs::remove_file(&output).unwrap();
        }
    }
}

#[test]
fn pa32_imported_inline_and_cold_hints() {
    use urc_lowir::ir_symbol_model_h::{SF_COLD, SF_FORCE_INLINE, SF_INLINE_HINT, SF_NO_INLINE};

    let dir = std::env::temp_dir().join(format!("rustgm-pa32-hints-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let metadata = dir.join("mark.rgcrate");
    let provider = dir.join("mark.rs");
    let client = dir.join("client.rs");
    std::fs::write(
        &provider,
        r#"
        #![no_core]
        #![feature(no_core, lang_items)]
        #[lang = "pointee_sized"] pub trait PointeeSized {}
        #[lang = "meta_sized"] pub trait MetaSized: PointeeSized {}
        #[lang = "sized"] pub trait Sized: MetaSized {}
        #[inline(never)] #[cold] pub fn separate<T>(x: T) -> T { x }
        #[inline(always)] pub fn required<T>(x: T) -> T { x }
        #[inline] pub fn suggested<T>(x: T) -> T { x }
    "#,
    )
    .unwrap();
    std::fs::write(
        &client,
        r#"
        #[unsafe(no_mangle)] pub extern "C" fn check(x: u32) -> u32 {
            mark::suggested(mark::required(mark::separate(x)))
        }
    "#,
    )
    .unwrap();

    for (name, source) in [("mark", provider), ("client", client)] {
        let mut args = vec![
            "--emit-object",
            "--object-opt-level=3",
            "--edition=2024",
            "--crate-type=lib",
            "--cap-lints=allow",
            "--crate-name",
            name,
            "--crate-disambiguator",
            "id",
        ];
        let external = format!("mark={}", metadata.display());
        if name == "mark" {
            args.extend([
                "--source-core",
                "mark@id",
                "--source-profile",
                "module-body-operations-v14",
                "--metadata-output",
                metadata.to_str().unwrap(),
            ]);
        } else {
            args.extend(["--source-client", "mark@id", "--extern", &external]);
        }
        args.push(source.to_str().unwrap());
        let mut flags = Vec::new();
        let result = Request::parse(args.into_iter().map(OsString::from)).and_then(|request| {
            request.run(&urc_frontend_rust::LocalFiles, |program, _, _| {
                let mask = SF_COLD.0 | SF_FORCE_INLINE.0 | SF_INLINE_HINT.0 | SF_NO_INLINE.0;
                flags.extend(
                    program
                        .symbols
                        .iter()
                        .map(|s| s.metadata.facts.flags & mask)
                        .filter(|bits| *bits != 0),
                );
                Ok(())
            })
        });
        if let Err(error) = result {
            error.report();
            panic!("failed to compile {name}");
        }
        if name == "client" {
            flags.sort_unstable();
            assert_eq!(
                flags,
                [
                    SF_FORCE_INLINE.0,
                    SF_INLINE_HINT.0,
                    SF_NO_INLINE.0 | SF_COLD.0
                ]
            );
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reference_param_bytes_and_nonnull_returns() {
    use urc_lowir::ir_symbol_model_h::{CRM_NONNULL, PPM_DIRECT};

    let args = ["--emit-object", "--object-opt-level=0", "/book/facts.rs"];
    let result = Request::parse(args.into_iter().map(OsString::from)).and_then(|request| {
        request.run(&Memory, |program, _, _| {
            let direct_16 = program
                .parameters
                .iter()
                .filter(|p| p.metadata.pass == PPM_DIRECT && p.metadata.object_bytes == 16)
                .count();
            assert_eq!(direct_16, 1, "expected &Pair to state 16 object_bytes");
            let nonnull_returns = program
                .signatures
                .iter()
                .filter(|s| s.boundary.returns == CRM_NONNULL)
                .count();
            assert_eq!(
                nonnull_returns, 1,
                "expected &u64 return to state CRM_NONNULL and *const u64 not to"
            );
            Ok(())
        })
    });
    if let Err(error) = result {
        error.report();
        panic!("failed to lower reference/nonnull facts");
    }
}
