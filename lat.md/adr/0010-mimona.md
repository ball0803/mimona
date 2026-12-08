# ADR-0010 — The product is called Mimona

**Status:** Accepted

**Context.**

The project shipped under the name "Phoneme Coach". The name had four problems.

- **It named the field, not the product.** A learner hears a whole word, repeats it, and sees how
  their articulators and formants differ from a native speaker's. "Phoneme" is the unit the
  scoring works in, but it is not what the learner does, and it is the wrong thing to put on a
  window title.
- **It said the category out loud.** "Pronunciation coach" is the phrase every competitor — ELSA
  Speak, Speak and the rest — is indexed under. A name that repeats the category is a name that
  competes with the category on every search.
- **It was hard to say.** Two words, and the second one is a compound that has to be spelled to
  be heard. A learner who cannot say the app's name cannot recommend it.
- **A brand has to survive its own category.** The name will be searched next to speech,
  pronunciation and English-learning apps for the life of the product.

The name was chosen for what it says about the work: the app measures a **mimicry** against a
native speaker, the measurement is of a **sonant** — a sound the vocal tract makes with a
constriction and a voice — and every measurement is of a **mouth**. It also reads as *mimosa*, the
tender one, which is the register a coach should be in.

**Decision.**

The product is called **Mimona**.

- **MI**me, s**ON**ant, a **M**outh: the sound your mouth makes when you copy a native speaker.
- The spelling is three syllables — *mi-MOH-na* — with no consonant cluster and no ambiguity
  about where the stress falls, so a learner can hear the name once and say it.
- The name is used in the product's own surface: the window title, the shell's brand line, the
  browser title, the Tauri `productName`, the bundle identifier `app.mimona`, the npm package,
  the Rust crate, the learner's database file and the engine's console prefix.
- **"Phoneme" stays.** It is the domain vocabulary — the target contract, the scorecard and the
  curriculum are all written in phones and formants. The product is renamed; the science is not.

**Consequences.**

- **(+) The name is free in the product's own categories.** A sweep of the registries and the
  stores found no application named Mimona and no registration in the classes this product needs.
  USPTO holds no "mimona" wordmark, live or dead. EUIPO holds one near match — `TIMIMONA`, a
  withdrawn pharmaceutical mark — and nothing else. The WIPO Global Brand Database holds six
  records containing the word, all of them in food, retail or jewellery (classes 14, 29, 30, 31,
  32 and 35) and none in class 9 (software), class 41 (education) or class 42 (software as a
  service). npm, PyPI and crates.io hold no package under the name, and GitHub holds only
  personal profile repositories.
- **(+) The name says what the product does.** It is short enough to fit a window title, and it
  is not the category, so it does not compete with the category on search.
- **(−) A bare search for the name is not clean.** "Mimona" is also the name of a village in the
  Czech Republic, a district in Tripoli, a Norwegian freighter and a Maghrebi Jewish celebration
  spelled *Mimouna*. None of them is a product and none of them is in this product's category,
  but a search for the bare name surfaces them.
- **(−) The name attracts one kind of spam.** "Mimona" is used as a pseudonym on adult-directory
  sites, and those pages rank for a bare name. This is not a trademark matter and it does not
  touch the app's category, but it is a reason to build the name into the product's own store
  listing rather than rely on the bare term.
- **(−) The identifiers change with the name.** The bundle identifier, the npm package, the Rust
  crate, the SQLite file and the lesson-pack id all carry the name, so the rename reaches stored
  data as well as the visible surface.
- **(−) The name is checked, not cleared.** This is a screening search over the public
  registries, not a trademark attorney's opinion. A filing in classes 9, 41 or 42 should still be
  cleared before the name is spent on marketing.

**Related.**

- [[lat.md/product/product]] — what the product is, and who it is for.
- [[lat.md/product/intent]] — the native-speaking goal the measurements serve.
- [[lat.md/adr/0001-tauri-over-kotlin]] — the platforms the name has to work on.
