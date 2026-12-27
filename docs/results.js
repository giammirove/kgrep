const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 13.88,
   "kgrep": 12.7,
   "ripgrep": 21.42,
   "memory": {
    "bgrep": [
     1.5,
     6.1
    ],
    "kgrep": [
     1.5,
     5.3
    ],
    "ripgrep": [
     4.3,
     265.7
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 45.22,
   "kgrep": 41.34,
   "ripgrep": 107.4,
   "memory": {
    "bgrep": [
     1.6,
     6.5
    ],
    "kgrep": [
     1.6,
     5.6
    ],
    "ripgrep": [
     4.3,
     265.7
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 16.07,
   "kgrep": 13.23,
   "ripgrep": 74.38,
   "memory": {
    "bgrep": [
     1.5,
     6.1
    ],
    "kgrep": [
     1.5,
     5.3
    ],
    "ripgrep": [
     4.3,
     265.7
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 37.24,
   "kgrep": 32.09,
   "ripgrep": 147.2,
   "memory": {
    "bgrep": [
     1.5,
     6.2
    ],
    "kgrep": [
     1.5,
     5.5
    ],
    "ripgrep": [
     4.3,
     265.7
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 27.43,
   "kgrep": 25.7,
   "ripgrep": 34.25,
   "memory": {
    "bgrep": [
     2.1,
     6.8
    ],
    "kgrep": [
     2.1,
     6.1
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 19.79,
   "kgrep": 17.99,
   "ripgrep": 20.72,
   "memory": {
    "bgrep": [
     0.3,
     262.8
    ],
    "kgrep": [
     0.5,
     262.3
    ],
    "ripgrep": [
     4.3,
     265.7
    ]
   }
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 119.09,
   "kgrep": 109.45,
   "ripgrep": 108.53,
   "memory": {
    "bgrep": [
     0.4,
     263.3
    ],
    "kgrep": [
     0.6,
     262.8
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 24.94,
   "kgrep": 26.04,
   "ripgrep": 34.83,
   "memory": {
    "bgrep": [
     0.4,
     263.1
    ],
    "kgrep": [
     0.6,
     262.7
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.24,
   "kgrep": 8.92,
   "ripgrep": 20.36,
   "memory": {
    "bgrep": [
     8.7,
     12.2
    ],
    "kgrep": [
     8.8,
     11.6
    ],
    "ripgrep": [
     72.6,
     76.1
    ]
   }
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 55.19,
   "kgrep": 54.69,
   "ripgrep": 80.95,
   "memory": {
    "bgrep": [
     0.9,
     5.7
    ],
    "kgrep": [
     1.1,
     5.2
    ],
    "ripgrep": [
     4.4,
     7.9
    ]
   }
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 24.14,
   "kgrep": 17.63,
   "ripgrep": 84.38,
   "memory": {
    "bgrep": [
     14.5,
     18.2
    ],
    "kgrep": [
     17.4,
     20.1
    ],
    "ripgrep": [
     4.3,
     7.9
    ]
   }
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 75.68,
   "kgrep": 75.96,
   "ripgrep": 173.09,
   "memory": {
    "bgrep": [
     0.8,
     5.6
    ],
    "kgrep": [
     0.9,
     5.1
    ],
    "ripgrep": [
     10.3,
     13.9
    ]
   }
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.8,
   "kgrep": 0.63,
   "ripgrep": 1.58,
   "memory": {
    "bgrep": [
     0.3,
     5.0
    ],
    "kgrep": [
     0.5,
     4.2
    ],
    "ripgrep": [
     4.3,
     7.9
    ]
   }
  }
 ]
};
