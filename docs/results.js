const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 14.27,
   "kgrep": 12.71,
   "ripgrep": 19.62
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 47.3,
   "kgrep": 42.39,
   "ripgrep": 114.46
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 15.17,
   "kgrep": 13.35,
   "ripgrep": 63.01
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 36.77,
   "kgrep": 33.85,
   "ripgrep": 157.91
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 27.86,
   "kgrep": 25.79,
   "ripgrep": 34.33
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 19.04,
   "kgrep": 17.04,
   "ripgrep": 20.23
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 130.92,
   "kgrep": 119.95,
   "ripgrep": 118.58
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 24.96,
   "kgrep": 26.34,
   "ripgrep": 33.24
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.1,
   "kgrep": 9.18,
   "ripgrep": 20.72
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 53.64,
   "kgrep": 56.05,
   "ripgrep": 84.35
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 23.01,
   "kgrep": 18.33,
   "ripgrep": 85.1
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 79.26,
   "kgrep": 78.68,
   "ripgrep": 176.91
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.72,
   "kgrep": 0.68,
   "ripgrep": 1.52
  }
 ]
};
