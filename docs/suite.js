const SUITE = {
 "runs": 7,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 60.2,
   "plain": 54.7,
   "kgrep": 45.2,
   "ripgrep": 79.9,
   "memory": {
    "bgrep": [
     12.1,
     94.6
    ],
    "plain": [
     11.3,
     98.5
    ],
    "kgrep": [
     15.3,
     17.5
    ],
    "ripgrep": [
     71.0,
     74.4
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 60.6,
   "plain": 58.8,
   "kgrep": 46.2,
   "ripgrep": 84.3,
   "memory": {
    "bgrep": [
     11.9,
     86.6
    ],
    "plain": [
     11.5,
     85.2
    ],
    "kgrep": [
     14.7,
     17.3
    ],
    "ripgrep": [
     71.0,
     74.1
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal (mmap)",
   "bgrep": 58.9,
   "plain": 56.7,
   "kgrep": 45.0,
   "ripgrep": 578.9,
   "memory": {
    "bgrep": [
     11.9,
     88.3
    ],
    "plain": [
     11.4,
     93.1
    ],
    "kgrep": [
     14.9,
     17.8
    ],
    "ripgrep": [
     63.0,
     89.8
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 67.7,
   "plain": 66.2,
   "kgrep": 52.1,
   "ripgrep": 96.4,
   "memory": {
    "bgrep": [
     11.3,
     105.9
    ],
    "plain": [
     11.4,
     103.4
    ],
    "kgrep": [
     15.2,
     17.6
    ],
    "ripgrep": [
     69.2,
     72.4
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 63.0,
   "plain": 61.5,
   "kgrep": 51.2,
   "ripgrep": 584.6,
   "memory": {
    "bgrep": [
     12.0,
     97.1
    ],
    "plain": [
     11.2,
     94.0
    ],
    "kgrep": [
     15.1,
     18.1
    ],
    "ripgrep": [
     72.8,
     99.2
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 64.0,
   "plain": 59.3,
   "kgrep": 48.2,
   "ripgrep": 86.0,
   "memory": {
    "bgrep": [
     11.8,
     94.5
    ],
    "plain": [
     11.8,
     113.0
    ],
    "kgrep": [
     15.5,
     18.1
    ],
    "ripgrep": [
     71.0,
     74.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "word",
   "bgrep": 60.0,
   "plain": 58.6,
   "kgrep": 45.6,
   "ripgrep": 85.2,
   "memory": {
    "bgrep": [
     11.5,
     94.1
    ],
    "plain": [
     11.3,
     87.3
    ],
    "kgrep": [
     15.3,
     17.8
    ],
    "ripgrep": [
     71.1,
     74.5
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 68.0,
   "plain": 65.1,
   "kgrep": 52.0,
   "ripgrep": 291.3,
   "memory": {
    "bgrep": [
     12.1,
     80.7
    ],
    "plain": [
     11.4,
     82.7
    ],
    "kgrep": [
     15.5,
     18.5
    ],
    "ripgrep": [
     67.2,
     70.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 64.7,
   "plain": 66.3,
   "kgrep": 52.6,
   "ripgrep": 291.7,
   "memory": {
    "bgrep": [
     11.9,
     80.0
    ],
    "plain": [
     11.5,
     85.4
    ],
    "kgrep": [
     15.2,
     18.5
    ],
    "ripgrep": [
     61.3,
     64.4
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 65.4,
   "plain": 61.8,
   "kgrep": 48.2,
   "ripgrep": 90.4,
   "memory": {
    "bgrep": [
     12.2,
     90.8
    ],
    "plain": [
     11.6,
     94.0
    ],
    "kgrep": [
     15.5,
     18.1
    ],
    "ripgrep": [
     69.3,
     72.5
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 63.0,
   "plain": 59.1,
   "kgrep": 47.9,
   "ripgrep": 85.4,
   "memory": {
    "bgrep": [
     12.1,
     87.1
    ],
    "plain": [
     11.4,
     84.9
    ],
    "kgrep": [
     15.3,
     18.0
    ],
    "ripgrep": [
     67.1,
     70.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 369.3,
   "plain": 345.2,
   "kgrep": 112.3,
   "ripgrep": 355.5,
   "memory": {
    "bgrep": [
     11.0,
     100.7
    ],
    "plain": [
     11.7,
     107.3
    ],
    "kgrep": [
     18.7,
     21.0
    ],
    "ripgrep": [
     72.7,
     76.0
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 354.3,
   "plain": 335.8,
   "kgrep": 105.6,
   "ripgrep": 354.9,
   "memory": {
    "bgrep": [
     11.0,
     103.8
    ],
    "plain": [
     11.3,
     94.7
    ],
    "kgrep": [
     18.6,
     21.3
    ],
    "ripgrep": [
     65.1,
     68.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 90.1,
   "plain": 85.0,
   "kgrep": 66.5,
   "ripgrep": 136.4,
   "memory": {
    "bgrep": [
     11.7,
     95.9
    ],
    "plain": [
     11.4,
     84.5
    ],
    "kgrep": [
     15.6,
     18.3
    ],
    "ripgrep": [
     69.1,
     72.5
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 104.0,
   "plain": 97.2,
   "kgrep": 83.5,
   "ripgrep": 170.9,
   "memory": {
    "bgrep": [
     11.7,
     101.1
    ],
    "plain": [
     11.4,
     92.2
    ],
    "kgrep": [
     15.0,
     17.8
    ],
    "ripgrep": [
     67.2,
     70.5
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 73.0,
   "plain": 70.7,
   "kgrep": 40.0,
   "ripgrep": 108.5,
   "memory": {
    "bgrep": [
     1.7,
     6.3
    ],
    "plain": [
     1.7,
     5.1
    ],
    "kgrep": [
     2.8,
     5.8
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 78.9,
   "plain": 80.8,
   "kgrep": 41.2,
   "ripgrep": 215.8,
   "memory": {
    "bgrep": [
     1.7,
     6.2
    ],
    "plain": [
     1.6,
     5.5
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     7.9
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 103.1,
   "plain": 84.8,
   "kgrep": 57.0,
   "ripgrep": 174.9,
   "memory": {
    "bgrep": [
     3.1,
     7.4
    ],
    "plain": [
     3.1,
     6.6
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 98.7,
   "plain": 90.9,
   "kgrep": 47.2,
   "ripgrep": 374.0,
   "memory": {
    "bgrep": [
     1.7,
     6.2
    ],
    "plain": [
     1.7,
     5.5
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 113.7,
   "plain": 94.8,
   "kgrep": 58.6,
   "ripgrep": 435.5,
   "memory": {
    "bgrep": [
     3.1,
     7.4
    ],
    "plain": [
     3.2,
     6.7
    ],
    "kgrep": [
     2.9,
     6.2
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 100.9,
   "plain": 98.4,
   "kgrep": 51.9,
   "ripgrep": 179.7,
   "memory": {
    "bgrep": [
     3.2,
     7.7
    ],
    "plain": [
     3.2,
     6.8
    ],
    "kgrep": [
     2.8,
     6.3
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 81.6,
   "plain": 88.4,
   "kgrep": 56.2,
   "ripgrep": 179.2,
   "memory": {
    "bgrep": [
     3.1,
     7.6
    ],
    "plain": [
     3.1,
     6.8
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 119.3,
   "plain": 124.6,
   "kgrep": 62.8,
   "ripgrep": 419.1,
   "memory": {
    "bgrep": [
     3.1,
     7.7
    ],
    "plain": [
     3.2,
     7.0
    ],
    "kgrep": [
     2.9,
     6.1
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 118.8,
   "plain": 106.0,
   "kgrep": 48.6,
   "ripgrep": 486.4,
   "memory": {
    "bgrep": [
     1.7,
     6.3
    ],
    "plain": [
     1.7,
     5.6
    ],
    "kgrep": [
     2.8,
     6.3
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate casei",
   "bgrep": 168.1,
   "plain": 173.6,
   "kgrep": 79.6,
   "ripgrep": 578.7,
   "memory": {
    "bgrep": [
     3.1,
     7.6
    ],
    "plain": [
     3.2,
     7.0
    ],
    "kgrep": [
     2.9,
     6.2
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words",
   "bgrep": 94.7,
   "plain": 96.0,
   "kgrep": 55.3,
   "ripgrep": 187.1,
   "memory": {
    "bgrep": [
     3.3,
     7.7
    ],
    "plain": [
     3.1,
     7.1
    ],
    "kgrep": [
     2.9,
     6.4
    ],
    "ripgrep": [
     4.3,
     1555.4
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "surrounding words (ASCII)",
   "bgrep": 102.5,
   "plain": 103.8,
   "kgrep": 51.8,
   "ripgrep": 177.6,
   "memory": {
    "bgrep": [
     2.9,
     7.7
    ],
    "plain": [
     3.0,
     6.6
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 551.6,
   "plain": 539.6,
   "kgrep": 132.5,
   "ripgrep": 2405.7,
   "memory": {
    "bgrep": [
     2.8,
     7.4
    ],
    "plain": [
     2.9,
     6.7
    ],
    "kgrep": [
     3.1,
     6.4
    ],
    "ripgrep": [
     12.0,
     1562.8
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 541.5,
   "plain": 506.7,
   "kgrep": 125.2,
   "ripgrep": 2365.6,
   "memory": {
    "bgrep": [
     2.8,
     7.3
    ],
    "plain": [
     2.8,
     6.6
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1555.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 77.7,
   "plain": 71.2,
   "kgrep": 40.0,
   "ripgrep": 110.2,
   "memory": {
    "bgrep": [
     1.7,
     6.4
    ],
    "plain": [
     1.7,
     5.3
    ],
    "kgrep": [
     2.8,
     5.7
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (no mmap)",
   "bgrep": 79.8,
   "plain": 74.7,
   "kgrep": 40.1,
   "ripgrep": 219.1,
   "memory": {
    "bgrep": [
     1.7,
     6.1
    ],
    "plain": [
     1.7,
     5.4
    ],
    "kgrep": [
     2.8,
     5.8
    ],
    "ripgrep": [
     4.3,
     7.9
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 87.1,
   "plain": 83.5,
   "kgrep": 56.6,
   "ripgrep": 180.7,
   "memory": {
    "bgrep": [
     3.0,
     7.5
    ],
    "plain": [
     3.1,
     6.8
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 263.3,
   "plain": 195.0,
   "kgrep": 87.9,
   "ripgrep": 345.3,
   "memory": {
    "bgrep": [
     1.7,
     6.1
    ],
    "plain": [
     1.7,
     5.3
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei (lines)",
   "bgrep": 304.3,
   "plain": 208.2,
   "kgrep": 95.6,
   "ripgrep": 397.8,
   "memory": {
    "bgrep": [
     3.0,
     7.5
    ],
    "plain": [
     3.1,
     6.9
    ],
    "kgrep": [
     2.8,
     6.1
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 25598.1,
   "plain": 22317.1,
   "kgrep": 58.1,
   "ripgrep": 187.7,
   "memory": {
    "bgrep": [
     3.2,
     7.7
    ],
    "plain": [
     3.2,
     6.8
    ],
    "kgrep": [
     2.9,
     6.2
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 107.0,
   "plain": 96.2,
   "kgrep": 58.7,
   "ripgrep": 198.9,
   "memory": {
    "bgrep": [
     3.1,
     7.6
    ],
    "plain": [
     3.1,
     6.5
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 677.1,
   "plain": 601.3,
   "kgrep": 84.7,
   "ripgrep": 467.3,
   "memory": {
    "bgrep": [
     3.1,
     7.4
    ],
    "plain": [
     3.1,
     6.8
    ],
    "kgrep": [
     2.8,
     6.1
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate",
   "bgrep": 618.8,
   "plain": 557.0,
   "kgrep": 80.4,
   "ripgrep": 433.0,
   "memory": {
    "bgrep": [
     1.7,
     6.4
    ],
    "plain": [
     1.7,
     5.6
    ],
    "kgrep": [
     2.8,
     6.3
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 5969.5,
   "plain": 4904.6,
   "kgrep": 257.7,
   "ripgrep": 1548.6,
   "memory": {
    "bgrep": [
     3.1,
     7.5
    ],
    "plain": [
     3.2,
     7.0
    ],
    "kgrep": [
     2.9,
     6.3
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2402.7,
   "plain": 2383.9,
   "kgrep": 56.5,
   "ripgrep": 198.8,
   "memory": {
    "bgrep": [
     3.3,
     7.8
    ],
    "plain": [
     3.0,
     6.7
    ],
    "kgrep": [
     2.9,
     6.4
    ],
    "ripgrep": [
     4.3,
     1643.4
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1428.8,
   "plain": 1398.1,
   "kgrep": 131.1,
   "ripgrep": 2604.3,
   "memory": {
    "bgrep": [
     2.8,
     7.5
    ],
    "plain": [
     2.9,
     6.7
    ],
    "kgrep": [
     3.1,
     6.6
    ],
    "ripgrep": [
     12.0,
     1650.9
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1171.9,
   "plain": 1171.4,
   "kgrep": 136.6,
   "ripgrep": 2441.4,
   "memory": {
    "bgrep": [
     2.3,
     7.0
    ],
    "plain": [
     2.2,
     6.3
    ],
    "kgrep": [
     2.9,
     6.3
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  }
 ]
};
