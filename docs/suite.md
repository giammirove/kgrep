# ripgrep's own benchmark suite

Median of 5 runs in ms. Made by `make suite`.
The Linux kernel is searched as source, without building it first as the suite asks.

| Benchmark | bgrep | kgrep | ripgrep |
|---|--:|--:|--:|
| linux_literal_default | 69.4 | 63.2 | 80.3 |
| linux_literal | 61.3 | 61.5 | 83.8 |
| linux_literal (mmap) | 60.3 | 60.8 | 589.2 |
| linux_literal_casei | 67.5 | 61.8 | 94.5 |
| linux_literal_casei (mmap) | 64.1 | 62.3 | 576.1 |
| linux_re_literal_suffix | 65.8 | 62.6 | 83.7 |
| linux_word | 63.3 | 63.2 | 83.3 |
| linux_unicode_greek | 70.9 | 66.0 | 289.1 |
| linux_unicode_greek_casei | 70.0 | 70.6 | 290.0 |
| linux_unicode_word | 66.8 | 65.0 | 88.4 |
| linux_unicode_word (ASCII) | 75.7 | 62.9 | 96.0 |
| linux_no_literal | 349.4 | 345.5 | 340.4 |
| linux_no_literal (ASCII) | 332.8 | 323.9 | 336.3 |
| linux_alternates | 87.6 | 83.7 | 133.6 |
| linux_alternates_casei | 100.1 | 99.2 | 165.3 |
| subtitles_en_literal | 90.9 | 87.7 | 210.8 |
| subtitles_en_literal (no mmap) | 88.5 | 87.8 | 266.5 |
| subtitles_en_literal (lines) | 99.5 | 97.3 | 286.9 |
| subtitles_en_literal_casei | 100.3 | 100.0 | 405.3 |
| subtitles_en_literal_casei (lines) | 109.8 | 123.5 | 477.2 |
| subtitles_en_literal_word (ASCII) | 101.1 | 101.2 | 279.7 |
| subtitles_en_literal_word | 95.7 | 96.1 | 282.8 |
| subtitles_en_alternate (lines) | 117.5 | 124.9 | 459.1 |
| subtitles_en_alternate | 110.9 | 107.2 | 402.8 |
| subtitles_en_alternate_casei | 170.9 | 161.6 | 610.9 |
| subtitles_en_surrounding_words | 99.7 | 97.6 | 285.8 |
| subtitles_en_surrounding_words (ASCII) | 102.1 | 96.1 | 279.8 |
| subtitles_en_no_literal | 546.0 | 516.8 | 2462.3 |
| subtitles_en_no_literal (ASCII) | 522.7 | 506.9 | 2424.5 |
| subtitles_ru_literal | 81.8 | 76.7 | 165.4 |
| subtitles_ru_literal (no mmap) | 76.8 | 76.7 | 224.6 |
| subtitles_ru_literal (lines) | 87.8 | 84.7 | 235.5 |
| subtitles_ru_literal_casei | 238.4 | 174.3 | 382.7 |
| subtitles_ru_literal_casei (lines) | 257.3 | 190.0 | 424.3 |
| subtitles_ru_literal_word (ASCII) | 24696.9 | 21777.4 | 244.8 |
| subtitles_ru_literal_word | 95.4 | 99.8 | 248.9 |
| subtitles_ru_alternate (lines) | 622.9 | 590.9 | 473.5 |
| subtitles_ru_alternate | 564.8 | 542.2 | 416.6 |
| subtitles_ru_alternate_casei | 5667.5 | 4842.0 | 1582.3 |
| subtitles_ru_surrounding_words | 2308.5 | 2277.0 | 260.8 |
| subtitles_ru_no_literal | 1373.1 | 1369.6 | 2588.9 |
| subtitles_ru_no_literal (ASCII) | 1093.1 | 1135.3 | 2506.3 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.79x** | **1.87x** | **1.00x** |
