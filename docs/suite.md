# ripgrep's own benchmark suite

Median of 5 runs in ms. Made by `make suite`.
The Linux kernel is searched as source, without building it first as the suite asks.

| Benchmark | bgrep | kgrep | ripgrep |
|---|--:|--:|--:|
| linux_literal_default | 61.7 | 59.5 | 79.5 |
| linux_literal | 61.8 | 60.7 | 82.5 |
| linux_literal (mmap) | 58.3 | 59.0 | 563.3 |
| linux_literal_casei | 66.8 | 63.5 | 90.8 |
| linux_literal_casei (mmap) | 60.9 | 57.8 | 569.2 |
| linux_re_literal_suffix | 59.3 | 60.3 | 81.6 |
| linux_word | 62.7 | 57.3 | 82.2 |
| linux_unicode_greek | 71.4 | 68.4 | 279.6 |
| linux_unicode_greek_casei | 65.2 | 65.1 | 279.9 |
| linux_unicode_word | 64.2 | 64.8 | 84.3 |
| linux_unicode_word (ASCII) | 64.7 | 62.8 | 80.6 |
| linux_no_literal | 257.8 | 248.9 | 283.0 |
| linux_no_literal (ASCII) | 253.3 | 250.5 | 277.3 |
| linux_alternates | 68.3 | 69.6 | 94.5 |
| linux_alternates_casei | 81.2 | 75.1 | 117.4 |
| subtitles_en_literal | 89.5 | 81.1 | 199.2 |
| subtitles_en_literal (no mmap) | 83.3 | 84.3 | 244.9 |
| subtitles_en_literal (lines) | 90.4 | 91.7 | 270.8 |
| subtitles_en_literal_casei | 94.6 | 93.4 | 391.7 |
| subtitles_en_literal_casei (lines) | 98.8 | 98.8 | 458.8 |
| subtitles_en_literal_word (ASCII) | 94.8 | 92.7 | 268.0 |
| subtitles_en_literal_word | 93.2 | 88.3 | 267.9 |
| subtitles_en_alternate (lines) | 113.0 | 108.3 | 451.3 |
| subtitles_en_alternate | 99.9 | 99.1 | 388.4 |
| subtitles_en_alternate_casei | 147.0 | 144.0 | 595.7 |
| subtitles_en_surrounding_words | 91.6 | 92.0 | 271.9 |
| subtitles_en_surrounding_words (ASCII) | 96.5 | 94.7 | 273.5 |
| subtitles_en_no_literal | 475.7 | 483.6 | 2360.3 |
| subtitles_en_no_literal (ASCII) | 479.2 | 468.3 | 2351.6 |
| subtitles_ru_literal | 79.0 | 72.1 | 163.1 |
| subtitles_ru_literal (no mmap) | 71.8 | 73.8 | 213.2 |
| subtitles_ru_literal (lines) | 82.3 | 80.0 | 231.3 |
| subtitles_ru_literal_casei | 212.0 | 145.9 | 340.9 |
| subtitles_ru_literal_casei (lines) | 240.1 | 163.0 | 409.4 |
| subtitles_ru_literal_word (ASCII) | 23631.1 | 30212.7 | 239.6 |
| subtitles_ru_literal_word | 94.3 | 88.5 | 241.3 |
| subtitles_ru_alternate (lines) | 575.0 | 557.5 | 484.9 |
| subtitles_ru_alternate | 545.6 | 518.9 | 419.0 |
| subtitles_ru_alternate_casei | 5521.2 | 4673.4 | 1624.9 |
| subtitles_ru_surrounding_words | 2218.4 | 2256.8 | 255.3 |
| subtitles_ru_no_literal | 1269.8 | 1305.6 | 2670.6 |
| subtitles_ru_no_literal (ASCII) | 1079.0 | 1126.5 | 2411.8 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.84x** | **1.90x** | **1.00x** |
