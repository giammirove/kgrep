# ripgrep's own benchmark suite

Median of 7 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.
All data is read from disk again before the first search, see `scripts/fresh.py`.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 62.6 | 62.3 | 48.8 | 83.5 |
| linux_literal | 63.0 | 58.8 | 50.0 | 85.4 |
| linux_literal (mmap) | 60.6 | 58.6 | 49.0 | 608.2 |
| linux_literal_casei | 66.2 | 63.8 | 56.4 | 100.9 |
| linux_literal_casei (mmap) | 67.0 | 64.2 | 55.6 | 613.4 |
| linux_re_literal_suffix | 69.8 | 66.0 | 56.5 | 100.0 |
| linux_word | 70.7 | 64.8 | 54.2 | 106.0 |
| linux_unicode_greek | 74.7 | 72.2 | 57.2 | 309.6 |
| linux_unicode_greek_casei | 75.0 | 70.4 | 64.8 | 369.2 |
| linux_unicode_word | 84.8 | 79.5 | 65.4 | 123.3 |
| linux_unicode_word (ASCII) | 83.0 | 79.5 | 65.0 | 118.6 |
| linux_no_literal | 382.9 | 351.0 | 123.7 | 376.2 |
| linux_no_literal (ASCII) | 371.3 | 362.3 | 115.6 | 354.2 |
| linux_alternates | 91.3 | 83.0 | 73.7 | 138.4 |
| linux_alternates_casei | 103.0 | 96.1 | 92.9 | 174.3 |
| subtitles_en_literal | 74.9 | 74.9 | 51.4 | 110.0 |
| subtitles_en_literal (no mmap) | 97.7 | 92.9 | 53.8 | 228.1 |
| subtitles_en_literal (lines) | 117.7 | 97.8 | 62.2 | 178.4 |
| subtitles_en_literal_casei | 99.8 | 105.5 | 56.4 | 369.2 |
| subtitles_en_literal_casei (lines) | 115.9 | 108.2 | 67.2 | 409.7 |
| subtitles_en_literal_word (ASCII) | 103.0 | 107.8 | 59.6 | 187.4 |
| subtitles_en_literal_word | 88.1 | 106.6 | 59.3 | 182.3 |
| subtitles_en_alternate (lines) | 138.7 | 122.6 | 74.6 | 418.7 |
| subtitles_en_alternate | 126.4 | 117.4 | 65.2 | 423.8 |
| subtitles_en_alternate_casei | 202.9 | 183.4 | 102.7 | 608.9 |
| subtitles_en_surrounding_words | 114.3 | 103.0 | 59.5 | 185.8 |
| subtitles_en_surrounding_words (ASCII) | 100.7 | 103.2 | 61.5 | 187.2 |
| subtitles_en_no_literal | 596.0 | 562.1 | 164.5 | 2502.1 |
| subtitles_en_no_literal (ASCII) | 555.1 | 535.2 | 155.3 | 2362.1 |
| subtitles_ru_literal | 78.5 | 77.4 | 53.3 | 113.5 |
| subtitles_ru_literal (no mmap) | 77.6 | 79.8 | 50.6 | 228.6 |
| subtitles_ru_literal (lines) | 103.5 | 96.8 | 63.6 | 185.6 |
| subtitles_ru_literal_casei | 279.2 | 192.0 | 104.5 | 338.1 |
| subtitles_ru_literal_casei (lines) | 302.5 | 214.7 | 118.6 | 397.8 |
| subtitles_ru_literal_word (ASCII) | 26190.2 | 23061.7 | 62.8 | 184.6 |
| subtitles_ru_literal_word | 100.2 | 109.2 | 63.0 | 190.6 |
| subtitles_ru_alternate (lines) | 640.5 | 614.4 | 97.8 | 454.0 |
| subtitles_ru_alternate | 619.5 | 575.7 | 92.2 | 417.7 |
| subtitles_ru_alternate_casei | 6092.4 | 4972.2 | 333.8 | 1648.0 |
| subtitles_ru_surrounding_words | 2387.4 | 2454.5 | 67.8 | 200.5 |
| subtitles_ru_no_literal | 1388.1 | 1402.0 | 169.5 | 2593.2 |
| subtitles_ru_no_literal (ASCII) | 1197.0 | 1159.5 | 157.2 | 2444.4 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.57x** | **1.66x** | **3.92x** | **1.00x** |
