const SUITE = {
 "runs": 5,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 69.4,
   "kgrep": 63.2,
   "ripgrep": 80.3
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 61.3,
   "kgrep": 61.5,
   "ripgrep": 83.8
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 60.3,
   "kgrep": 60.8,
   "ripgrep": 589.2
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 67.5,
   "kgrep": 61.8,
   "ripgrep": 94.5
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 64.1,
   "kgrep": 62.3,
   "ripgrep": 576.1
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 65.8,
   "kgrep": 62.6,
   "ripgrep": 83.7
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 63.3,
   "kgrep": 63.2,
   "ripgrep": 83.3
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 70.9,
   "kgrep": 66.0,
   "ripgrep": 289.1
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 70.0,
   "kgrep": 70.6,
   "ripgrep": 290.0
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 66.8,
   "kgrep": 65.0,
   "ripgrep": 88.4
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 75.7,
   "kgrep": 62.9,
   "ripgrep": 96.0
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 349.4,
   "kgrep": 345.5,
   "ripgrep": 340.4
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 332.8,
   "kgrep": 323.9,
   "ripgrep": 336.3
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 87.6,
   "kgrep": 83.7,
   "ripgrep": 133.6
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 100.1,
   "kgrep": 99.2,
   "ripgrep": 165.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 90.9,
   "kgrep": 87.7,
   "ripgrep": 210.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 88.5,
   "kgrep": 87.8,
   "ripgrep": 266.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 99.5,
   "kgrep": 97.3,
   "ripgrep": 286.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 100.3,
   "kgrep": 100.0,
   "ripgrep": 405.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 109.8,
   "kgrep": 123.5,
   "ripgrep": 477.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 101.1,
   "kgrep": 101.2,
   "ripgrep": 279.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 95.7,
   "kgrep": 96.1,
   "ripgrep": 282.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 117.5,
   "kgrep": 124.9,
   "ripgrep": 459.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 110.9,
   "kgrep": 107.2,
   "ripgrep": 402.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 170.9,
   "kgrep": 161.6,
   "ripgrep": 610.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 99.7,
   "kgrep": 97.6,
   "ripgrep": 285.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 102.1,
   "kgrep": 96.1,
   "ripgrep": 279.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 546.0,
   "kgrep": 516.8,
   "ripgrep": 2462.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 522.7,
   "kgrep": 506.9,
   "ripgrep": 2424.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 81.8,
   "kgrep": 76.7,
   "ripgrep": 165.4
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 76.8,
   "kgrep": 76.7,
   "ripgrep": 224.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 87.8,
   "kgrep": 84.7,
   "ripgrep": 235.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 238.4,
   "kgrep": 174.3,
   "ripgrep": 382.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 257.3,
   "kgrep": 190.0,
   "ripgrep": 424.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 24696.9,
   "kgrep": 21777.4,
   "ripgrep": 244.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 95.4,
   "kgrep": 99.8,
   "ripgrep": 248.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 622.9,
   "kgrep": 590.9,
   "ripgrep": 473.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 564.8,
   "kgrep": 542.2,
   "ripgrep": 416.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5667.5,
   "kgrep": 4842.0,
   "ripgrep": 1582.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2308.5,
   "kgrep": 2277.0,
   "ripgrep": 260.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1373.1,
   "kgrep": 1369.6,
   "ripgrep": 2588.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1093.1,
   "kgrep": 1135.3,
   "ripgrep": 2506.3
  }
 ]
};
