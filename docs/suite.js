const SUITE = {
 "runs": 5,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 61.9,
   "plain": 59.9,
   "kgrep": 61.3,
   "ripgrep": 83.6
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 60.5,
   "plain": 63.5,
   "kgrep": 61.8,
   "ripgrep": 88.7
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 60.1,
   "plain": 56.8,
   "kgrep": 61.3,
   "ripgrep": 632.0
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 67.9,
   "plain": 67.2,
   "kgrep": 66.4,
   "ripgrep": 101.1
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 63.5,
   "plain": 62.5,
   "kgrep": 60.3,
   "ripgrep": 628.5
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 71.8,
   "plain": 64.8,
   "kgrep": 67.0,
   "ripgrep": 88.8
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 74.7,
   "plain": 65.0,
   "kgrep": 66.0,
   "ripgrep": 93.6
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 74.9,
   "plain": 64.6,
   "kgrep": 68.0,
   "ripgrep": 296.5
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 75.5,
   "plain": 74.0,
   "kgrep": 72.1,
   "ripgrep": 374.0
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 84.7,
   "plain": 82.9,
   "kgrep": 78.3,
   "ripgrep": 125.6
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 86.2,
   "plain": 82.3,
   "kgrep": 81.1,
   "ripgrep": 118.4
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 359.1,
   "plain": 365.5,
   "kgrep": 371.1,
   "ripgrep": 385.8
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 358.5,
   "plain": 373.6,
   "kgrep": 366.2,
   "ripgrep": 365.0
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 91.6,
   "plain": 83.6,
   "kgrep": 84.5,
   "ripgrep": 135.5
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 107.7,
   "plain": 101.2,
   "kgrep": 99.9,
   "ripgrep": 174.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 93.3,
   "plain": 97.2,
   "kgrep": 92.1,
   "ripgrep": 219.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 91.3,
   "plain": 92.2,
   "kgrep": 91.3,
   "ripgrep": 253.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 99.0,
   "plain": 99.8,
   "kgrep": 96.5,
   "ripgrep": 286.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 103.3,
   "plain": 100.2,
   "kgrep": 102.3,
   "ripgrep": 405.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 110.5,
   "plain": 111.6,
   "kgrep": 119.8,
   "ripgrep": 499.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 102.7,
   "plain": 101.4,
   "kgrep": 101.1,
   "ripgrep": 303.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 101.6,
   "plain": 96.9,
   "kgrep": 98.1,
   "ripgrep": 291.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 122.9,
   "plain": 118.5,
   "kgrep": 124.3,
   "ripgrep": 479.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 116.5,
   "plain": 115.7,
   "kgrep": 115.5,
   "ripgrep": 398.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 169.6,
   "plain": 167.1,
   "kgrep": 164.1,
   "ripgrep": 649.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 101.9,
   "plain": 100.4,
   "kgrep": 100.1,
   "ripgrep": 294.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 105.4,
   "plain": 100.0,
   "kgrep": 101.4,
   "ripgrep": 290.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 543.9,
   "plain": 545.4,
   "kgrep": 539.8,
   "ripgrep": 2514.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 559.7,
   "plain": 555.1,
   "kgrep": 551.8,
   "ripgrep": 2523.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 77.8,
   "plain": 76.8,
   "kgrep": 78.5,
   "ripgrep": 177.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 77.5,
   "plain": 77.3,
   "kgrep": 77.5,
   "ripgrep": 233.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 87.9,
   "plain": 90.0,
   "kgrep": 89.1,
   "ripgrep": 253.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 243.2,
   "plain": 169.8,
   "kgrep": 175.2,
   "ripgrep": 375.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 269.5,
   "plain": 190.7,
   "kgrep": 204.7,
   "ripgrep": 453.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 26287.1,
   "plain": 23037.0,
   "kgrep": 92.3,
   "ripgrep": 253.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 86.4,
   "plain": 91.2,
   "kgrep": 95.5,
   "ripgrep": 255.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 623.1,
   "plain": 593.5,
   "kgrep": 157.9,
   "ripgrep": 518.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 564.6,
   "plain": 532.8,
   "kgrep": 156.3,
   "ripgrep": 435.4
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 6034.3,
   "plain": 4946.3,
   "kgrep": 542.0,
   "ripgrep": 1665.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2257.5,
   "plain": 2291.3,
   "kgrep": 109.5,
   "ripgrep": 269.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1338.1,
   "plain": 1357.2,
   "kgrep": 1373.4,
   "ripgrep": 2660.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1213.3,
   "plain": 1243.4,
   "kgrep": 1209.0,
   "ripgrep": 2657.6
  }
 ]
};
