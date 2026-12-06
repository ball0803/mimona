/**
 * The drill's own small tables: what each articulator key is called, what unit its coordinate is
 * in, the corpus the native distributions come from, and the words the scorecard says when there
 * is no score yet.
 *
 * WHY THEY ARE HERE AND NOT IN THE CONTRACT: the contract (`src/ui/contract.ts`) carries the
 * numbers and the keys, and the engine's own documentation says what each key means
 * (`crates/chimera/src/anatomy/human.rs`: "Articulator state (template coordinates, cm, unless
 * noted)"). A key on its own — `ttX` — means nothing to a learner, and a coordinate without its
 * unit is half a number, so both are written down once, here, where the panel cannot get them
 * wrong.
 */
import { NOT_SCORED_YET } from "../subScores.ts";

/**
 * The name of each articulator, as the learner reads it, the unit of its coordinate, and the slot
 * it belongs to.
 *
 * The unit is the engine's: centimetres for the positions and the openings, square centimetres
 * for the velum's port area, and nothing at all for the 0..1 shaping factors (the curl, the lip
 * spreading, the twang). A factor with no unit is shown as the number it is.
 *
 * THE SLOT is the colour the articulator is drawn in on the mouth — the vendor's four control
 * slots: green for the tongue, red for the jaw, pink for the lips, white for the soft palate. The
 * instruction list marks each row with the same colour, so a row on the screen and a dot on the
 * mouth are the same thing.
 */
export const ARTICULATORS: Record<string, { name: string; unit: string; slot: string }> = {
  jaw: { name: "Jaw", unit: "cm", slot: "var(--red)" },
  tbX: { name: "Tongue body X", unit: "cm", slot: "var(--green)" },
  tbY: { name: "Tongue body Y", unit: "cm", slot: "var(--green)" },
  ttX: { name: "Tongue tip X", unit: "cm", slot: "var(--green)" },
  ttY: { name: "Tongue tip Y", unit: "cm", slot: "var(--green)" },
  ttCurl: { name: "Tip curl", unit: "", slot: "var(--green)" },
  root: { name: "Tongue root", unit: "cm", slot: "var(--green)" },
  dorsum: { name: "Tongue dorsum", unit: "", slot: "var(--green)" },
  lipAp: { name: "Lip aperture", unit: "cm", slot: "var(--pink)" },
  lipProt: { name: "Lip protrusion", unit: "cm", slot: "var(--pink)" },
  lipWidth: { name: "Lip spreading", unit: "", slot: "var(--pink)" },
  labiodental: { name: "Lip to teeth", unit: "", slot: "var(--pink)" },
  velum: { name: "Velum", unit: "cm²", slot: "var(--white)" },
  epilarynx: { name: "Epilarynx", unit: "", slot: "var(--white)" },
  ventricular: { name: "Ventricular folds", unit: "", slot: "var(--white)" },
  lateral: { name: "Lateral channel", unit: "", slot: "var(--white)" },
  larynx: { name: "Larynx", unit: "cm", slot: "var(--label)" },
};

/**
 * The reference corpus the native-speaker distributions come from.
 *
 * The contract says the scorecard's reference names its source ("tsp" for the reference corpus),
 * and the curriculum says which corpus that is: the TSP Speech Database
 * ([[lat.md/product/curriculum]]). While there is no scorecard, this is the corpus the panel
 * names next to the reference distribution.
 */
export const REFERENCE_SOURCE = "TSP";

/**
 * The short form of the pending state, taken from the contract's own sentence rather than written
 * out again: `NOT_SCORED_YET` is "not scored yet — the scoring service is not built, …", so the
 * value cell says the first clause and the panel says the whole sentence once.
 */
export const NOT_SCORED_SHORT = NOT_SCORED_YET.split("—")[0]?.trim() ?? NOT_SCORED_YET;

/** The articulator's name, or its own key when the engine names one this table does not know. */
export function articulatorName(key: string): string {
  return ARTICULATORS[key]?.name ?? key;
}

/** The unit of the articulator's coordinate: centimetres, square centimetres, or none. */
export function articulatorUnit(key: string): string {
  return ARTICULATORS[key]?.unit ?? "";
}

/** The colour the articulator is drawn in on the mouth. */
export function articulatorSlot(key: string): string {
  return ARTICULATORS[key]?.slot ?? "var(--label)";
}
