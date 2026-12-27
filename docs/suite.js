const SUITE = {
 "runs": 7,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 64.5,
   "plain": 61.6,
   "kgrep": 47.8,
   "ripgrep": 81.0
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 64.1,
   "plain": 59.5,
   "kgrep": 48.7,
   "ripgrep": 84.3
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 59.2,
   "plain": 55.4,
   "kgrep": 48.4,
   "ripgrep": 591.8
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 66.2,
   "plain": 63.0,
   "kgrep": 54.1,
   "ripgrep": 98.9
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 62.6,
   "plain": 64.9,
   "kgrep": 52.9,
   "ripgrep": 601.0
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 65.2,
   "plain": 62.9,
   "kgrep": 49.4,
   "ripgrep": 86.1
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 62.5,
   "plain": 61.9,
   "kgrep": 48.3,
   "ripgrep": 86.4
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 71.8,
   "plain": 65.6,
   "kgrep": 54.6,
   "ripgrep": 292.9
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 68.3,
   "plain": 68.1,
   "kgrep": 54.4,
   "ripgrep": 286.9
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 66.6,
   "plain": 61.9,
   "kgrep": 50.1,
   "ripgrep": 90.3
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 76.0,
   "plain": 75.9,
   "kgrep": 61.0,
   "ripgrep": 115.6
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 358.2,
   "plain": 353.4,
   "kgrep": 112.2,
   "ripgrep": 346.4
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 349.0,
   "plain": 331.1,
   "kgrep": 111.5,
   "ripgrep": 332.7
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 85.6,
   "plain": 78.6,
   "kgrep": 68.6,
   "ripgrep": 129.8
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 96.9,
   "plain": 96.4,
   "kgrep": 86.1,
   "ripgrep": 164.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 71.9,
   "plain": 71.8,
   "kgrep": 38.9,
   "ripgrep": 100.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 69.2,
   "plain": 68.1,
   "kgrep": 39.7,
   "ripgrep": 196.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 80.5,
   "plain": 77.7,
   "kgrep": 54.1,
   "ripgrep": 167.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 84.5,
   "plain": 83.6,
   "kgrep": 44.3,
   "ripgrep": 358.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 91.8,
   "plain": 90.7,
   "kgrep": 58.3,
   "ripgrep": 400.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 88.9,
   "plain": 81.7,
   "kgrep": 53.2,
   "ripgrep": 168.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 83.8,
   "plain": 81.8,
   "kgrep": 57.8,
   "ripgrep": 168.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 100.6,
   "plain": 102.5,
   "kgrep": 61.8,
   "ripgrep": 398.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 90.7,
   "plain": 88.7,
   "kgrep": 48.2,
   "ripgrep": 413.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 146.4,
   "plain": 147.0,
   "kgrep": 76.9,
   "ripgrep": 544.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 84.8,
   "plain": 78.4,
   "kgrep": 55.0,
   "ripgrep": 173.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 84.3,
   "plain": 84.0,
   "kgrep": 56.1,
   "ripgrep": 169.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 519.4,
   "plain": 490.1,
   "kgrep": 128.4,
   "ripgrep": 2330.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 494.1,
   "plain": 476.9,
   "kgrep": 124.2,
   "ripgrep": 2278.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 69.2,
   "plain": 70.7,
   "kgrep": 41.4,
   "ripgrep": 107.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 70.3,
   "plain": 69.2,
   "kgrep": 38.6,
   "ripgrep": 214.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 82.9,
   "plain": 79.3,
   "kgrep": 56.6,
   "ripgrep": 174.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 234.5,
   "plain": 150.2,
   "kgrep": 75.7,
   "ripgrep": 326.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 261.0,
   "plain": 181.6,
   "kgrep": 90.2,
   "ripgrep": 398.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 24308.1,
   "plain": 21430.0,
   "kgrep": 55.9,
   "ripgrep": 179.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 104.2,
   "plain": 86.4,
   "kgrep": 57.2,
   "ripgrep": 185.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 618.4,
   "plain": 563.1,
   "kgrep": 80.4,
   "ripgrep": 436.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 567.7,
   "plain": 519.5,
   "kgrep": 72.8,
   "ripgrep": 398.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5726.0,
   "plain": 4739.7,
   "kgrep": 238.6,
   "ripgrep": 1508.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2276.8,
   "plain": 2252.2,
   "kgrep": 59.1,
   "ripgrep": 200.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1312.5,
   "plain": 1339.0,
   "kgrep": 136.2,
   "ripgrep": 2578.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1136.7,
   "plain": 1104.9,
   "kgrep": 129.7,
   "ripgrep": 2418.7
  }
 ]
};
