import { Chip, Screen } from "@chimera/ui";
import { failingText, overallText, trendText } from "./format";
import type { PhoneMasteryRow, ScheduledWordRow, WordSummary } from "./contract";

/**
 * The word list: the corpus itself, searched by text and filtered by language and by sound.
 *
 * THE LIST SHOWS MEASUREMENTS AND NEVER A BARE SCORE: a word's latest overall is shown with its
 * name and its trend with the attempt it is measured from, and a word that has never been scored
 * says so instead of showing a zero ([[lat.md/agents/agent-rules]] → *Every score names a
 * measurement and a reference*).
 */
export function WordListPanel(props: {
  /** the words the corpus answered with */
  readonly words: readonly WordSummary[] | null;
  /** why the words could not be read */
  readonly wordsError: string | null;
  /** the languages the corpus holds */
  readonly languages: readonly string[];
  /** the recurring sounds, and how many words hold each */
  readonly mastery: readonly PhoneMasteryRow[] | null;
  /** why the recurring sounds could not be read */
  readonly masteryError: string | null;
  /** the words that are due */
  readonly due: readonly ScheduledWordRow[] | null;
  /** why the words that are due could not be read */
  readonly dueError: string | null;
  /** the text the learner is searching for */
  readonly query: string;
  /** the language the list is filtered by, or none */
  readonly language: string | null;
  /** the sound the list is filtered by, or none */
  readonly phoneId: string | null;
  /** the word whose record is shown */
  readonly selected: { readonly id: string | null; readonly text: string } | null;
  /** the word being opened, while the corpus is asked for it */
  readonly opening: string | null;
  /** whether an open or a save is in flight */
  readonly busy: boolean;
  /** the id of the search field */
  readonly searchId: string;
  /** the id of the language field */
  readonly languageId: string;
  /** the screen's own setter for the search text */
  readonly setQuery: (value: string) => void;
  /** the screen's own setter for the language filter */
  readonly setLanguage: (value: string | null) => void;
  /** the screen's own setter for the selected word */
  readonly setSelected: (word: { readonly id: string | null; readonly text: string }) => void;
  /** choose a recurring sound: it filters the list, and it is the `phone` collection */
  readonly choosePhone: (id: string) => void;
  /** open a typed word: the corpus's own word if it holds one, the engine's lookup if it does not */
  readonly onOpenLookup: (word: string) => void;
}) {
  const {
    words,
    wordsError,
    languages,
    mastery,
    masteryError,
    due,
    dueError,
    query,
    language,
    phoneId,
    selected,
    opening,
    busy,
    searchId,
    languageId,
    setQuery,
    setLanguage,
    setSelected,
    choosePhone,
    onOpenLookup,
  } = props;

  // THE TYPED WORD IS ALWAYS REACHABLE: when it names no word in the list as it is filtered, it
  // is offered as a lookup, so the search never dead-ends on "not saved".
  const typed = query.trim();
  const inList = words?.some((word) => word.text.trim().toLowerCase() === typed.toLowerCase());
  const lookup = typed.length > 0 && words !== null && !inList ? typed : null;
  const openingHere = opening !== null && opening.trim().toLowerCase() === typed.toLowerCase();

  return (
    <Screen
      title="Words"
      sub={words === null ? "Loading…" : `${words.length} shown`}
      className="dict-list"
      label="The saved words: the corpus, searched by text and filtered by collection, language and sound"
    >
      <div className="dict-list-body">
        <div className="dict-filters">
          <span className="dict-filter">
            <label className="dict-filter-label" htmlFor={searchId}>
              Search
            </label>
            <input
              id={searchId}
              type="text"
              value={query}
              placeholder="a word, or part of one"
              onChange={(event) => setQuery(event.target.value)}
            />
          </span>
          <span className="dict-filter">
            <label className="dict-filter-label" htmlFor={languageId}>
              Language
            </label>
            <select
              id={languageId}
              value={language ?? ""}
              onChange={(event) =>
                setLanguage(event.target.value === "" ? null : event.target.value)
              }
            >
              <option value="">All languages</option>
              {languages.map((known) => (
                <option key={known} value={known}>
                  {known}
                </option>
              ))}
            </select>
          </span>
        </div>

        <div className="dict-detector">
          <h3 className="dict-detector-title">Recurring sounds</h3>
          <p className="dict-note">
            The sounds that come up in several saved words — the join between the words you
            practise and the sounds you practise. Choosing one filters the list by it.
          </p>
          <div className="dict-detector-phones" role="radiogroup" aria-label="Recurring sounds">
            {mastery?.map((row) => (
              <Chip
                key={row.phoneId}
                className="dict-phone"
                toggle={false}
                role="radio"
                aria-checked={phoneId === row.phoneId}
                on={phoneId === row.phoneId}
                onClick={() => choosePhone(row.phoneId)}
              >
                <span className="dict-phone-ipa">{row.ipa}</span>
                <span className="dict-phone-words">
                  {row.words} {row.words === 1 ? "word" : "words"}
                </span>
              </Chip>
            ))}
          </div>
          {masteryError && (
            <p className="act-error dict-error">
              The recurring sounds could not be read: {masteryError}
            </p>
          )}
          {mastery !== null && mastery.length === 0 && (
            <p className="dict-note">
              No sound comes up in more than one saved word yet, so there is no recurring
              problem to show.
            </p>
          )}
        </div>

        {dueError && (
          <p className="act-error dict-error">The words that are due could not be read: {dueError}</p>
        )}
        {due !== null && due.length > 0 && (
          <p className="dict-note">
            <b>Due</b>
            {due.map((entry) => entry.text).join(", ")}
          </p>
        )}

        {wordsError && (
          <p className="act-error dict-error">The words could not be read: {wordsError}</p>
        )}
        {words !== null && words.length === 0 && (
          <p className="dict-waiting">No saved word matches this filter.</p>
        )}

        {lookup !== null && (
          <div className="dict-lookup">
            <p className="dict-note">
              <b>Look this up</b>
              the dictionary can show this word whether the corpus holds it or not: its reading, its
              sounds and its reference. If the corpus already holds it, its saved record opens.
            </p>
            <button
              type="button"
              className={`dict-word is-lookup${selected?.id === null && selected.text === lookup ? " is-selected" : ""}`}
              onClick={() => onOpenLookup(lookup)}
              disabled={busy}
              aria-busy={openingHere}
              aria-current={
                selected?.id === null && selected.text === lookup ? "true" : undefined
              }
            >
              <span className="dict-word-text">{lookup}</span>
              <span className="dict-word-ipa">
                {openingHere ? "opening…" : "look up in the dictionary"}
              </span>
            </button>
          </div>
        )}

        <ul className="dict-words">
          {words?.map((word) => (
            <li key={word.id}>
              <button
                type="button"
                className={`dict-word${selected?.id === word.id ? " is-selected" : ""}`}
                onClick={() => setSelected({ id: word.id, text: word.text })}
                disabled={busy}
                aria-current={selected?.id === word.id ? "true" : undefined}
              >
                <span className="dict-word-text">{word.text}</span>
                <span className="dict-word-score">{overallText(word.overall)}</span>
                <span className="dict-word-ipa">{word.ipa ?? "no reading yet"}</span>
                <span className="dict-word-trend">{trendText(word.trend)}</span>
                <span
                  className={`dict-word-phones${word.problemPhones.length > 0 ? " is-failing" : ""}`}
                >
                  {failingText(word.problemPhones)}
                </span>
                <span className="dict-word-attempts">
                  {word.attempts} {word.attempts === 1 ? "attempt" : "attempts"}
                </span>
              </button>
            </li>
          ))}
        </ul>
      </div>
    </Screen>
  );
}
