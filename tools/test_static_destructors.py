"""Check the lifetime of a Linux shared library's compiler scratch storage."""
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest import TestCase, skipUnless


@skipUnless(sys.platform == 'linux', 'ELF destructor registration')
class StaticDestructors(TestCase):
    def test_unload(self):
        source = Path(__file__).resolve().parents[1] / 'crates/host/src/static_destructors.rs'
        with TemporaryDirectory() as work:
            root = Path(work)
            (root / 'callbacks.rs').write_bytes(source.read_bytes())
            (root / 'probe.rs').write_text("""
mod callbacks;
extern "C" fn finish(tag: *mut std::ffi::c_void) {
    std::fs::write("finished", (tag as usize).to_string()).unwrap();
}
#[unsafe(no_mangle)]
pub extern "C" fn start() {
    callbacks::register(finish, 42);
}
""")
            subprocess.run(['rustc', '--edition=2024', '--crate-type=cdylib', 'probe.rs'],
                           cwd=root, check=True)
            # Isolate the loader so an invalid process-exit callback fails this test alone.
            subprocess.run([sys.executable, '-c', """
import _ctypes
import ctypes
from pathlib import Path
library = ctypes.CDLL('./libprobe.so')
library.start.restype = None
library.start()
assert not Path('finished').exists()
_ctypes.dlclose(library._handle)
assert Path('finished').read_text() == '42'
"""], cwd=root, check=True)
