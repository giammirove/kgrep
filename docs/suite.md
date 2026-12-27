# ripgrep's own benchmark suite

Median of 5 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 61.9 | 59.9 | 61.3 | 83.6 |
| linux_literal | 60.5 | 63.5 | 61.8 | 88.7 |
| linux_literal (mmap) | 60.1 | 56.8 | 61.3 | 632.0 |
| linux_literal_casei | 67.9 | 67.2 | 66.4 | 101.1 |
| linux_literal_casei (mmap) | 63.5 | 62.5 | 60.3 | 628.5 |
| linux_re_literal_suffix | 71.8 | 64.8 | 67.0 | 88.8 |
| linux_word | 74.7 | 65.0 | 66.0 | 93.6 |
| linux_unicode_greek | 74.9 | 64.6 | 68.0 | 296.5 |
| linux_unicode_greek_casei | 75.5 | 74.0 | 72.1 | 374.0 |
| linux_unicode_word | 84.7 | 82.9 | 78.3 | 125.6 |
| linux_unicode_word (ASCII) | 86.2 | 82.3 | 81.1 | 118.4 |
| linux_no_literal | 359.1 | 365.5 | 371.1 | 385.8 |
| linux_no_literal (ASCII) | 358.5 | 373.6 | 366.2 | 365.0 |
| linux_alternates | 91.6 | 83.6 | 84.5 | 135.5 |
| linux_alternates_casei | 107.7 | 101.2 | 99.9 | 174.5 |
| subtitles_en_literal | 93.3 | 97.2 | 92.1 | 219.4 |
| subtitles_en_literal (no mmap) | 91.3 | 92.2 | 91.3 | 253.9 |
| subtitles_en_literal (lines) | 99.0 | 99.8 | 96.5 | 286.7 |
| subtitles_en_literal_casei | 103.3 | 100.2 | 102.3 | 405.4 |
| subtitles_en_literal_casei (lines) | 110.5 | 111.6 | 119.8 | 499.6 |
| subtitles_en_literal_word (ASCII) | 102.7 | 101.4 | 101.1 | 303.3 |
| subtitles_en_literal_word | 101.6 | 96.9 | 98.1 | 291.0 |
| subtitles_en_alternate (lines) | 122.9 | 118.5 | 124.3 | 479.9 |
| subtitles_en_alternate | 116.5 | 115.7 | 115.5 | 398.8 |
| subtitles_en_alternate_casei | 169.6 | 167.1 | 164.1 | 649.1 |
| subtitles_en_surrounding_words | 101.9 | 100.4 | 100.1 | 294.3 |
| subtitles_en_surrounding_words (ASCII) | 105.4 | 100.0 | 101.4 | 290.1 |
| subtitles_en_no_literal | 543.9 | 545.4 | 539.8 | 2514.8 |
| subtitles_en_no_literal (ASCII) | 559.7 | 555.1 | 551.8 | 2523.1 |
| subtitles_ru_literal | 77.8 | 76.8 | 78.5 | 177.5 |
| subtitles_ru_literal (no mmap) | 77.5 | 77.3 | 77.5 | 233.1 |
| subtitles_ru_literal (lines) | 87.9 | 90.0 | 89.1 | 253.8 |
| subtitles_ru_literal_casei | 243.2 | 169.8 | 175.2 | 375.0 |
| subtitles_ru_literal_casei (lines) | 269.5 | 190.7 | 204.7 | 453.7 |
| subtitles_ru_literal_word (ASCII) | 26287.1 | 23037.0 | 92.3 | 253.8 |
| subtitles_ru_literal_word | 86.4 | 91.2 | 95.5 | 255.2 |
| subtitles_ru_alternate (lines) | 623.1 | 593.5 | 157.9 | 518.6 |
| subtitles_ru_alternate | 564.6 | 532.8 | 156.3 | 435.4 |
| subtitles_ru_alternate_casei | 6034.3 | 4946.3 | 542.0 | 1665.9 |
| subtitles_ru_surrounding_words | 2257.5 | 2291.3 | 109.5 | 269.3 |
| subtitles_ru_no_literal | 1338.1 | 1357.2 | 1373.4 | 2660.0 |
| subtitles_ru_no_literal (ASCII) | 1213.3 | 1243.4 | 1209.0 | 2657.6 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.85x** | **1.93x** | **2.64x** | **1.00x** |
