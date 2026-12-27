"""Time searches in eight languages that are not in ripgrep's suite, each program on one thread.

usage: languages.py [RUNS]    writes docs/languages.md; downloads up to 60 MB of subtitles for each language
"""
import os, random, statistics, subprocess, sys, time
import fresh

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WORK = ROOT + '/work'
RUNS = int(sys.argv[1]) if len(sys.argv) > 1 else 9
TOOLS = {'bgrep': WORK + '/bgrep', 'plain': WORK + '/kgrep-plain', 'kgrep': ROOT + '/target/release/kgrep', 'ripgrep': WORK + '/ripgrep/rg'}
URL = 'https://object.pouta.csc.fi/OPUS-OpenSubtitles/v2016/mono/%s.txt.gz'
NAMES = {'el': 'Greek', 'zh_cn': 'Chinese', 'de': 'German', 'ja': 'Japanese', 'ar': 'Arabic', 'ko': 'Korean', 'ru': 'Russian', 'en': 'English'}
SEARCHES = {
    'el':['Σέρλοκ|Γουάτσον|Λονδίνο|αστυνομία',r'\w+\s+Λονδίνο\s+\w+','[αειουω]{4}',r'\w{12,}',r'(καλά|ωραία)\s+\w+'],
    'zh_cn':['福尔摩斯|华生|伦敦|警察局',r'\w+\s*福尔摩斯\s*\w+','[一二三四五六七八九十]{3}',r'\w{20,}',r'(你|我)们\w+(吗|吧)'],
    'de':['für|über|möglich|müssen',r'\w+\s+München\s+\w+','[äöüß]{2}',r'\w{25,}',r'\b(ver|be|ent)\w{12,}(ung|heit|keit)\b'],
    'ja':['ホームズ|ワトソン|ロンドン|警察',r'\w+ロンドン\w+','[ァ-ヶ]{8,}',r'\w{30,}',r'(私|僕|俺)[はがも]\w+(か|よ|ね)'],
    'ar':['شرلوك|واتسون|لندن|الشرطة',r'\w+\s+لندن\s+\w+','[اوي]{4}',r'\w{12,}',r'(هذا|هذه)\s+\w+\s+\w+ة'],
    'ko':['셜록|왓슨|런던|경찰서',r'\w+\s+런던\w*\s+\w+','[가-깋]{3}',r'\w{10,}',r'(나|너)는\s+\w+(요|다)'],
    'ru':[r'(очень|самый)\s+\w+(ый|ий)\b','[аеиоу]{3}',r'\d+(\.\d+)?\s*(руб|долл)'],
    'en':[r'(\w+|\d+)-\d{3}',r'\d{1,2}(st|nd|rd|th)\s+[A-Z]\w+',r'(Mr|Mrs|Dr)\.?\s+[A-Z]\w+\s+[A-Z]\w+',r'\d+(\.\d+)?\s*(km|kg|cm)\b',r'(0x)?[0-9a-f]{8,}',r'\b(un|re)\w{10,}(ing|ed)\b'],
}


def run(tool, args, out):
    return subprocess.run([TOOLS[tool], '--no-config', '-j1'] + args, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.DEVNULL)


def main():
    os.makedirs(WORK + '/languages', exist_ok=True)
    lines, rows, wrong = [], [], 0

    def say(line):
        print(line, flush=True)
        lines.append(line)

    say('| Language | Search | ' + ' | '.join(TOOLS) + ' |\n|---|---|' + '--:|' * len(TOOLS))
    for lang, patterns in SEARCHES.items():
        data = f'{WORK}/languages/{lang}.txt'
        if not os.path.exists(data):
            # `head` stops early, so curl's complaint about that is expected.
            subprocess.run(['bash', '-c', f'(curl -fsSL --retry 3 {URL % lang} 2>/dev/null || true) | (gunzip 2>/dev/null || true) | head -c 60000000 > {data}.part'
                            f' && test -s {data}.part && mv {data}.part {data}'], check=True)
        fresh.reload(data)
        searches = [('-c', p) for p in patterns] + ([('-ci', patterns[0])] if lang not in ('ru', 'en') else [])
        for flag, pattern in searches:
            args = [flag, '-e', pattern, data]
            counts = {t: run(t, args, subprocess.PIPE).stdout for t in TOOLS}
            wrong += len(set(counts.values())) > 1
            times = {t: [] for t in TOOLS}
            for _ in range(RUNS):
                for tool in random.sample(list(TOOLS), len(TOOLS)):
                    start = time.perf_counter()
                    run(tool, args, subprocess.DEVNULL)
                    times[tool].append((time.perf_counter() - start) * 1e3)
            ms = {t: statistics.median(v) for t, v in times.items()}
            rows.append(ms)
            shown = pattern.replace('|', '\\|') + (' (ignore case)' if flag == '-ci' else '')
            say(f'| {NAMES[lang]} | <code>{shown}</code> | ' + ' | '.join(f'{ms[t]:.1f}' for t in TOOLS) + ' |')
    wins = sum(r['kgrep'] < r['ripgrep'] for r in rows)
    say(f'\nkgrep is faster than ripgrep in {wins} of {len(rows)} searches. ' + (f'{wrong} searches gave different results.' if wrong else 'All programs found the same number of lines.'))
    with open(ROOT + '/docs/languages.md', 'w') as f:
        f.write(f"# Searches in eight languages\n\nMedian of {RUNS} runs in ms, on one thread, on up to 60 MB of film subtitles for each language. Made by `make languages`.\n"
                "These searches were picked to find what to improve in kgrep, so they are not a sample of everyday use.\n"
                "`plain` is kgrep as translated, without the searches it adds to bgrep's.\n\n" + '\n'.join(lines) + '\n')
    sys.exit(wrong > 0)


main()
