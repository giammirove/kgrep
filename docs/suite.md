# ripgrep's own benchmark suite

Median of 11 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.
All data is read from disk again before the first search, see `scripts/fresh.py`.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 59.5 | 59.7 | 44.2 | 80.0 |
| linux_literal | 59.3 | 59.2 | 44.5 | 83.7 |
| linux_literal (mmap) | 59.5 | 55.4 | 44.9 | 583.0 |
| linux_literal_casei | 67.3 | 61.2 | 49.9 | 95.1 |
| linux_literal_casei (mmap) | 67.7 | 64.6 | 53.3 | 629.0 |
| linux_re_literal_suffix | 83.0 | 79.1 | 60.2 | 120.9 |
| linux_word | 81.0 | 77.1 | 58.9 | 117.9 |
| linux_unicode_greek | 68.2 | 64.7 | 54.2 | 340.7 |
| linux_unicode_greek_casei | 69.3 | 64.4 | 55.9 | 336.9 |
| linux_unicode_word | 77.8 | 74.4 | 55.5 | 114.6 |
| linux_unicode_word (ASCII) | 82.1 | 75.9 | 60.8 | 118.6 |
| linux_no_literal | 366.6 | 355.3 | 115.9 | 369.9 |
| linux_no_literal (ASCII) | 369.0 | 381.1 | 110.5 | 379.2 |
| linux_alternates | 88.4 | 86.5 | 67.1 | 137.1 |
| linux_alternates_casei | 104.4 | 95.3 | 82.8 | 169.4 |
| subtitles_en_literal | 73.9 | 73.4 | 39.7 | 106.3 |
| subtitles_en_literal (no mmap) | 72.2 | 70.0 | 39.6 | 197.1 |
| subtitles_en_literal (lines) | 79.1 | 79.2 | 54.2 | 168.8 |
| subtitles_en_literal_casei | 83.7 | 81.5 | 44.6 | 378.6 |
| subtitles_en_literal_casei (lines) | 94.7 | 91.6 | 59.2 | 395.7 |
| subtitles_en_literal_word (ASCII) | 84.3 | 80.5 | 54.3 | 172.7 |
| subtitles_en_literal_word | 83.2 | 81.5 | 57.6 | 176.9 |
| subtitles_en_alternate (lines) | 102.4 | 103.2 | 60.7 | 406.2 |
| subtitles_en_alternate | 97.7 | 97.5 | 48.5 | 444.4 |
| subtitles_en_alternate_casei | 155.1 | 162.3 | 83.1 | 566.5 |
| subtitles_en_surrounding_words | 87.0 | 86.6 | 57.4 | 186.9 |
| subtitles_en_surrounding_words (ASCII) | 88.2 | 84.4 | 57.4 | 189.6 |
| subtitles_en_no_literal | 570.9 | 539.4 | 146.6 | 2456.5 |
| subtitles_en_no_literal (ASCII) | 543.8 | 525.2 | 139.9 | 2399.9 |
| subtitles_ru_literal | 74.7 | 73.8 | 39.3 | 113.7 |
| subtitles_ru_literal (no mmap) | 72.7 | 74.5 | 40.7 | 219.9 |
| subtitles_ru_literal (lines) | 82.0 | 85.4 | 59.1 | 188.0 |
| subtitles_ru_literal_casei | 252.7 | 175.0 | 86.5 | 334.0 |
| subtitles_ru_literal_casei (lines) | 275.8 | 188.4 | 95.2 | 406.2 |
| subtitles_ru_literal_word (ASCII) | 27561.0 | 24255.3 | 58.4 | 183.6 |
| subtitles_ru_literal_word | 88.9 | 85.9 | 61.4 | 195.7 |
| subtitles_ru_alternate (lines) | 652.0 | 601.8 | 79.2 | 516.6 |
| subtitles_ru_alternate | 630.9 | 570.2 | 69.8 | 417.2 |
| subtitles_ru_alternate_casei | 6622.3 | 5410.9 | 253.2 | 1789.2 |
| subtitles_ru_surrounding_words | 2482.2 | 2524.7 | 56.7 | 202.4 |
| subtitles_ru_no_literal | 1319.5 | 1351.8 | 145.9 | 2571.7 |
| subtitles_ru_no_literal (ASCII) | 1059.1 | 1031.2 | 131.8 | 2327.5 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.69x** | **1.78x** | **4.47x** | **1.00x** |

## Peak memory

Memory that a program allocates itself, in MB, and in brackets its resident memory (RSS), which also counts its code and
the files it maps into memory. The system can take those back at any time. Median peak of 3 more runs.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 12.1 (77.6) | 11.2 (80.6) | 15.2 (17.9) | 71.0 (74.1) |
| linux_literal | 11.7 (82.5) | 11.4 (86.3) | 13.9 (16.3) | 71.0 (74.1) |
| linux_literal (mmap) | 11.7 (101.9) | 11.4 (91.7) | 14.5 (17.2) | 68.8 (95.3) |
| linux_literal_casei | 11.6 (94.4) | 11.2 (90.9) | 15.5 (18.5) | 61.3 (64.3) |
| linux_literal_casei (mmap) | 11.8 (91.0) | 11.1 (104.6) | 15.4 (18.0) | 68.9 (95.0) |
| linux_re_literal_suffix | 11.9 (86.1) | 11.5 (77.5) | 15.1 (18.1) | 71.0 (74.3) |
| linux_word | 11.7 (85.5) | 11.4 (91.6) | 14.7 (17.6) | 71.1 (74.3) |
| linux_unicode_greek | 11.8 (96.7) | 11.4 (101.4) | 15.0 (17.7) | 67.2 (70.2) |
| linux_unicode_greek_casei | 11.9 (82.1) | 11.3 (99.4) | 15.2 (18.1) | 71.1 (74.2) |
| linux_unicode_word | 11.9 (85.9) | 11.9 (99.0) | 15.4 (17.9) | 65.4 (68.5) |
| linux_unicode_word (ASCII) | 11.7 (84.8) | 11.4 (98.6) | 13.2 (16.2) | 65.1 (68.0) |
| linux_no_literal | 10.9 (109.5) | 11.5 (86.6) | 17.8 (20.5) | 71.4 (74.5) |
| linux_no_literal (ASCII) | 10.6 (95.3) | 11.2 (99.0) | 18.8 (21.4) | 67.1 (70.2) |
| linux_alternates | 11.8 (93.4) | 11.4 (91.7) | 14.8 (17.9) | 67.1 (70.0) |
| linux_alternates_casei | 11.3 (92.6) | 11.2 (69.5) | 14.8 (17.8) | 65.2 (68.4) |
| subtitles_en_literal | 1.7 (6.1) | 1.7 (5.1) | 2.8 (6.0) | 4.3 (1555.2) |
| subtitles_en_literal (no mmap) | 1.7 (6.1) | 1.6 (5.4) | 2.8 (5.9) | 4.3 (7.8) |
| subtitles_en_literal (lines) | 3.1 (7.4) | 3.1 (6.8) | 2.8 (6.0) | 4.3 (1555.2) |
| subtitles_en_literal_casei | 1.7 (5.9) | 1.7 (5.1) | 2.8 (5.9) | 4.3 (1555.2) |
| subtitles_en_literal_casei (lines) | 3.1 (7.6) | 3.2 (6.9) | 2.8 (6.1) | 4.3 (1555.2) |
| subtitles_en_literal_word (ASCII) | 3.2 (7.8) | 3.2 (7.0) | 2.8 (6.4) | 4.3 (1555.2) |
| subtitles_en_literal_word | 3.1 (7.4) | 3.1 (6.6) | 2.8 (5.8) | 4.3 (1555.1) |
| subtitles_en_alternate (lines) | 3.1 (7.7) | 3.2 (7.1) | 2.8 (6.1) | 4.3 (1555.2) |
| subtitles_en_alternate | 1.7 (6.4) | 1.7 (5.6) | 2.8 (6.2) | 4.3 (1555.2) |
| subtitles_en_alternate_casei | 3.1 (7.6) | 3.2 (7.1) | 2.9 (6.4) | 4.3 (1555.2) |
| subtitles_en_surrounding_words | 3.0 (7.7) | 3.1 (6.9) | 2.9 (6.5) | 4.3 (1555.3) |
| subtitles_en_surrounding_words (ASCII) | 3.2 (7.9) | 3.0 (6.8) | 2.8 (6.4) | 4.3 (1555.2) |
| subtitles_en_no_literal | 2.8 (7.4) | 2.9 (6.7) | 3.0 (6.7) | 12.0 (1562.9) |
| subtitles_en_no_literal (ASCII) | 2.8 (7.5) | 2.8 (6.5) | 2.9 (6.5) | 4.3 (1555.2) |
| subtitles_ru_literal | 1.7 (5.9) | 1.7 (5.1) | 2.8 (5.9) | 4.3 (1643.2) |
| subtitles_ru_literal (no mmap) | 1.7 (6.2) | 1.7 (5.3) | 2.8 (5.9) | 4.3 (7.8) |
| subtitles_ru_literal (lines) | 3.0 (7.5) | 3.1 (6.6) | 2.8 (5.8) | 4.3 (1643.1) |
| subtitles_ru_literal_casei | 1.7 (6.2) | 1.7 (5.3) | 2.8 (6.1) | 4.3 (1643.2) |
| subtitles_ru_literal_casei (lines) | 3.1 (7.4) | 3.1 (6.9) | 2.8 (6.1) | 4.3 (1643.2) |
| subtitles_ru_literal_word (ASCII) | 3.2 (7.8) | 3.2 (6.7) | 2.9 (6.5) | 4.3 (1643.2) |
| subtitles_ru_literal_word | 3.0 (7.4) | 3.1 (6.6) | 2.8 (5.8) | 4.3 (1643.2) |
| subtitles_ru_alternate (lines) | 3.1 (7.7) | 3.1 (6.8) | 2.8 (6.4) | 4.3 (1643.2) |
| subtitles_ru_alternate | 1.7 (6.2) | 1.7 (5.6) | 2.8 (6.0) | 4.3 (1643.2) |
| subtitles_ru_alternate_casei | 3.1 (7.4) | 3.1 (6.8) | 2.9 (6.1) | 4.3 (1643.1) |
| subtitles_ru_surrounding_words | 3.3 (7.6) | 3.0 (6.7) | 2.9 (6.5) | 4.3 (1643.3) |
| subtitles_ru_no_literal | 2.8 (7.4) | 2.9 (6.5) | 3.1 (6.6) | 12.0 (1650.7) |
| subtitles_ru_no_literal (ASCII) | 2.3 (7.0) | 2.2 (6.2) | 2.9 (6.5) | 4.3 (1643.2) |
