# ripgrep's own benchmark suite

Median of 7 runs in ms. Made by `make suite`. `plain` is kgrep as translated,
without the searches it adds to bgrep's, to compare the languages with the same code.
The Linux kernel is searched as source, without building it first as the suite asks.
All data is read from disk again before the first search, see `scripts/fresh.py`.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 60.2 | 54.7 | 45.2 | 79.9 |
| linux_literal | 60.6 | 58.8 | 46.2 | 84.3 |
| linux_literal (mmap) | 58.9 | 56.7 | 45.0 | 578.9 |
| linux_literal_casei | 67.7 | 66.2 | 52.1 | 96.4 |
| linux_literal_casei (mmap) | 63.0 | 61.5 | 51.2 | 584.6 |
| linux_re_literal_suffix | 64.0 | 59.3 | 48.2 | 86.0 |
| linux_word | 60.0 | 58.6 | 45.6 | 85.2 |
| linux_unicode_greek | 68.0 | 65.1 | 52.0 | 291.3 |
| linux_unicode_greek_casei | 64.7 | 66.3 | 52.6 | 291.7 |
| linux_unicode_word | 65.4 | 61.8 | 48.2 | 90.4 |
| linux_unicode_word (ASCII) | 63.0 | 59.1 | 47.9 | 85.4 |
| linux_no_literal | 369.3 | 345.2 | 112.3 | 355.5 |
| linux_no_literal (ASCII) | 354.3 | 335.8 | 105.6 | 354.9 |
| linux_alternates | 90.1 | 85.0 | 66.5 | 136.4 |
| linux_alternates_casei | 104.0 | 97.2 | 83.5 | 170.9 |
| subtitles_en_literal | 73.0 | 70.7 | 40.0 | 108.5 |
| subtitles_en_literal (no mmap) | 78.9 | 80.8 | 41.2 | 215.8 |
| subtitles_en_literal (lines) | 103.1 | 84.8 | 57.0 | 174.9 |
| subtitles_en_literal_casei | 98.7 | 90.9 | 47.2 | 374.0 |
| subtitles_en_literal_casei (lines) | 113.7 | 94.8 | 58.6 | 435.5 |
| subtitles_en_literal_word (ASCII) | 100.9 | 98.4 | 51.9 | 179.7 |
| subtitles_en_literal_word | 81.6 | 88.4 | 56.2 | 179.2 |
| subtitles_en_alternate (lines) | 119.3 | 124.6 | 62.8 | 419.1 |
| subtitles_en_alternate | 118.8 | 106.0 | 48.6 | 486.4 |
| subtitles_en_alternate_casei | 168.1 | 173.6 | 79.6 | 578.7 |
| subtitles_en_surrounding_words | 94.7 | 96.0 | 55.3 | 187.1 |
| subtitles_en_surrounding_words (ASCII) | 102.5 | 103.8 | 51.8 | 177.6 |
| subtitles_en_no_literal | 551.6 | 539.6 | 132.5 | 2405.7 |
| subtitles_en_no_literal (ASCII) | 541.5 | 506.7 | 125.2 | 2365.6 |
| subtitles_ru_literal | 77.7 | 71.2 | 40.0 | 110.2 |
| subtitles_ru_literal (no mmap) | 79.8 | 74.7 | 40.1 | 219.1 |
| subtitles_ru_literal (lines) | 87.1 | 83.5 | 56.6 | 180.7 |
| subtitles_ru_literal_casei | 263.3 | 195.0 | 87.9 | 345.3 |
| subtitles_ru_literal_casei (lines) | 304.3 | 208.2 | 95.6 | 397.8 |
| subtitles_ru_literal_word (ASCII) | 25598.1 | 22317.1 | 58.1 | 187.7 |
| subtitles_ru_literal_word | 107.0 | 96.2 | 58.7 | 198.9 |
| subtitles_ru_alternate (lines) | 677.1 | 601.3 | 84.7 | 467.3 |
| subtitles_ru_alternate | 618.8 | 557.0 | 80.4 | 433.0 |
| subtitles_ru_alternate_casei | 5969.5 | 4904.6 | 257.7 | 1548.6 |
| subtitles_ru_surrounding_words | 2402.7 | 2383.9 | 56.5 | 198.8 |
| subtitles_ru_no_literal | 1428.8 | 1398.1 | 131.1 | 2604.3 |
| subtitles_ru_no_literal (ASCII) | 1171.9 | 1171.4 | 136.6 | 2441.4 |
| **Average speed, ripgrep = 1 (geometric mean, higher is faster)** | **1.60x** | **1.71x** | **4.43x** | **1.00x** |

## Peak memory

Memory that a program allocates itself, in MB, and in brackets its resident memory (RSS), which also counts its code and
the files it maps into memory. The system can take those back at any time. Median peak of 3 more runs.

| Benchmark | bgrep | plain | kgrep | ripgrep |
|---|--:|--:|--:|--:|
| linux_literal_default | 12.1 (94.6) | 11.3 (98.5) | 15.3 (17.5) | 71.0 (74.4) |
| linux_literal | 11.9 (86.6) | 11.5 (85.2) | 14.7 (17.3) | 71.0 (74.1) |
| linux_literal (mmap) | 11.9 (88.3) | 11.4 (93.1) | 14.9 (17.8) | 63.0 (89.8) |
| linux_literal_casei | 11.3 (105.9) | 11.4 (103.4) | 15.2 (17.6) | 69.2 (72.4) |
| linux_literal_casei (mmap) | 12.0 (97.1) | 11.2 (94.0) | 15.1 (18.1) | 72.8 (99.2) |
| linux_re_literal_suffix | 11.8 (94.5) | 11.8 (113.0) | 15.5 (18.1) | 71.0 (74.3) |
| linux_word | 11.5 (94.1) | 11.3 (87.3) | 15.3 (17.8) | 71.1 (74.5) |
| linux_unicode_greek | 12.1 (80.7) | 11.4 (82.7) | 15.5 (18.5) | 67.2 (70.3) |
| linux_unicode_greek_casei | 11.9 (80.0) | 11.5 (85.4) | 15.2 (18.5) | 61.3 (64.4) |
| linux_unicode_word | 12.2 (90.8) | 11.6 (94.0) | 15.5 (18.1) | 69.3 (72.5) |
| linux_unicode_word (ASCII) | 12.1 (87.1) | 11.4 (84.9) | 15.3 (18.0) | 67.1 (70.3) |
| linux_no_literal | 11.0 (100.7) | 11.7 (107.3) | 18.7 (21.0) | 72.7 (76.0) |
| linux_no_literal (ASCII) | 11.0 (103.8) | 11.3 (94.7) | 18.6 (21.3) | 65.1 (68.3) |
| linux_alternates | 11.7 (95.9) | 11.4 (84.5) | 15.6 (18.3) | 69.1 (72.5) |
| linux_alternates_casei | 11.7 (101.1) | 11.4 (92.2) | 15.0 (17.8) | 67.2 (70.5) |
| subtitles_en_literal | 1.7 (6.3) | 1.7 (5.1) | 2.8 (5.8) | 4.3 (1555.3) |
| subtitles_en_literal (no mmap) | 1.7 (6.2) | 1.6 (5.5) | 2.8 (5.9) | 4.3 (7.9) |
| subtitles_en_literal (lines) | 3.1 (7.4) | 3.1 (6.6) | 2.8 (5.9) | 4.3 (1555.3) |
| subtitles_en_literal_casei | 1.7 (6.2) | 1.7 (5.5) | 2.8 (5.9) | 4.3 (1555.3) |
| subtitles_en_literal_casei (lines) | 3.1 (7.4) | 3.2 (6.7) | 2.9 (6.2) | 4.3 (1555.3) |
| subtitles_en_literal_word (ASCII) | 3.2 (7.7) | 3.2 (6.8) | 2.8 (6.3) | 4.3 (1555.3) |
| subtitles_en_literal_word | 3.1 (7.6) | 3.1 (6.8) | 2.8 (5.9) | 4.3 (1555.3) |
| subtitles_en_alternate (lines) | 3.1 (7.7) | 3.2 (7.0) | 2.9 (6.1) | 4.3 (1555.3) |
| subtitles_en_alternate | 1.7 (6.3) | 1.7 (5.6) | 2.8 (6.3) | 4.3 (1555.3) |
| subtitles_en_alternate_casei | 3.1 (7.6) | 3.2 (7.0) | 2.9 (6.2) | 4.3 (1555.2) |
| subtitles_en_surrounding_words | 3.3 (7.7) | 3.1 (7.1) | 2.9 (6.4) | 4.3 (1555.4) |
| subtitles_en_surrounding_words (ASCII) | 2.9 (7.7) | 3.0 (6.6) | 2.9 (6.5) | 4.3 (1555.3) |
| subtitles_en_no_literal | 2.8 (7.4) | 2.9 (6.7) | 3.1 (6.4) | 12.0 (1562.8) |
| subtitles_en_no_literal (ASCII) | 2.8 (7.3) | 2.8 (6.6) | 2.9 (6.5) | 4.3 (1555.3) |
| subtitles_ru_literal | 1.7 (6.4) | 1.7 (5.3) | 2.8 (5.7) | 4.3 (1643.2) |
| subtitles_ru_literal (no mmap) | 1.7 (6.1) | 1.7 (5.4) | 2.8 (5.8) | 4.3 (7.9) |
| subtitles_ru_literal (lines) | 3.0 (7.5) | 3.1 (6.8) | 2.8 (5.9) | 4.3 (1643.3) |
| subtitles_ru_literal_casei | 1.7 (6.1) | 1.7 (5.3) | 2.8 (5.9) | 4.3 (1643.3) |
| subtitles_ru_literal_casei (lines) | 3.0 (7.5) | 3.1 (6.9) | 2.8 (6.1) | 4.3 (1643.3) |
| subtitles_ru_literal_word (ASCII) | 3.2 (7.7) | 3.2 (6.8) | 2.9 (6.2) | 4.3 (1643.3) |
| subtitles_ru_literal_word | 3.1 (7.6) | 3.1 (6.5) | 2.8 (5.9) | 4.3 (1643.3) |
| subtitles_ru_alternate (lines) | 3.1 (7.4) | 3.1 (6.8) | 2.8 (6.1) | 4.3 (1643.2) |
| subtitles_ru_alternate | 1.7 (6.4) | 1.7 (5.6) | 2.8 (6.3) | 4.3 (1643.3) |
| subtitles_ru_alternate_casei | 3.1 (7.5) | 3.2 (7.0) | 2.9 (6.3) | 4.3 (1643.3) |
| subtitles_ru_surrounding_words | 3.3 (7.8) | 3.0 (6.7) | 2.9 (6.4) | 4.3 (1643.4) |
| subtitles_ru_no_literal | 2.8 (7.5) | 2.9 (6.7) | 3.1 (6.6) | 12.0 (1650.9) |
| subtitles_ru_no_literal (ASCII) | 2.3 (7.0) | 2.2 (6.3) | 2.9 (6.3) | 4.3 (1643.2) |
