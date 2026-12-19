# Submissions

Write your own solutions here, then grade them with:

```bash
python3 grader/grade.py grade --track easy_medium
python3 grader/grade.py grade --track hard
python3 grader/grade.py grade --problem 42
```

## Structure

```
submissions/
  hard/
    p0004_median_of_two_sorted_arrays.rs
    ...
  easy_medium/
    p0001_two_sum.rs
    p0146_lru_cache.rs
    ...
```

Create skeletons with `python3 grader/grade.py init --track hard` (or `easy_medium`, or `--problem <number|id>`). Replace `todo!()` bodies; keep public names/signatures. Full instructions, rules per problem kind, and hints: [`../grader/README.md`](../grader/README.md).

If you prefer not to commit your attempts, add `*.rs` under this folder to `.git/info/exclude` or your global gitignore — the repo ships only this README here.
