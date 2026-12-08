#!/usr/bin/env python3
"""Re-derive every corpus figure cited in the curriculum drafts.

The drafts in docs/curriculum/ are a snapshot of a measurement, not the
measurement itself. This script recomputes the numbers so a future implementer
can check them instead of trusting them -- which is the standard the project
already sets for the scorecard's reference distributions
(lat.md/adr/0004, lat.md/specs/scoring-spec).

    python3 docs/curriculum/analysis/corpus_analysis.py            # everything
    python3 docs/curriculum/analysis/corpus_analysis.py coverage   # one section

Sections map to:
    coverage  -> the coverage matrix (english-curriculum.md S6, README)
    reference -> the phone reference table (english-curriculum.md S4.2)
    lexicon   -> the per-word risk lexicon (english-curriculum.md S4.2)
    context   -> the utterance-context split (english-curriculum.md S4.2 M1)
    segments  -> rhotic / coda-l / reduction (english-curriculum.md S4.2 M2-4)
    pairs     -> context-matched minimal pairs (english-learning-path.md F-7)

Source of truth: vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz
(TSP Speech Database v2, Simplified BSD; MFA 3.4.3, english_us_arpa v3.0.0).
"""

from __future__ import annotations

import csv
import gzip
import io
import math
import os
import sys
from collections import Counter, defaultdict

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
ALIGN = os.path.join(
    REPO, "vendor", "chimera-vocal-synth", "tools", "tsp", "alignment.tsv.gz")

VOWELS = set("AA AE AH AO AW AY EH ER EY IH IY OW OY UH UW".split())

ENGLISH_PHONES = VOWELS | set(
    "B CH D DH F G HH JH K L M N NG P R S SH T TH V W Y Z ZH".split())

# The focus phones of the v1 curriculum, in the order the drafts use them.
FOCUS = ["R", "L", "AE", "EH", "IH", "IY", "TH", "T", "S", "DH", "D", "Z"]


# ---------------------------------------------------------------- loading


def speaker(rec: str) -> str:
    """FA01_03 -> FA01. The corpus records are <speaker>_<sentence>."""
    return rec.split("_")[0].rstrip("0123456789")


def load():
    """Return (word_rows, phone_rows) as (rec, start, end, label) tuples."""
    words, phones = [], []
    with gzip.open(ALIGN, "rt") as fh:
        for row in csv.reader(fh, delimiter="\t"):
            if len(row) < 5:
                continue
            rec, tier, start, end, label = row[0], row[1], float(row[2]), float(row[3]), row[4]
            (words if tier == "word" else phones).append((rec, start, end, label))
    return words, phones


def occurrences(words, phones):
    """Map every phone segment onto the word it belongs to.

    MFA emits a word row and a phone row per segment, both with timings, so a
    phone belongs to the word whose span contains it. A 2 ms tolerance covers
    the rounding in the exported timings.
    """
    by_rec = defaultdict(list)
    for rec, start, end, label in words:
        by_rec[rec].append((start, end, label))
    for rec in by_rec:
        by_rec[rec].sort()

    occ = defaultdict(list)
    for rec, start, end, label in phones:
        hit = None
        for w_start, w_end, w_label in by_rec[rec]:
            if w_start - 0.002 <= start and end <= w_end + 0.002:
                hit = (w_start, w_end, w_label)
                break
        if hit is None:
            continue
        occ[(rec, hit[0])].append((start, (end - start) * 1000.0, hit[2], label))
    return occ


# ------------------------------------------------------------ statistics


def percentile(values, p):
    if not values:
        return None
    values = sorted(values)
    k = (len(values) - 1) * p
    lo, hi = math.floor(k), math.ceil(k)
    if lo == hi:
        return values[lo]
    return values[lo] + (values[hi] - values[lo]) * (k - lo)


def median(values):
    return percentile(values, 0.5)


def iqr(values):
    q1, q3 = percentile(values, 0.25), percentile(values, 0.75)
    return 0.0 if q1 is None else q3 - q1


# ---------------------------------------------------------------- shared


class Corpus:
    """One pass over the alignments, with the derived tables the docs cite."""

    def __init__(self):
        words, phones = load()
        self.occ = occurrences(words, phones)
        self.tokens = []       # (base, stress, pos, word, speaker, dur_ms)
        self.by_word = {}      # word -> [base, ...] (one utterance's sequence)

        for (rec, word_start), items in self.occ.items():
            items.sort()
            n = len(items)
            sequence = [(label.rstrip("012"), label[len(label.rstrip("012")):])
                        for _, _, _, label in items]
            word = items[0][2].lower()
            self.by_word.setdefault(word, Counter())[tuple(s[0] for s in sequence)] += 1
            for i, (start, dur, w_label, label) in enumerate(items):
                base = label.rstrip("012")
                stress = label[len(base):]
                pos = "initial" if i == 0 else ("final" if i == n - 1 else "medial")
                self.tokens.append((base, stress, pos, word, speaker(rec), dur))

        # phone reference: median and IQR over every token of that phone
        self.reference = defaultdict(list)
        for base, _, _, _, _, dur in self.tokens:
            self.reference[base].append(dur)
        self.ref = {}
        for base, durations in self.reference.items():
            self.ref[base] = {
                "n": len(durations),
                "median": median(durations),
                "iqr": iqr(durations),
            }

        # per (phone, word) cell
        self.cells = defaultdict(list)
        self.cell_speakers = defaultdict(set)
        self.word_speakers = defaultdict(set)
        for base, _, _, word, spk, dur in self.tokens:
            self.cells[(base, word)].append(dur)
            self.cell_speakers[(base, word)].add(spk)
            self.word_speakers[word].add(spk)

    def cell(self, word, base):
        durations = self.cells.get((base, word), [])
        if not durations:
            return None
        return {
            "median": median(durations),
            "iqr": iqr(durations),
            "n": len(durations),
            "speakers": len(self.cell_speakers.get((base, word), ())),
        }

    def dev(self, base, word):
        """(word median - phone median) / phone IQR. A robust z-score."""
        c, r = self.cell(word, base), self.ref.get(base)
        if not c or not r or not r["iqr"]:
            return None
        return (c["median"] - r["median"]) / r["iqr"]

    def spread(self, base, word):
        """IQR of the word's occurrences / IQR of the phone. Native disagreement."""
        c, r = self.cell(word, base), self.ref.get(base)
        if not c or not r or not r["iqr"]:
            return None
        return c["iqr"] / r["iqr"]


# -------------------------------------------------------------- sections


def section_coverage(c: Corpus, out):
    """The coverage matrix: which phones and phone x position buckets are usable."""
    pos_tokens = defaultdict(int)
    pos_speakers = defaultdict(set)
    word_types = defaultdict(set)

    for base, _, pos, word, spk, _ in c.tokens:
        pos_tokens[(base, pos)] += 1
        pos_speakers[(base, pos)].add(spk)
        word_types[base].add(word)

    print("=== phone coverage (tokens / speakers / word types) ===")
    print(f"{'ARP':5} {'tokens':>7} {'speakers':>9} {'words':>6}   initial / medial / final"
          f"        status")
    usable = 0
    phone_speakers = defaultdict(set)
    for base, _, _, _, spk, _ in c.tokens:
        phone_speakers[base].add(spk)

    for base in sorted(c.ref, key=lambda b: -c.ref[b]["n"]):
        r = c.ref[base]
        buckets = []
        for pos in ("initial", "medial", "final"):
            n = pos_tokens.get((base, pos), 0)
            s = len(pos_speakers.get((base, pos), ()))
            if n:
                buckets.append(f"{pos[:3]}:{n}/{s}")
        speakers = len(phone_speakers[base])
        if r["n"] >= 50 and speakers >= 8:
            status = "STRONG"
            usable += 1
        elif r["n"] >= 6 and speakers >= 5:
            status = "usable"
            usable += 1
        else:
            status = "WEAK"
        print(f"{base:5} {r['n']:7} {speakers:9} {len(word_types[base]):6}   "
              f"{' '.join(buckets):30} {status}")

    buckets_usable = sum(
        1 for key in pos_tokens
        if pos_tokens[key] >= 6 and len(pos_speakers.get(key, ())) >= 5)
    english = [b for b in c.ref if b in ENGLISH_PHONES]
    total_buckets = len(english) * 3
    print(f"\nphones with a usable reference: {usable}/{len(english)}"
          f"   (English phones only)")
    print(f"phone x position buckets with a usable reference: "
          f"{buckets_usable}/{total_buckets}")
    out.append((usable, len(english), buckets_usable, total_buckets))


def section_reference(c: Corpus, out):
    """The phone reference table used as the baseline for every dev score."""
    print("=== phone reference (the baseline for every dev score) ===")
    print(f"{'phone':6} {'median ms':>10} {'IQR ms':>8} {'tokens':>8}")
    for base in FOCUS:
        if base not in c.ref:
            continue
        r = c.ref[base]
        print(f"{base:6} {r['median']:10.1f} {r['iqr']:8.1f} {r['n']:8}")
    out.append("reference")


def section_lexicon(c: Corpus, out):
    """The per-word risk lexicon: where the native target is least canonical."""
    print("=== per-word risk lexicon (dev = robust z in phone-IQR units) ===")
    print("qualification floor: n >= 3 tokens AND >= 3 speakers")
    for base in FOCUS:
        if base not in c.ref:
            continue
        r = c.ref[base]
        rows = []
        for (b, word), durations in c.cells.items():
            if b != base:
                continue
            speakers = len(c.cell_speakers.get((b, word), ()))
            if len(durations) < 3 or speakers < 3:
                continue
            rows.append((abs(c.dev(base, word)), word, len(durations), speakers,
                         median(durations), c.dev(base, word), c.spread(base, word)))
        if not rows:
            continue
        rows.sort(reverse=True)
        print(f"\n{base} (phone median {r['median']:.0f} ms, IQR {r['iqr']:.0f} ms)")
        print(f"  {'word':14} {'n':>3} {'spk':>4} {'med ms':>8} {'dev':>7} {'spread':>8}")
        for _, word, n, spk, med, dev, spread in rows[:10]:
            print(f"  {word:14} {n:3} {spk:4} {med:8.1f} {dev:+7.2f} {spread:8.2f}")
    out.append("lexicon")


def recording_word_sequences():
    """Per recording, the ordered words, each as (phones, durations_ms)."""
    words, phones = load()
    by_rec = defaultdict(list)
    for rec, start, end, label in words:
        by_rec[rec].append((start, end, label))
    for rec in by_rec:
        by_rec[rec].sort()
    phone_by_rec = defaultdict(list)
    for rec, start, end, label in phones:
        phone_by_rec[rec].append((start, end, label))

    sequences = {}
    for rec in sorted(by_rec):
        word_phones = []
        for w_start, w_end, _ in sorted(by_rec[rec]):
            inside = sorted((s, e, l) for s, e, l in phone_by_rec.get(rec, [])
                            if w_start - 0.002 <= s and e <= w_end + 0.002)
            word_phones.append(([l.rstrip("012") for _, _, l in inside],
                                [(e - s) * 1000.0 for s, e, _ in inside]))
        sequences[rec] = word_phones
    return sequences


def section_context(c: Corpus, out):
    """Mechanism 1: what follows a word-final phone across the word boundary."""
    print("=== utterance context: what follows a word-final phone ===")
    print("(the phone-level reference is the median of a MIXTURE of these)")

    duration_by_next_phone = defaultdict(list)
    for word_phones in recording_word_sequences().values():
        for i, (seq, durations) in enumerate(word_phones):
            for j, base in enumerate(seq):
                if j < len(seq) - 1:
                    nxt = seq[j + 1]
                elif i + 1 < len(word_phones) and word_phones[i + 1][0]:
                    nxt = word_phones[i + 1][0][0]
                else:
                    nxt = "#"
                duration_by_next_phone[(base, nxt)].append(durations[j])

    for base in ["T", "S", "Z", "TH", "DH", "L", "R", "D"]:
        if base not in c.ref:
            continue
        r = c.ref[base]
        rows = []
        for (b, nxt), durations in duration_by_next_phone.items():
            if b != base or len(durations) < 6:
                continue
            rows.append(((median(durations) - r["median"]) / r["iqr"],
                         nxt, len(durations), median(durations)))
        if not rows:
            continue
        rows.sort(reverse=True)
        print(f"\n{base} (phone median {r['median']:.0f} ms, IQR {r['iqr']:.0f} ms)")
        print(f"  {'before':>8} {'n':>5} {'median ms':>10} {'dev':>7}")
        for dev, nxt, n, med in rows:
            print(f"  {nxt:>8} {n:5} {med:10.1f} {dev:+7.2f}")
    out.append("context")


def section_segments(c: Corpus, out):
    """Mechanisms 2-4: rhotic finals, coda /l/, reduced function words."""
    print("=== Mechanism 2: the rhotic vowel is not the consonantal /R/ ===")
    by_pos = defaultdict(list)
    for base, _, pos, _, _, dur in c.tokens:
        if base == "R":
            by_pos[pos].append(dur)
    r = c.ref["R"]
    for pos in ("initial", "medial", "final"):
        v = by_pos.get(pos, [])
        if v:
            print(f"  R {pos:8} n={len(v):5} median={median(v):6.1f} "
                  f"dev={(median(v) - r['median']) / r['iqr']:+.2f}")

    print("\n=== Mechanism 3: the coda /l/ is not the /l/ of 'light' ===")
    rows = []
    for (b, word), durations in c.cells.items():
        if b != "L":
            continue
        speakers = len(c.cell_speakers.get((b, word), ()))
        if len(durations) < 3 or speakers < 3:
            continue
        if not self_is_coda_l(c, word):
            continue
        rows.append((median(durations), word, len(durations), speakers, iqr(durations)))
    rows.sort(reverse=True)
    lref = c.ref["L"]
    print(f"  {'word':12} {'med ms':>8} {'n':>3} {'spk':>4} {'IQR':>7} {'spread':>8}")
    for med, word, n, spk, word_iqr in rows[:20]:
        print(f"  {word:12} {med:8.1f} {n:3} {spk:4} {word_iqr:7.1f} "
              f"{word_iqr / lref['iqr']:8.2f}")

    print("\n=== Mechanism 4: the function word is reduced ===")
    for word, base in [("and", "AE"), ("as", "AE"), ("had", "AE"), ("than", "AE"),
                        ("its", "S"), ("gets", "S"), ("then", "DH")]:
        cell = c.cell(word, base)
        if not cell:
            continue
        r = c.ref[base]
        print(f"  {word:8} {base:3} {cell['median']:6.1f} ms "
              f"({cell['n']}t/{cell['speakers']}s)  phone median {r['median']:.0f} ms"
              f"  dev={(cell['median'] - r['median']) / r['iqr']:+.2f}")
    out.append("segments")


def self_is_coda_l(c: Corpus, word: str) -> bool:
    """True when the /l/ in this word follows a vowel and is not pre-vocalic."""
    sequences = c.by_word.get(word, {})
    if not sequences:
        return False
    seq = sequences.most_common(1)[0][0]
    for j, base in enumerate(seq):
        if base != "L":
            continue
        prev = seq[j - 1] if j > 0 else "#"
        nxt = seq[j + 1] if j < len(seq) - 1 else "#"
        if prev in VOWELS and nxt not in VOWELS:
            return True
    return False


def rl_classes(seq):
    """The realisation class of every /R/ and /l/ in a word's phone sequence.

    A canonical /R/ is one preceded by a consonant or a word boundary; a
    canonical /l/ is one followed by a vowel. The other two classes are the
    r-coloured offglide and the dark coda /l/, which are different segments
    from the ones the /r/-/l/ lesson teaches.
    """
    found = set()
    for j, base in enumerate(seq):
        if base == "R":
            prev = seq[j - 1] if j > 0 else "#"
            found.add("R-canonical" if prev not in VOWELS else "R-rhotic")
        elif base == "L":
            nxt = seq[j + 1] if j < len(seq) - 1 else "#"
            found.add("L-canonical" if nxt in VOWELS else "L-coda")
    return found


def section_pairs(c: Corpus, out):
    """F-7: every minimal pair, flagged for whether the contexts match."""
    print("=== minimal pairs with usable references on the differing phone ===")
    print("(n >= 6 tokens and >= 5 speakers on BOTH sides)")
    print("CTX-CONFOUND: the two words differ in the /r/-/l/ realisation as well,")
    print("               so the pair varies more than its stated contrast.\n")

    canonical = {"R-canonical", "L-canonical"}

    def usable(word, base):
        cell = c.cell(word, base)
        return cell and cell["n"] >= 6 and cell["speakers"] >= 5

    sequences = {w: s.most_common(1)[0][0] for w, s in c.by_word.items()}
    names = sorted(sequences)
    printed = 0
    for i, w1 in enumerate(names):
        s1 = sequences[w1]
        for w2 in names[i + 1:]:
            s2 = sequences[w2]
            if len(s1) != len(s2):
                continue
            diff = [k for k, (a, b) in enumerate(zip(s1, s2)) if a != b]
            if len(diff) != 1:
                continue
            k = diff[0]
            p1, p2 = s1[k], s2[k]
            if not (usable(w1, p1) and usable(w2, p2)):
                continue

            classes1, classes2 = rl_classes(s1), rl_classes(s2)
            if {p1, p2} == {"R", "L"}:
                ok1 = ("R-canonical" if p1 == "R" else "L-canonical") in classes1
                ok2 = ("R-canonical" if p2 == "R" else "L-canonical") in classes2
                verdict = "CTX-MATCH" if (ok1 and ok2) else "CTX-CONFOUND"
            elif classes1 and classes2 and classes1 != classes2:
                noncanonical = (classes1 | classes2) - canonical
                verdict = "CTX-CONFOUND" if noncanonical else "CTX-MATCH"
            else:
                verdict = "n/a"

            c1, c2 = c.cell(w1, p1), c.cell(w2, p2)
            print(f"  [{verdict:14}] {w1:9}({p1:2} {c1['median']:5.0f}ms "
                  f"{c1['n']:>3}t/{c1['speakers']:>2}s "
                  f"{','.join(sorted(classes1)) or '-':28}) ~ "
                  f"{w2:9}({p2:2} {c2['median']:5.0f}ms {c2['n']:>3}t/"
                  f"{c2['speakers']:>2}s {','.join(sorted(classes2)) or '-'})")
            printed += 1
    print(f"\n{printed} pairs")
    out.append("pairs")


def section_rhotic(c: Corpus, out):
    """The rhotic continuum: the corpus labels it two ways, the engine a third."""
    print("=== the rhotic continuum, as the corpus actually labels it ===")

    consonantal, offglide, rhotic_vowel = [], [], []
    for (rec, word_start), items in c.occ.items():
        items.sort()
        sequence = [label.rstrip("012") for _, _, _, label in items]
        for i, (_, dur, _, label) in enumerate(items):
            base = label.rstrip("012")
            prev = sequence[i - 1] if i > 0 else "#"
            if base == "ER":
                rhotic_vowel.append(dur)
            elif base == "R":
                (consonantal if prev not in VOWELS else offglide).append(dur)

    def report(name, values):
        if not values:
            print(f"  {name:38} (none)")
            return
        print(f"  {name:38} n={len(values):5} median={median(values):6.1f} "
              f"IQR={iqr(values):5.1f}")

    report("R preceded by a consonant", consonantal)
    report("R preceded by a vowel (offglide)", offglide)
    report("ER (the rhotic vowel phoneme)", rhotic_vowel)
    report("R, all labels", consonantal + offglide)
    report("R + ER together", consonantal + offglide + rhotic_vowel)

    label_r = consonantal + offglide
    inflation = (median(label_r) - median(consonantal)) / median(consonantal)
    print(f"\n  using every R-labelled token inflates the /R/ median by "
          f"{100 * inflation:+.0f}%")
    print(f"  the consonantal subset is the one the /r/ lesson needs: "
          f"n={len(consonantal)}, median={median(consonantal):.1f}, IQR={iqr(consonantal):.1f}")

    variants = defaultdict(Counter)
    for (rec, word_start), items in c.occ.items():
        items.sort()
        sequence = [label.rstrip("012") for _, _, _, label in items]
        word = items[0][2].lower()
        if sequence and (sequence[-1] == "ER"
                         or (len(sequence) > 1 and sequence[-1] == "R"
                             and sequence[-2] in VOWELS)):
            variants[word][" ".join(sequence)] += 1

    ambiguous = {w: v for w, v in variants.items() if len(v) > 1}
    total = sum(sum(v.values()) for v in ambiguous.values())
    print(f"\n  words the corpus transcribes BOTH ways: {len(ambiguous)} "
          f"({total} tokens)")
    for word, counts in sorted(ambiguous.items()):
        rendered = "   ".join(f"{s}:{c}" for s, c in counts.most_common())
        print(f"    {word:9} {rendered}")
    out.append("rhotic")


SECTIONS = {
    "coverage": section_coverage,
    "reference": section_reference,
    "lexicon": section_lexicon,
    "context": section_context,
    "segments": section_segments,
    "rhotic": section_rhotic,
    "pairs": section_pairs,
}


def main(argv):
    wanted = argv[1:] or list(SECTIONS)
    unknown = [w for w in wanted if w not in SECTIONS]
    if unknown:
        print(f"unknown section(s): {', '.join(unknown)}")
        print(f"available: {', '.join(SECTIONS)}")
        return 2
    c = Corpus()
    out = []
    for name in wanted:
        SECTIONS[name](c, out)
        print()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
