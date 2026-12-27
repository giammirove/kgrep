"""Peak memory of a program: what it allocates itself, and its resident memory (RSS), which also counts files that it maps into memory."""
import os, statistics, subprocess

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LAUNCHER = ROOT + '/work/rss'
RUNS = 3  # apart from the timed runs, so that measuring doesn't slow those down


def build():
    source = ROOT + '/scripts/rss.c'
    if not os.path.exists(LAUNCHER) or os.path.getmtime(LAUNCHER) < os.path.getmtime(source):
        subprocess.run(['clang', '-O2', '-o', LAUNCHER, source], check=True)


def once(command, **kwargs):
    r, w = os.pipe()
    # The launcher expects the pipe as descriptor 3.
    p = subprocess.Popen(['sh', '-c', f'exec "$@" 3>&{w} {w}>&-' if w != 3 else 'exec "$@"', 'sh', LAUNCHER] + command,
                         pass_fds=[w], stdout=subprocess.DEVNULL, **kwargs)
    os.close(w)
    with os.fdopen(r) as f: rss, own = map(int, f.read().split() or (0, 0))
    if p.wait() > 2 or not rss: raise RuntimeError(f'failed to run {command}')
    return own / 1024, rss / 1024


def peak(command, **kwargs):
    """The medians in MB: own memory, RSS."""
    build()
    return [round(statistics.median(v), 1) for v in zip(*(once(command, **kwargs) for _ in range(RUNS)))]
