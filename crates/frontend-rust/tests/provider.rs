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
            Some("/book/main.rs" | "/book/math.rs")
        ))
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        match path.to_str() {
            Some("/book/main.rs") => {
                Ok(b"mod math; fn main() { let _n = math::double(21); }".to_vec())
            }
            Some("/book/math.rs") => Ok(b"pub fn double(n: u32) -> u32 { n + n }".to_vec()),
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
            assert!(program.functions.len() >= 2);
            assert!(!output.exists());
        } else {
            assert!(!std::fs::read(&output).unwrap().is_empty());
            std::fs::remove_file(&output).unwrap();
        }
    }
}
