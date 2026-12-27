const RESULTS = {
 "cpu": "Intel(R) Core(TM) Ultra 7 155H",
 "threads": 22,
 "date": "2026-12-27",
 "runs": 11,
 "rows": [
  {
   "group": "256 MB log, all threads",
   "name": "count a word",
   "bgrep": 14.18,
   "kgrep": 13.4,
   "ripgrep": 20.27
  },
  {
   "group": "256 MB log, all threads",
   "name": "count a regex",
   "bgrep": 45.48,
   "kgrep": 40.38,
   "ripgrep": 117.8
  },
  {
   "group": "256 MB log, all threads",
   "name": "count, ignore case",
   "bgrep": 14.78,
   "kgrep": 13.31,
   "ripgrep": 51.75
  },
  {
   "group": "256 MB log, all threads",
   "name": "count any of 4 words",
   "bgrep": 38.34,
   "kgrep": 35.54,
   "ripgrep": 177.18
  },
  {
   "group": "256 MB log, all threads",
   "name": "print matching lines",
   "bgrep": 28.89,
   "kgrep": 26.9,
   "ripgrep": 34.82
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a word",
   "bgrep": 19.03,
   "kgrep": 18.12,
   "ripgrep": 19.79
  },
  {
   "group": "256 MB log, one thread",
   "name": "count a regex",
   "bgrep": 133.76,
   "kgrep": 123.45,
   "ripgrep": 119.06
  },
  {
   "group": "256 MB log, one thread",
   "name": "print matching lines",
   "bgrep": 26.16,
   "kgrep": 25.79,
   "ripgrep": 36.11
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "all threads",
   "bgrep": 10.29,
   "kgrep": 9.53,
   "ripgrep": 20.02
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "one thread",
   "bgrep": 58.9,
   "kgrep": 60.95,
   "ripgrep": 90.7
  },
  {
   "group": "Source tree, 8,000 files",
   "name": "sorted by path",
   "bgrep": 21.49,
   "kgrep": 18.09,
   "ripgrep": 91.2
  },
  {
   "group": "Other",
   "name": "search inside gzip",
   "bgrep": 81.29,
   "kgrep": 82.78,
   "ripgrep": 186.95
  },
  {
   "group": "Other",
   "name": "startup (empty input)",
   "bgrep": 0.85,
   "kgrep": 0.79,
   "ripgrep": 1.8
  }
 ]
};
