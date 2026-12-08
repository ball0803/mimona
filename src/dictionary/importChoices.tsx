import { Chip, Screen } from "@chimera/ui";
import type { PendingChoice } from "./contract";

/**
 * The readings waiting for the learner: one word, the readings it may be read as, and the
 * learner's answer.
 *
 * THE CHOICE IS THE LEARNER'S: nothing here is guessed and nothing here is measured. The platform
 * could not map a reading to one phone, so the readings are named and the learner picks — and the
 * reading they pick is the one that is stored
 * ([[lat.md/plans/platform-roadmap]] → *P5.9*).
 */
export function ImportChoicePanel(props: {
  /** the readings that are waiting */
  readonly choices: readonly PendingChoice[] | null;
  /** why they could not be read */
  readonly choicesError: string | null;
  /** the choice being answered, while the answer is on its way */
  readonly confirming: string | null;
  /** the learner's answer */
  readonly onConfirm: (choiceId: string, index: number) => void;
}) {
  const { choices, choicesError, confirming, onConfirm } = props;

  if (choicesError !== null) {
    return (
      <Screen
        title="Readings to confirm"
        className="dict-choices"
        label="The readings waiting for you"
      >
        <p className="act-error dict-error">
          The waiting readings could not be read: {choicesError}
        </p>
      </Screen>
    );
  }

  if (choices === null || choices.length === 0) return null;

  return (
    <Screen
      title="Readings to confirm"
      sub={`${choices.length} waiting`}
      className="dict-choices"
      label="The readings waiting for you"
    >
      <p className="dict-note">
        <b>Pick one</b>
        a word's reading was not one-to-one. The reading you pick is the one that is stored.
      </p>
      {choices.map((choice) => (
        <div key={choice.id} className="dict-choice">
          <p className="dict-choice-word">
            <b>{choice.word}</b>
            {choice.accent ? ` (${choice.accent})` : ""}
          </p>
          <div className="dict-choice-readings">
            {choice.alternatives.map((reading, index) => (
              <Chip
                key={reading.ipa}
                className="dict-choice-reading"
                toggle={false}
                disabled={confirming !== null}
                onClick={() => onConfirm(choice.id, index)}
              >
                {reading.ipa}
              </Chip>
            ))}
          </div>
        </div>
      ))}
    </Screen>
  );
}
