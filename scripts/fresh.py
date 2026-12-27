"""Reload test data from disk before timing.

A file that was just downloaded or written lies in small pieces in the system's file cache. Read from disk it lies in
large ones, which can make a search twice as fast, and ripgrep gains the most. Reloading gives every run the same start.
"""
import os


def reload(path):
    files = [os.path.join(d, n) for d, _, names in os.walk(path) for n in names] if os.path.isdir(path) else [path]
    for name in files:
        if os.path.islink(name) or not os.path.isfile(name): continue
        fd = os.open(name, os.O_RDONLY)
        try:
            os.fsync(fd)  # only data that is on disk can be dropped
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
            while os.read(fd, 1 << 20): pass
        finally:
            os.close(fd)
