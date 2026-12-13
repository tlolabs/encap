import stat
from pathlib import Path
import tempfile
import unittest
import zipfile
from verify_macos_qualification import preflight_zip, compare_signed_build

class MacQualificationControls(unittest.TestCase):
    def check_archive(self, entries):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'package.zip'
            with zipfile.ZipFile(path, 'w') as archive:
                for name, data in entries:
                    archive.writestr(name, data)
            preflight_zip(path)

    @staticmethod
    def symlink(name):
        link = zipfile.ZipInfo(name)
        link.create_system = 3
        link.external_attr = (stat.S_IFLNK | 0o777) << 16
        return link

    def test_noncanonical_entry_names_rejected(self):
        for name in ('App.app/./Contents/file', 'App.app//Contents/file', 'App.app/Contents//'):
            with self.subTest(name=name), self.assertRaises(ValueError):
                self.check_archive([(name, b'')])

    def test_case_and_unicode_aliases_rejected(self):
        for first, second in (
            ('Info.plist', 'info.plist'),
            ('Caf\u00e9.txt', 'Cafe\u0301.txt'),
        ):
            with self.subTest(first=first, second=second), self.assertRaises(ValueError):
                self.check_archive([('App.app/' + first, b'a'), ('App.app/' + second, b'b')])

    def test_case_aliased_link_parent_rejected_in_either_order(self):
        for child_first in (False, True):
            entries = [(self.symlink('App.app/Link'), 'inside'), ('App.app/link/child', b'data')]
            if child_first:
                entries.reverse()
            with self.subTest(child_first=child_first), self.assertRaises(ValueError):
                self.check_archive(entries)

    def test_file_cannot_also_be_a_directory_in_either_order(self):
        for other in ('App.app/item/', 'App.app/item/child'):
            for file_first in (True, False):
                entries = [('App.app/item', b'file'), (other, b'')]
                if not file_first:
                    entries.reverse()
                with self.subTest(other=other, file_first=file_first), self.assertRaises(ValueError):
                    self.check_archive(entries)

    def test_traversal_and_link_writes_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/'package.zip'
            with zipfile.ZipFile(path,'w') as z:z.writestr('../outside','bad')
            with self.assertRaises(ValueError):preflight_zip(path)
            with zipfile.ZipFile(path,'w') as z:
                link=zipfile.ZipInfo('App.app/link');link.external_attr=(stat.S_IFLNK|0o777)<<16
                z.writestr(link,'inside')
                z.writestr('App.app/link/file','bad')
            with self.assertRaises(ValueError):preflight_zip(path)
            with zipfile.ZipFile(path,'w') as z:
                link=zipfile.ZipInfo('App.app/link');link.external_attr=(stat.S_IFLNK|0o777)<<16
                z.writestr(link,'../../outside')
            with self.assertRaises(ValueError):preflight_zip(path)
    def test_framework_links_inside_root_allowed(self):
        framework = 'App.app/Contents/Frameworks/F.framework/'
        self.check_archive([
            ('App.app/Contents/', b''),
            ('App.app/Contents/Info.plist', b'metadata'),
            ('App.app/Contents/MacOS/App', b'executable'),
            (self.symlink(framework + 'Versions/Current'), 'B'),
            (self.symlink(framework + 'F'), 'Versions/Current/F'),
            (self.symlink(framework + 'Resources'), 'Versions/Current/Resources'),
            (framework + 'Versions/B/F', b'payload'),
            (framework + 'Versions/B/Resources/Info.plist', b'metadata'),
        ])

    def test_changed_resources_cannot_be_blessed_as_signing(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d);old=root/'original';new=root/'signed';old.mkdir();new.mkdir()
            (old/'resource').write_text('qualified');(new/'resource').write_text('changed')
            with self.assertRaisesRegex(ValueError,'resource'):compare_signed_build(old,new)

if __name__=='__main__':unittest.main()
