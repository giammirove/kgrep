const SUITE = {
 "runs": 5,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 61.7,
   "kgrep": 59.5,
   "ripgrep": 79.5
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 61.8,
   "kgrep": 60.7,
   "ripgrep": 82.5
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 58.3,
   "kgrep": 59.0,
   "ripgrep": 563.3
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 66.8,
   "kgrep": 63.5,
   "ripgrep": 90.8
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 60.9,
   "kgrep": 57.8,
   "ripgrep": 569.2
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 59.3,
   "kgrep": 60.3,
   "ripgrep": 81.6
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 62.7,
   "kgrep": 57.3,
   "ripgrep": 82.2
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 71.4,
   "kgrep": 68.4,
   "ripgrep": 279.6
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 65.2,
   "kgrep": 65.1,
   "ripgrep": 279.9
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 64.2,
   "kgrep": 64.8,
   "ripgrep": 84.3
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 64.7,
   "kgrep": 62.8,
   "ripgrep": 80.6
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 257.8,
   "kgrep": 248.9,
   "ripgrep": 283.0
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 253.3,
   "kgrep": 250.5,
   "ripgrep": 277.3
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 68.3,
   "kgrep": 69.6,
   "ripgrep": 94.5
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 81.2,
   "kgrep": 75.1,
   "ripgrep": 117.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 89.5,
   "kgrep": 81.1,
   "ripgrep": 199.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 83.3,
   "kgrep": 84.3,
   "ripgrep": 244.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 90.4,
   "kgrep": 91.7,
   "ripgrep": 270.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 94.6,
   "kgrep": 93.4,
   "ripgrep": 391.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 98.8,
   "kgrep": 98.8,
   "ripgrep": 458.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 94.8,
   "kgrep": 92.7,
   "ripgrep": 268.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 93.2,
   "kgrep": 88.3,
   "ripgrep": 267.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 113.0,
   "kgrep": 108.3,
   "ripgrep": 451.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 99.9,
   "kgrep": 99.1,
   "ripgrep": 388.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 147.0,
   "kgrep": 144.0,
   "ripgrep": 595.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 91.6,
   "kgrep": 92.0,
   "ripgrep": 271.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 96.5,
   "kgrep": 94.7,
   "ripgrep": 273.5
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 475.7,
   "kgrep": 483.6,
   "ripgrep": 2360.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 479.2,
   "kgrep": 468.3,
   "ripgrep": 2351.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 79.0,
   "kgrep": 72.1,
   "ripgrep": 163.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 71.8,
   "kgrep": 73.8,
   "ripgrep": 213.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 82.3,
   "kgrep": 80.0,
   "ripgrep": 231.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 212.0,
   "kgrep": 145.9,
   "ripgrep": 340.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 240.1,
   "kgrep": 163.0,
   "ripgrep": 409.4
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 23631.1,
   "kgrep": 30212.7,
   "ripgrep": 239.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 94.3,
   "kgrep": 88.5,
   "ripgrep": 241.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 575.0,
   "kgrep": 557.5,
   "ripgrep": 484.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 545.6,
   "kgrep": 518.9,
   "ripgrep": 419.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5521.2,
   "kgrep": 4673.4,
   "ripgrep": 1624.9
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2218.4,
   "kgrep": 2256.8,
   "ripgrep": 255.3
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1269.8,
   "kgrep": 1305.6,
   "ripgrep": 2670.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1079.0,
   "kgrep": 1126.5,
   "ripgrep": 2411.8
  }
 ]
};
