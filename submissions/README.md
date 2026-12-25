# Submissions

Write your own solutions here, then grade them with:

```bash
./grader/grade grade --track easy_medium
./grader/grade grade --track hard
./grader/grade grade --problem 42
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

Create skeletons with `./grader/grade init --track hard` (or `easy_medium`, or `--problem <number|id>`). Replace `todo!()` bodies; keep public names/signatures. Full instructions, rules per problem kind, and hints: [`../grader/README.md`](../grader/README.md).

## 200-Project Master Catalogue Submissions

Project core-module attempts live under `submissions/catalogue/<tier>/<id>.rs`. Scaffold and grade them with:

```bash
./catalogue/project_grader/pgrade init --project 0.07
./catalogue/project_grader/pgrade grade --project 0.07
./catalogue/project_grader/pgrade dashboard
```

See [`../catalogue/README.md`](../catalogue/README.md) for all 200 projects, guides, hints, and exercises.

If you prefer not to commit your attempts, add `*.rs` under this folder to `.git/info/exclude` or your global gitignore — the repo ships only this README here.
