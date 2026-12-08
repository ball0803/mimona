import { Chip } from "@chimera/ui";
import { collectionQuery } from "./format";
import type { CollectionId, CollectionSummary } from "./contract";

/**
 * The collections bar: the six of the practice queue, each a filter on the list.
 *
 * IT IS A BAR AND NOT A LIST: the six collections sit in one row across the top of the screen and
 * the one that is chosen is lit, because the choice filters everything below it. What each
 * collection *is* is said under the bar, in the corpus's own words, so the learner never has to
 * guess what a filter does.
 */
export function CollectionsBar(props: {
  /** the collections the corpus answered with, and their counts */
  readonly collections: readonly CollectionSummary[] | null;
  /** why the collections could not be read */
  readonly collectionsError: string | null;
  /** the collection that is chosen, or none of them */
  readonly collection: CollectionId | null;
  /** the screen's own note, when it has one to say */
  readonly note: string | null;
  /** choose a collection, or let it go again */
  readonly chooseCollection: (id: string) => void;
}) {
  const { collections, collectionsError, collection, note, chooseCollection } = props;
  return (
    <div className="dict-bar">
      <div className="dict-bar-row" role="radiogroup" aria-label="Collections">
        <span className="dict-bar-label">Collections</span>
        {collections?.map((entry) => (
          <Chip
            key={entry.id}
            className="dict-collection"
            toggle={false}
            role="radio"
            aria-checked={collection === entry.id}
            on={collection === entry.id}
            onClick={() => chooseCollection(entry.id)}
          >
            {entry.label}
            <span className="dict-collection-count">{entry.count}</span>
          </Chip>
        ))}
        {collections === null && !collectionsError && <span className="dict-bar-note">Loading…</span>}
      </div>
      {collectionsError && (
        <p className="act-error dict-error">The collections could not be read: {collectionsError}</p>
      )}
      <p className="dict-bar-query">
        {collection === null
          ? "Every saved word. Choosing a collection filters the list by it."
          : collectionQuery(collection)}
      </p>
      {note && <p className="dict-bar-note">{note}</p>}
    </div>
  );
}
