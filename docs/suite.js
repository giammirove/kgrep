const SUITE = {
 "runs": 7,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 62.0,
   "plain": 61.2,
   "kgrep": 63.9,
   "ripgrep": 79.6
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 62.2,
   "plain": 61.0,
   "kgrep": 63.2,
   "ripgrep": 85.2
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 58.8,
   "plain": 60.5,
   "kgrep": 60.7,
   "ripgrep": 582.2
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 70.8,
   "plain": 66.2,
   "kgrep": 66.8,
   "ripgrep": 98.6
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 66.5,
   "plain": 62.9,
   "kgrep": 64.7,
   "ripgrep": 585.7
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 67.3,
   "plain": 72.8,
   "kgrep": 69.0,
   "ripgrep": 104.2
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 81.4,
   "plain": 72.1,
   "kgrep": 70.3,
   "ripgrep": 105.2
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 81.7,
   "plain": 82.9,
   "kgrep": 75.8,
   "ripgrep": 305.1
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 81.1,
   "plain": 81.1,
   "kgrep": 75.5,
   "ripgrep": 327.4
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 84.4,
   "plain": 83.7,
   "kgrep": 81.0,
   "ripgrep": 120.7
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 83.4,
   "plain": 80.0,
   "kgrep": 79.9,
   "ripgrep": 116.1
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 362.5,
   "plain": 359.7,
   "kgrep": 115.5,
   "ripgrep": 353.7
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 357.7,
   "plain": 354.2,
   "kgrep": 108.7,
   "ripgrep": 362.7
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 89.8,
   "plain": 84.3,
   "kgrep": 83.4,
   "ripgrep": 134.2
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 101.8,
   "plain": 98.4,
   "kgrep": 97.4,
   "ripgrep": 171.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 115.0,
   "plain": 97.3,
   "kgrep": 125.0,
   "ripgrep": 221.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 129.4,
   "plain": 103.0,
   "kgrep": 116.8,
   "ripgrep": 278.6
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 124.7,
   "plain": 121.1,
   "kgrep": 130.8,
   "ripgrep": 298.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 143.1,
   "plain": 118.4,
   "kgrep": 130.6,
   "ripgrep": 414.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 146.0,
   "plain": 128.9,
   "kgrep": 121.8,
   "ripgrep": 498.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 113.0,
   "plain": 112.0,
   "kgrep": 135.2,
   "ripgrep": 327.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 129.2,
   "plain": 122.4,
   "kgrep": 127.1,
   "ripgrep": 315.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 152.0,
   "plain": 160.7,
   "kgrep": 146.1,
   "ripgrep": 489.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 128.1,
   "plain": 133.0,
   "kgrep": 139.5,
   "ripgrep": 433.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 208.3,
   "plain": 201.0,
   "kgrep": 218.4,
   "ripgrep": 663.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 118.3,
   "plain": 121.9,
   "kgrep": 111.8,
   "ripgrep": 297.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 125.0,
   "plain": 114.0,
   "kgrep": 130.3,
   "ripgrep": 299.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 600.3,
   "plain": 570.1,
   "kgrep": 283.9,
   "ripgrep": 2505.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 587.7,
   "plain": 570.5,
   "kgrep": 270.1,
   "ripgrep": 2381.4
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 80.1,
   "plain": 83.7,
   "kgrep": 88.5,
   "ripgrep": 172.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 78.9,
   "plain": 82.9,
   "kgrep": 85.9,
   "ripgrep": 239.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 100.2,
   "plain": 92.6,
   "kgrep": 99.1,
   "ripgrep": 246.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 275.9,
   "plain": 195.1,
   "kgrep": 197.8,
   "ripgrep": 365.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 303.0,
   "plain": 218.6,
   "kgrep": 220.4,
   "ripgrep": 443.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 25185.1,
   "plain": 22051.3,
   "kgrep": 93.7,
   "ripgrep": 240.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 100.4,
   "plain": 110.6,
   "kgrep": 101.9,
   "ripgrep": 251.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 645.3,
   "plain": 581.3,
   "kgrep": 195.2,
   "ripgrep": 495.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 611.4,
   "plain": 534.6,
   "kgrep": 179.0,
   "ripgrep": 432.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5810.5,
   "plain": 4829.8,
   "kgrep": 565.6,
   "ripgrep": 1658.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2347.2,
   "plain": 2332.8,
   "kgrep": 106.4,
   "ripgrep": 258.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1355.3,
   "plain": 1361.4,
   "kgrep": 280.6,
   "ripgrep": 2662.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1161.7,
   "plain": 1149.6,
   "kgrep": 275.0,
   "ripgrep": 2573.6
  }
 ]
};
