"""Release integrity and target selection checks without building a compiler."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

from check_release import MACHINES, check_machine
import release


class Release(TestCase):
    def test_machine(self):
        self.assertEqual(set(MACHINES), {*release.TARGETS, release.WASI})
        with TemporaryDirectory() as directory:
            path = Path(directory) / 'tool'
            for name, (magic, offset, machine) in MACHINES.items():
                path.write_bytes(magic.ljust(offset, b'\0') + machine)
                check_machine(path, name)
                for other in MACHINES.keys() - {name}:
                    with self.assertRaises(ValueError):
                        check_machine(path, other)

    def test_all_archives_must_match_one_revision(self):
        with TemporaryDirectory() as directory:
            assets = Path(directory)
            for kind in (*release.TARGETS, release.WASI, *release.SOURCES):
                path = assets / f'urustc-{release.TAG}-{kind}.tar.gz'
                path.write_bytes(kind.encode())
                release.provenance(path, 'revision')
            release.verify(assets, 'revision')
            self.assertEqual(len((assets / 'SHA256SUMS').read_text().splitlines()), 14)
            with self.assertRaises(ValueError):
                release.verify(assets, 'other')
            path.write_bytes(b'changed')
            with self.assertRaises(ValueError):
                release.verify(assets, 'revision')
            path.unlink()
            with self.assertRaises(FileNotFoundError):
                release.verify(assets, 'revision')
