"""Time bgrep (Blood), kgrep (the same code in Rust) and ripgrep on the same searches.

usage: bench.py [RUNS]    writes docs/results.js, which the web page reads
"""
import datetime, gzip, hashlib, json, os, platform, random, statistics, subprocess, sys, time
import fresh, memory

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WORK = ROOT + '/work'
RUNS = int(sys.argv[1]) if len(sys.argv) > 1 else 11
TOOLS = {
    'bgrep': WORK + '/bgrep',
    'kgrep': WORK + '/kgrep-plain',  # only bgrep's own searches, without src/faster.rs
    'ripgrep': WORK + '/ripgrep/rg',
}
LOG, GZ = WORK + '/log.txt', WORK + '/log.gz'
ENV = {k: v for k, v in os.environ.items() if k not in ('RIPGREP_CONFIG_PATH', 'BGREP_CONFIG_PATH')}


def make_log():
    """A 256 MB service log, the same on every machine."""
    r = random.Random(1)
    words = 'request finished started failed connection retried user cache loaded queued worker expired token updated'.split()
    lines = [
        f'2026-01-{r.randint(1, 28):02} {r.randint(0, 23):02}:{r.randint(0, 59):02}:{r.randint(0, 59):02} '
        f'{r.choices(["INFO", "DEBUG", "WARN", "ERROR"], [70, 20, 8, 2])[0]} svc-{r.randint(0, 99):02} '
        f'{" ".join(r.choices(words, k=r.randint(3, 9)))} id={r.getrandbits(48):012x} ms={r.randint(0, 999)}\n'
        for _ in range(200_000)
    ]
    size = 0
    with open(LOG + '.part', 'w') as f:
        while size < 256 << 20:
            block = ''.join(r.choices(lines, k=100_000))
            f.write(block)
            size += len(block)
    with open(LOG + '.part', 'rb') as f, gzip.GzipFile(GZ, 'wb', 6, mtime=0) as z:
        z.write(f.read(64 << 20))
    os.rename(LOG + '.part', LOG)


REGEX = r'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}'  # from Blood's own benchmark
CASES = [  # group, name, arguments, files are printed in any order
    ('256 MB log, all threads', 'count a word', ['-c', 'ERROR', LOG], False),
    ('256 MB log, all threads', 'count a regex', ['-c', REGEX, LOG], False),
    ('256 MB log, all threads', 'count, ignore case', ['-c', '-i', 'error', LOG], False),
    ('256 MB log, all threads', 'count any of 4 words', ['-c', 'ERROR|expired|token|cache', LOG], False),
    ('256 MB log, all threads', 'print matching lines', ['-n', 'ERROR', LOG], False),
    ('256 MB log, one thread', 'count a word', ['-j1', '-c', 'ERROR', LOG], False),
    ('256 MB log, one thread', 'count a regex', ['-j1', '-c', REGEX, LOG], False),
    ('256 MB log, one thread', 'print matching lines', ['-j1', '-n', 'ERROR', LOG], False),
    ('Source tree, 8,000 files', 'all threads', ['-n', 'pub fn', 'tree'], True),
    ('Source tree, 8,000 files', 'one thread', ['-j1', '-n', 'pub fn', 'tree'], True),
    ('Source tree, 8,000 files', 'sorted by path', ['--sort', 'path', '-n', 'pub fn', 'tree'], False),
    ('Other', 'search inside gzip', ['-z', '-c', 'ERROR', GZ], False),
    ('Other', 'startup (empty input)', ['foo', '/dev/null'], False),
]


def run(tool, args, out):
    return subprocess.run([TOOLS[tool], '--no-config'] + args, cwd=WORK, env=ENV, stdin=subprocess.DEVNULL,
                          stdout=out, stderr=subprocess.DEVNULL)


def digest(tool, args, unordered):
    p = run(tool, args, subprocess.PIPE)
    out = b'\n'.join(sorted(p.stdout.split(b'\n'))) if unordered else p.stdout
    return p.returncode, hashlib.sha256(out).hexdigest()


def cpu():
    for line in open('/proc/cpuinfo'):
        if line.startswith('model name'):
            return line.split(':', 1)[1].strip()
    return platform.machine()


def main():
    if not os.path.exists(LOG):
        print('making the test data (once)', flush=True)
        make_log()
    for path in (LOG, GZ, WORK + '/tree'): fresh.reload(path)
    rows, wrong = [], 0
    print(f'\n| Search | bgrep (Blood) | kgrep (Rust) | ripgrep | bgrep speedup | kgrep speedup |\n|---|--:|--:|--:|--:|--:|')
    for group, name, args, unordered in CASES:
        want = digest('bgrep', args, unordered)  # also warms the file cache
        for tool in ('kgrep', 'ripgrep'):
            if digest(tool, args, unordered) != want:
                wrong += tool == 'kgrep'
                print(f'DIFFERENT OUTPUT: {tool} {args}', file=sys.stderr)
        times = {t: [] for t in TOOLS}
        for i in range(RUNS * (10 if args[-1] == '/dev/null' else 1)):
            order = list(TOOLS)
            for tool in order[i % 3:] + order[:i % 3]:
                start = time.perf_counter()
                run(tool, args, subprocess.DEVNULL)
                times[tool].append((time.perf_counter() - start) * 1e3)
        ms = {t: round(statistics.median(v), 2) for t, v in times.items()}
        rows.append({'group': group, 'name': name, **ms})
        print(f"| {group}: {name} | {ms['bgrep']:.1f} | {ms['kgrep']:.1f} | {ms['ripgrep']:.1f} | "
              f"{ms['ripgrep'] / ms['bgrep']:.2f}x | {ms['ripgrep'] / ms['kgrep']:.2f}x |", flush=True)
    print('\nPeak memory in MB (with mapped files)\n\n| Search | bgrep (Blood) | kgrep (Rust) | ripgrep |\n|---|--:|--:|--:|')
    for row, (group, name, args, _) in zip(rows, CASES):  # after all timed runs, as this keeps the processor hot
        mb = row['memory'] = {t: memory.peak([TOOLS[t], '--no-config'] + args, cwd=WORK, env=ENV, stdin=subprocess.DEVNULL, stderr=subprocess.DEVNULL) for t in TOOLS}
        print(f'| {group}: {name} | ' + ' | '.join('{:.1f} ({:.1f})'.format(*mb[t]) for t in TOOLS) + ' |', flush=True)
    mean = lambda t: statistics.geometric_mean(r['ripgrep'] / r[t] for r in rows)
    print(f"\nTimes in ms. Average speed (geometric mean), ripgrep = 1: bgrep {mean('bgrep'):.2f}x, kgrep {mean('kgrep'):.2f}x (higher is faster)")
    print('kgrep printed the same as bgrep in every search' if not wrong else f'{wrong} searches differ from bgrep')
    data = {'cpu': cpu(), 'threads': os.cpu_count(), 'date': str(datetime.date.today()), 'runs': RUNS, 'rows': rows}
    with open(ROOT + '/docs/results.js', 'w') as f:
        f.write('const RESULTS = ' + json.dumps(data, indent=1) + ';\n')
    sys.exit(wrong > 0)


main()
