/**
 * The curriculum: which sounds v1 drills, and which words it uses.
 *
 * The list is the curriculum's ([[lat.md/product/curriculum]]), and the curriculum is sized by the
 * reference corpus rather than by a word list: every duration score needs a native-speaker
 * distribution for that phone in that word position, so a word the corpus never covers cannot be
 * scored honestly.
 *
 * Each item names the phone to drill and a word that contains it. The pair is the minimal-pair
 * partner the curriculum gives — the word that differs in exactly that one phone and nothing else,
 * which is the sharpest thing a drill can show.
 *
 * The focus phone is resolved in the engine's plan for the word, not assumed: a word the engine
 * plans differently (CMUdict's G2P, and the planner's own expansions) may not contain the phone
 * the curriculum names, and the drill says so rather than drilling a different sound.
 */
export interface DrillItem {
  /** the phone the item is about */
  focus: string;
  /** the phone's name, as the curriculum calls it */
  name: string;
  /** why this phone is in v1 */
  why: string;
  /** the word to drill */
  word: string;
  /** the minimal-pair partner: the same word with that one phone different */
  pair: string;
  /** the pair's other phone, as the curriculum contrasts them */
  contrast: string;
}

/** The v1 items: the curriculum's six focus phones and the words it uses. */
export const DRILL_ITEMS: DrillItem[] = [
  {
    focus: "ə",
    name: "schwa",
    why: "the most frequent English vowel and the most common L2 target; present in nearly every multi-syllable word",
    word: "about",
    pair: "buttercup",
    contrast: "/ə/ ~ /ʌ/",
  },
  {
    focus: "ɪ",
    name: "near-close front unrounded",
    why: "routinely confused with /iː/",
    word: "ship",
    pair: "sheep",
    contrast: "/ɪ/ ~ /iː/",
  },
  {
    focus: "θ",
    name: "voiceless dental fricative",
    why: "commonly substituted with /s/ or /f/",
    word: "think",
    pair: "sink",
    contrast: "/θ/ ~ /s/",
  },
  {
    focus: "ð",
    name: "voiced dental fricative",
    why: "commonly substituted with /z/ or /d/",
    word: "then",
    pair: "den",
    contrast: "/ð/ ~ /d/",
  },
  {
    focus: "ɹ",
    name: "alveolar approximant",
    why: "commonly substituted with /l/",
    word: "right",
    pair: "light",
    contrast: "/ɹ/ ~ /l/",
  },
  {
    focus: "ɹ",
    name: "alveolar approximant",
    why: "commonly substituted with /l/",
    word: "road",
    pair: "load",
    contrast: "/ɹ/ ~ /l/",
  },
  {
    focus: "æ",
    name: "open-mid front unrounded",
    why: "vowel-length confusion",
    word: "bad",
    pair: "bed",
    contrast: "/æ/ ~ /ɛ/",
  },
  {
    focus: "æ",
    name: "open-mid front unrounded",
    why: "vowel-length confusion",
    word: "man",
    pair: "men",
    contrast: "/æ/ ~ /ɛ/",
  },
];

/** The items for one phone. */
export function itemsForFocus(focus: string): DrillItem[] {
  return DRILL_ITEMS.filter((i) => i.focus === focus);
}

/** The six focus phones, in the curriculum's order. */
export const FOCUS_PHONES: { ipa: string; name: string; why: string }[] = (() => {
  const seen = new Set<string>();
  const out: { ipa: string; name: string; why: string }[] = [];
  for (const item of DRILL_ITEMS) {
    if (seen.has(item.focus)) continue;
    seen.add(item.focus);
    out.push({ ipa: item.focus, name: item.name, why: item.why });
  }
  return out;
})();
