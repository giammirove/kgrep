const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 14.1,
   "kgrep": 12.58,
   "ripgrep": 19.87
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 42.81,
   "kgrep": 40.67,
   "ripgrep": 108.65
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 14.8,
   "kgrep": 13.23,
   "ripgrep": 59.29
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 32.54,
   "kgrep": 32.76,
   "ripgrep": 150.36
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 26.48,
   "kgrep": 26.18,
   "ripgrep": 33.22
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 18.71,
   "kgrep": 17.84,
   "ripgrep": 20.1
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 115.29,
   "kgrep": 110.49,
   "ripgrep": 106.72
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 25.12,
   "kgrep": 24.69,
   "ripgrep": 34.07
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.11,
   "kgrep": 9.91,
   "ripgrep": 19.99
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 55.76,
   "kgrep": 55.69,
   "ripgrep": 82.04
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 22.57,
   "kgrep": 19.81,
   "ripgrep": 81.07
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 75.02,
   "kgrep": 76.82,
   "ripgrep": 173.37
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.72,
   "kgrep": 0.87,
   "ripgrep": 1.5
  }
 ]
};
