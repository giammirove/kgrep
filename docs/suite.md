# ripgrep's own benchmark suite

Median of 7 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 62.0 | 61.2 | 63.9 | 79.6 |
| linux_literal | 62.2 | 61.0 | 63.2 | 85.2 |
| linux_literal (mmap) | 58.8 | 60.5 | 60.7 | 582.2 |
| linux_literal_casei | 70.8 | 66.2 | 66.8 | 98.6 |
| linux_literal_casei (mmap) | 66.5 | 62.9 | 64.7 | 585.7 |
| linux_re_literal_suffix | 67.3 | 72.8 | 69.0 | 104.2 |
| linux_word | 81.4 | 72.1 | 70.3 | 105.2 |
| linux_unicode_greek | 81.7 | 82.9 | 75.8 | 305.1 |
| linux_unicode_greek_casei | 81.1 | 81.1 | 75.5 | 327.4 |
| linux_unicode_word | 84.4 | 83.7 | 81.0 | 120.7 |
| linux_unicode_word (ASCII) | 83.4 | 80.0 | 79.9 | 116.1 |
| linux_no_literal | 362.5 | 359.7 | 115.5 | 353.7 |
| linux_no_literal (ASCII) | 357.7 | 354.2 | 108.7 | 362.7 |
| linux_alternates | 89.8 | 84.3 | 83.4 | 134.2 |
| linux_alternates_casei | 101.8 | 98.4 | 97.4 | 171.1 |
| subtitles_en_literal | 115.0 | 97.3 | 125.0 | 221.6 |
| subtitles_en_literal (no mmap) | 129.4 | 103.0 | 116.8 | 278.6 |
| subtitles_en_literal (lines) | 124.7 | 121.1 | 130.8 | 298.7 |
| subtitles_en_literal_casei | 143.1 | 118.4 | 130.6 | 414.7 |
| subtitles_en_literal_casei (lines) | 146.0 | 128.9 | 121.8 | 498.9 |
| subtitles_en_literal_word (ASCII) | 113.0 | 112.0 | 135.2 | 327.8 |
| subtitles_en_literal_word | 129.2 | 122.4 | 127.1 | 315.9 |
| subtitles_en_alternate (lines) | 152.0 | 160.7 | 146.1 | 489.4 |
| subtitles_en_alternate | 128.1 | 133.0 | 139.5 | 433.0 |
| subtitles_en_alternate_casei | 208.3 | 201.0 | 218.4 | 663.9 |
| subtitles_en_surrounding_words | 118.3 | 121.9 | 111.8 | 297.2 |
| subtitles_en_surrounding_words (ASCII) | 125.0 | 114.0 | 130.3 | 299.3 |
| subtitles_en_no_literal | 600.3 | 570.1 | 283.9 | 2505.0 |
| subtitles_en_no_literal (ASCII) | 587.7 | 570.5 | 270.1 | 2381.4 |
| subtitles_ru_literal | 80.1 | 83.7 | 88.5 | 172.3 |
| subtitles_ru_literal (no mmap) | 78.9 | 82.9 | 85.9 | 239.7 |
| subtitles_ru_literal (lines) | 100.2 | 92.6 | 99.1 | 246.2 |
| subtitles_ru_literal_casei | 275.9 | 195.1 | 197.8 | 365.7 |
| subtitles_ru_literal_casei (lines) | 303.0 | 218.6 | 220.4 | 443.0 |
| subtitles_ru_literal_word (ASCII) | 25185.1 | 22051.3 | 93.7 | 240.3 |
| subtitles_ru_literal_word | 100.4 | 110.6 | 101.9 | 251.2 |
| subtitles_ru_alternate (lines) | 645.3 | 581.3 | 195.2 | 495.0 |
| subtitles_ru_alternate | 611.4 | 534.6 | 179.0 | 432.5 |
| subtitles_ru_alternate_casei | 5810.5 | 4829.8 | 565.6 | 1658.2 |
| subtitles_ru_surrounding_words | 2347.2 | 2332.8 | 106.4 | 258.2 |
| subtitles_ru_no_literal | 1355.3 | 1361.4 | 280.6 | 2662.9 |
| subtitles_ru_no_literal (ASCII) | 1161.7 | 1149.6 | 275.0 | 2573.6 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.70x** | **1.79x** | **2.81x** | **1.00x** |
