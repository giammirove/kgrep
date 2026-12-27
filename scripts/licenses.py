"""Copy the licence files of every crate in the program to a folder: licenses.py FOLDER"""
import glob, json, os, shutil, subprocess, sys

meta = json.loads(subprocess.check_output(['cargo', 'metadata', '--locked', '--format-version', '1', '--filter-platform', 'x86_64-unknown-linux-gnu']))
for package in meta['packages']:
    if package['source'] is None: continue
    root = os.path.dirname(package['manifest_path'])
    files = [f for pattern in ('LICEN[SC]E*', 'COPYRIGHT*', 'NOTICE*') for f in glob.glob(f'{root}/{pattern}') if os.path.isfile(f)]
    if not files: sys.exit(f"{package['name']} has no licence file")
    folder = f"{sys.argv[1]}/{package['name']}-{package['version']}"
    os.makedirs(folder, exist_ok=True)
    for f in files: shutil.copy(f, folder)
