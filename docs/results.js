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
   "ripgrep": 19.5
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 45.27,
   "kgrep": 43.72,
   "ripgrep": 112.09
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 15.13,
   "kgrep": 13.0,
   "ripgrep": 61.28
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 36.7,
   "kgrep": 32.9,
   "ripgrep": 155.88
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 29.11,
   "kgrep": 24.47,
   "ripgrep": 32.71
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 19.58,
   "kgrep": 17.48,
   "ripgrep": 20.44
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 120.84,
   "kgrep": 112.12,
   "ripgrep": 113.37
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 25.22,
   "kgrep": 24.61,
   "ripgrep": 32.79
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 9.98,
   "kgrep": 9.04,
   "ripgrep": 20.22
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 56.52,
   "kgrep": 55.31,
   "ripgrep": 83.96
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 22.61,
   "kgrep": 17.61,
   "ripgrep": 84.06
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 75.94,
   "kgrep": 76.25,
   "ripgrep": 176.5
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.72,
   "kgrep": 0.68,
   "ripgrep": 1.56
  }
 ]
};
