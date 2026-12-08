#!/usr/bin/env python3
"""Re-derive every spelling-strand figure cited in the curriculum drafts.

The spelling strand claims a measured reliability for the engine's own
letter-to-sound fallback. This script recomputes it so a future implementer can
check it instead of trusting it -- the same standard the corpus figures meet
(lat.md/adr/0004, lat.md/specs/scoring-spec).

    python3 docs/curriculum/analysis/spelling_analysis.py          # everything
    python3 docs/curriculum/analysis/spelling_analysis.py table    # the published table
    python3 docs/curriculum/analysis/spelling_analysis.py sample   # the 152-slot sample
    python3 docs/curriculum/analysis/spelling_analysis.py corpus   # corpus-wide figures

Why this script exists rather than a hand-copied table
------------------------------------------------------
The rule table is PARSED OUT OF THE RUST SOURCE, not retyped, so the
measurement cannot drift from the engine. Two bugs found this way are worth
recording, because both made the published numbers wrong while looking fine:

  1. `arpa()` in english.rs maps ARPAbet "G" to ASCII 'g' (U+0067). An earlier
     port used U+0261 'ɡ' in the dictionary map while the rule table kept ASCII
     'g', so every word containing a hard /g/ compared unequal and was scored a
     false MISMATCH. The 'g' family measured 9.1 % when it is 15.1 %, and the
     corpus-wide figure 14.2 % when it is 15.3 %.
  2. The engine's `load_dict` takes the LAST entry for a word, and its
     `word()` resolves a word through `homograph()` first, then the dictionary,
     then a possessive stem, and only then the fallback. An earlier port took
     the FIRST dictionary entry and skipped the homograph override.

The document's table is printed by this script in markdown, ready to paste.

Source of truth:
    vendor/chimera-vocal-synth/crates/chimera/src/phonetics/english.rs
    vendor/chimera-vocal-synth/public/data/cmudict.txt.gz
"""

from __future__ import annotations

import gzip
import os
import re
import sys

def _repo_root():
    """Walk up from this file until the repo root (the dir holding lat.md/)."""
    here = os.path.dirname(os.path.abspath(__file__))
    while True:
        if os.path.isdir(os.path.join(here, "lat.md")):
            return here
        parent = os.path.dirname(here)
        if parent == here:
            raise RuntimeError("repo root (dir containing lat.md/) not found")
        here = parent


REPO = _repo_root()
ENGLISH_RS = os.path.join(
    REPO, "vendor", "chimera-vocal-synth", "crates", "chimera", "src",
    "phonetics", "english.rs")
CMUDICT = os.path.join(
    REPO, "vendor", "chimera-vocal-synth", "public", "data", "cmudict.txt.gz")

VOWELS = set("aeiouy")


# ---------------------------------------------------------------- Rust tables
def _parse_rust():
    """Read the rule table, the ARPAbet map and the homograph override from Rust.

    Every table is parsed from the source and compared codepoint-exactly, so a
    change in the engine shows up as a failure here rather than as a quietly
    wrong number in a document.
    """
    src = open(ENGLISH_RS, encoding="utf-8").read()

    body = re.search(r"const RULES: &\[Rule\] = &\[(.*?)\n\];", src, re.S).group(1)
    rules = [tuple(m.groups()) for m in re.finditer(
        r'\(\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*"([^"]*)"\s*\)', body)]

    body = re.search(r"fn arpa\(base: &str\) -> Option<&'static str> \{(.*?)\n\}",
                     src, re.S).group(1)
    arpa = {m.group(1): m.group(2) for m in
            re.finditer(r'"([A-Z]{1,2})" => "([^"]*)"', body)}

    body = re.search(r"fn homograph\(w: &str\) -> Option<&'static str> \{(.*?)\n\}",
                     src, re.S).group(1)
    homograph = {m.group(1): m.group(2) for m in
                 re.finditer(r'"([^"]+)" => "([^"]+)"', body)}
    return rules, arpa, homograph


RULES, ARPA, HOMOGRAPH = _parse_rust()


# ---------------------------------------------------------------- the port
def _ctx_ok(word, i, ctx, dirn):
    """`match_ctx` (english.rs:433-460). dirn=-1 walks left, dirn=+1 walks right."""
    if not ctx:
        return True
    pos = i
    for k in range(len(ctx)):
        c = ctx[k] if dirn == 1 else ctx[len(ctx) - 1 - k]
        ch = word[pos] if 0 <= pos < len(word) else None
        if c == "#":
            if ch is not None:
                return False
        elif c == "V":
            if ch is None or ch not in VOWELS:
                return False
        elif c == "C":
            if ch is None or ch in VOWELS:
                return False
        elif ch != c:
            return False
        pos += dirn
    return True


def letter_to_sound(word):
    """`letter_to_sound` (english.rs:465-504): the fallback.

    Returns (phones, [(grapheme, phones)]) -- the second value is the trace the
    app would need in order to show the learner which letters produced which
    sound (english-curriculum.md fork 10).
    """
    w = word.lower()
    out, fired = [], []
    i = 0
    while i < len(w):
        done = False
        for pre, g, post, ph in RULES:
            if not w.startswith(g, i):
                continue
            if not _ctx_ok(w, i - 1, pre, -1):
                continue
            if not _ctx_ok(w, i + len(g), post, 1):
                continue
            if ph:
                out += ph.split()
            fired.append((g, ph))
            i += len(g)
            done = True
            break
        if not done:
            i += 1
    return out, fired


def arpabet_to_segments(phones):
    """`arpabet_to_segments` (english.rs:295-322)."""
    out = []
    for ph in phones.split():
        base = ph.rstrip("012")
        digit = ph[len(base):]
        if not base or not base.isascii() or not base.isupper():
            continue
        stress = {"1": 1, "2": 2}.get(digit, 0)
        if base not in ARPA:
            continue
        ipa = ARPA[base]
        if base == "AH" and stress == 0:
            ipa = "ə"
        if base == "ER" and stress == 0:
            ipa = "ɚ"
        out.append(ipa)
    return out


# ---------------------------------------------------------------- the dictionary
def load_cmudict():
    """`EnglishG2P::load_dict` (english.rs:119-129): last entry wins."""
    d = {}
    with gzip.open(CMUDICT, "rt", errors="ignore") as fh:
        for line in fh:
            tab = line.find("\t")
            if tab > 0:
                d[line[:tab].lower()] = line[tab + 1:].strip()
    return d


DICT = load_cmudict()


def _append_s(segs):
    """`append_s` (english.rs:253-263): the English 's' allomorph."""
    if not segs:
        return
    last = segs[-1]
    if last in ("s", "z", "ʃ", "ʒ", "tʃ", "dʒ"):
        segs += ["ɪ", "z"]
    elif last in ("p", "t", "k", "f", "θ"):
        segs += ["s"]
    else:
        segs += ["z"]


def dict_path(word):
    """What the engine's dictionary path yields for `word`, or None.

    Mirrors `EnglishG2P::word()` (english.rs:180-220): the homograph override
    first, then the dictionary, then a possessive stem.
    """
    lower = word.lower()
    clean = lower.strip("'")
    entry = HOMOGRAPH.get(clean)
    if entry is None:
        entry = DICT.get(clean)
    if entry:
        return arpabet_to_segments(entry)
    stem = clean[:-2] if clean.endswith("'s") else None
    if stem is None and lower.endswith("s'") and not clean.endswith("ss"):
        stem = clean[:-1]
    if stem and len(stem) >= 2:
        entry = HOMOGRAPH.get(stem) or DICT.get(stem)
        if entry:
            segs = arpabet_to_segments(entry)
            _append_s(segs)
            return segs
    return None


def fallback(word):
    """What the engine's own fallback yields for `word`."""
    return letter_to_sound(word.lower())[0]


def display(phones):
    """The document prints IPA 'ɡ' (U+0261) for /g/.

    The engine emits ASCII 'g' (U+0067) on both paths, and `ipa.rs` maps
    U+0261 to it on input, so the two are the same sound. Normalising here means
    a glyph difference can never be scored as a pronunciation difference.
    """
    return "".join("ɡ" if p == "g" else p for p in phones)


def compare(word):
    """(fallback, dictionary, verdict) for one word, as the document shows it."""
    fb = fallback(word)
    db = dict_path(word)
    f = display(fb)
    d = display(db) if db is not None else ""
    return f, d, ("OK" if fb == db else "MISMATCH")


# ---------------------------------------------------------------- the table
# The published word selection, kept as the pedagogical choice it is. The
# orphaned duplicate row (cough under `ou`, which already appears under
# `-ough`) is not reproduced: it made the table count the same word twice.
TABLE = [
    ("-tion", ["action", "nation", "station", "question"]),
    ("-sion", ["vision", "decision"]),
    ("-ture", ["picture", "future"]),
    ("-ough", ["thought", "though", "through", "bought", "tough", "rough",
               "cough", "enough", "dough"]),
    ("-augh", ["daughter", "caught"]),
    ("-igh", ["night", "light", "right", "high", "might"]),
    ("tch", ["watch", "match"]),
    ("dge", ["bridge"]),
    ("sch", ["school", "scholar"]),
    ("ch", ["cheap", "church"]),
    ("sh", ["ship", "shop"]),
    ("th", ["think", "three"]),
    ("ph", ["phone", "photograph"]),
    ("wh", ["white"]),
    ("ck", ["back", "pick"]),
    ("ng", ["sing", "long"]),
    ("qu", ["quick", "quiet"]),
    ("kn", ["know", "knife"]),
    ("wr", ["write", "wrong"]),
    ("-gh", ["laugh"]),
    ("ee", ["see", "need", "green"]),
    ("ea", ["eat", "read"]),
    ("oo", ["moon", "food", "look"]),
    ("ou", ["out", "house"]),
    ("ow", ["now", "town", "down"]),
    ("oi/oy", ["oil", "boy"]),
    ("ai/ay", ["rain", "day"]),
    ("au/aw", ["autumn", "saw"]),
    ("ey", ["they", "key", "money"]),
    ("oa", ["boat", "coat"]),
    ("ar", ["car", "star"]),
    ("ir/ur", ["bird", "first", "turn"]),
    ("or", ["for", "more", "work", "short"]),
    ("-le", ["table", "little", "simple"]),
    ("-ed", ["walked", "wanted"]),
    ("-es", ["boxes", "churches"]),
    ("y", ["my", "yes", "happy", "city"]),
    ("c", ["cat", "cent", "ice", "music"]),
    ("g", ["go", "get", "gem"]),
    ("x", ["box", "six", "next", "tax"]),
    ("silent-e", ["make", "time", "note", "name", "like"]),
    ("er", ["her", "here", "after"]),
    ("ie", ["field"]),
    ("ei", ["receive"]),
    ("ue", ["value", "queue"]),
]

# The wider curated list the prose quotes as the 61.2 % robustness check, kept
# separate from TABLE (the published 116-row table) so the two figures are
# independent. It counts word *slots*: a word that belongs to two families is
# measured twice, because the families are what is sampled, not the vocabulary.
SAMPLE = [
    ("-tion", ["action", "nation", "station", "question", "mention"]),
    ("-sion", ["vision", "television", "decision", "collision"]),
    ("-ture", ["picture", "future", "nature", "adventure"]),
    ("-ough", ["thought", "though", "through", "bought", "brought"]),
    ("-augh", ["daughter", "caught", "taught", "sauce"]),
    ("-igh", ["night", "light", "right", "high", "might"]),
    ("tch/dge", ["watch", "match", "bridge", "judge"]),
    ("-sch", ["school", "scholar", "scheme"]),
    ("ch/sh", ["cheap", "church", "chip", "ship", "shop"]),
    ("th/ph", ["think", "three", "phone", "graph", "photograph"]),
    ("wh/ck", ["white", "which", "back", "pick"]),
    ("ng", ["sing", "long", "thing", "strong"]),
    ("qu", ["quick", "quiet", "question", "square"]),
    ("kn/wr", ["know", "knife", "write", "wrong"]),
    ("-gh", ["night", "light", "high", "laugh"]),
    ("ee/ea", ["see", "need", "green", "eat", "read"]),
    ("oo", ["moon", "food", "book", "look"]),
    ("ou/ow", ["out", "house", "now", "town", "down"]),
    ("oi/oy", ["oil", "boy", "noise", "enjoy"]),
    ("ai/ay", ["rain", "day", "wait", "play"]),
    ("au/aw", ["autumn", "saw", "pause", "draw"]),
    ("ie/ei", ["field", "piece", "receive", "ceiling"]),
    ("ey", ["they", "key", "money", "eye"]),
    ("oa", ["boat", "coat", "road", "goal"]),
    ("ue", ["blue", "true", "value", "queue"]),
    ("ar/er", ["car", "star", "her", "here", "after"]),
    ("ir/ur", ["bird", "first", "girl", "turn"]),
    ("or", ["for", "more", "work", "short"]),
    ("-le", ["table", "little", "simple", "people"]),
    ("-ed/-es", ["walked", "played", "wanted", "boxes", "churches"]),
    ("y", ["yes", "my", "happy", "city", "boy"]),
    ("c", ["cat", "city", "cent", "ice", "music"]),
    ("g", ["go", "get", "giant", "gem", "log"]),
    ("x", ["box", "six", "next", "tax"]),
    ("silent-e", ["make", "time", "note", "name", "like"]),
]


def section_sample():
    """The 152-slot curated sample the prose quotes as a robustness check."""
    rows = []
    for family, words in SAMPLE:
        for w in words:
            rows.append((family, w) + compare(w))
    exact = sum(1 for r in rows if r[4] == "OK")
    distinct = len({r[1] for r in rows})
    print(f"curated sample: {len(rows)} word slots across {len(SAMPLE)} families, "
          f"{distinct} distinct words")
    print(f"exact: {exact}/{len(rows)} = {100 * exact / len(rows):.1f} %")
    print()
    print("per family:")
    fams = {}
    for family, w, f, d, v in rows:
        a = fams.setdefault(family, [0, 0])
        a[0] += 1
        a[1] += (v == "OK")
    for family, (n, ok) in fams.items():
        flag = "  all OK" if ok == n else ""
        print(f"  {family:10} {ok:2}/{n:2}{flag}")


def section_table():
    """The curated table, and the per-family reliability the prose cites."""
    rows = []
    for family, words in TABLE:
        for w in words:
            rows.append((family, w) + compare(w))
    print(f"curated table: {len(rows)} rows, "
          f"{len({r[1] for r in rows})} distinct words")
    exact = sum(1 for r in rows if r[4] == "OK")
    print(f"exact: {exact}/{len(rows)} = {100 * exact / len(rows):.1f} %")
    print()
    for family, w, f, d, v in rows:
        print(f"| `{family}` | {w} | {f} | {d} | {v} |")
    print()
    print("per family:")
    fams = {}
    for family, w, f, d, v in rows:
        a = fams.setdefault(family, [0, 0])
        a[0] += 1
        a[1] += (v == "OK")
    for family, (n, ok) in fams.items():
        flag = "  all OK" if ok == n else ""
        print(f"  {family:10} {ok:2}/{n:2}{flag}")
    return rows


# ---------------------------------------------------------------- the corpus
def section_corpus():
    """The corpus-wide reliability: the fallback against every dictionary word."""
    words = {w: ph for w, ph in DICT.items() if re.fullmatch(r"[a-z']+", w)}
    total = exact = same = 0
    families = {}
    for w in words:
        fb = fallback(w)
        db = dict_path(w)
        if db is None:
            continue
        total += 1
        ok = fb == db
        exact += ok
        same += (len(fb) == len(db))
        for family, pats in TABLE:
            if any(p in w for p in pats):
                a = families.setdefault(family, [0, 0])
                a[0] += 1
                a[1] += ok
    print(f"=== the fallback against {total} CMUdict word types ===")
    print(f"  exact phone-sequence match: {exact} ({100 * exact / total:.1f} %)")
    print(f"  same phone count:          {same} ({100 * same / total:.1f} %)")
    print()
    print("  per family, over the words containing it:")
    for family, (n, ok) in sorted(families.items(), key=lambda kv: -kv[1][1] / kv[1][0]):
        print(f"    {family:10} n={n:6}  exact {100 * ok / n:5.1f} %")


def main(argv):
    wanted = argv[1:] or ["table", "sample", "corpus"]
    if "table" in wanted:
        section_table()
    if "sample" in wanted:
        section_sample()
    if "corpus" in wanted:
        section_corpus()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
