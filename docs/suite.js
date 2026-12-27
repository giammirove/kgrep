const SUITE = {
 "runs": 7,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 61.6,
   "plain": 61.1,
   "kgrep": 61.9,
   "ripgrep": 80.0
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 62.3,
   "plain": 60.6,
   "kgrep": 62.7,
   "ripgrep": 82.7
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 59.1,
   "plain": 60.4,
   "kgrep": 60.8,
   "ripgrep": 571.6
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 66.1,
   "plain": 66.5,
   "kgrep": 64.5,
   "ripgrep": 93.6
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 65.1,
   "plain": 64.2,
   "kgrep": 66.1,
   "ripgrep": 580.5
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 65.3,
   "plain": 60.5,
   "kgrep": 64.8,
   "ripgrep": 85.4
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 64.2,
   "plain": 65.5,
   "kgrep": 64.0,
   "ripgrep": 85.6
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 67.3,
   "plain": 65.9,
   "kgrep": 64.8,
   "ripgrep": 282.4
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 70.6,
   "plain": 69.7,
   "kgrep": 66.3,
   "ripgrep": 320.9
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 79.3,
   "plain": 75.8,
   "kgrep": 73.2,
   "ripgrep": 113.8
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 80.6,
   "plain": 77.4,
   "kgrep": 77.0,
   "ripgrep": 109.5
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 359.1,
   "plain": 340.1,
   "kgrep": 120.4,
   "ripgrep": 344.3
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 351.5,
   "plain": 342.8,
   "kgrep": 111.4,
   "ripgrep": 340.3
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 83.4,
   "plain": 84.1,
   "kgrep": 80.2,
   "ripgrep": 128.2
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 98.4,
   "plain": 93.8,
   "kgrep": 92.9,
   "ripgrep": 166.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 93.1,
   "plain": 86.3,
   "kgrep": 92.0,
   "ripgrep": 207.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 101.3,
   "plain": 99.2,
   "kgrep": 88.0,
   "ripgrep": 267.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 111.7,
   "plain": 103.6,
   "kgrep": 105.0,
   "ripgrep": 283.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 111.5,
   "plain": 109.4,
   "kgrep": 109.7,
   "ripgrep": 407.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 124.8,
   "plain": 116.4,
   "kgrep": 118.8,
   "ripgrep": 475.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 110.5,
   "plain": 111.8,
   "kgrep": 101.9,
   "ripgrep": 287.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 99.2,
   "plain": 109.1,
   "kgrep": 111.1,
   "ripgrep": 282.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 136.6,
   "plain": 133.6,
   "kgrep": 133.0,
   "ripgrep": 464.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 125.0,
   "plain": 117.0,
   "kgrep": 133.0,
   "ripgrep": 404.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 203.4,
   "plain": 198.8,
   "kgrep": 196.6,
   "ripgrep": 626.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 116.7,
   "plain": 107.9,
   "kgrep": 114.8,
   "ripgrep": 290.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 114.8,
   "plain": 109.7,
   "kgrep": 120.3,
   "ripgrep": 287.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 580.8,
   "plain": 562.2,
   "kgrep": 288.2,
   "ripgrep": 2537.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 555.7,
   "plain": 536.1,
   "kgrep": 298.0,
   "ripgrep": 2339.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 82.9,
   "plain": 76.1,
   "kgrep": 81.8,
   "ripgrep": 168.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 84.4,
   "plain": 81.7,
   "kgrep": 87.0,
   "ripgrep": 236.4
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 90.1,
   "plain": 89.1,
   "kgrep": 96.2,
   "ripgrep": 243.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 265.5,
   "plain": 190.2,
   "kgrep": 189.3,
   "ripgrep": 366.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 304.3,
   "plain": 207.7,
   "kgrep": 202.6,
   "ripgrep": 423.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 24933.5,
   "plain": 22401.1,
   "kgrep": 91.0,
   "ripgrep": 245.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 108.4,
   "plain": 95.0,
   "kgrep": 95.8,
   "ripgrep": 250.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 635.4,
   "plain": 591.0,
   "kgrep": 178.3,
   "ripgrep": 493.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 592.6,
   "plain": 547.8,
   "kgrep": 174.7,
   "ripgrep": 409.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5882.5,
   "plain": 4873.2,
   "kgrep": 559.8,
   "ripgrep": 1543.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2353.7,
   "plain": 2399.5,
   "kgrep": 114.5,
   "ripgrep": 258.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1375.1,
   "plain": 1398.4,
   "kgrep": 293.6,
   "ripgrep": 2641.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1157.8,
   "plain": 1146.8,
   "kgrep": 299.7,
   "ripgrep": 2414.1
  }
 ]
};
