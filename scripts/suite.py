"""Run ripgrep's own benchmark suite, unmodified, on every program here.

The 25 searches come from benchsuite/benchsuite in ripgrep's source: only the commands that start `rg`
are used, and `rg` is replaced by each program in turn. The order is random in every round.

usage: suite.py [RUNS] [NAME PATTERN]    EXTRA="name=/path/to/program ..." adds programs
"""
import hashlib, importlib.machinery, importlib.util, json, os, random, re, statistics, subprocess, sys, time
import fresh, memory

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WORK = ROOT + '/work'
DATA = WORK + '/suite'
RUNS = int(sys.argv[1]) if len(sys.argv) > 1 else 5
ONLY = sys.argv[2] if len(sys.argv) > 2 else ''
# `plain` is kgrep without src/faster.rs: the same searches as bgrep.
TOOLS = {'bgrep': WORK + '/bgrep', 'plain': WORK + '/kgrep-plain', 'kgrep': ROOT + '/target/release/kgrep', 'ripgrep': WORK + '/ripgrep/rg'}
TOOLS.update(pair.split('=', 1) for pair in os.environ.get('EXTRA', '').split())
CORPORA = {'linux': 'Linux source code', 'subtitles_en': 'English subtitles, 1.6 GB', 'subtitles_ru': 'Russian subtitles, 1.7 GB'}


def shell(command):
    print('+', command, flush=True)
    subprocess.run(['bash', '-o', 'pipefail', '-c', command], check=True, cwd=DATA)


def download(suite, names):
    needs = lambda corpus: any(n.startswith('bench_' + corpus) for n in names)
    os.makedirs(DATA + '/subtitles', exist_ok=True)
    if needs('linux') and not os.path.exists(DATA + '/linux.ok'):
        shell(f'rm -rf linux && git clone -q --depth 1 {suite.LINUX_CLONE} linux && touch linux.ok')
    if needs('subtitles_ru') and not os.path.exists(DATA + '/subtitles/ru.txt'):
        shell(f'curl -fsSL --retry 3 {suite.SUBTITLES_RU_URL} | gunzip > ru.part && mv ru.part subtitles/ru.txt')
    if needs('subtitles_en') and not os.path.exists(DATA + '/subtitles/en.sample.txt'):
        # The suite searches the first 55 million lines, so the rest is never written to disk.
        shell(f'(curl -fsSL --retry 3 {suite.SUBTITLES_EN_URL} || true) | (gunzip 2>/dev/null || true) | head -n 55000000 > en.part'
              ' && test $(wc -l < en.part) = 55000000 && mv en.part subtitles/en.sample.txt')


def main():
    loader = importlib.machinery.SourceFileLoader('benchsuite', WORK + '/ripgrep-src/benchsuite/benchsuite')
    suite = importlib.util.module_from_spec(importlib.util.spec_from_loader('benchsuite', loader))
    sys.dont_write_bytecode = True
    loader.exec_module(suite)
    names = [n for n in vars(suite) if n.startswith('bench_') and re.search(ONLY, n)]
    download(suite, names)
    if '--download' in sys.argv: return
    suite.has_linux = lambda _: True  # the kernel's source, without building it first
    rows, lines, page, used, later = [], [], [], [], []
    for corpus, path in {'linux': 'linux', 'subtitles_en': 'subtitles/en.sample.txt', 'subtitles_ru': 'subtitles/ru.txt'}.items():
        if any(n.startswith('bench_' + corpus) for n in names): fresh.reload(DATA + '/' + path)

    def say(line):
        print(line, flush=True)
        lines.append(line)

    say('| Benchmark | ' + ' | '.join(TOOLS) + ' |\n|---' + '|--:' * len(TOOLS) + '|')
    for name in names:
        for command in getattr(suite, name)(DATA).commands:
            if command.cmd[0] != 'rg': continue
            label = name[6:] + command.name[2:]
            kwargs = {**command.kwargs, 'stdin': subprocess.DEVNULL, 'stderr': subprocess.DEVNULL}
            kwargs['env'] = {**os.environ, **(kwargs.get('env') or {})}
            kwargs['env'].pop('RIPGREP_CONFIG_PATH', None)
            results = {}
            for tool, path in TOOLS.items():  # also warms the file cache
                p = subprocess.run([path] + command.cmd[1:], stdout=subprocess.PIPE, **kwargs)
                results[tool] = hashlib.sha256(b'\n'.join(sorted(p.stdout.split(b'\n')))).hexdigest(), p.stdout.count(b'\n')
            different = [t for t in TOOLS if results[t] != results['ripgrep']]
            times = {t: [] for t in TOOLS}
            for i in range(RUNS):
                for tool in random.sample(list(TOOLS), len(TOOLS)):
                    start = time.perf_counter()
                    subprocess.run([TOOLS[tool]] + command.cmd[1:], stdout=subprocess.DEVNULL, **kwargs)
                    times[tool].append((time.perf_counter() - start) * 1e3)
            ms = {t: statistics.median(v) for t, v in times.items()}
            rows.append(ms)
            corpus = next(c for c in CORPORA if label.startswith(c))
            page.append({'group': CORPORA[corpus], 'name': label[len(corpus) + 1:].replace('_', ' '), **{t: round(v, 1) for t, v in ms.items()}})
            later.append((label, command.cmd[1:], kwargs))
            note = f' (lines: {", ".join(f"{t} {results[t][1]}" for t in ["ripgrep"] + different)})' if different else ''
            say(f'| {label}{note} | ' + ' | '.join(f'{ms[t]:.1f}' for t in TOOLS) + ' |')
    means = {t: statistics.geometric_mean(r['ripgrep'] / r[t] for r in rows) for t in TOOLS}
    say(f'| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | ' + ' | '.join(f'**{means[t]:.2f}x**' for t in TOOLS) + ' |')
    for row, (label, args, kwargs) in zip(page, later):  # after all timed runs, as this keeps the processor hot
        mb = row['memory'] = {t: memory.peak([TOOLS[t]] + args, **kwargs) for t in TOOLS}
        used.append(f'| {label} | ' + ' | '.join('{:.1f} ({:.1f})'.format(*mb[t]) for t in TOOLS) + ' |')
    print('\nPeak memory in MB (with mapped files)\n\n' + '\n'.join(used))
    if not ONLY:
        with open(ROOT + '/docs/suite.md', 'w') as f:
            f.write(f"# ripgrep's own benchmark suite\n\nMedian of {RUNS} runs in ms. Made by `make suite`. `plain` is kgrep as translated,\n"
                    "without the searches it adds to bgrep's, to compare the languages with the same code.\n"
                    'The Linux kernel is searched as source, without building it first as the suite asks.\n'
                    'All data is read from disk again before the first search, see `scripts/fresh.py`.\n\n' + '\n'.join(lines) + '\n\n'
                    '## Peak memory\n\nMemory that a program allocates itself, in MB, and in brackets its resident memory (RSS), which also counts its code and\n'
                    'the files it maps into memory. The system can take those back at any time. Median peak of 3 more runs.\n\n'
                    '| Benchmark | ' + ' | '.join(TOOLS) + ' |\n|---' + '|--:' * len(TOOLS) + '|\n' + '\n'.join(used) + '\n')
        with open(ROOT + '/docs/suite.js', 'w') as f:
            f.write('const SUITE = ' + json.dumps({'runs': RUNS, 'rows': page}, indent=1) + ';\n')


main()
