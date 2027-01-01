#!/usr/bin/env python3
"""Check external reference URLs in RUST_REFERENCES.md.

Hard failures are HTTP 404/410 (and 5xx after retries) plus connection errors.
Bot-protection responses (401/403/406/429) are reported as warnings because
many reputable publishers block non-browser clients.
"""
from __future__ import annotations

import argparse
import concurrent.futures
import pathlib
import re
import sys
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
REF_FILE = ROOT / "RUST_REFERENCES.md"
SOFT_CODES = {401, 403, 406, 429}


def extract_urls() -> list[str]:
    text = REF_FILE.read_text(encoding="utf-8")
    urls = re.findall(r"\]\((https?://[^)\s]+)\)", text)
    seen: set[str] = set()
    out: list[str] = []
    for url in urls:
        if url not in seen:
            seen.add(url)
            out.append(url)
    return out


def probe(url: str, timeout: float, retries: int) -> tuple[int | None, str]:
    req = urllib.request.Request(
        url,
        method="GET",
        headers={
            "User-Agent": "Mozilla/5.0 (compatible; rust_practice-link-checker/1.0)",
            "Accept": "text/html,application/xhtml+xml,application/pdf,*/*;q=0.8",
        },
    )
    last_error = ""
    for attempt in range(retries + 1):
        try:
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                return resp.status, ""
        except urllib.error.HTTPError as exc:
            if exc.code in SOFT_CODES:
                return exc.code, f"HTTP {exc.code} (bot-protection; not fatal)"
            if exc.code < 500 or attempt == retries:
                return exc.code, f"HTTP {exc.code}"
            last_error = f"HTTP {exc.code}"
        except Exception as exc:  # network/DNS/TLS/timeouts
            last_error = f"{type(exc).__name__}: {exc}"
            if attempt == retries:
                return None, last_error
            time.sleep(0.5 * (attempt + 1))
    return None, last_error


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timeout", type=float, default=20.0)
    parser.add_argument("--workers", type=int, default=16)
    parser.add_argument("--retries", type=int, default=1)
    args = parser.parse_args()

    urls = extract_urls()
    failures: list[tuple[str, str]] = []
    warnings: list[tuple[str, str]] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as pool:
        future_map = {pool.submit(probe, u, args.timeout, args.retries): u for u in urls}
        for fut in concurrent.futures.as_completed(future_map):
            url = future_map[fut]
            code, detail = fut.result()
            if code is not None and 200 <= code < 400:
                continue
            if code in SOFT_CODES:
                warnings.append((url, detail))
            else:
                failures.append((url, detail or f"status {code}"))

    print(f"Checked {len(urls)} unique reference URLs: "
          f"{len(urls) - len(failures) - len(warnings)} ok, "
          f"{len(warnings)} soft-blocked, {len(failures)} failed")
    for url, detail in sorted(warnings):
        print(f"WARN  {url} — {detail}")
    for url, detail in sorted(failures):
        print(f"FAIL  {url} — {detail}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
