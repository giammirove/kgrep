const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-28",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 13.45,
   "kgrep": 12.37,
   "ripgrep": 21.9,
   "memory": {
    "bgrep": [
     1.5,
     6.0
    ],
    "kgrep": [
     1.5,
     5.4
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 45.58,
   "kgrep": 42.3,
   "ripgrep": 110.52,
   "memory": {
    "bgrep": [
     1.6,
     6.4
    ],
    "kgrep": [
     1.6,
     5.8
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 16.42,
   "kgrep": 13.51,
   "ripgrep": 66.8,
   "memory": {
    "bgrep": [
     1.5,
     6.0
    ],
    "kgrep": [
     1.5,
     5.4
    ],
    "ripgrep": [
     4.3,
     265.5
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 36.16,
   "kgrep": 34.25,
   "ripgrep": 150.27,
   "memory": {
    "bgrep": [
     1.5,
     6.0
    ],
    "kgrep": [
     1.5,
     5.4
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 26.81,
   "kgrep": 24.52,
   "ripgrep": 33.24,
   "memory": {
    "bgrep": [
     2.1,
     6.7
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
   "bgrep": 20.43,
   "kgrep": 18.11,
   "ripgrep": 21.59,
   "memory": {
    "bgrep": [
     0.3,
     262.8
    ],
    "kgrep": [
     0.5,
     262.4
    ],
    "ripgrep": [
     4.3,
     265.6
    ]
   }
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 122.4,
   "kgrep": 112.0,
   "ripgrep": 109.34,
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
   "bgrep": 26.3,
   "kgrep": 24.87,
   "ripgrep": 35.34,
   "memory": {
    "bgrep": [
     0.4,
     263.1
    ],
    "kgrep": [
     0.6,
     262.5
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
   "bgrep": 10.69,
   "kgrep": 9.69,
   "ripgrep": 21.36,
   "memory": {
    "bgrep": [
     8.9,
     12.7
    ],
    "kgrep": [
     8.7,
     11.5
    ],
    "ripgrep": [
     62.7,
     66.2
    ]
   }
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 64.62,
   "kgrep": 61.96,
   "ripgrep": 89.92,
   "memory": {
    "bgrep": [
     0.9,
     5.5
    ],
    "kgrep": [
     1.1,
     5.5
    ],
    "ripgrep": [
     4.4,
     7.8
    ]
   }
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 24.76,
   "kgrep": 22.46,
   "ripgrep": 92.34,
   "memory": {
    "bgrep": [
     14.2,
     18.0
    ],
    "kgrep": [
     17.9,
     20.8
    ],
    "ripgrep": [
     4.3,
     7.8
    ]
   }
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 73.72,
   "kgrep": 75.69,
   "ripgrep": 171.42,
   "memory": {
    "bgrep": [
     0.8,
     5.5
    ],
    "kgrep": [
     0.9,
     5.1
    ],
    "ripgrep": [
     10.3,
     13.8
    ]
   }
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.9,
   "kgrep": 0.72,
   "ripgrep": 1.75,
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
     7.8
    ]
   }
  }
 ]
};
