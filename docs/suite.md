# ripgrep's own benchmark suite

Median of 7 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 61.6 | 61.1 | 61.9 | 80.0 |
| linux_literal | 62.3 | 60.6 | 62.7 | 82.7 |
| linux_literal (mmap) | 59.1 | 60.4 | 60.8 | 571.6 |
| linux_literal_casei | 66.1 | 66.5 | 64.5 | 93.6 |
| linux_literal_casei (mmap) | 65.1 | 64.2 | 66.1 | 580.5 |
| linux_re_literal_suffix | 65.3 | 60.5 | 64.8 | 85.4 |
| linux_word | 64.2 | 65.5 | 64.0 | 85.6 |
| linux_unicode_greek | 67.3 | 65.9 | 64.8 | 282.4 |
| linux_unicode_greek_casei | 70.6 | 69.7 | 66.3 | 320.9 |
| linux_unicode_word | 79.3 | 75.8 | 73.2 | 113.8 |
| linux_unicode_word (ASCII) | 80.6 | 77.4 | 77.0 | 109.5 |
| linux_no_literal | 359.1 | 340.1 | 120.4 | 344.3 |
| linux_no_literal (ASCII) | 351.5 | 342.8 | 111.4 | 340.3 |
| linux_alternates | 83.4 | 84.1 | 80.2 | 128.2 |
| linux_alternates_casei | 98.4 | 93.8 | 92.9 | 166.3 |
| subtitles_en_literal | 93.1 | 86.3 | 92.0 | 207.7 |
| subtitles_en_literal (no mmap) | 101.3 | 99.2 | 88.0 | 267.0 |
| subtitles_en_literal (lines) | 111.7 | 103.6 | 105.0 | 283.4 |
| subtitles_en_literal_casei | 111.5 | 109.4 | 109.7 | 407.6 |
| subtitles_en_literal_casei (lines) | 124.8 | 116.4 | 118.8 | 475.6 |
| subtitles_en_literal_word (ASCII) | 110.5 | 111.8 | 101.9 | 287.0 |
| subtitles_en_literal_word | 99.2 | 109.1 | 111.1 | 282.5 |
| subtitles_en_alternate (lines) | 136.6 | 133.6 | 133.0 | 464.6 |
| subtitles_en_alternate | 125.0 | 117.0 | 133.0 | 404.7 |
| subtitles_en_alternate_casei | 203.4 | 198.8 | 196.6 | 626.3 |
| subtitles_en_surrounding_words | 116.7 | 107.9 | 114.8 | 290.6 |
| subtitles_en_surrounding_words (ASCII) | 114.8 | 109.7 | 120.3 | 287.5 |
| subtitles_en_no_literal | 580.8 | 562.2 | 288.2 | 2537.8 |
| subtitles_en_no_literal (ASCII) | 555.7 | 536.1 | 298.0 | 2339.2 |
| subtitles_ru_literal | 82.9 | 76.1 | 81.8 | 168.0 |
| subtitles_ru_literal (no mmap) | 84.4 | 81.7 | 87.0 | 236.4 |
| subtitles_ru_literal (lines) | 90.1 | 89.1 | 96.2 | 243.5 |
| subtitles_ru_literal_casei | 265.5 | 190.2 | 189.3 | 366.9 |
| subtitles_ru_literal_casei (lines) | 304.3 | 207.7 | 202.6 | 423.2 |
| subtitles_ru_literal_word (ASCII) | 24933.5 | 22401.1 | 91.0 | 245.3 |
| subtitles_ru_literal_word | 108.4 | 95.0 | 95.8 | 250.7 |
| subtitles_ru_alternate (lines) | 635.4 | 591.0 | 178.3 | 493.8 |
| subtitles_ru_alternate | 592.6 | 547.8 | 174.7 | 409.3 |
| subtitles_ru_alternate_casei | 5882.5 | 4873.2 | 559.8 | 1543.1 |
| subtitles_ru_surrounding_words | 2353.7 | 2399.5 | 114.5 | 258.3 |
| subtitles_ru_no_literal | 1375.1 | 1398.4 | 293.6 | 2641.1 |
| subtitles_ru_no_literal (ASCII) | 1157.8 | 1146.8 | 299.7 | 2414.1 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.72x** | **1.81x** | **2.86x** | **1.00x** |
