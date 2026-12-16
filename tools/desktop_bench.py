"""Run unmodified Linux clients on an isolated, software-rendered Wayland display."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess as sp
import tempfile
import time

NAMES = ('no-ui', 'raw-wgpu', 'egui', 'iced', 'slint', 'gpui')
BENCH = 'benchmarks/orchestrator/target/release/windkiln-bench'


def submissions(lines, expected):
    launches = []
    surface = None
    attached = False
    for line in lines:
        new = re.search(r'\.get_xdg_surface\(.*?, (wl_surface#\d+)\)', line)
        if new:
            surface = new.group(1)
            attached = False
            launches.append([])
        if not surface:
            continue
        if f'{surface}.attach(' in line:
            attached = f'{surface}.attach(wl_buffer#' in line
        if attached and f'{surface}.commit()' in line:
            attached = False
            match = re.match(r'\[(\d+):(\d+):(\d+)\.(\d{6})\]', line)
            if not match:
                raise ValueError('Require hh:mm:ss.microseconds Wayland timestamps')
            h, m, s, us = map(int, match.groups())
            launches[-1].append(((h*60 + m)*60 + s)*1_000_000 + us)
    result = []
    for trace in launches:
        if len(trace) != expected:
            raise ValueError(f'Expected {expected} frames, received {len(trace)}')
        times = [(b-a)/1000 for a, b in zip(trace, trace[1:])]
        if min(times) <= 0:
            raise ValueError('Clock changed during recording')
        result.append(times)
    return result


def assign(variants, traces):
    count = len(variants)
    rounds = len(variants[0]['samples'])
    if len(traces) != (rounds + 1) * count:
        raise ValueError('Wrong number of Wayland clients')
    for v in variants:
        for r, sample in enumerate(v['samples'], start=1):
            sample['submit_ms'] = traces[count*r + sample['order']]


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def graph(directory):
    tree = sp.check_output(['cargo', 'tree', '--locked', '--manifest-path',
                            directory/'Cargo.toml', '--edges', 'normal,build',
                            '--prefix', 'depth', '--format', '{p}'], text=True)
    edges = set()
    parents = []
    packages = set()
    for line in tree.splitlines():
        depth, name, version = re.match(r'(\d+)(\S+) (v\S+)', line).groups()
        node = f'{name} {version}'
        packages.add(node)
        parents[int(depth):] = [node]
        if len(parents) > 1:
            edges.add(tuple(parents[-2:]))
    return {'packages': len(packages), 'edges': len(edges),
            'lock_sha256': digest(directory/'Cargo.lock'),
            'graph_sha256': hashlib.sha256(json.dumps(sorted(edges)).encode()).hexdigest()}


def measure(args, folder):
    config = folder/'config'
    config.write_text('output * mode 1280x720\nxwayland disable\ndefault_border none\n')
    env = {k:v for k,v in os.environ.items() if k not in
           ('WAYLAND_DISPLAY','SWAYSOCK','DISPLAY','WAYLAND_DEBUG')}
    env.update(XDG_RUNTIME_DIR=str(folder), WGPU_BACKEND='gl', LIBGL_ALWAYS_SOFTWARE='1')
    log = folder/'trace'
    with log.open('w') as f:
        server = sp.Popen(['sway', '-c', config], stdout=f, stderr=f,
                          env=dict(env, WLR_BACKENDS='headless', WLR_HEADLESS_OUTPUTS='1',
                                   WLR_RENDERER='pixman', WLR_LIBINPUT_NO_DEVICES='1',
                                   WAYLAND_DEBUG='server'))
        try:
            for _ in range(200):
                sockets = [p for p in folder.glob('wayland-*') if p.is_socket()]
                if sockets:
                    break
                time.sleep(.025)
            if len(sockets) != 1:
                raise RuntimeError(log.read_text()[:500])
            env['WAYLAND_DISPLAY'] = sockets[0].name
            paths = ['target/release/windkiln-' + name for name in NAMES]
            data = json.loads(sp.check_output([BENCH, 'run', str(args.runs),
                                               str(args.frames), *paths], env=env))
        finally:
            server.terminate()
            server.wait(timeout=10)
    with log.open() as lines:
        assign(data['variants'], submissions(lines, args.frames))
    data['display'] = '1280x720, headless Wayland, pixman, GL software'
    data['sway'] = sp.check_output(['sway','-v'], text=True).strip()
    for name, path, variant in zip(NAMES, paths, data['variants']):
        variant['sha256'] = digest(Path(path))
        variant.update(graph(args.source/'clients/desktop'/name))
        intervals = folder/'intervals'
        intervals.write_text(''.join(f'{t}\n' for s in variant['samples'] for t in s['submit_ms']))
        variant['summary']['submit_ms'] = json.loads(sp.check_output([BENCH, 'frames', intervals]))
    return data


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--runs', type=int, default=12)
    parser.add_argument('--frames', type=int, default=120)
    parser.add_argument('--source', type=Path, default=Path('.'))
    args = parser.parse_args()
    if args.frames < 2 or not os.environ.get('WINDKILN_RIG'):
        parser.error('Set WINDKILN_RIG and use at least two frames')
    with tempfile.TemporaryDirectory() as directory:
        print(json.dumps(measure(args, Path(directory)), separators=(',', ':')))
