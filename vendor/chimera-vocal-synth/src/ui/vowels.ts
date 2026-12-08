/**
 * The reference a vowel is measured against: the target's own vowels, as this body makes them.
 *
 * WHY THIS IS SEPARATE FROM THE ATTEMPT: the engine measures the attempt now, and it answers with
 * the target's formants for every phone it measured ([[lat.md/specs/scoring-spec]]). What is left
 * here is the REFERENCE — the catalogue's calibrated vowels, blended over the body's weights — and
 * the word's own target, which wins over the catalogue's blend.
 *
 * THE ARITHMETIC IS THE CHART'S: a formant is the weighted mean of the bodies' formants, over the
 * bodies that have one, normalised by their weights — the same arithmetic the vowel map uses to
 * place the reference vowels, so the chart and the reference cannot disagree.
 */
import { bodyWeights, type BodyMix } from "./body.ts";
import type { Catalog, TargetSpec, VowelTarget } from "./contract.ts";

/**
 * The catalogue's vowels, as this body produces them: the per-preset tables blended by the
 * body's weights.
 */
export function blendedVowels(
  catalog: Catalog,
  body: BodyMix,
): Map<string, { F1: number; F2: number }> {
  const parts = bodyWeights(body)
    .filter(([, w]) => w > 0)
    .map(([name, w]) => ({ w, table: catalog.vowelTargets[name] ?? {} }));
  const ipas = new Set<string>();
  for (const part of parts) for (const ipa of Object.keys(part.table)) ipas.add(ipa);

  const out = new Map<string, { F1: number; F2: number }>();
  for (const ipa of ipas) {
    const at = (f: (t: VowelTarget) => number | undefined) => {
      let acc = 0, ws = 0;
      for (const part of parts) {
        const x = f(part.table[ipa]);
        if (x !== undefined) {
          acc += part.w * x;
          ws += part.w;
        }
      }
      return ws > 0 ? acc / ws : undefined;
    };
    const F1 = at((t) => t.formants[0]);
    const F2 = at((t) => t.formants[1]);
    if (F1 !== undefined && F2 !== undefined) out.set(ipa, { F1, F2 });
  }
  return out;
}

/**
 * The reference a vowel is measured against: the target for THIS body.
 *
 * THE WORD'S OWN TARGET FIRST: the plan carries the targets the core computed for the body the
 * word was rendered with — the blended ones, so a woman's target is a woman's target and not a
 * man's target played higher. When the phone is not in the word's plan (a competitor in the vowel
 * space), the catalogue's per-preset tables are blended by the body's weights instead.
 */
export function vowelReference(
  spec: TargetSpec | null,
  ipa: string,
  catalog: Catalog | null,
  body: BodyMix,
): { F1: number; F2: number } | null {
  const phone = spec?.phonemes.find((p) => p.ipa === ipa);
  const formants = phone?.targets.formantsHz ?? [];
  if (formants.length >= 2) return { F1: formants[0]!, F2: formants[1]! };
  if (!catalog) return null;
  return blendedVowels(catalog, body).get(ipa) ?? null;
}
