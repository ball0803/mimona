import { useState } from "react";
import { Chip } from "../components/Screen.tsx";
import { FOCUS_PHONES, itemsForFocus } from "../items.ts";
import { useStore } from "../store.ts";
import "./drill.css";

/**
 * The item picker: the six focus phones of the v1 curriculum, and the words each one is drilled
 * with.
 *
 * WHY THE PICKER KEEPS ITS OWN FOCUS: the engine resolves the focus phone in the plan for the
 * word, not from the curriculum ([[lat.md/product/curriculum]]), so a word whose plan has no such
 * phone clears the focus in the store. The picker remembers what the learner chose anyway — that
 * is the sound they are drilling — and keeps offering its words, so a plan that cannot be drilled
 * is something the drill can report, not a dead end.
 */
export function ItemPicker() {
  const focus = useStore((s) => s.focus);
  const setFocus = useStore((s) => s.setFocus);
  const setWord = useStore((s) => s.setWord);
  const [chosen, setChosen] = useState<string | null>(null);
  const ipa = chosen ?? focus;
  const items = ipa ? itemsForFocus(ipa) : [];
  const phone = FOCUS_PHONES.find((p) => p.ipa === ipa) ?? null;

  /** Choose the sound, and a word that has it: the drill is always about both. */
  const pickFocus = (symbol: string) => {
    setChosen(symbol);
    const first = itemsForFocus(symbol)[0];
    void setFocus(symbol);
    if (first) void setWord(first.word);
  };

  /** Choose the word. The focus goes first, so the engine's plan resolves the phone in it. */
  const pickWord = (word: string) => {
    if (ipa) void setFocus(ipa);
    void setWord(word);
  };

  return (
    <div className="drill-picker">
      <div className="drill-picker-row" role="radiogroup" aria-label="Sound to drill">
        <span className="drill-picker-label">Sound</span>
        {FOCUS_PHONES.map((p) => (
          <Chip
            key={p.ipa}
            className="drill-chip"
            toggle={false}
            role="radio"
            aria-checked={ipa === p.ipa}
            on={ipa === p.ipa}
            title={`${p.name} — ${p.why}`}
            onClick={() => pickFocus(p.ipa)}
          >
            {p.ipa} {p.name}
          </Chip>
        ))}
      </div>
      <div className="drill-picker-row" role="radiogroup" aria-label="Word to drill">
        <span className="drill-picker-label">Word</span>
        {items.map((item) => (
          <Chip
            key={item.word}
            className="drill-chip"
            toggle={false}
            role="radio"
            aria-checked={false}
            title={`${item.word} — contrasted with ${item.pair} (${item.contrast})`}
            onClick={() => pickWord(item.word)}
          >
            {item.word}
          </Chip>
        ))}
      </div>
      {phone && (
        <p className="drill-picker-why">
          <b>{phone.name}</b> — {phone.why}
        </p>
      )}
    </div>
  );
}
