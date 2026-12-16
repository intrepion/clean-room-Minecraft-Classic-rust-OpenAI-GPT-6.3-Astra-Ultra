import hashlib
import tempfile
import unittest
import zipfile
from pathlib import Path

from bundle import archive, inventory, missing_mit


class Package(unittest.TestCase):
    def test_missing_notices_are_specific_to_reviewed_upstreams(self):
        for repo, names in [
            ('https://github.com/madsmtm/objc2', [b'Mads Marquart', b'Steven Sheldon']),
            ('http://github.com/SSheldon/rust-dispatch', [b'Steven Sheldon']),
        ]:
            texts = missing_mit(repo)
            for name in names:
                self.assertTrue(any(name in data and b'Permission is hereby granted' in data for data in texts))
        self.assertFalse(missing_mit('https://other.example/objc2'))


    def test_no_absolute_host_paths_and_shared_packages_appear_once(self):
        lines = ['0windkiln-desktop v0.1.0 (/tmp/private)',
                 '1first v1.3.1', '2shared v0.1.2', '1second v2.0.1',
                 '2shared v0.1.2 (*)']
        packages, edges = inventory(lines)
        self.assertEqual(len(packages), 4)
        self.assertEqual(len(edges), 4)
        self.assertEqual(sorted(packages)[-1], ('windkiln-desktop', '0.1.0'))
        self.assertIn(('second@2.0.1','shared@0.1.2'), edges)
        with self.assertRaises(ValueError):
            inventory(['1dangling v1'])

    def test_repeated_zip_has_identical_content_and_checksums(self):
        payloads = {'windkiln':b'executable', 'README.md':b'help'}
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)/'client.zip'
            archive(path, 'windkiln', payloads)
            first = path.read_bytes()
            archive(path, 'windkiln', dict(reversed(list(payloads.items()))))
            self.assertEqual(first, path.read_bytes())
            with zipfile.ZipFile(path) as z:
                self.assertTrue(z.getinfo('windkiln').external_attr >> 16 & 0o100)
                for row in z.read('SHA256SUMS').decode().splitlines():
                    digest, file = row.split('  ', 1)
                    self.assertEqual(hashlib.sha256(z.read(file)).hexdigest(), digest)
            with self.assertRaises(ValueError):
                archive(path, 'windkiln', {'../outside': b'invalid'})
