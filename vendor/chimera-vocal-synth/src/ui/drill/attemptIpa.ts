/**
 * The attempt's IPA: the target's, and what the engine heard, read as tokens.
 *
 * WHY A PARSER AND NOT A SPLIT: the engine hands the panel two strings — the target's own IPA and
 * the IPA it aligned the learner against — and both are built by concatenating one symbol per
 * phone, with no separator between them (`crates/drill-core/src/measure.rs`, `heard_ipa`). A word
 * like "ship" is `ʃɪp` with no gap in it, so the string cannot be split on anything: the panel has
 * to know where each phone's symbol ends.
 *
 * WHY THE PLAN IS THE ANCHOR: the plan knows how many phones there are and what each one is, so
 * the parse is driven by the plan and not by guesswork. For every phone of the plan, in order, the
 * parser takes the one symbol that the engine could have written there:
 *
 *   - the phone's own IPA, when the learner made it;
 *   - the phone's `closestOther`, when the measurement was nearer to another vowel;
 *   - the missing mark (`∅`), when the phone was not made at all.
 *
 * The stress mark (`ˈ`) belongs to the phone before it, and an extra sound is written in
 * parentheses — `(æ)` — and does not take a phone's place.
 *
 * IF THE STRINGS DO NOT FIT THE PLAN: the parse fails and the caller shows the plain text. A row
 * of IPA with no highlighting is honest; a row of IPA highlighted against the wrong phone is not.
 */
import type { PhoneMeasure } from "../contract.ts";

/** The mark for a phone that was not made: the engine's own empty-set symbol. */
export const MISSING = "\u2205";

/** The primary stress mark, the one the engine writes before a stressed phone. */
const STRESS = "\u02C8";

/** One symbol of an IPA string, read against the plan. */
export interface IpaToken {
  /** the symbol as written */
  ipa: string;
  /** whether the token carries the stress mark */
  stress: boolean;
  /** whether the token is a sound the learner made that the target does not have */
  extra: boolean;
  /** the plan phone the token stands for; -1 for an extra sound */
  phoneIndex: number;
  /** whether the symbol is the mark for a phone that was not made */
  missing: boolean;
}

/**
 * The IPA string read against the plan, or null when it does not fit.
 *
 * @param text the engine's own IPA string
 * @param phones the plan's phones, as the measurement holds them
 * @param mode which string it is: the target's own, or what the engine heard
 */
export function tokenizeIpa(text: string, phones: PhoneMeasure[], mode: "target" | "heard"): IpaToken[] | null {
  const tokens: IpaToken[] = [];
  let at = 0;
  let phone = 0;

  while (at < text.length) {
    // AN EXTRA SOUND: written in parentheses, and it takes no phone's place.
    if (text[at] === "(") {
      const close = text.indexOf(")", at + 1);
      if (close < 0) return null;
      const ipa = text.slice(at + 1, close);
      tokens.push({ ipa, stress: false, extra: true, phoneIndex: -1, missing: ipa === MISSING });
      at = close + 1;
      continue;
    }

    const plan = phones[phone];
    if (!plan) return null;

    // THE STRESS MARK: it belongs to the phone it stands in front of.
    const stress = text[at] === STRESS;
    if (stress) at += 1;

    const symbol = symbolAt(text, at, plan, mode);
    if (symbol === null) return null;

    tokens.push({ ipa: symbol, stress, extra: false, phoneIndex: phone, missing: symbol === MISSING });
    at += symbol.length;
    phone += 1;
  }

  // THE PLAN IS EXHAUSTED: the string held more or fewer phones than the plan does.
  if (phone !== phones.length) return null;
  return tokens;
}

/**
 * The symbol the engine wrote for one phone, at `at` in the string.
 *
 * THE TARGET'S OWN STRING writes the phone's IPA and nothing else. The heard string writes the
 * phone's own IPA when the learner made it, the vowel it was nearer to when the measurement was
 * off, and the missing mark when the phone was not made at all. A consonant's silence is only
 * written in the string, so it is read from there.
 */
function symbolAt(text: string, at: number, plan: PhoneMeasure, mode: "target" | "heard"): string | null {
  if (mode === "target") {
    return text.startsWith(plan.ipa, at) ? plan.ipa : null;
  }

  // A VOWEL THE ENGINE MEASURED: its own IPA, or the vowel it was nearer to.
  if (plan.kind === "vowel" && plan.measured) {
    const other = plan.closestOther;
    const preferred = plan.off && other ? other : plan.ipa;
    const fallback = plan.off && other ? plan.ipa : other;
    if (text.startsWith(preferred, at)) return preferred;
    if (fallback && text.startsWith(fallback, at)) return fallback;
    return null;
  }

  // A VOWEL THAT WAS NOT MADE: the missing mark.
  if (plan.kind === "vowel") {
    return text.startsWith(MISSING, at) ? MISSING : null;
  }

  // A CONSONANT: its own IPA, or the missing mark when it was silent.
  if (text.startsWith(MISSING, at)) return MISSING;
  return text.startsWith(plan.ipa, at) ? plan.ipa : null;
}
