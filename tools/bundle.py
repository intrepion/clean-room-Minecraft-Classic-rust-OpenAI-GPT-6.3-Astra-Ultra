"""Build and package the default desktop client on the current host."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
import zipfile


def inventory(lines):
    packages, edges = set(), set()
    parents = []
    for line in lines:
        match = re.fullmatch(r'(\d+)([A-Za-z_][\w-]*) v([^ ]+)(?: .*)?', line)
        if not match or int(match[1]) > len(parents):
            raise ValueError(f'Unexpected dependency row {line}')
        depth, name, version = match.groups()
        packages.add((name, version))
        parents[int(depth):] = [name + '@' + version]
        if len(parents) > 1:
            edges.add(tuple(parents[-2:]))
    return packages, edges


def checksum(data):
    return hashlib.sha256(data).hexdigest()


def archive(path, executable, files):
    if executable not in files or any('/' in key or '\\' in key or key.startswith('.') for key in files):
        raise ValueError('Expected flat file names and an executable')
    ordered = sorted(files.items())
    sums = ''.join(f'{checksum(data)}  {name}\n' for name, data in ordered)
    with zipfile.ZipFile(path, 'w') as target:
        for name, data in [*ordered, ('SHA256SUMS', sums.encode())]:
            entry = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100755 if name == executable else 0o100644) << 16
            target.writestr(entry, data, zipfile.ZIP_DEFLATED, compresslevel=9)


def output(*args):
    return subprocess.check_output(args, encoding='utf-8').strip()


def missing_mit(repository):
    folder = Path(__file__).with_name('notices')
    original = folder / 'objc2-original.txt'
    if repository == 'https://github.com/madsmtm/objc2':
        return [original.read_bytes(), (folder/'objc2-current.txt').read_bytes()]
    if repository == 'http://github.com/SSheldon/rust-dispatch':
        return [original.read_bytes()]
    return []


def notices(packages, metadata, directory):
    source = {(p['name'],p['version']): p for p in metadata['packages']}
    lock = tomllib.loads((directory/'Cargo.lock').read_text())
    hashes = {(p['name'],p['version']):p.get('checksum') for p in lock['package']}
    records = []
    # Keep one copy of identical license texts, indexed by their digests.
    texts = {}
    for key in sorted(packages):
        pkg = source[key]
        files = []
        if pkg['source']:
            folder = Path(pkg['manifest_path']).parent
            for path in sorted(folder.iterdir()):
                if path.name.lower().startswith(('licen','copying','notice')) and path.is_file():
                    data = path.read_bytes()
                    texts[checksum(data)] = data
                    files.append(checksum(data))
            if not files and pkg['license'] == 'MIT':
                for data in missing_mit(pkg['repository']):
                    texts[checksum(data)] = data
                    files.append(checksum(data))
        records.append(dict(name=pkg['name'], version=pkg['version'], checksum=hashes[key],
                            license=pkg['license'] or ('MIT' if not pkg['source'] else pkg['license_file']),
                            repository=pkg['repository'], notices=files))
    # A few Apache-licensed crates omit the standard license from the crate archive.
    apache = next(d for d,data in texts.items() if b'Apache License' in data and
                  b'END OF TERMS AND CONDITIONS' in data)
    for pkg in records:
        if pkg['checksum'] and not pkg['notices']:
            if 'Apache-2.0' not in (pkg['license'] or ''):
                raise ValueError('Review missing license for ' + pkg['name'])
            pkg['notices'] = [apache]
    return records, b'\n\n'.join(d.encode()+b'\n\n'+data for d,data in sorted(texts.items()))


def build():
    directory = Path('clients/desktop/raw-wgpu')
    manifest = ('--locked','--manifest-path',directory/'Cargo.toml')
    compiler = output('rustc','-vV')
    host = re.search('^host: (.+)$', compiler, re.MULTILINE)[1]
    subprocess.run(['cargo','build','--release',*manifest],check=True)
    metadata = json.loads(output('cargo','metadata',*manifest,'--format-version','1',
                                 '--filter-platform',host))
    packages, edges = inventory(output('cargo','tree',*manifest,'--format','{p}',
                                       '--prefix','depth','-e','normal,build').splitlines())
    records, licenses = notices(packages, metadata, directory)
    executable = 'windkiln-raw-wgpu' + ('.exe' if os.name == 'nt' else '')
    files = {executable: (Path(metadata['target_directory'])/'release'/executable).read_bytes(),
             'LICENSE': Path('LICENSE').read_bytes(), 'README.md': Path('README.md').read_bytes(),
             'ASSETS.md': Path('assets/README.md').read_bytes(), 'NOTICES.txt':licenses}
    bill = dict(commit=output('git','rev-parse','HEAD'), compiler=compiler, profile='release',
                lockfile=checksum((directory/'Cargo.lock').read_bytes()), packages=records,
                edges=sorted(edges), save_format='WKIL v1')
    files['dependencies.json'] = json.dumps(bill,sort_keys=True,indent=2).encode()
    folder = Path('target/distribution')
    folder.mkdir(parents=True,exist_ok=True)
    path = folder / f'windkiln-{host}.zip'
    archive(path, executable, files)
    path.with_suffix('.sha256').write_text(f'{checksum(path.read_bytes())}  {path.name}\n')
    print(path)


if __name__ == '__main__':
    build()
