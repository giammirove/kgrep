const SUITE = {
 "runs": 7,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 62.6,
   "plain": 62.3,
   "kgrep": 48.8,
   "ripgrep": 83.5
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 63.0,
   "plain": 58.8,
   "kgrep": 50.0,
   "ripgrep": 85.4
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 60.6,
   "plain": 58.6,
   "kgrep": 49.0,
   "ripgrep": 608.2
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 66.2,
   "plain": 63.8,
   "kgrep": 56.4,
   "ripgrep": 100.9
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 67.0,
   "plain": 64.2,
   "kgrep": 55.6,
   "ripgrep": 613.4
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 69.8,
   "plain": 66.0,
   "kgrep": 56.5,
   "ripgrep": 100.0
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 70.7,
   "plain": 64.8,
   "kgrep": 54.2,
   "ripgrep": 106.0
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 74.7,
   "plain": 72.2,
   "kgrep": 57.2,
   "ripgrep": 309.6
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 75.0,
   "plain": 70.4,
   "kgrep": 64.8,
   "ripgrep": 369.2
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 84.8,
   "plain": 79.5,
   "kgrep": 65.4,
   "ripgrep": 123.3
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 83.0,
   "plain": 79.5,
   "kgrep": 65.0,
   "ripgrep": 118.6
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 382.9,
   "plain": 351.0,
   "kgrep": 123.7,
   "ripgrep": 376.2
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 371.3,
   "plain": 362.3,
   "kgrep": 115.6,
   "ripgrep": 354.2
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 91.3,
   "plain": 83.0,
   "kgrep": 73.7,
   "ripgrep": 138.4
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 103.0,
   "plain": 96.1,
   "kgrep": 92.9,
   "ripgrep": 174.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 74.9,
   "plain": 74.9,
   "kgrep": 51.4,
   "ripgrep": 110.0
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 97.7,
   "plain": 92.9,
   "kgrep": 53.8,
   "ripgrep": 228.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 117.7,
   "plain": 97.8,
   "kgrep": 62.2,
   "ripgrep": 178.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 99.8,
   "plain": 105.5,
   "kgrep": 56.4,
   "ripgrep": 369.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 115.9,
   "plain": 108.2,
   "kgrep": 67.2,
   "ripgrep": 409.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 103.0,
   "plain": 107.8,
   "kgrep": 59.6,
   "ripgrep": 187.4
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 88.1,
   "plain": 106.6,
   "kgrep": 59.3,
   "ripgrep": 182.3
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 138.7,
   "plain": 122.6,
   "kgrep": 74.6,
   "ripgrep": 418.7
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 126.4,
   "plain": 117.4,
   "kgrep": 65.2,
   "ripgrep": 423.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 202.9,
   "plain": 183.4,
   "kgrep": 102.7,
   "ripgrep": 608.9
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 114.3,
   "plain": 103.0,
   "kgrep": 59.5,
   "ripgrep": 185.8
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 100.7,
   "plain": 103.2,
   "kgrep": 61.5,
   "ripgrep": 187.2
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 596.0,
   "plain": 562.1,
   "kgrep": 164.5,
   "ripgrep": 2502.1
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 555.1,
   "plain": 535.2,
   "kgrep": 155.3,
   "ripgrep": 2362.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 78.5,
   "plain": 77.4,
   "kgrep": 53.3,
   "ripgrep": 113.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 77.6,
   "plain": 79.8,
   "kgrep": 50.6,
   "ripgrep": 228.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 103.5,
   "plain": 96.8,
   "kgrep": 63.6,
   "ripgrep": 185.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 279.2,
   "plain": 192.0,
   "kgrep": 104.5,
   "ripgrep": 338.1
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 302.5,
   "plain": 214.7,
   "kgrep": 118.6,
   "ripgrep": 397.8
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 26190.2,
   "plain": 23061.7,
   "kgrep": 62.8,
   "ripgrep": 184.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 100.2,
   "plain": 109.2,
   "kgrep": 63.0,
   "ripgrep": 190.6
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 640.5,
   "plain": 614.4,
   "kgrep": 97.8,
   "ripgrep": 454.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 619.5,
   "plain": 575.7,
   "kgrep": 92.2,
   "ripgrep": 417.7
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 6092.4,
   "plain": 4972.2,
   "kgrep": 333.8,
   "ripgrep": 1648.0
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2387.4,
   "plain": 2454.5,
   "kgrep": 67.8,
   "ripgrep": 200.5
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1388.1,
   "plain": 1402.0,
   "kgrep": 169.5,
   "ripgrep": 2593.2
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1197.0,
   "plain": 1159.5,
   "kgrep": 157.2,
   "ripgrep": 2444.4
  }
 ]
};
