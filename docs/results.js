const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 14.25,
   "kgrep": 12.39,
   "ripgrep": 19.38
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 43.22,
   "kgrep": 41.13,
   "ripgrep": 112.38
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 15.73,
   "kgrep": 13.4,
   "ripgrep": 59.69
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 35.8,
   "kgrep": 32.91,
   "ripgrep": 156.07
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 28.01,
   "kgrep": 24.79,
   "ripgrep": 33.55
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 19.59,
   "kgrep": 17.65,
   "ripgrep": 19.79
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 122.92,
   "kgrep": 112.56,
   "ripgrep": 111.84
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 25.19,
   "kgrep": 23.65,
   "ripgrep": 32.8
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.06,
   "kgrep": 9.33,
   "ripgrep": 20.02
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 54.4,
   "kgrep": 54.29,
   "ripgrep": 83.94
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 23.04,
   "kgrep": 17.4,
   "ripgrep": 82.05
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 77.87,
   "kgrep": 77.25,
   "ripgrep": 180.76
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.72,
   "kgrep": 0.68,
   "ripgrep": 1.74
  }
 ]
};
