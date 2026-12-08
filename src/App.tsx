import { Component, useEffect, useState, type ErrorInfo, type ReactNode } from "react";
import DrillApp from "@chimera/drill";
import { Chip } from "@chimera/ui";
import DictionaryScreen from "./dictionary/DictionaryScreen";
import PerceptionExercise from "./exercise/PerceptionExercise";

/**
 * The app shell.
 *
 * The shell adds nothing to the drill but the boundary that keeps a failure from being a blank
 * page: the vendored tree carries the design system, and the shell only says which of the three
 * surfaces is on screen.
 */
class Boundary extends Component<{ children: ReactNode }, { message: string | null }> {
  state: { message: string | null } = { message: null };

  static getDerivedStateFromError(error: unknown): { message: string } {
    return { message: error instanceof Error ? error.message : String(error) };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error("the drill failed:", error, info);
  }

  render(): ReactNode {
    if (this.state.message !== null) {
      return (
        <div className="shell-error">
          <h1>Phoneme Coach</h1>
          <p>The app could not start.</p>
          <pre>{this.state.message}</pre>
        </div>
      );
    }
    return this.props.children;
  }
}

/**
 * The three surfaces the app ships.
 *
 * "Say it" is the drill: the learner says a word and the app measures them against native
 * speakers. "Hear it" is the perception template: the learner listens and says which one they
 * heard. They are different quantities — one measures production, the other discrimination — so
 * they are separate surfaces, and the shell only says which one is on screen.
 *
 * "Words" is the personal pronunciation dictionary: the words the learner has practised, what was
 * measured on them, and what to work on next ([[lat.md/product/vision]] → *The personal
 * pronunciation dictionary*).
 */
type Template = "perception" | "production" | "dictionary";

export default function App() {
  const [template, setTemplate] = useState<Template>("perception");
  /**
   * The word the shell is sending to the drill.
   *
   * It is set when the learner chooses a word in the dictionary, and it is cleared once the drill
   * has taken it — so the drill is left on whatever word the learner last chose, and the shell does
   * not keep handing it the same one.
   */
  const [drillWord, setDrillWord] = useState<string | undefined>(undefined);

  /** Send the learner to the drill to practise a word of their choosing. */
  function practise(word: string): void {
    setDrillWord(word);
    setTemplate("production");
  }

  // THE WORD IS CLEARED AFTER THE DRILL HAS TAKEN IT: a child's effect runs before its parent's, so
  // by the time this clears the word the drill has already set it on the store. The drill keeps the
  // word it was given, and the shell stops holding it — so the same word chosen again is a change
  // the drill can see, rather than a value that never changed.
  useEffect(() => {
    if (template !== "production" || drillWord === undefined) return;
    setDrillWord(undefined);
  }, [template, drillWord]);

  return (
    <Boundary>
      <div className="shell">
        <header className="shell-bar">
          <h1 className="shell-brand">Phoneme Coach</h1>
          <div className="shell-templates" role="radiogroup" aria-label="Exercise template">
            <Chip
              className="shell-chip"
              toggle={false}
              role="radio"
              aria-checked={template === "perception"}
              on={template === "perception"}
              onClick={() => setTemplate("perception")}
            >
              Hear it
            </Chip>
            <Chip
              className="shell-chip"
              toggle={false}
              role="radio"
              aria-checked={template === "production"}
              on={template === "production"}
              onClick={() => setTemplate("production")}
            >
              Say it
            </Chip>
            <Chip
              className="shell-chip"
              toggle={false}
              role="radio"
              aria-checked={template === "dictionary"}
              on={template === "dictionary"}
              onClick={() => setTemplate("dictionary")}
            >
              Words
            </Chip>
          </div>
        </header>
        <main className="shell-main">
          {template === "perception" ? (
            <PerceptionExercise />
          ) : template === "dictionary" ? (
            <DictionaryScreen onPractice={practise} />
          ) : (
            <DrillApp word={drillWord} />
          )}
        </main>
      </div>
    </Boundary>
  );
}
