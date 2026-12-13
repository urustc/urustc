//! Validation only: exact observations against independent frozen C++ code.
use std::alloc::Layout;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::ptr;
use std::sync::atomic::{AtomicIsize, Ordering};
use urc_driver::arena_h::{CoPool, with_co_arena};
use urc_driver::compat::arena_slice::CompactBytes;
use urc_driver::compat::byte_string::{ByteString, StringError};
use urc_driver::compat::owned::MonotonicOwnedVec;
use urc_driver::compat::probe_allocator::{AllocationPolicy, ProbeAllocator};
use urc_driver::identifier_table_h::Identifier;
use urc_driver::preprocess_error_h::PreprocessError;
use urc_driver::source_buffer_h::{SourceBuffer, SourceFailureKind, SourceTranslation};
use urc_driver::source_files_cpp::GetFileIdentity;
use urc_driver::source_files_h::*;
static FAIL_AFTER: AtomicIsize = AtomicIsize::new(-1);
struct ProbePolicy;
impl AllocationPolicy for ProbePolicy {
    fn allocate(_layout: Layout) -> bool {
        let n = FAIL_AFTER.load(Ordering::SeqCst);
        if n == 0 {
            FAIL_AFTER.store(-1, Ordering::SeqCst);
            return false;
        }
        if n > 0 {
            FAIL_AFTER.fetch_sub(1, Ordering::SeqCst);
        }
        true
    }
}
#[global_allocator]
static ALLOCATOR: ProbeAllocator<ProbePolicy> = ProbeAllocator::new();

fn mix(mut h: u64, mut v: u64) -> u64 {
    for _ in 0..8 {
        h = (h ^ (v & 255)).wrapping_mul(1099511628211);
        v >>= 8;
    }
    h
}
fn hash(p: &[u8]) -> u64 {
    let mut h = mix(14695981039346656037, p.len() as u64);
    for &c in p {
        h = mix(h, c as u64);
    }
    h
}
fn string(p: &[u8]) -> ByteString {
    ByteString::from_bytes(p).unwrap()
}
fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        Vec::new()
    } else {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }
}
fn bytes(f: &SourceFiles) -> u64 {
    #[cfg(not(feature = "telemetry-off"))]
    {
        f.bytes_read()
    }
    #[cfg(feature = "telemetry-off")]
    {
        let _ = f.bytes_read();
        0
    }
}
fn file_hash(f: SourceFileHandle<'_>) -> u64 {
    mix(
        mix(
            mix(
                hash(f.path().as_bytes()),
                hash(&f.buffer().data()[..f.buffer().size() as usize]),
            ),
            f.buffer().begin_offset() as u64,
        ),
        f.has_identity() as u64,
    )
}
fn is_alloc(e: SourceFilesFailure) -> bool {
    match e.into_kind() {
        SourceFilesFailureKind::Source(e) => matches!(
            e.into_kind(),
            SourceFailureKind::Allocation(_)
                | SourceFailureKind::String(StringError::Allocation(_))
        ),
        e => matches!(
            e,
            SourceFilesFailureKind::Allocation(_)
                | SourceFilesFailureKind::String(StringError::Allocation(_))
                | SourceFilesFailureKind::File(
                    urc_driver::compat::file_input::FileReadFailure::Allocation(_)
                        | urc_driver::compat::file_input::FileReadFailure::String(
                            StringError::Allocation(_)
                        )
                )
        ),
    }
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    for row in input.lines() {
        let a: Vec<_> = row.split_whitespace().collect();
        let n = |i: usize| a[i].parse::<u32>().unwrap();
        let fail = |i: usize| a[i].parse::<isize>().unwrap();
        match a[0] {
            "P" => {
                use urc_driver::compat::hash_map::{MapKey, PathKey};
                println!("P {}", PathKey::key_hash(&unhex(a[1])));
            }
            "H" => {
                let x = FileIdentity {
                    device: a[1].parse().unwrap(),
                    inode: a[2].parse().unwrap(),
                };
                let y = FileIdentity {
                    device: a[3].parse().unwrap(),
                    inode: a[4].parse().unwrap(),
                };
                println!("H {} {}", (x == y) as u8, FileIdentityHash.call(&x));
            }
            "E" => {
                let mut message = unhex(a[2]);
                message.push(0);
                let c = std::ffi::CStr::from_bytes_until_nul(&message).unwrap();
                FAIL_AFTER.store(fail(3), Ordering::SeqCst);
                let result = PreprocessError::new(n(1), c);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (bad, value) = match result {
                    Ok(e) => {
                        message.fill(b'x');
                        (
                            false,
                            mix(hash(e.runtime_error.what().to_bytes()), e.location() as u64),
                        )
                    }
                    Err(_) => (true, 0),
                };
                println!("E {} {}", bad as u8, value);
            }
            "L" => {
                let f = SourceFileData::new(
                    string(b"x"),
                    &FileIdentity {
                        device: 0,
                        inode: 0,
                    },
                    false,
                    SourceBuffer::new(string(&unhex(a[2]))).unwrap(),
                );
                let mut h = 0;
                FAIL_AFTER.store(fail(3), Ordering::SeqCst);
                for i in 0..f.buffer().size() + 4 {
                    let at = if i % 2 != 0 {
                        i / 2
                    } else {
                        f.buffer().size() + 3 - i / 2
                    };
                    let value = if n(1) != 0 {
                        f.physical_column(at)
                    } else {
                        f.physical_line(at)
                    };
                    h = match value {
                        Ok(value) => mix(mix(h, 0), value as u64),
                        Err(_) => mix(mix(h, 1), 0),
                    };
                    FAIL_AFTER.store(-1, Ordering::SeqCst);
                }
                h = mix(
                    mix(h, f.physical_line(u32::MAX).unwrap() as u64),
                    f.physical_column(u32::MAX).unwrap() as u64,
                );
                println!("L {h}");
            }
            "A" => {
                let mut pool = MonotonicOwnedVec::new();
                let f = SourceFiles::new(CoPool::from_owned(&mut pool));
                for _ in 0..n(1) {
                    f.add_text(string(b"x"), string(b"a")).unwrap();
                }
                let name = string(&vec![b'p'; n(2) as usize]);
                let text = string(&unhex(a[3]));
                FAIL_AFTER.store(fail(4), Ordering::SeqCst);
                let result = f.add_text(name, text);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (bad, h) = match result {
                    Ok(p) => (false, file_hash(p)),
                    Err(e) => {
                        assert!(is_alloc(e));
                        (true, 0)
                    }
                };
                let before = f.file_count();
                let size = bytes(&f);
                let next = f.add_text(string(b"ok"), string(b"y")).unwrap();
                let count = f.file_count();
                let hash = file_hash(next);
                println!(
                    "A {} {} {} {} {} {}",
                    bad as u8, before, size, h, count, hash
                );
            }
            "I" | "O" => {
                let mut pool = MonotonicOwnedVec::new();
                let f = SourceFiles::new(CoPool::from_owned(&mut pool));
                let p = f
                    .add_text(string(b"file"), string(&vec![b'x'; n(2) as usize]))
                    .unwrap();
                for i in 0..n(1) {
                    f.enter(p, string(b"name"), kNoInclusion, i).unwrap();
                }
                let name = string(b"last");
                FAIL_AFTER.store(fail(3), Ordering::SeqCst);
                let result = f.enter(
                    p,
                    name,
                    if n(1) > 0 { n(1) - 1 } else { kNoInclusion },
                    0x12345678,
                );
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (kind, msg) = match result.map_err(SourceFilesFailure::into_kind) {
                    Ok(_) => (0, 0),
                    Err(SourceFilesFailureKind::Preprocess(e)) => (
                        2,
                        mix(hash(e.runtime_error.what().to_bytes()), e.location() as u64),
                    ),
                    Err(e) => {
                        assert!(is_alloc(SourceFilesFailure::throw(e)));
                        (1, 0)
                    }
                };
                let mut h = 0;
                for i in [0, n(1) / 2, n(1)] {
                    if i < f.inclusion_count() {
                        let base = f.inclusion(i).base;
                        let item_ptr = ptr::from_ref(&*f.inclusion(i));
                        let q = ptr::from_ref(&*f.inclusion_at(base));
                        {
                            let item = f.inclusion(i);
                            h = mix(
                                mix(
                                    mix(mix(h, base as u64), item.parent as u64),
                                    item.included_at as u64,
                                ),
                                ptr::eq(q, item_ptr) as u64,
                            );
                        }
                        let end = base + p.buffer().size();
                        h = mix(h, ptr::eq(ptr::from_ref(&*f.inclusion_at(end)), q) as u64);
                        let item = f.inclusion(i);
                        let lit = item.file_literal.get();
                        h = mix(
                            mix(h, lit.is_none() as u64),
                            lit.map_or(0, |s| s.len() as u64),
                        );
                        h = mix(
                            mix(mix(h, item.line_delta as u64), item.earlier.len() as u64),
                            item.system_from as u64,
                        );
                        h = mix(h, hash(item.presumed_name.as_bytes()));
                    }
                }
                println!("{} {} {} {} {}", a[0], kind, msg, f.inclusion_count(), h);
            }
            "F" => {
                let path = string(&unhex(a[3]));
                let slash = path.as_bytes().iter().rposition(|&c| c == b'/').unwrap();
                let prefix = &path.as_bytes()[..slash + 1];
                let mut pool = MonotonicOwnedVec::new();
                let f = SourceFiles::new(CoPool::from_owned(&mut pool));
                for i in 0..n(1) {
                    let mut seed = string(prefix);
                    seed.append(format!("seed{i}").as_bytes()).unwrap();
                    f.open(&seed).unwrap();
                }
                FAIL_AFTER.store(fail(2), Ordering::SeqCst);
                let result = f.open(&path);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (bad, present, h) = match result.map_err(SourceFilesFailure::into_kind) {
                    Ok(p) => {
                        let h = p.map_or(0, file_hash);
                        (0, p.is_some(), h)
                    }
                    Err(SourceFilesFailureKind::File(
                        urc_driver::compat::file_input::FileReadFailure::Io(e),
                    )) => (2, false, hash(e.what().to_bytes())),
                    Err(e) => {
                        assert!(is_alloc(SourceFilesFailure::throw(e)));
                        (1, false, 0)
                    }
                };
                let before = f.file_count();
                let size = bytes(&f);
                let p = f.open(&path).unwrap();
                let q = f.open(&path).unwrap();
                println!(
                    "F {} {} {} {} {} {} {} {}",
                    bad as u8,
                    present as u8,
                    before,
                    size,
                    h,
                    f.file_count(),
                    bytes(&f),
                    (p == q) as u8
                );
            }
            "B" => {
                let path = string(&unhex(a[1]));
                let mut pool = MonotonicOwnedVec::new();
                let files = SourceFiles::with_translation(
                    CoPool::from_owned(&mut pool),
                    SourceTranslation {
                        c_line_endings: true,
                        trigraphs: false,
                        spaced_splices: true,
                    },
                );
                FAIL_AFTER.store(fail(2), Ordering::SeqCst);
                let first = files.open_primary(&path);
                FAIL_AFTER.store(-1, Ordering::SeqCst);
                let (status, first) = match first {
                    Ok(file) => (u8::from(file.is_some()), file),
                    Err(error) => {
                        assert!(is_alloc(error));
                        (2, None)
                    }
                };
                let second = files.open_primary(&path).unwrap();
                let (first_hash, second_hash) =
                    (first.map_or(0, file_hash), second.map_or(0, file_hash));
                println!(
                    "B {status} {first_hash} {second_hash} {} {} {} {}",
                    (first == second) as u8,
                    (files.open(&path).unwrap() == second) as u8,
                    files.file_count(),
                    bytes(&files)
                );
            }
            "S" => {
                let mut pool = MonotonicOwnedVec::new();
                let f = SourceFiles::new(CoPool::from_owned(&mut pool));
                let p = f.add_text(string(b"same"), string(b"b")).unwrap();
                let q = f
                    .add_text(string(b"same"), string(b"\xef\xbb\xbf"))
                    .unwrap();
                static LITERAL: &[u8] = b"\"retained\"\0";
                for i in 0..n(1) {
                    let index = f
                        .enter(
                            if i % 2 != 0 { q } else { p },
                            string(b"name"),
                            if i > 0 { i - 1 } else { kNoInclusion },
                            i + 42,
                        )
                        .unwrap();
                    let mut item = f.inclusion_mut(index);
                    item.presumed_name.assign(b"new\0name").unwrap();
                    item.line_delta = -(i as i64) - 7;
                    item.file_literal
                        .set(Some(CompactBytes::new(&LITERAL[..10])));
                    item.system_from = if i % 2 != 0 {
                        item.base + 1
                    } else {
                        kNoLocation
                    };
                    let base = item.base;
                    item.earlier.push(SourceLineState {
                        until: base + 1,
                        line_delta: -12,
                        presumed_name: string(b"previous"),
                    });
                }
                let mut h = 0;
                for i in 0..n(1) {
                    let item = f.inclusion(i);
                    h = mix(
                        mix(
                            mix(
                                mix(mix(h, item.base as u64), item.parent as u64),
                                item.included_at as u64,
                            ),
                            hash(item.presumed_name.as_bytes()),
                        ),
                        item.line_delta as u64,
                    );
                    let lit = item.file_literal.get();
                    h = mix(
                        mix(
                            mix(
                                h,
                                (lit.map_or(ptr::null(), |s| s.as_ptr()) == LITERAL.as_ptr())
                                    as u64,
                            ),
                            lit.map_or(0, |s| s.len() as u64),
                        ),
                        item.system_from as u64,
                    );
                    h = mix(
                        mix(
                            mix(
                                mix(h, item.earlier.len() as u64),
                                item.earlier[0].until as u64,
                            ),
                            item.earlier[0].line_delta as u64,
                        ),
                        hash(item.earlier[0].presumed_name.as_bytes()),
                    );
                    h = mix(h, (item.file() == if i % 2 != 0 { q } else { p }) as u64);
                    let base = item.base;
                    let item_ptr = ptr::from_ref(&*item);
                    drop(item);
                    h = mix(
                        h,
                        ptr::eq(ptr::from_ref(&*f.inclusion_at(base)), item_ptr) as u64,
                    );
                }
                println!("S {} {} {}", h, f.file_count(), bytes(&f));
            }
            "C" => check_file_cache(&a),
            _ => panic!("unknown case"),
        }
    }
}

fn check_file_cache(a: &[&str]) {
    let root = unhex(a[1]);
    let root = std::path::Path::new(std::ffi::OsStr::from_bytes(&root));
    let path = root.join("cache");
    let alias = root.join("alias");
    let sym = root.join("sym");
    let missing = root.join("missing");
    for p in [&alias, &sym, &missing] {
        let _ = std::fs::remove_file(p);
    }
    std::fs::write(&path, b"\xef\xbb\xbfa\n\nb").unwrap();
    std::fs::hard_link(&path, &alias).unwrap();
    std::os::unix::fs::symlink(&path, &sym).unwrap();
    let path = string(path.as_os_str().as_encoded_bytes());
    let alias = string(alias.as_os_str().as_encoded_bytes());
    let sym = string(sym.as_os_str().as_encoded_bytes());
    let missing = string(missing.as_os_str().as_encoded_bytes());
    let mut x = FileIdentity {
        device: 7,
        inode: 9,
    };
    let mut y = FileIdentity {
        device: 3,
        inode: 4,
    };
    let mut h = 0;
    h = mix(h, GetFileIdentity(&missing, &mut x) as u64);
    h = mix(mix(h, x.device), x.inode);
    h = mix(
        h,
        GetFileIdentity(&string(root.as_os_str().as_encoded_bytes()), &mut x) as u64,
    );
    let mut other_pool = MonotonicOwnedVec::new();
    let other = SourceFiles::new(CoPool::from_owned(&mut other_pool));
    with_co_arena::<Identifier, SourceFileData, _>(|arena, pool| {
        let f = SourceFiles::new(pool);
        let p = f.open(&path).unwrap().unwrap();
        h = mix(h, 1);
        h = mix(h, (f.open(&alias).unwrap() == Some(p)) as u64);
        h = mix(h, (f.open(&sym).unwrap() == Some(p)) as u64);
        let mut nul = string(path.as_bytes());
        nul.append(b"\0tail").unwrap();
        h = mix(h, (f.open(&nul).unwrap() == Some(p)) as u64);
        h = mix(
            h,
            (GetFileIdentity(&path, &mut x) && GetFileIdentity(&sym, &mut y) && x == y) as u64,
        );
        h = mix(h, f.open(&missing).unwrap().is_none() as u64);
        let os = |p: &ByteString| {
            std::path::Path::new(std::ffi::OsStr::from_bytes(p.as_bytes())).to_path_buf()
        };
        std::fs::write(os(&missing), b"created").unwrap();
        h = mix(h, f.open(&missing).unwrap().is_none() as u64);
        std::fs::write(os(&path), b"changed").unwrap();
        h = mix(h, (f.open(&alias).unwrap() == Some(p)) as u64);
        h = mix(h, file_hash(p));
        std::fs::remove_file(os(&path)).unwrap();
        h = mix(h, (f.open(&path).unwrap() == Some(p)) as u64);
        let guard = arena
            .alloc_node(Identifier::from_static(c"G", 1, 1, 1, 0))
            .unwrap();
        p.set_guard(Some(guard.as_ref()));
        h = mix(
            h,
            p.guard().is_some_and(|g| ptr::eq(g, guard.as_ref())) as u64,
        );
        p.set_guard(None);
        h = mix(h, p.guard().is_none() as u64);
        let t = f.add_text(string(alias.as_bytes()), string(b"x")).unwrap();
        h = mix(h, (t != p && !t.has_identity()) as u64);
        h = mix(h, (f.open(&alias).unwrap() == Some(p)) as u64);
        h = mix(h, other.open(&missing).unwrap().is_some() as u64);
        h = mix(
            mix(mix(h, f.file_count() as u64), bytes(&f)),
            other.file_count() as u64,
        );
    });
    println!("C {h}");
    let os = |p: &ByteString| {
        std::path::Path::new(std::ffi::OsStr::from_bytes(p.as_bytes())).to_path_buf()
    };
    for p in [&alias, &sym, &missing] {
        std::fs::remove_file(os(p)).unwrap();
    }
}
