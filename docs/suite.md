# ripgrep's own benchmark suite

Median of 7 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.
All data is read from disk again before the first search, see `scripts/fresh.py`.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 64.5 | 61.6 | 47.8 | 81.0 |
| linux_literal | 64.1 | 59.5 | 48.7 | 84.3 |
| linux_literal (mmap) | 59.2 | 55.4 | 48.4 | 591.8 |
| linux_literal_casei | 66.2 | 63.0 | 54.1 | 98.9 |
| linux_literal_casei (mmap) | 62.6 | 64.9 | 52.9 | 601.0 |
| linux_re_literal_suffix | 65.2 | 62.9 | 49.4 | 86.1 |
| linux_word | 62.5 | 61.9 | 48.3 | 86.4 |
| linux_unicode_greek | 71.8 | 65.6 | 54.6 | 292.9 |
| linux_unicode_greek_casei | 68.3 | 68.1 | 54.4 | 286.9 |
| linux_unicode_word | 66.6 | 61.9 | 50.1 | 90.3 |
| linux_unicode_word (ASCII) | 76.0 | 75.9 | 61.0 | 115.6 |
| linux_no_literal | 358.2 | 353.4 | 112.2 | 346.4 |
| linux_no_literal (ASCII) | 349.0 | 331.1 | 111.5 | 332.7 |
| linux_alternates | 85.6 | 78.6 | 68.6 | 129.8 |
| linux_alternates_casei | 96.9 | 96.4 | 86.1 | 164.1 |
| subtitles_en_literal | 71.9 | 71.8 | 38.9 | 100.9 |
| subtitles_en_literal (no mmap) | 69.2 | 68.1 | 39.7 | 196.7 |
| subtitles_en_literal (lines) | 80.5 | 77.7 | 54.1 | 167.6 |
| subtitles_en_literal_casei | 84.5 | 83.6 | 44.3 | 358.7 |
| subtitles_en_literal_casei (lines) | 91.8 | 90.7 | 58.3 | 400.5 |
| subtitles_en_literal_word (ASCII) | 88.9 | 81.7 | 53.2 | 168.2 |
| subtitles_en_literal_word | 83.8 | 81.8 | 57.8 | 168.3 |
| subtitles_en_alternate (lines) | 100.6 | 102.5 | 61.8 | 398.1 |
| subtitles_en_alternate | 90.7 | 88.7 | 48.2 | 413.2 |
| subtitles_en_alternate_casei | 146.4 | 147.0 | 76.9 | 544.6 |
| subtitles_en_surrounding_words | 84.8 | 78.4 | 55.0 | 173.5 |
| subtitles_en_surrounding_words (ASCII) | 84.3 | 84.0 | 56.1 | 169.3 |
| subtitles_en_no_literal | 519.4 | 490.1 | 128.4 | 2330.2 |
| subtitles_en_no_literal (ASCII) | 494.1 | 476.9 | 124.2 | 2278.8 |
| subtitles_ru_literal | 69.2 | 70.7 | 41.4 | 107.8 |
| subtitles_ru_literal (no mmap) | 70.3 | 69.2 | 38.6 | 214.1 |
| subtitles_ru_literal (lines) | 82.9 | 79.3 | 56.6 | 174.2 |
| subtitles_ru_literal_casei | 234.5 | 150.2 | 75.7 | 326.3 |
| subtitles_ru_literal_casei (lines) | 261.0 | 181.6 | 90.2 | 398.9 |
| subtitles_ru_literal_word (ASCII) | 24308.1 | 21430.0 | 55.9 | 179.2 |
| subtitles_ru_literal_word | 104.2 | 86.4 | 57.2 | 185.6 |
| subtitles_ru_alternate (lines) | 618.4 | 563.1 | 80.4 | 436.3 |
| subtitles_ru_alternate | 567.7 | 519.5 | 72.8 | 398.9 |
| subtitles_ru_alternate_casei | 5726.0 | 4739.7 | 238.6 | 1508.1 |
| subtitles_ru_surrounding_words | 2276.8 | 2252.2 | 59.1 | 200.7 |
| subtitles_ru_no_literal | 1312.5 | 1339.0 | 136.2 | 2578.9 |
| subtitles_ru_no_literal (ASCII) | 1136.7 | 1104.9 | 129.7 | 2418.7 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.66x** | **1.76x** | **4.29x** | **1.00x** |
