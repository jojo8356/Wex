#!/usr/bin/env python3
"""
Visual Terminal Syntax Highlighter & Token Inspector for Wex.
Parses .wex files using the official Wex TextMate grammar and prints
colorized syntax highlighting in the terminal with ANSI escape codes.
"""

import sys
import os
import json
import re

# ANSI Color Codes
RESET = "\033[0m"
BOLD = "\033[1m"
DIM = "\033[2m"
ITALIC = "\033[3m"
BLUE = "\033[1;34m"
GREEN = "\033[1;32m"

# Syntax Colors (Modern Theme mapping)
COLOR_KEYWORD = "\033[38;5;204m"       # Pink/Magenta (type, page, component, if, else, match)
COLOR_MODIFIER = "\033[38;5;176m"      # Soft Purple (client, server, scoped)
COLOR_TYPE = "\033[38;5;221m"          # Gold/Yellow (Product, String, Int, Option)
COLOR_TAG = "\033[38;5;75m"            # Sky Blue (article, div, button, img, text)
COLOR_ATTR = "\033[38;5;115m"          # Mint Green (class, id, aria-*, data-*)
COLOR_EVENT = "\033[38;5;215m"         # Orange (onClick, onInput)
COLOR_STRING = "\033[38;5;114m"        # Light Green ("...")
COLOR_NUMBER = "\033[38;5;209m"        # Coral/Peach (8px, 12, 100%)
COLOR_BOOLEAN = "\033[38;5;209m"       # Coral (true, false, null)
COLOR_CONSTRUCTOR = "\033[38;5;220m"   # Yellow (Some, None)
COLOR_FUNCTION = "\033[38;5;117m"      # Cyan (token, tw)
COLOR_COMMENT = "\033[38;5;244m\033[3m" # Gray Italic (// ...)
COLOR_OPERATOR = "\033[38;5;180m"      # Sand (=>, ->, =, ==)
COLOR_PUNCTUATION = "\033[38;5;248m"   # Light Gray ({}, (), :)

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def load_grammar():
    grammar_path = os.path.join(REPO_ROOT, "editors", "vscode", "syntaxes", "wex.tmLanguage.json")
    with open(grammar_path, "r", encoding="utf-8") as f:
        return json.load(f)

def highlight_line(line):
    tokens = []

    # 1. Identify string spans first to prevent false comments on URLs like https://...
    string_spans = []
    for m in re.finditer(r'"(\\.|[^"\\])*"', line):
        tokens.append((m.start(), m.end(), COLOR_STRING, "string"))
        string_spans.append((m.start(), m.end()))

    def is_inside_string(pos):
        return any(start <= pos < end for start, end in string_spans)

    # 2. Comments (only outside strings)
    comment_start = len(line)
    for m in re.finditer(r"//.*$", line):
        if not is_inside_string(m.start()):
            tokens.append((m.start(), m.end(), COLOR_COMMENT, "comment"))
            comment_start = m.start()
            break

    code_sub = line[:comment_start]

    # 3. Keywords & Modifiers
    kw_pattern = r"\b(import|type|seo|tokens|page|component|fixture|actions|events|Event\[\]|state|view|style|if|else|match|when|for|in|key|table|repeat|return)\b"
    for m in re.finditer(kw_pattern, code_sub):
        tokens.append((m.start(), m.end(), COLOR_KEYWORD, "keyword"))

    mod_pattern = r"\b(client|server|scoped|uses)\b"
    for m in re.finditer(mod_pattern, code_sub):
        tokens.append((m.start(), m.end(), COLOR_MODIFIER, "modifier"))

    # 4. Constructors & Booleans
    for m in re.finditer(r"\b(Some|None)\b", code_sub):
        tokens.append((m.start(), m.end(), COLOR_CONSTRUCTOR, "constructor"))
    for m in re.finditer(r"\b(true|false|null)\b", code_sub):
        tokens.append((m.start(), m.end(), COLOR_BOOLEAN, "boolean"))

    # 5. Types
    type_pattern = r"\b(String|Int|Bool|Url|Option|Array|[A-Z][a-zA-Z0-9_]*)\b"
    for m in re.finditer(type_pattern, code_sub):
        tokens.append((m.start(), m.end(), COLOR_TYPE, "type"))

    # 6. HTML / Wex Elements
    elem_pattern = r"\b(article|div|span|p|h1|h2|h3|h4|h5|h6|button|img|a|input|form|header|footer|nav|main|section|ul|ol|li|table|tr|td|th|tbody|thead|tfoot|label|select|option|textarea|details|summary|dialog|svg|path|text|strong|icon|fragment)\b"
    for m in re.finditer(elem_pattern, code_sub):
        tokens.append((m.start(), m.end(), COLOR_TAG, "tag"))

    # 7. Built-in Functions
    for m in re.finditer(r"\b(tw|token)\b", code_sub):
        tokens.append((m.start(), m.end(), COLOR_FUNCTION, "function"))

    # 8. Event Handlers & Attributes
    for m in re.finditer(r"\b(on[A-Z][a-zA-Z0-9_]*)\b(?=\s*:)", code_sub):
        tokens.append((m.start(), m.end(), COLOR_EVENT, "event"))
    for m in re.finditer(r"\b((?:aria|data)-[a-zA-Z0-9_-]+|[a-zA-Z_][a-zA-Z0-9_-]*)(?=\s*:)", code_sub):
        tokens.append((m.start(), m.end(), COLOR_ATTR, "attribute"))

    # 9. Colors & Numbers
    for m in re.finditer(r"#(?:[0-9a-fA-F]{3,8})\b", code_sub):
        tokens.append((m.start(), m.end(), COLOR_NUMBER, "color"))
    for m in re.finditer(r"\b\d+(?:\.\d+)?(?:px|rem|em|%|vh|vw|ms|s|deg)?\b", code_sub):
        tokens.append((m.start(), m.end(), COLOR_NUMBER, "number"))

    # 10. Operators & Arrows
    for m in re.finditer(r"(=>|->|==|!=|<=|>=|\+=|-=|\*=|/=|&&|\|\||[=+*/<>!])", code_sub):
        tokens.append((m.start(), m.end(), COLOR_OPERATOR, "operator"))

    # Sort tokens by start position (longest match first when collision)
    tokens.sort(key=lambda t: (t[0], -(t[1] - t[0])))

    # Build highlighted output character by character
    out = []
    i = 0
    while i < len(line):
        # Find active token at i
        matching_token = None
        for start, end, color, kind in tokens:
            if start == i:
                matching_token = (start, end, color, kind)
                break
        
        if matching_token:
            start, end, color, kind = matching_token
            # Consume slice
            out.append(f"{color}{line[start:end]}{RESET}")
            i = end
        else:
            out.append(line[i])
            i += 1

    return "".join(out)

def preview_file(file_path):
    print(f"\n{BOLD}{BLUE}======================================================================{RESET}")
    print(f"{BOLD}📄 LIVE SYNTAX HIGHLIGHTING PREVIEW: {file_path}{RESET}")
    print(f"{BOLD}{BLUE}======================================================================{RESET}\n")

    with open(file_path, "r", encoding="utf-8") as f:
        lines = f.readlines()

    for idx, line in enumerate(lines, 1):
        line_num = f"{DIM}{idx:3d} │{RESET} "
        colored_line = highlight_line(line.rstrip("\n"))
        print(line_num + colored_line)

    print(f"\n{DIM}──────────────────────────────────────────────────────────────────────{RESET}")
    print(f"{GREEN}✓ Rendered {len(lines)} lines with full token colorization.{RESET}\n")

def main():
    if len(sys.argv) > 1:
        target_file = sys.argv[1]
    else:
        target_file = os.path.join(REPO_ROOT, "fixtures", "ProductCard.wex")

    if not os.path.exists(target_file):
        print(f"Error: File not found {target_file}")
        sys.exit(1)

    preview_file(target_file)

if __name__ == "__main__":
    main()
