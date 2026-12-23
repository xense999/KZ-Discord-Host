#!/usr/bin/env python3
"""Check Chinese docs against docs/寫作規範.md. Installed by the ste-writing skill.

Usage:
  python scripts/check_writing.py             lines changed since the last commit
  python scripts/check_writing.py --all       every line of CLAUDE.md and docs/
  python scripts/check_writing.py FILE...     every line of the given files

Exit code: 0 clean, 1 findings, 2 cannot run.
The word lists are read from 寫作規範.md and 術語表.md, so edit those, not this file.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
STANDARD = ROOT / "docs" / "寫作規範.md"
GLOSSARY = ROOT / "docs" / "術語表.md"

CJK = r"\u3400-\u4dbf\u4e00-\u9fff"
# Stands in for masked text. It is neither CJK nor alphanumeric, so it never triggers a rule.
MASK = "\x00"

IGNORE = re.compile(r"<!--\s*ste-ignore:\s*\S.*?-->")
FENCE = re.compile(r"^[\s>]*(`{3,}|~{3,})")
GLOSSARY_FIELD = re.compile(r"^_(Code|Avoid|介面)_\s*[:：]")
MASKED = [
    re.compile(r"(`+)(?!`).+?(?<!`)\1(?!`)"),
    re.compile(r"<!--.*?-->"),
    re.compile(r"(?<=\])\((?:[^()]|\([^()]*\))*\)"),
    re.compile(r"https?://[^\s）)」]+"),
    re.compile(r"</?[A-Za-z][^>]*>"),
    re.compile(r"「[^「」]*」"),
]
DOUBLE_NEGATIVE = re.compile(
    r"(?<!會)不會不|(?<!是)不是不|(?<!能)不能不|(?<!可)不可不|不得不|不可能不"
    r"|(?<!有)沒有人?不|並非不|並非沒有|無不"
)
SPACING = re.compile(rf"[{CJK}][A-Za-z0-9]|[A-Za-z0-9%][{CJK}]")
ACRONYM = re.compile(r"(?<![A-Za-z0-9_])[A-Z]{2,}[A-Z0-9]*(?![A-Za-z0-9_])")
NUMERAL = r"[0-9一二兩三四五六七八九十百千萬半幾]"


def fail(message):
    print(message, file=sys.stderr)
    sys.exit(2)


def section(text, number):
    match = re.search(rf"^#+ {re.escape(number)}\.? .*?(?=^#+ \d|\Z)", text, re.M | re.S)
    return match.group(0) if match else ""


def split_words(cell):
    cell = re.sub(r"（[^）]*）", "", cell)
    return [w.strip() for w in cell.split("、") if w.strip() not in ("", "—", "-")]


def unit_rows(text):
    for line in text.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.lstrip().startswith("|") and len(cells) == 3:
            if cells[0] != "量" and not set(cells[0]) <= set("-: "):
                yield split_words(cells[1]), split_words(cells[2])


def fuzzy_pattern(word):
    # 左右 is also a direction (左右方向鍵); only an amount before it makes it vague.
    if word == "左右":
        return re.compile(rf"{NUMERAL}\s*[^\s，。、；：]{{0,3}}\s*左右(?=[\s，。、；）|的]|$)")
    return re.compile(re.escape(word))


def unit_pattern(unit):
    if unit == "百分之":
        return re.compile(unit)
    if re.fullmatch(r"[A-Za-z]+", unit):
        return re.compile(rf"[0-9]\s*{unit}(?![A-Za-z])(?!\s*[0-9])")
    return re.compile(rf"[0-9]\s*{re.escape(unit)}")


class Rules:
    def __init__(self):
        standard = STANDARD.read_text(encoding="utf-8")
        glossary = GLOSSARY.read_text(encoding="utf-8")

        fuzzy = re.findall(r"^- (.+)$", section(standard, "2.2"), re.M)
        self.fuzzy = [(w, fuzzy_pattern(w)) for line in fuzzy for w in split_words(line)]

        common = list(unit_rows(section(standard, "2.3")))
        project = list(unit_rows(section(standard, "8.1")))
        if not self.fuzzy or not common:
            fail("無法從 docs/寫作規範.md 讀出第 2.2 節的模糊詞或第 2.3 節的單位表。")
        allowed = {u for ok, _ in project for u in ok}
        banned = {u for _, bad in common for u in bad} - allowed
        banned |= {u for _, bad in project for u in bad}
        self.units = [(u, unit_pattern(u)) for u in sorted(banned, key=len, reverse=True)]

        body = re.sub(r"^```.*?^```", "", glossary, flags=re.M | re.S)
        self.terms = sorted(re.findall(r"^\*\*(.+?)\*\*", body, re.M), key=len, reverse=True)
        self.avoid = []
        for line in re.findall(r"^_Avoid_\s*[:：]\s*(.+)$", body, re.M):
            for word in split_words(line):
                # A lone character also occurs inside unrelated words (邊 in 邊緣).
                if len(word) == 1:
                    continue
                edge = r"(?<![A-Za-z0-9]){}(?![A-Za-z0-9])" if word.isascii() else "{}"
                self.avoid.append((word, re.compile(edge.format(re.escape(word)))))
        self.acronyms = set(ACRONYM.findall(body))


def visible(line):
    for pattern in MASKED:
        line = pattern.sub(MASK, line)
    return re.sub(r"\*\*|~~", "", line)


def check_line(line, rules):
    text = visible(line)
    if not re.search(rf"[{CJK}]", text):
        return
    without_terms = text
    for term in rules.terms:
        without_terms = without_terms.replace(term, MASK)

    for word, pattern in rules.avoid:
        if pattern.search(without_terms):
            yield f"術語表列為 _Avoid_ 的詞「{word}」"
    for word, pattern in rules.fuzzy:
        if pattern.search(without_terms):
            yield f"模糊詞「{word}」"
    for unit, pattern in rules.units:
        if pattern.search(without_terms):
            yield f"不使用的單位寫法「{unit}」"
    for word in dict.fromkeys(ACRONYM.findall(text)):
        if word not in rules.acronyms:
            yield f"未在術語表登記的縮寫「{word}」"
    for match in DOUBLE_NEGATIVE.finditer(text):
        yield f"雙重否定「{match.group(0)}」"
    spots = [m.group(0) for m in SPACING.finditer(text)]
    if spots:
        yield "中英文之間少了半形空格：" + "、".join(f"「{s}」" for s in dict.fromkeys(spots))


def check_file(path, rules, only):
    fence = None
    in_comment = False
    for number, line in enumerate(path.read_text(encoding="utf-8-sig").splitlines(), 1):
        marker = FENCE.match(line)
        if fence:
            if marker and marker.group(1).startswith(fence):
                fence = None
            continue
        if in_comment:
            in_comment = "-->" not in line
            continue
        if marker:
            fence = marker.group(1)
            continue
        if "<!--" in line and "-->" not in line.rsplit("<!--", 1)[1]:
            in_comment = True
            line = line.rsplit("<!--", 1)[0]
        if only is not None and number not in only:
            continue
        if IGNORE.search(line) or (path == GLOSSARY and GLOSSARY_FIELD.match(line)):
            continue
        for message in check_line(line, rules):
            yield number, message


def git(*args):
    result = subprocess.run(
        ["git", "-C", str(ROOT), "-c", "core.quotepath=false", *args],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    return result.stdout if result.returncode == 0 else None


def all_docs():
    files = [ROOT / "CLAUDE.md", *sorted((ROOT / "docs").rglob("*.md"))]
    return {f: None for f in files if f.is_file()}


def changed_docs():
    """Map each changed doc to its changed line numbers; None means every line."""
    if git("rev-parse", "--verify", "HEAD") is None:
        return all_docs()
    diff = git("diff", "HEAD", "-U0", "--relative", "--no-color", "--no-ext-diff",
               "--src-prefix=a/", "--dst-prefix=b/", "--", "CLAUDE.md", "docs")
    untracked = git("ls-files", "-z", "--others", "--exclude-standard", "--", "CLAUDE.md", "docs")
    if diff is None or untracked is None:
        fail("git 無法列出改動。請改用 --all。")
    changed = {}
    current = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            name = line[4:].rstrip("\t")
            current = ROOT / name[2:] if name.startswith("b/") and name.endswith(".md") else None
        elif line.startswith("@@") and current:
            start, count = re.match(r"@@ -\S+ \+(\d+)(?:,(\d+))? @@", line).groups()
            lines = range(int(start), int(start) + int(count or 1))
            changed.setdefault(current, set()).update(lines)
    for name in untracked.split("\0"):
        if name.endswith(".md"):
            changed[ROOT / name] = None
    return changed


def main():
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    if {"-h", "--help"} & set(args):
        print(__doc__)
        return 0
    for path in (STANDARD, GLOSSARY):
        if not path.is_file():
            fail(f"找不到 {path.relative_to(ROOT)}。")
    if args == ["--all"]:
        targets = all_docs()
    elif args:
        targets = {Path(a).resolve(): None for a in args}
        for path in targets:
            if not path.is_file():
                fail(f"找不到檔案：{path}")
    else:
        targets = changed_docs()

    # The standard quotes the forbidden wording as examples.
    targets.pop(STANDARD, None)

    rules = Rules()
    total = 0
    for path, only in sorted(targets.items()):
        name = path.relative_to(ROOT) if path.is_relative_to(ROOT) else path
        for number, message in check_file(path, rules, only):
            print(f"{name}:{number}: {message}")
            total += 1
    print(f"檢查 {len(targets)} 個檔案，找到 {total} 個問題。")
    return 1 if total else 0


if __name__ == "__main__":
    sys.exit(main())
