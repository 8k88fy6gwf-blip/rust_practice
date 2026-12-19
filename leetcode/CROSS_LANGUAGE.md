# Same Problem, Three Languages: C vs Python vs Rust

Side-by-side implementations for 10 representative Hard problems. The goal is fluency translating the same algorithm across three models:

- **C:** manual memory/pointers, fixed-width ints, no std collections, signed overflow UB.
- **Python:** dynamic lists/dicts, arbitrary-precision ints, exceptions, expressive but slower loops.
- **Rust:** ownership/borrowing, checked-by-default safety, strong typed collections, explicit casts/overflow behavior.

Use these to practice explaining language differences in interviews. (Full tested solutions are in `src/`; snippets below are condensed for readability.)

---

## 42. Trapping Rain Water

**C**
```c
#include <stdint.h>
int64_t trap(int *h, int n) {
    int l = 0, r = n - 1, lmax = 0, rmax = 0;
    int64_t water = 0;
    while (l < r) {
        if (h[l] <= h[r]) {
            if (h[l] > lmax) lmax = h[l];
            water += lmax - h[l];
            l++;
        } else {
            if (h[r] > rmax) rmax = h[r];
            water += rmax - h[r];
            r--;
        }
    }
    return water;
}
```
**Python**
```python
def trap(h: list[int]) -> int:
    l, r = 0, len(h) - 1
    lmax = rmax = water = 0
    while l < r:
        if h[l] <= h[r]:
            lmax = max(lmax, h[l])
            water += lmax - h[l]
            l += 1
        else:
            rmax = max(rmax, h[r])
            water += rmax - h[r]
            r -= 1
    return water
```
**Rust**
```rust
pub fn trap(h: &[i32]) -> i64 {
    let (mut l, mut r) = (0usize, h.len().saturating_sub(1));
    let (mut lmax, mut rmax, mut water) = (0i32, 0i32, 0i64);
    while l < r {
        if h[l] <= h[r] {
            lmax = lmax.max(h[l]);
            water += (lmax - h[l]) as i64;
            l += 1;
        } else {
            rmax = rmax.max(h[r]);
            water += (rmax - h[r]) as i64;
            r -= 1;
        }
    }
    water
}
```
**Takeaways:** C returns `int64_t` to avoid overflow; Python ints never overflow; Rust requires explicit `as i64` and `usize` indices (careful underflow). Two-pointer invariant is identical.

---

## 84. Largest Rectangle in Histogram

**C**
```c
#include <stdlib.h>
int largestRectangleArea(int *h, int n) {
    int *st = malloc(sizeof(int) * (n + 1));
    int top = 0, best = 0;
    for (int i = 0; i <= n; i++) {
        int cur = (i == n) ? 0 : h[i];
        while (top > 0 && h[st[top - 1]] > cur) {
            int height = h[st[--top]];
            int left = top == 0 ? 0 : st[top - 1] + 1;
            int area = height * (i - left);
            if (area > best) best = area;
        }
        st[top++] = i;
    }
    free(st);
    return best;
}
```
**Python**
```python
def largest_rectangle_area(h: list[int]) -> int:
    stack, best = [], 0
    for i, cur in enumerate(h + [0]):
        while stack and h[stack[-1]] > cur:
            height = h[stack.pop()]
            left = stack[-1] + 1 if stack else 0
            best = max(best, height * (i - left))
        stack.append(i)
    return best
```
**Rust**
```rust
pub fn largest_rectangle_area(h: &[i32]) -> i32 {
    let mut stack: Vec<usize> = Vec::new();
    let mut best = 0i32;
    for i in 0..=h.len() {
        let cur = if i == h.len() { 0 } else { h[i] };
        while let Some(&top) = stack.last() {
            if h[top] <= cur { break; }
            stack.pop();
            let height = h[top];
            let left = stack.last().map_or(0, |&j| j + 1);
            best = best.max(height * (i - left) as i32);
        }
        stack.push(i);
    }
    best
}
```
**Takeaways:** C manual `malloc/free` and stack array; Python sentinel list concatenation allocates; Rust `Vec` stack + `Option`/`last` avoids sentinel branch overflow. Same monotonic invariant.

---

## 72. Edit Distance

**C**
```c
#include <stdlib.h>
#include <string.h>
int minDistance(const char *a, const char *b) {
    int m = strlen(a), n = strlen(b);
    int *dp = malloc(sizeof(int) * (n + 1));
    for (int j = 0; j <= n; j++) dp[j] = j;
    for (int i = 1; i <= m; i++) {
        int prev = dp[0]; dp[0] = i;
        for (int j = 1; j <= n; j++) {
            int tmp = dp[j];
            int cost = a[i - 1] == b[j - 1] ? 0 : 1;
            int v = dp[j] + 1 < dp[j - 1] + 1 ? dp[j] + 1 : dp[j - 1] + 1;
            if (v > prev + cost) v = prev + cost;
            dp[j] = v; prev = tmp;
        }
    }
    int res = dp[n]; free(dp); return res;
}
```
**Python**
```python
def min_distance(a: str, b: str) -> int:
    m, n = len(a), len(b)
    dp = list(range(n + 1))
    for i in range(1, m + 1):
        prev_diag, dp[0] = dp[0], i
        for j in range(1, n + 1):
            old = dp[j]
            cost = 0 if a[i - 1] == b[j - 1] else 1
            dp[j] = min(dp[j] + 1, dp[j - 1] + 1, prev_diag + cost)
            prev_diag = old
    return dp[n]
```
**Rust**
```rust
pub fn min_distance(a: &str, b: &str) -> i32 {
    let n = b.len();
    let mut dp: Vec<i32> = (0..=n as i32).collect();
    for (i, ca) in a.bytes().enumerate() {
        let mut prev_diag = dp[0];
        dp[0] = i as i32 + 1;
        for (j, cb) in b.bytes().enumerate() {
            let old = dp[j + 1];
            let cost = if ca == cb { 0 } else { 1 };
            dp[j + 1] = (dp[j + 1] + 1)
                .min(dp[j] + 1)
                .min(prev_diag + cost);
            prev_diag = old;
        }
    }
    dp[n]
}
```
**Takeaways:** C strings are NUL-terminated byte arrays (`strlen`, no bounds); Python Unicode strings indexed by code point; Rust `bytes()` gives ASCII byte iteration with O(1) memory rolling row. Rolling row needs `prev_diag` saved before overwrite in all three.

---

## 239. Sliding Window Maximum

**C**
```c
#include <stdlib.h>
int *maxSlidingWindow(int *nums, int n, int k, int *outLen) {
    int *dq = malloc(sizeof(int) * n);
    int head = 0, tail = 0, oi = 0;
    int *out = malloc(sizeof(int) * (n - k + 1));
    for (int i = 0; i < n; i++) {
        while (head < tail && dq[head] <= i - k) head++;
        while (head < tail && nums[dq[tail - 1]] <= nums[i]) tail--;
        dq[tail++] = i;
        if (i >= k - 1) out[oi++] = nums[dq[head]];
    }
    free(dq); *outLen = oi; return out;
}
```
**Python**
```python
from collections import deque

def max_sliding_window(nums: list[int], k: int) -> list[int]:
    dq, out = deque(), []
    for i, x in enumerate(nums):
        while dq and dq[0] <= i - k:
            dq.popleft()
        while dq and nums[dq[-1]] <= x:
            dq.pop()
        dq.append(i)
        if i >= k - 1:
            out.append(nums[dq[0]])
    return out
```
**Rust**
```rust
use std::collections::VecDeque;
pub fn max_sliding_window(nums: Vec<i32>, k: usize) -> Vec<i32> {
    let mut dq: VecDeque<usize> = VecDeque::new();
    let mut out = Vec::with_capacity(nums.len() - k + 1);
    for i in 0..nums.len() {
        while dq.front().is_some_and(|&j| j + k <= i) {
            dq.pop_front();
        }
        while dq.back().is_some_and(|&j| nums[j] <= nums[i]) {
            dq.pop_back();
        }
        dq.push_back(i);
        if i + 1 >= k {
            out.push(nums[dq[0]]);
        }
    }
    out
}
```
**Takeaways:** C needs a manual ring/array deque and caller-provided output length/malloc; Python `deque` concise; Rust `VecDeque<usize>` + `is_some_and` makes expiry check clean (`j + k <= i` avoids underflow that `j <= i - k` would cause at `i < k`!). That's a classic Rust interview gotcha.

---

## 312. Burst Balloons

**C**
```c
int maxCoins(int *nums, int n) {
    int N = n + 2;
    int *a = calloc(N, sizeof(int));
    a[0] = a[N - 1] = 1;
    for (int i = 0; i < n; i++) a[i + 1] = nums[i];
    int *dp = calloc((size_t)N * N, sizeof(int));
    for (int len = 1; len <= n; len++) {
        for (int l = 1; l + len - 1 <= n; l++) {
            int r = l + len - 1, best = 0;
            for (int i = l; i <= r; i++) {
                int v = dp[l * N + i - 1] + dp[(i + 1) * N + r]
                      + a[l - 1] * a[i] * a[r + 1];
                if (v > best) best = v;
            }
            dp[l * N + r] = best;
        }
    }
    int ans = dp[1 * N + n]; free(a); free(dp); return ans;
}
```
**Python**
```python
def max_coins(nums: list[int]) -> int:
    a = [1] + nums + [1]
    n = len(nums)
    dp = [[0] * (n + 2) for _ in range(n + 2)]
    for length in range(1, n + 1):
        for l in range(1, n - length + 2):
            r = l + length - 1
            dp[l][r] = max(
                dp[l][i - 1] + dp[i + 1][r] + a[l - 1] * a[i] * a[r + 1]
                for i in range(l, r + 1)
            )
    return dp[1][n]
```
**Rust**
```rust
pub fn max_coins(nums: Vec<i32>) -> i32 {
    let n = nums.len();
    let mut a = vec![1];
    a.extend(nums);
    a.push(1);
    let mut dp = vec![vec![0i32; n + 2]; n + 2];
    for len in 1..=n {
        for l in 1..=n - len + 1 {
            let r = l + len - 1;
            let mut best = 0;
            for i in l..=r {
                let v = dp[l][i - 1] + dp[i + 1][r] + a[l - 1] * a[i] * a[r + 1];
                best = best.max(v);
            }
            dp[l][r] = best;
        }
    }
    dp[1][n]
}
```
**Takeaways:** C flat 2D indexing `dp[l*N+r]`; Python comprehension `max(generator)` readable; Rust nested `Vec` and i32 keeps index math clear. Complexity O(n³) in all.

---

## 135. Candy

**C**
```c
int candy(int *r, int n) {
    int *c = malloc(sizeof(int) * n);
    for (int i = 0; i < n; i++) c[i] = 1;
    for (int i = 1; i < n; i++)
        if (r[i] > r[i - 1]) c[i] = c[i - 1] + 1;
    for (int i = n - 2; i >= 0; i--)
        if (r[i] > r[i + 1] && c[i] <= c[i + 1]) c[i] = c[i + 1] + 1;
    int sum = 0;
    for (int i = 0; i < n; i++) sum += c[i];
    free(c);
    return sum;
}
```
**Python**
```python
def candy(ratings: list[int]) -> int:
    n = len(ratings)
    c = [1] * n
    for i in range(1, n):
        if ratings[i] > ratings[i - 1]:
            c[i] = c[i - 1] + 1
    for i in range(n - 2, -1, -1):
        if ratings[i] > ratings[i + 1]:
            c[i] = max(c[i], c[i + 1] + 1)
    return sum(c)
```
**Rust**
```rust
pub fn candy(ratings: Vec<i32>) -> i32 {
    let n = ratings.len();
    let mut c = vec![1i32; n];
    for i in 1..n {
        if ratings[i] > ratings[i - 1] {
            c[i] = c[i - 1] + 1;
        }
    }
    for i in (0..n - 1).rev() {
        if ratings[i] > ratings[i + 1] && c[i] <= c[i + 1] {
            c[i] = c[i + 1] + 1;
        }
    }
    c.iter().sum()
}
```
**Takeaways:** C reverse loop uses `int i` and `i >= 0` (watch unsigned trap); Rust uses `(0..n-1).rev()` and `i32` avoiding underflow. Python `sum` built-in. Greedy proof same.

---

## 149. Max Points on a Line

**C**
```c
#include <stdlib.h>
typedef struct { int dx, dy, count; } Slope;
static int gcd(int a, int b) { a = abs(a); b = abs(b); while (b) { int t = a % b; a = b; b = t; } return a; }
int maxPoints(int **pts, int n, int *cols) {
    (void)cols;
    if (n <= 2) return n;
    int best = 1;
    for (int i = 0; i < n; i++) {
        Slope *m = malloc(sizeof(Slope) * n);
        int msz = 0, dup = 1;
        for (int j = i + 1; j < n; j++) {
            int dx = pts[j][0] - pts[i][0], dy = pts[j][1] - pts[i][1];
            if (dx == 0 && dy == 0) { dup++; continue; }
            int g = gcd(dy, dx); dx /= g; dy /= g;
            if (dx < 0 || (dx == 0 && dy < 0)) { dx = -dx; dy = -dy; }
            int found = 0;
            for (int k = 0; k < msz; k++) {
                if (m[k].dx == dx && m[k].dy == dy) { m[k].count++; found = 1; break; }
            }
            if (!found) { m[msz++] = (Slope){dx, dy, 1}; }
        }
        int local = 0;
        for (int k = 0; k < msz; k++) if (m[k].count > local) local = m[k].count;
        if (local + dup > best) best = local + dup;
        free(m);
    }
    return best;
}
```
*C has no standard hash map — this uses an O(n) linear scan per anchor (O(n³) worst), unless you implement a hash table; this highlights the ergonomics difference. Python/Rust keep O(n²) with maps.*
**Python**
```python
from math import gcd

def max_points(points: list[list[int]]) -> int:
    n = len(points)
    if n <= 2:
        return n
    best = 1
    for i in range(n):
        slopes: dict[tuple[int, int], int] = {}
        dup = 1
        for j in range(i + 1, n):
            dx = points[j][0] - points[i][0]
            dy = points[j][1] - points[i][1]
            if dx == 0 and dy == 0:
                dup += 1
                continue
            g = gcd(dy, dx)
            dx //= g
            dy //= g
            if dx < 0 or (dx == 0 and dy < 0):
                dx, dy = -dx, -dy
            slopes[(dx, dy)] = slopes.get((dx, dy), 0) + 1
        best = max(best, dup + max(slopes.values(), default=0))
    return best
```
**Rust**
```rust
use std::collections::HashMap;
fn gcd(mut a: i32, mut b: i32) -> i32 {
    a = a.abs(); b = b.abs();
    while b != 0 { let t = a % b; a = b; b = t; }
    a
}
pub fn max_points(points: Vec<Vec<i32>>) -> i32 {
    let n = points.len();
    if n <= 2 { return n as i32; }
    let mut best = 1;
    for i in 0..n {
        let mut slopes: HashMap<(i32, i32), i32> = HashMap::new();
        let mut dup = 1;
        for j in i + 1..n {
            let (dx0, dy0) = (points[j][0] - points[i][0], points[j][1] - points[i][1]);
            if dx0 == 0 && dy0 == 0 { dup += 1; continue; }
            let g = gcd(dy0, dx0);
            let (mut dx, mut dy) = (dx0 / g, dy0 / g);
            if dx < 0 || (dx == 0 && dy < 0) { dx = -dx; dy = -dy; }
            *slopes.entry((dx, dy)).or_insert(0) += 1;
        }
        let max_slope = slopes.values().copied().max().unwrap_or(0);
        best = best.max(dup + max_slope);
    }
    best
}
```
**Takeaways:** no-stdlib map in C forces custom implementation (or O(n³) scan); Python tuple keys + `math.gcd`; Rust `HashMap<(i32,i32),i32>` entry API + explicit `gcd` helper; `i32::abs` could overflow on `i32::MIN` (use i64 if unconstrained).

---

## 4. Median of Two Sorted Arrays

**C**
```c
double findMedianSortedArrays(int *a, int m, int *b, int n) {
    if (m > n) { int *t = a; a = b; b = t; int tmp = m; m = n; n = tmp; }
    int half = (m + n + 1) / 2, lo = 0, hi = m;
    while (lo <= hi) {
        int i = (lo + hi) / 2, j = half - i;
        int la = i == 0 ? INT32_MIN : a[i - 1];
        int ra = i == m ? INT32_MAX : a[i];
        int lb = j == 0 ? INT32_MIN : b[j - 1];
        int rb = j == n ? INT32_MAX : b[j];
        if (la <= rb && lb <= ra) {
            int left = la > lb ? la : lb;
            if ((m + n) % 2) return (double)left;
            int right = ra < rb ? ra : rb;
            return (left + right) / 2.0;
        } else if (la > rb) hi = i - 1;
        else lo = i + 1;
    }
    return 0.0;
}
```
**Python**
```python
def find_median_sorted_arrays(a: list[int], b: list[int]) -> float:
    if len(a) > len(b):
        a, b = b, a
    m, n = len(a), len(b)
    half, lo, hi = (m + n + 1) // 2, 0, m
    while lo <= hi:
        i = (lo + hi) // 2
        j = half - i
        la = a[i - 1] if i > 0 else -float("inf")
        ra = a[i] if i < m else float("inf")
        lb = b[j - 1] if j > 0 else -float("inf")
        rb = b[j] if j < n else float("inf")
        if la <= rb and lb <= ra:
            left = max(la, lb)
            if (m + n) % 2:
                return left
            return (left + min(ra, rb)) / 2.0
        elif la > rb:
            hi = i - 1
        else:
            lo = i + 1
    return 0.0
```
**Rust**
```rust
pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
    let (a, b) = if nums1.len() <= nums2.len() { (&nums1, &nums2) } else { (&nums2, &nums1) };
    let (m, n) = (a.len(), b.len());
    let half = (m + n + 1) / 2;
    let (mut lo, mut hi) = (0usize, m);
    loop {
        let i = lo + (hi - lo) / 2;
        let j = half - i;
        let la = if i == 0 { i32::MIN } else { a[i - 1] };
        let ra = if i == m { i32::MAX } else { a[i] };
        let lb = if j == 0 { i32::MIN } else { b[j - 1] };
        let rb = if j == n { i32::MAX } else { b[j] };
        if la <= rb && lb <= ra {
            let left = la.max(lb) as f64;
            return if (m + n) % 2 == 1 { left } else {
                (left + ra.min(rb) as f64) / 2.0
            };
        } else if la > rb { hi = i - 1; } else { lo = i + 1; }
    }
}
```
**Takeaways:** C/HAL sentinels `INT32_MIN/MAX` and swapping pointers; Python `float('inf')`; Rust `i32::MIN/MAX` and `usize` careful hi = i-1 (when i>0 because la > rb). Same partition invariant; all O(log min(m,n)).

---

## 127. Word Ladder

**C** (wildcard-free BFS with per-level word mutation)
```c
#include <string.h>
#include <stdlib.h>
static int one_diff(const char *a, const char *b) {
    int d = 0; for (int i = 0; a[i]; i++) if (a[i] != b[i] && ++d > 1) return 0;
    return d == 1;
}
int ladderLength(char **words, int n, const char *begin, const char *end) {
    // assume words == wordList (n words) and begin != end; BFS with visited array
    unsigned char *vis = calloc(n, 1);
    int *q = malloc(sizeof(int) * (n + 1)); int head = 0, tail = 0, depth = 1;
    for (int i = 0; i < n; i++) if (one_diff(begin, words[i])) { q[tail++] = i; vis[i] = 1; }
    while (head < tail) {
        int level_end = tail; depth++;
        while (head < level_end) {
            int u = q[head++];
            if (!strcmp(words[u], end)) { free(vis); free(q); return depth; }
            for (int v = 0; v < n; v++) if (!vis[v] && one_diff(words[u], words[v])) {
                vis[v] = 1; q[tail++] = v;
            }
        }
    }
    free(vis); free(q); return 0;
}
```
**Python**
```python
from collections import deque

def ladder_length(begin: str, end: str, words: list[str]) -> int:
    words = set(words)
    if end not in words:
        return 0
    q, steps = deque([begin]), 1
    while q:
        for _ in range(len(q)):
            w = q.popleft()
            if w == end:
                return steps
            for i in range(len(w)):
                for c in "abcdefghijklmnopqrstuvwxyz":
                    nxt = w[:i] + c + w[i + 1:]
                    if nxt in words:
                        words.remove(nxt)
                        q.append(nxt)
        steps += 1
    return 0
```
**Rust**
```rust
use std::collections::{HashSet, VecDeque};
pub fn ladder_length(begin: String, end: String, words: Vec<String>) -> i32 {
    let mut unused: HashSet<String> = words.into_iter().collect();
    if !unused.contains(&end) { return 0; }
    let mut q = VecDeque::from([begin]);
    let mut steps = 1;
    while !q.is_empty() {
        for _ in 0..q.len() {
            let w = q.pop_front().unwrap();
            if w == end { return steps; }
            let mut bytes = w.into_bytes();
            for i in 0..bytes.len() {
                let old = bytes[i];
                for c in b'a'..=b'z' {
                    bytes[i] = c;
                    if let Ok(candidate) = std::str::from_utf8(&bytes) {
                        if unused.remove(candidate) {
                            q.push_back(candidate.to_string());
                        }
                    }
                }
                bytes[i] = old;
            }
        }
        steps += 1;
    }
    0
}
```
**Takeaways:** C string comparisons O(n²·L) with manual allocations; Python slicing/set concise but allocates new strings; Rust reuses byte buffer + `HashSet::remove` and UTF-8 check (ASCII always valid). All BFS levels return minimum steps.

---

## 224. Basic Calculator

**C**
```c
#include <ctype.h>
int calculate(char *s) {
    int st[1024], top = 0, i = 0;
    long res = 0, num = 0; int sign = 1;
    while (s[i]) {
        char c = s[i];
        if (isdigit((unsigned char)c)) {
            num = num * 10 + (c - '0');
        } else if (c == '+' || c == '-') {
            res += sign * num; num = 0;
            sign = c == '+' ? 1 : -1;
        } else if (c == '(') {
            st[top++] = (int)res; st[top++] = sign;
            res = 0; sign = 1;
        } else if (c == ')') {
            res += sign * num; num = 0;
            int oldSign = st[--top], oldRes = st[--top];
            res = oldRes + oldSign * res; sign = 1;
        }
        i++;
    }
    return (int)(res + sign * num);
}
```
**Python**
```python
def calculate(s: str) -> int:
    stack, res, sign, num = [], 0, 1, 0
    for ch in s:
        if ch.isdigit():
            num = num * 10 + int(ch)
        elif ch in "+-":
            res += sign * num
            num = 0
            sign = 1 if ch == "+" else -1
        elif ch == "(":
            stack.append((res, sign))
            res, sign = 0, 1
        elif ch == ")":
            res += sign * num
            num = 0
            old_res, old_sign = stack.pop()
            res = old_res + old_sign * res
            sign = 1
    return res + sign * num
```
**Rust**
```rust
pub fn calculate(s: String) -> i32 {
    let (mut stack, mut res, mut sign, mut num) = (Vec::new(), 0i64, 1i64, 0i64);
    for b in s.bytes() {
        match b {
            b'0'..=b'9' => num = num * 10 + (b - b'0') as i64,
            b'+' | b'-' => {
                res += sign * num;
                num = 0;
                sign = if b == b'+' { 1 } else { -1 };
            }
            b'(' => {
                stack.push((res, sign));
                res = 0;
                sign = 1;
            }
            b')' => {
                res += sign * num;
                num = 0;
                let (old_res, old_sign) = stack.pop().unwrap();
                res = old_res + old_sign * res;
                sign = 1;
            }
            _ => {}
        }
    }
    (res + sign * num) as i32
}
```
**Takeaways:** C `char*` scanning with `isdigit`; Python character loop and tuple stack; Rust `bytes()` + `match` on byte ranges (no UTF-8 allocation/index issues, but stack fixed in C needs dynamic if unbounded — Rust `Vec` safe). All fold on `)` and at end.
