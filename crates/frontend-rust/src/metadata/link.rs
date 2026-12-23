//! What a link with a library's object needs of its metadata (version
//! 41): the native libraries it uses, the symbols it exports by name, the
//! crates it names (version 42) and the panic strategy and overflow checks
//! it was compiled with.

use super::wire::{Malformed, Reader, WResult, Writer};

/// A native library, as `#[link]` or `-l` names it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeLibrary {
    pub name: String,
    pub is_static: bool,
    pub verbatim: bool,
    pub whole_archive: bool,
    pub as_needed: bool,
}

/// A library's link contract.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub unwind: bool,
    /// Whether its integer arithmetic checks for overflow: what its
    /// bodies do in a client too, but those that inherit the client's
    /// ([`super::HEAD_INHERITS`]).
    pub checks: bool,
    pub libraries: Vec<NativeLibrary>,
    /// The linker names of the definitions it exports.
    pub exports: Vec<String>,
    /// The crates its source names, by their places among its metadata's
    /// dependencies. As rustc loads the crates that are named, a program
    /// is linked with these and theirs.
    pub uses: Vec<u32>,
    /// The linker names of the statics `#[used]` keeps: a link takes the
    /// crate's object for them, whatever else needs it (version 43).
    pub kept: Vec<String>,
}

/// The function a `#[global_allocator]` defines ([`crate::expand`]'s
/// `allocator`).
const ALLOCATOR: &str = "__rust_alloc";

impl Link {
    /// Whether the crate has the program's `#[global_allocator]`.
    pub fn allocates(&self) -> bool {
        self.exports.iter().any(|name| name == ALLOCATOR)
    }

    pub fn write(&self, w: &mut Writer) {
        w.u8(u8::from(self.unwind) | u8::from(self.checks) << 1);
        w.u32(self.libraries.len() as u32);
        for library in &self.libraries {
            w.str(&library.name);
            w.u8(u8::from(library.is_static)
                | u8::from(library.verbatim) << 1
                | u8::from(library.whole_archive) << 2
                | u8::from(library.as_needed) << 3);
        }
        w.u32(self.exports.len() as u32);
        self.exports.iter().for_each(|name| w.str(name));
        w.u32(self.uses.len() as u32);
        self.uses.iter().for_each(|&at| w.u32(at));
        w.u32(self.kept.len() as u32);
        self.kept.iter().for_each(|name| w.str(name));
    }

    pub fn read(r: &mut Reader<'_>) -> WResult<Link> {
        let bits = r.u8()?;
        if bits > 3 {
            return Err(Malformed("invalid metadata link contract"));
        }
        let n = r.count(5)?;
        let mut libraries = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let name = r.str()?.to_owned();
            let bits = r.u8()?;
            if bits > 15 {
                return Err(Malformed("invalid metadata native library"));
            }
            libraries.push(NativeLibrary {
                name,
                is_static: bits & 1 != 0,
                verbatim: bits & 2 != 0,
                whole_archive: bits & 4 != 0,
                as_needed: bits & 8 != 0,
            });
        }
        let n = r.count(4)?;
        let exports = (0..n).map(|_| r.str().map(str::to_owned));
        let exports = exports.collect::<WResult<_>>()?;
        let n = r.count(4)?;
        let uses = (0..n).map(|_| r.u32()).collect::<WResult<_>>()?;
        let n = r.count(4)?;
        let kept = (0..n).map(|_| r.str().map(str::to_owned));
        Ok(Link {
            unwind: bits & 1 != 0,
            checks: bits & 2 != 0,
            libraries,
            exports,
            uses,
            kept: kept.collect::<WResult<_>>()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::wire::{Reader, Writer};
    use super::{Link, NativeLibrary};

    #[test]
    fn a_contract_reads_back() {
        let library = NativeLibrary {
            name: "z".into(),
            is_static: true,
            whole_archive: true,
            ..NativeLibrary::default()
        };
        let link = Link {
            unwind: true,
            checks: true,
            libraries: vec![library],
            exports: vec!["a".into(), "__rust_alloc".into()],
            uses: vec![0, 2],
            kept: vec!["b".into()],
        };
        let mut w = Writer::default();
        link.write(&mut w);
        let mut r = Reader::new(&w.buf, 0);
        assert_eq!(Link::read(&mut r), Ok(link.clone()));
        assert!(r.is_done() && link.allocates());
    }
}
