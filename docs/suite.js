const SUITE = {
 "runs": 11,
 "rows": [
  {
   "group": "Linux source code",
   "name": "literal default",
   "bgrep": 59.5,
   "plain": 59.7,
   "kgrep": 44.2,
   "ripgrep": 80.0,
   "memory": {
    "bgrep": [
     12.1,
     77.6
    ],
    "plain": [
     11.2,
     80.6
    ],
    "kgrep": [
     15.2,
     17.9
    ],
    "ripgrep": [
     71.0,
     74.1
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal",
   "bgrep": 59.3,
   "plain": 59.2,
   "kgrep": 44.5,
   "ripgrep": 83.7,
   "memory": {
    "bgrep": [
     11.7,
     82.5
    ],
    "plain": [
     11.4,
     86.3
    ],
    "kgrep": [
     13.9,
     16.3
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
   "bgrep": 59.5,
   "plain": 55.4,
   "kgrep": 44.9,
   "ripgrep": 583.0,
   "memory": {
    "bgrep": [
     11.7,
     101.9
    ],
    "plain": [
     11.4,
     91.7
    ],
    "kgrep": [
     14.5,
     17.2
    ],
    "ripgrep": [
     68.8,
     95.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal casei",
   "bgrep": 67.3,
   "plain": 61.2,
   "kgrep": 49.9,
   "ripgrep": 95.1,
   "memory": {
    "bgrep": [
     11.6,
     94.4
    ],
    "plain": [
     11.2,
     90.9
    ],
    "kgrep": [
     15.5,
     18.5
    ],
    "ripgrep": [
     61.3,
     64.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "literal casei (mmap)",
   "bgrep": 67.7,
   "plain": 64.6,
   "kgrep": 53.3,
   "ripgrep": 629.0,
   "memory": {
    "bgrep": [
     11.8,
     91.0
    ],
    "plain": [
     11.1,
     104.6
    ],
    "kgrep": [
     15.4,
     18.0
    ],
    "ripgrep": [
     68.9,
     95.0
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "re literal suffix",
   "bgrep": 83.0,
   "plain": 79.1,
   "kgrep": 60.2,
   "ripgrep": 120.9,
   "memory": {
    "bgrep": [
     11.9,
     86.1
    ],
    "plain": [
     11.5,
     77.5
    ],
    "kgrep": [
     15.1,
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
   "bgrep": 81.0,
   "plain": 77.1,
   "kgrep": 58.9,
   "ripgrep": 117.9,
   "memory": {
    "bgrep": [
     11.7,
     85.5
    ],
    "plain": [
     11.4,
     91.6
    ],
    "kgrep": [
     14.7,
     17.6
    ],
    "ripgrep": [
     71.1,
     74.3
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode greek",
   "bgrep": 68.2,
   "plain": 64.7,
   "kgrep": 54.2,
   "ripgrep": 340.7,
   "memory": {
    "bgrep": [
     11.8,
     96.7
    ],
    "plain": [
     11.4,
     101.4
    ],
    "kgrep": [
     15.0,
     17.7
    ],
    "ripgrep": [
     67.2,
     70.2
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode greek casei",
   "bgrep": 69.3,
   "plain": 64.4,
   "kgrep": 55.9,
   "ripgrep": 336.9,
   "memory": {
    "bgrep": [
     11.9,
     82.1
    ],
    "plain": [
     11.3,
     99.4
    ],
    "kgrep": [
     15.2,
     18.1
    ],
    "ripgrep": [
     71.1,
     74.2
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode word",
   "bgrep": 77.8,
   "plain": 74.4,
   "kgrep": 55.5,
   "ripgrep": 114.6,
   "memory": {
    "bgrep": [
     11.9,
     85.9
    ],
    "plain": [
     11.9,
     99.0
    ],
    "kgrep": [
     15.4,
     17.9
    ],
    "ripgrep": [
     65.4,
     68.5
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "unicode word (ASCII)",
   "bgrep": 82.1,
   "plain": 75.9,
   "kgrep": 60.8,
   "ripgrep": 118.6,
   "memory": {
    "bgrep": [
     11.7,
     84.8
    ],
    "plain": [
     11.4,
     98.6
    ],
    "kgrep": [
     13.2,
     16.2
    ],
    "ripgrep": [
     65.1,
     68.0
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "no literal",
   "bgrep": 366.6,
   "plain": 355.3,
   "kgrep": 115.9,
   "ripgrep": 369.9,
   "memory": {
    "bgrep": [
     10.9,
     109.5
    ],
    "plain": [
     11.5,
     86.6
    ],
    "kgrep": [
     17.8,
     20.5
    ],
    "ripgrep": [
     71.4,
     74.5
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "no literal (ASCII)",
   "bgrep": 369.0,
   "plain": 381.1,
   "kgrep": 110.5,
   "ripgrep": 379.2,
   "memory": {
    "bgrep": [
     10.6,
     95.3
    ],
    "plain": [
     11.2,
     99.0
    ],
    "kgrep": [
     18.8,
     21.4
    ],
    "ripgrep": [
     67.1,
     70.2
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "alternates",
   "bgrep": 88.4,
   "plain": 86.5,
   "kgrep": 67.1,
   "ripgrep": 137.1,
   "memory": {
    "bgrep": [
     11.8,
     93.4
    ],
    "plain": [
     11.4,
     91.7
    ],
    "kgrep": [
     14.8,
     17.9
    ],
    "ripgrep": [
     67.1,
     70.0
    ]
   }
  },
  {
   "group": "Linux source code",
   "name": "alternates casei",
   "bgrep": 104.4,
   "plain": 95.3,
   "kgrep": 82.8,
   "ripgrep": 169.4,
   "memory": {
    "bgrep": [
     11.3,
     92.6
    ],
    "plain": [
     11.2,
     69.5
    ],
    "kgrep": [
     14.8,
     17.8
    ],
    "ripgrep": [
     65.2,
     68.4
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal",
   "bgrep": 73.9,
   "plain": 73.4,
   "kgrep": 39.7,
   "ripgrep": 106.3,
   "memory": {
    "bgrep": [
     1.7,
     6.1
    ],
    "plain": [
     1.7,
     5.1
    ],
    "kgrep": [
     2.8,
     6.0
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (no mmap)",
   "bgrep": 72.2,
   "plain": 70.0,
   "kgrep": 39.6,
   "ripgrep": 197.1,
   "memory": {
    "bgrep": [
     1.7,
     6.1
    ],
    "plain": [
     1.6,
     5.4
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     7.8
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal (lines)",
   "bgrep": 79.1,
   "plain": 79.2,
   "kgrep": 54.2,
   "ripgrep": 168.8,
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
     6.0
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei",
   "bgrep": 83.7,
   "plain": 81.5,
   "kgrep": 44.6,
   "ripgrep": 378.6,
   "memory": {
    "bgrep": [
     1.7,
     5.9
    ],
    "plain": [
     1.7,
     5.1
    ],
    "kgrep": [
     2.8,
     5.9
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal casei (lines)",
   "bgrep": 94.7,
   "plain": 91.6,
   "kgrep": 59.2,
   "ripgrep": 395.7,
   "memory": {
    "bgrep": [
     3.1,
     7.6
    ],
    "plain": [
     3.2,
     6.9
    ],
    "kgrep": [
     2.8,
     6.1
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word (ASCII)",
   "bgrep": 84.3,
   "plain": 80.5,
   "kgrep": 54.3,
   "ripgrep": 172.7,
   "memory": {
    "bgrep": [
     3.2,
     7.8
    ],
    "plain": [
     3.2,
     7.0
    ],
    "kgrep": [
     2.8,
     6.4
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "literal word",
   "bgrep": 83.2,
   "plain": 81.5,
   "kgrep": 57.6,
   "ripgrep": 176.9,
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
     5.8
    ],
    "ripgrep": [
     4.3,
     1555.1
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate (lines)",
   "bgrep": 102.4,
   "plain": 103.2,
   "kgrep": 60.7,
   "ripgrep": 406.2,
   "memory": {
    "bgrep": [
     3.1,
     7.7
    ],
    "plain": [
     3.2,
     7.1
    ],
    "kgrep": [
     2.8,
     6.1
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "alternate",
   "bgrep": 97.7,
   "plain": 97.5,
   "kgrep": 48.5,
   "ripgrep": 444.4,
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
   "name": "alternate casei",
   "bgrep": 155.1,
   "plain": 162.3,
   "kgrep": 83.1,
   "ripgrep": 566.5,
   "memory": {
    "bgrep": [
     3.1,
     7.6
    ],
    "plain": [
     3.2,
     7.1
    ],
    "kgrep": [
     2.9,
     6.4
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
   "bgrep": 87.0,
   "plain": 86.6,
   "kgrep": 57.4,
   "ripgrep": 186.9,
   "memory": {
    "bgrep": [
     3.0,
     7.7
    ],
    "plain": [
     3.1,
     6.9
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
   "name": "surrounding words (ASCII)",
   "bgrep": 88.2,
   "plain": 84.4,
   "kgrep": 57.4,
   "ripgrep": 189.6,
   "memory": {
    "bgrep": [
     3.2,
     7.9
    ],
    "plain": [
     3.0,
     6.8
    ],
    "kgrep": [
     2.8,
     6.4
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal",
   "bgrep": 570.9,
   "plain": 539.4,
   "kgrep": 146.6,
   "ripgrep": 2456.5,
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
     3.0,
     6.7
    ],
    "ripgrep": [
     12.0,
     1562.9
    ]
   }
  },
  {
   "group": "English subtitles, 1.6 GB",
   "name": "no literal (ASCII)",
   "bgrep": 543.8,
   "plain": 525.2,
   "kgrep": 139.9,
   "ripgrep": 2399.9,
   "memory": {
    "bgrep": [
     2.8,
     7.5
    ],
    "plain": [
     2.8,
     6.5
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1555.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal",
   "bgrep": 74.7,
   "plain": 73.8,
   "kgrep": 39.3,
   "ripgrep": 113.7,
   "memory": {
    "bgrep": [
     1.7,
     5.9
    ],
    "plain": [
     1.7,
     5.1
    ],
    "kgrep": [
     2.8,
     5.9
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
   "bgrep": 72.7,
   "plain": 74.5,
   "kgrep": 40.7,
   "ripgrep": 219.9,
   "memory": {
    "bgrep": [
     1.7,
     6.2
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
     7.8
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal (lines)",
   "bgrep": 82.0,
   "plain": 85.4,
   "kgrep": 59.1,
   "ripgrep": 188.0,
   "memory": {
    "bgrep": [
     3.0,
     7.5
    ],
    "plain": [
     3.1,
     6.6
    ],
    "kgrep": [
     2.8,
     5.8
    ],
    "ripgrep": [
     4.3,
     1643.1
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal casei",
   "bgrep": 252.7,
   "plain": 175.0,
   "kgrep": 86.5,
   "ripgrep": 334.0,
   "memory": {
    "bgrep": [
     1.7,
     6.2
    ],
    "plain": [
     1.7,
     5.3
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
   "name": "literal casei (lines)",
   "bgrep": 275.8,
   "plain": 188.4,
   "kgrep": 95.2,
   "ripgrep": 406.2,
   "memory": {
    "bgrep": [
     3.1,
     7.4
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
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word (ASCII)",
   "bgrep": 27561.0,
   "plain": 24255.3,
   "kgrep": 58.4,
   "ripgrep": 183.6,
   "memory": {
    "bgrep": [
     3.2,
     7.8
    ],
    "plain": [
     3.2,
     6.7
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "literal word",
   "bgrep": 88.9,
   "plain": 85.9,
   "kgrep": 61.4,
   "ripgrep": 195.7,
   "memory": {
    "bgrep": [
     3.0,
     7.4
    ],
    "plain": [
     3.1,
     6.6
    ],
    "kgrep": [
     2.8,
     5.8
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate (lines)",
   "bgrep": 652.0,
   "plain": 601.8,
   "kgrep": 79.2,
   "ripgrep": 516.6,
   "memory": {
    "bgrep": [
     3.1,
     7.7
    ],
    "plain": [
     3.1,
     6.8
    ],
    "kgrep": [
     2.8,
     6.4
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
   "bgrep": 630.9,
   "plain": 570.2,
   "kgrep": 69.8,
   "ripgrep": 417.2,
   "memory": {
    "bgrep": [
     1.7,
     6.2
    ],
    "plain": [
     1.7,
     5.6
    ],
    "kgrep": [
     2.8,
     6.0
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "alternate casei",
   "bgrep": 6622.3,
   "plain": 5410.9,
   "kgrep": 253.2,
   "ripgrep": 1789.2,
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
     2.9,
     6.1
    ],
    "ripgrep": [
     4.3,
     1643.1
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "surrounding words",
   "bgrep": 2482.2,
   "plain": 2524.7,
   "kgrep": 56.7,
   "ripgrep": 202.4,
   "memory": {
    "bgrep": [
     3.3,
     7.6
    ],
    "plain": [
     3.0,
     6.7
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1643.3
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal",
   "bgrep": 1319.5,
   "plain": 1351.8,
   "kgrep": 145.9,
   "ripgrep": 2571.7,
   "memory": {
    "bgrep": [
     2.8,
     7.4
    ],
    "plain": [
     2.9,
     6.5
    ],
    "kgrep": [
     3.1,
     6.6
    ],
    "ripgrep": [
     12.0,
     1650.7
    ]
   }
  },
  {
   "group": "Russian subtitles, 1.7 GB",
   "name": "no literal (ASCII)",
   "bgrep": 1059.1,
   "plain": 1031.2,
   "kgrep": 131.8,
   "ripgrep": 2327.5,
   "memory": {
    "bgrep": [
     2.3,
     7.0
    ],
    "plain": [
     2.2,
     6.2
    ],
    "kgrep": [
     2.9,
     6.5
    ],
    "ripgrep": [
     4.3,
     1643.2
    ]
   }
  }
 ]
};
