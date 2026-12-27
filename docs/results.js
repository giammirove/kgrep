const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 14.42,
   "kgrep": 13.19,
   "ripgrep": 22.39
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 45.62,
   "kgrep": 41.79,
   "ripgrep": 116.99
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 16.04,
   "kgrep": 13.61,
   "ripgrep": 67.32
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 36.4,
   "kgrep": 33.94,
   "ripgrep": 169.94
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 29.17,
   "kgrep": 27.08,
   "ripgrep": 36.08
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 20.1,
   "kgrep": 18.36,
   "ripgrep": 21.68
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 130.51,
   "kgrep": 119.57,
   "ripgrep": 114.97
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 27.47,
   "kgrep": 26.8,
   "ripgrep": 36.45
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.31,
   "kgrep": 9.38,
   "ripgrep": 21.12
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 61.7,
   "kgrep": 58.87,
   "ripgrep": 89.96
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 23.11,
   "kgrep": 18.52,
   "ripgrep": 87.93
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 79.63,
   "kgrep": 80.72,
   "ripgrep": 192.38
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.74,
   "kgrep": 0.64,
   "ripgrep": 1.54
  }
 ]
};
