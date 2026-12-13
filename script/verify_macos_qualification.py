#!/usr/bin/env python3
"""Authenticate locally notarized bytes, preserving exact native-build identity."""
import argparse
import json
import hashlib
import os
from pathlib import Path, PurePosixPath
import plistlib
import re
import shutil
import stat
import struct
import subprocess
import tempfile
import tomllib
import unicodedata
import zipfile
from core_runtime import digest, gh_json, obj, require

ROOT = Path(__file__).resolve().parents[1]
TEAM = 'VR64M92P2M'


def preflight_zip(path):
    with zipfile.ZipFile(path) as archive:
        names = set()
        components = {}
        directories = set()
        leaves = set()
        total = 0
        for item in archive.infolist():
            # Validate raw components before a path library can collapse them.
            name = item.filename.removesuffix('/')
            parts = name.split('/')
            require(item.orig_filename == item.filename and '\\' not in name and
                    all(p not in ('', '.', '..') for p in parts) and name not in names,
                    'Unsafe or duplicate Mac ZIP entry')
            names.add(name)
            # Include implied directories. An alias in any parent can redirect
            # children on a case- or normalization-insensitive Mac volume.
            # Assign a node number to each unique component under its parent
            # so even very deep entries need only linear space.
            parent = 0
            for component in parts:
                key = (parent, unicodedata.normalize('NFD', component).casefold())
                spelling, node = components.setdefault(key, (component, len(components) + 1))
                require(spelling == component, 'Ambiguous Mac ZIP path spelling')
                if parent:
                    directories.add(parent)
                parent = node
            mode = stat.S_IFMT(item.external_attr >> 16)
            if item.is_dir():
                require(mode in (0, stat.S_IFDIR), 'Invalid Mac ZIP directory type')
                directories.add(parent)
            else:
                require(mode in (0, stat.S_IFREG, stat.S_IFLNK), 'Invalid Mac ZIP file type')
                leaves.add(parent)
            total += item.file_size
            require(total <= 2 * 1024**3, 'Mac ZIP is too large')
            if stat.S_ISLNK(item.external_attr >> 16):
                require(item.file_size <= 4096, 'Oversized ZIP link')
                target = archive.read(item).decode()
                require(not target.startswith('/') and '\\' not in target, 'Unsafe Mac ZIP link')
                stack = list(parts[:-1])
                for part in PurePosixPath(target).parts:
                    if part == '..':
                        require(stack, 'Mac ZIP link escapes extraction root')
                        stack.pop()
                    elif part != '.':
                        stack.append(part)
        require(leaves.isdisjoint(directories), 'ZIP writes through a file or symbolic link')


def extract(path, output):
    preflight_zip(path)
    output.mkdir()
    subprocess.run(['ditto', '-x', '-k', str(path), str(output)], check=True)
    for entry in output.rglob('*'):
        if entry.is_symlink():
            require(entry.resolve().is_relative_to(output.resolve()), 'Extracted Mac link escapes root')


def verify_extracted_app(archive, app):
    """Bind the entire extracted app to the ZIP reader used for release metadata."""
    require(app.is_dir() and not app.is_symlink(), 'Missing extracted Mac application')
    expected = {item.filename: item for item in archive.infolist()
                if item.filename.startswith(app.name + '/') and not item.is_dir()}
    actual = {path.relative_to(app.parent).as_posix(): path for path in app.rglob('*')
              if path.is_symlink() or not path.is_dir()}
    require(actual.keys() == expected.keys(), 'Extracted application inventory differs from ZIP')
    for name, item in expected.items():
        path = actual[name]
        if stat.S_ISLNK(item.external_attr >> 16):
            require(path.is_symlink() and os.readlink(path).encode() == archive.read(item),
                    'Extracted application link differs from ZIP: ' + name)
        else:
            require(not path.is_symlink() and path.is_file(), 'Expected regular file: ' + name)
            with archive.open(item) as stream:
                require(hashlib.file_digest(stream, 'sha256').hexdigest() == digest(path),
                        'Extracted application file differs from ZIP: ' + name)


def code_hash(path, temporary):
    copy = temporary / 'unsigned-code'
    shutil.copy2(path, copy)
    subprocess.run(['codesign', '--remove-signature', str(copy)], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    data = bytearray(copy.read_bytes())
    # codesign removal retains the LINKEDIT virtual reservation of its old
    # signature. Compare all remaining bytes, normalizing only that reservation.
    bases = [0]
    if data[:4] == b'\xca\xfe\xba\xbe':
        count, = struct.unpack_from('>I', data, 4)
        require(0 < count <= 32, 'Invalid fat Mach-O architecture count')
        bases = [struct.unpack_from('>I', data, 8+i*20+8)[0] for i in range(count)]
    for base in bases:
        require(data[base:base+4] == b'\xcf\xfa\xed\xfe', 'Expected 64-bit Mach-O code')
        count, command_bytes = struct.unpack_from('<II', data, base+16)
        offset = base+32
        require(count <= 10000 and offset+command_bytes <= len(data), 'Invalid Mach-O load commands')
        for _ in range(count):
            command, size = struct.unpack_from('<II', data, offset)
            require(size >= 8 and offset+size <= base+32+command_bytes, 'Invalid Mach-O command length')
            if command == 0x19 and data[offset+8:offset+24].rstrip(b'\0') == b'__LINKEDIT':
                require(size >= 72, 'Invalid LINKEDIT command')
                struct.pack_into('<Q', data, offset+32, 0)
            offset += size
        require(offset == base+32+command_bytes, 'Invalid Mach-O command collection')
    result = hashlib.sha256(data).hexdigest()
    copy.unlink()
    return result


def magic(path):
    with path.open('rb') as stream:
        return stream.read(4)


def compare_signed_build(original, final):
    def entries(app):
        return {str(p.relative_to(app)):p for p in app.rglob('*')
                if (p.is_symlink() or not p.is_dir()) and '_CodeSignature' not in p.parts}
    before, after = entries(original), entries(final)
    require(before.keys() == after.keys(), 'Signing added or removed application payload files')
    with tempfile.TemporaryDirectory() as directory:
        temporary = Path(directory)
        for name, old in before.items():
            new = after[name]
            if old.is_symlink() or new.is_symlink():
                require(old.is_symlink() and new.is_symlink() and os.readlink(old) == os.readlink(new),
                        'Signing changed application links')
            elif magic(old) in (b'\xcf\xfa\xed\xfe', b'\xca\xfe\xba\xbe', b'\xbe\xba\xfe\xca'):
                require(code_hash(old, temporary) == code_hash(new, temporary), 'Signed executable code changed: '+name)
                subprocess.run(['codesign', '--verify', '--strict', '-R', '=anchor apple generic and certificate leaf[subject.OU] = "'+TEAM+'"', str(new)], check=True)
            elif old.name == 'signed-payload.json':
                a, b = obj(old), obj(new)
                for key in ('schema', 'target', 'original_binary_sha256', 'original_runtime_archive_sha256'):
                    require(a[key] == b[key], 'Original Core identity changed during signing')
            else:
                require(digest(old) == digest(new), 'Signing changed application resource: '+name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--application', choices=['ativ', 'encap'], required=True)
    parser.add_argument('--target', choices=['macos-arm64', 'macos-x86_64'], required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--sha256', required=True)
    parser.add_argument('--original-zip', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    repo, revision = os.environ['GITHUB_REPOSITORY'], os.environ['GITHUB_SHA']
    require(repo == 'tlolabs/'+args.application and os.environ['GITHUB_EVENT_NAME'] == 'workflow_dispatch', 'Maintainer dispatch required')
    version = tomllib.loads((ROOT/'Cargo.toml').read_text())['workspace']['package']['version']
    require(args.tag == 'qualification-'+version+'-'+revision[:12] and re.fullmatch('[0-9a-f]{64}', args.sha256), 'Exact draft qualification identity required')
    release = gh_json(f'repos/{repo}/releases/tags/{args.tag}')
    require(release['draft'] is True and release['target_commitish'] == revision, 'Qualification draft has wrong build revision')
    prefix, appname = ('ATIV', 'ATIV.app') if args.application == 'ativ' else ('EnCap', 'EnCap.app')
    label = 'arm64' if args.target.endswith('arm64') else 'intel'
    filename = f'{prefix}-{version}-macos-{label}.zip'
    assets = [a for a in release['assets'] if a['name'] == filename]
    require(len(assets) == 1 and assets[0].get('digest') == 'sha256:'+args.sha256, 'Signed input asset digest mismatch')
    require(not args.output.exists(), 'Fresh final-package output required')
    args.output.mkdir(parents=True)
    archive = args.output/filename
    with archive.open('wb') as stream:
        subprocess.run(['gh', 'api', '-H', 'Accept: application/octet-stream', f'repos/{repo}/releases/assets/{assets[0]["id"]}'], stdout=stream, check=True)
    require(digest(archive) == args.sha256, 'Signed input bytes changed')
    extract(args.original_zip.resolve(), args.output/'original')
    extract(archive.resolve(), args.output/'extracted')
    original, app = args.output/'original'/appname, args.output/'extracted'/appname
    compare_signed_build(original, app)
    info = plistlib.loads((app/'Contents/Info.plist').read_bytes())
    require(info['CFBundleShortVersionString'] == version, 'Signed app version mismatch')
    subprocess.run(['codesign', '--verify', '--deep', '--strict', '-R', '=anchor apple generic and certificate leaf[subject.OU] = "'+TEAM+'"', str(app)], check=True)
    subprocess.run(['xcrun', 'stapler', 'validate', str(app)], check=True)
    subprocess.run(['spctl', '--assess', '--type', 'execute', '--verbose=2', str(app)], check=True)
    print(json.dumps({'application_revision':revision,'target':args.target,'package_sha256':args.sha256,'status':'passed',
                      'scope':'Developer ID, notarization, stapled final archive and unchanged qualified executable code',
                      'team_id':TEAM,'qualification_draft_id':release['id'],'qualification_asset_id':assets[0]['id']}))

if __name__ == '__main__':main()
