#!/usr/bin/env python3
"""Build and query a compact local search index for this repository."""

from __future__ import annotations

import argparse
import fnmatch
import json
import math
import os
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path


DEFAULT_INDEX = Path(".cache/wex-search-index.json")
DEFAULT_EXCLUDES = {
    ".git",
    ".cache",
    ".playwright",
    "_bmad-output",
    "dist",
    "node_modules",
    "target",
    "playwright-report",
    "test-results",
}
TEXT_EXTENSIONS = {
    ".css",
    ".html",
    ".js",
    ".json",
    ".lock",
    ".md",
    ".mjs",
    ".rs",
    ".sh",
    ".toml",
    ".txt",
    ".wex",
    ".xml",
    ".yml",
    ".yaml",
}
TOKEN_RE = re.compile(r"[A-Za-z_][A-Za-z0-9_:-]*|[0-9]+")


def tokenize(text: str) -> list[str]:
    return [match.group(0).lower() for match in TOKEN_RE.finditer(text)]


def should_skip_dir(path: Path) -> bool:
    return any(part in DEFAULT_EXCLUDES for part in path.parts)


def is_text_file(path: Path) -> bool:
    return path.suffix.lower() in TEXT_EXTENSIONS or path.name in {
        ".gitignore",
        "Dockerfile",
    }


def read_text(path: Path, max_bytes: int) -> str | None:
    try:
        if path.stat().st_size > max_bytes:
            return None
        data = path.read_bytes()
    except OSError:
        return None
    if b"\0" in data:
        return None
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError:
        return data.decode("utf-8", errors="replace")


def iter_files(root: Path, max_bytes: int) -> tuple[list[dict], dict[str, int]]:
    docs: list[dict] = []
    df: dict[str, int] = defaultdict(int)
    for dirpath, dirnames, filenames in os.walk(root):
        current = Path(dirpath)
        dirnames[:] = [
            name for name in dirnames if not should_skip_dir(current.joinpath(name).relative_to(root))
        ]
        for filename in filenames:
            path = current / filename
            rel = path.relative_to(root)
            if should_skip_dir(rel) or not is_text_file(rel):
                continue
            text = read_text(path, max_bytes)
            if text is None:
                continue
            lines = text.splitlines()
            counts = Counter(tokenize(text))
            if not counts:
                continue
            for token in counts:
                df[token] += 1
            docs.append(
                {
                    "path": rel.as_posix(),
                    "ext": rel.suffix.lower(),
                    "line_count": len(lines),
                    "tokens": dict(counts),
                    "lines": lines,
                }
            )
    return docs, dict(df)


def build_index(args: argparse.Namespace) -> int:
    root = Path(args.root).resolve()
    docs, df = iter_files(root, args.max_bytes)
    index = {
        "schema": 1,
        "root": str(root),
        "doc_count": len(docs),
        "df": df,
        "docs": docs,
    }
    args.index.parent.mkdir(parents=True, exist_ok=True)
    args.index.write_text(json.dumps(index, separators=(",", ":")), encoding="utf-8")
    print(f"Indexed {len(docs)} files -> {args.index}")
    return 0


def load_index(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"Index missing: run `{sys.argv[0]} build` first.")


def path_allowed(path: str, include: list[str], exclude: list[str]) -> bool:
    if include and not any(fnmatch.fnmatch(path, pattern) for pattern in include):
        return False
    return not any(fnmatch.fnmatch(path, pattern) for pattern in exclude)


def matching_lines(lines: list[str], terms: list[str], max_lines: int, context: int) -> list[tuple[int, str]]:
    hits: list[int] = []
    lowered_terms = [term.lower() for term in terms]
    for index, line in enumerate(lines):
        lowered = line.lower()
        if any(term in lowered for term in lowered_terms):
            hits.extend(range(max(0, index - context), min(len(lines), index + context + 1)))
        if len(set(hits)) >= max_lines:
            break
    result = []
    for index in sorted(set(hits))[:max_lines]:
        result.append((index + 1, lines[index]))
    return result


def score_doc(doc: dict, terms: list[str], df: dict[str, int], doc_count: int) -> float:
    score = 0.0
    length = max(1, sum(doc["tokens"].values()))
    for term in terms:
        tf = doc["tokens"].get(term, 0)
        if tf == 0:
            continue
        idf = math.log((doc_count + 1) / (df.get(term, 0) + 1)) + 1.0
        score += (1.0 + math.log(tf)) * idf / math.sqrt(length)
    path = doc["path"].lower()
    if any(term in path for term in terms):
        score += 1.5
    return score


def search_index(args: argparse.Namespace) -> int:
    index = load_index(args.index)
    raw_terms = tokenize(args.query)
    if not raw_terms:
        raise SystemExit("Query must contain at least one searchable token.")
    terms = list(dict.fromkeys(raw_terms))
    scored = []
    for doc in index["docs"]:
        if not path_allowed(doc["path"], args.include, args.exclude):
            continue
        score = score_doc(doc, terms, index["df"], index["doc_count"])
        if score > 0:
            scored.append((score, doc))
    scored.sort(key=lambda item: (-item[0], item[1]["path"]))

    for score, doc in scored[: args.limit]:
        print(f"{doc['path']}  score={score:.3f}")
        for line_no, line in matching_lines(doc["lines"], terms, args.lines, args.context):
            print(f"  {line_no}: {line[: args.line_width]}")
    if not scored:
        print("No matches.")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", type=Path, default=DEFAULT_INDEX)
    subparsers = parser.add_subparsers(dest="command", required=True)

    build = subparsers.add_parser("build", help="build the local index")
    build.add_argument("--root", default=".")
    build.add_argument("--max-bytes", type=int, default=750_000)
    build.set_defaults(func=build_index)

    search = subparsers.add_parser("search", help="query the local index")
    search.add_argument("query")
    search.add_argument("--limit", type=int, default=8)
    search.add_argument("--lines", type=int, default=4)
    search.add_argument("--context", type=int, default=0)
    search.add_argument("--line-width", type=int, default=180)
    search.add_argument("--include", action="append", default=[])
    search.add_argument("--exclude", action="append", default=[])
    search.set_defaults(func=search_index)

    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
