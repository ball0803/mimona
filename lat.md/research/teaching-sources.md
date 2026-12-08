# Teaching sources

The licence, the rights, and the attribution each external teaching source carries — read from the source itself, not recalled.

> Every row was checked against the upstream page, file or licence text. Where two pages disagree, both readings are recorded.

**Status:** research complete, no application code written.
**Question:** which teaching materials may be redistributed inside a commercial app, on what terms, and with what attribution?

## How this was checked

Each licence below was read at the place it is published, not inferred from a search result.

| Source type | Where the licence was read |
| --- | --- |
| Web licence pages | the page's own statement, plus the licence strings its scripts emit |
| Webfont and font packages | CTAN's package API, the SIL font pages, the `LICENSE` file in the repository |
| Wikimedia Commons files | the MediaWiki API's `extmetadata` licence block per file |
| JavaScript libraries | the repository's `LICENSE` file and the data files it ships |
| Institutional sites | the footer or licence block on the page itself |
| Reference books | the publisher's catalogue entry and rights page |

Two things follow from this method. A host site's licence does **not** govern a file it merely
hosts, so every Wikimedia Commons and every dataset is recorded per file. And where two official
pages of the same organisation disagree, the disagreement is itself a finding and appears in
[[lat.md/research/teaching-sources]] under "Licence discrepancies" below.

## The IPA chart

The International Phonetic Association's chart, and the one asset whose licence is unambiguous
about commercial use.

| Property | Value |
| --- | --- |
| Current licence | **CC BY-SA 4.0** — <https://www.internationalphoneticassociation.org/content/ipa-chart> |
| Legacy page licence | **CC BY-SA 3.0 Unported** — <https://www.internationalphoneticassociation.org/content/full-ipa-chart> |
| Chart files | PDF (plain and with tooltips), SVG, PNG at 300/600/1200 ppi, JPEG, sub-charts, "List of symbols and diacritics" PDF |
| Four-fonts page | <https://www.internationalphoneticassociation.org/IPAcharts/IPA_charts_E/IPA_charts_E.html> |
| Fonts offered | IPA Kiel / LS Uni, Doulos SIL, DejaVu Sans, unitipa |
| Commercial use | **permitted** by CC BY-SA 4.0, with attribution and share-alike on adaptations |

The chart's own statement covers "the IPA Chart and all its subparts in all fonts, languages,
and formats". The attribution the IPA asks for has the form:

```
[REF], [LINK], available under a [L_SHORT].
Copyright © YYYY International Phonetic Association.
Date of access: [DD Month YYYY].
```

The four-fonts page carries a second, narrower statement in its footer: *"Copyright material
available on this webpage is licensed under a CC BY-NC-ND licence unless indicated otherwise."*
Read together, the chart files are BY-SA 4.0 and the surrounding page material — the interactive
i-chart's own design and its audio — is NC-ND unless a per-file panel says otherwise. This is
recorded in "Licence discrepancies" below because it is easy to quote the wrong one.

## The IPA i-chart and its audio

The i-chart is the interactive symbol chart; the recordings are what a learner actually hears.

| Item | Terms |
| --- | --- |
| i-chart fonts | IPA Sans under **CC BY-SA 4.0**, a derivative of DejaVu Sans Book; design, graphics and font modifications © Małgorzata Deroń; beta-testing by Soohwan Jung (UCLA) |
| IPA logo | Created by Greg Newton and John Esling (University of Victoria) |
| Audio credits | Esling, House, Ladefoged and Wells |
| Recordings use | Free of charge for research and educational use |
| Recordings redistribution | **Expressly prohibited** without the written consent of the copyright holders |
| Recordings commercial use | **Expressly prohibited** without written consent |
| Linking | Permitted, with proper attribution |
| Mirroring | Not permitted |

Source: <https://www.internationalphoneticassociation.org/content/ipa-recordings-copyright>.

The practical consequence is narrow and firm: the IPA's own audio may be **linked and played
from the IPA's site**, but it may not be copied into a shipped app, and it may not be used
commercially. The IPA's audio is therefore out of scope for a redistributed commercial product
no matter how it is attributed.

## Articulatory diagrams

Two independent sources of static articulatory illustrations, one clean and one mixed.

### The CC0 set

`drammock/phonetics-teaching-assets` — a university teaching set released into the public domain.

| Property | Value |
| --- | --- |
| Repository | <https://github.com/drammock/phonetics-teaching-assets> |
| Commit read | `4d02e4aadcef2f8f6b92d2e55b43e8d61e8ce39e` |
| Licence | **CC0 1.0 Universal** (`LICENSE` file) |
| Origin | University of Washington Linguistics Department, probably 2010 |
| Contents | 37 consonant SVGs and 7 vowel SVGs, each with a Windows Metafile twin, plus `glottis/` and `airstream_mechanisms/` directories |
| Stated terms | Distributed "as-is", with no additions or corrections claimed |

Coverage against the six v1 focus phones was established by reading the SVG geometry, not by
guessing from file names — the files encode voicing as a larynx marker, and the voicing marker
was compared across files to decide which is which.

| Focus phone | Asset | Verdict |
| --- | --- | --- |
| /ə/ | — | **absent** — the vowel set is `æ a ɛ i ɪ u ʊ` |
| /ɪ/ | `ɪ.svg` | present (near-close front unrounded) |
| /θ/ | `θ.svg` | present (voiceless dental fricative) |
| /ð/ | `eth.svg` | present (voiced dental fricative) |
| /ɹ/ | `r_retroflex.svg` | present (retroflex approximant) |
| /æ/ | `æ.svg` | present (open-mid front unrounded) |

`neutral.svg` is a resting vocal tract, not a phoneme, and `r_retroflex.svg` carries no filename
Unicode: it is the English /ɹ/, not a trill or a tap.

### Wikimedia Commons files

Commons files carry their own licences, which differ per file even inside one category.

| File | Licence | Attribution owed to |
| --- | --- | --- |
| `File:IPA chart 2020.svg` | CC BY-SA 3.0 | International Phonetic Association |
| `File:IPA unitipa (2026).pdf` | CC BY-SA 4.0 | International Phonetic Association |
| `File:IPA vowel chart.svg` | CC BY-SA 4.0 | — |
| `File:IPA English Vowels and Diphthongs with Sound Examples.svg` | CC BY-SA 4.0 | TheCPMills |
| `File:Midsagittal diagram unlabeled.svg` | **CC0** | Wugapodes |
| `File:VocalTract.svg` | CC BY 3.0 | Tavin |
| `File:Blank vowel trapezoid.png` | public domain | — |
| `File:Blank vowel trapezoid.svg` | public domain | — |
| `File:IPA vowel trapezium.svg` | CC BY-SA 3.0 (API) / GFDL + cc-by-sa-2.5,2.0,1.0 (wikitext) | — |
| `File:English vowel chart.png` | CC BY-SA 3.0 | Zhen Lin |

The vowels in the Commons set are the IPA's own chart, so they add no coverage that the
IPA chart itself does not already provide.

## Phoneme data

Machine-readable phoneme inventories and feature systems, all open, with one licence conflict.

| Project | Licence | What it holds |
| --- | --- | --- |
| [PanPhon](https://github.com/dmort27/panphon) | **MIT** | 24 feature columns and 147 phones in `panphon/data/ipa_bases.csv`; `panphon/feature_systems.py` registers the `panphon` and `phoible` systems, with `DEFAULT_SYSTEM = "panphon"`; the `phoible` system downloads `phoible-v2.0.1.zip` at runtime |
| [pHOIBLE](https://github.com/cldf-datasets/phoible) | repository `CC-BY-4.0`; website says **CC BY-SA 3.0 Unported** | CLDF data: 3,020 inventories, 2,177 languages, 3,164 segment types, 37 feature columns including `strident`, `sonorant`, `approximant`, `tap`, `trill`, `nasal`, `lateral`, `continuant`, `fortis` and the laryngeal and click features |
| [ipa-dict](https://github.com/open-dict-data/ipa-dict) | repository **MIT**; datasets keep their own licences | IPA transcriptions of many languages: `en_US` from `cmudict-ipa` (MIT), `en_UK` from `ipacards` (GPL 3.0), German CC BY-SA, others CC BY-SA 3.0, CC BY-NC 4.0, CC BY-NC-SA 4.0, CC BY 4.0 or CC BY-SA 2.5 |
| [Epitran](https://github.com/dmort27/epitran) | **MIT** | grapheme-to-phoneme rules for many orthographies |

Two of these need care before anything ships. pHOIBLE's own repository metadata and its own
website state different licences, and ipa-dict's repository is MIT while the datasets inside it
are not. Both are recorded as discrepancies below.

## Fonts

Fonts that must render IPA symbols in the app, and what each may be used under.

| Font | Licence | Source |
| --- | --- | --- |
| Doulos SIL | SIL Open Font License | <https://software.sil.org/doulos/> — complete IPA support |
| Charis SIL | SIL Open Font License | <https://software.sil.org/charis/> |
| IPA Sans | CC BY-SA 4.0 | from the IPA's i-chart pages; derivative of DejaVu Sans Book |
| `unitipa` (CTAN package) | **GPL-3.0+ and FDL**, v0.4 (2021-10-20), author `niranjan`, marked obsolete | <https://ctan.org/json/2.0/pkg/unitipa> |
| `tipa` (CTAN package) | LPPL 1.2 | <https://ctan.org/pkg/tipa> |
| `ipaex` / `ipaex-type1` | other-free | CTAN |
| `stoneipa` | LPPL 1.3 | CTAN |

The IPA's four-fonts page links `unitipa` to CTAN's `tipa` package. GPL and FDL are copyleft
licences aimed at software and documentation, which is the wrong shape for a font shipped inside
a proprietary app. Doulos SIL and IPA Sans are the low-risk choices, and both are OFL or BY-SA.

## Books

The two reference works behind the teaching notes, and where permission has to be sought.

| Work | Facts | Rights position |
| --- | --- | --- |
| *Handbook of the IPA*, International Phonetic Association (1999), Cambridge University Press | 213 pages; ISBN 9780521637510 (paperback), 9780511807954 and 9781107266490 (eBook) | Online access is a benefit of IPA membership, not an open licence. Copying its text or charts needs the Cambridge permission process |
| *Phonetic Symbol Guide*, Pullum & Ladusaw, 2nd ed. (1996), University of Chicago Press | 358 pages, 375 line drawings; ISBN 9780226685359 (cloth), 9780226685366 (paperback), eISBN 9780226924885 | Publisher's rights page gives the route: a permissions PDF form for republication, Copyright Clearance Center for course use |

Both are reference works. They inform what a teaching note says; their diagrams and text are not
assets the app may ship without a licence.

Note for the curriculum: the second book's author and title are **not** what the earlier note
said. See "Corrections" below.

## Institutional sources

Institutional sites carry the strongest restrictions, and two of them cannot go into a
redistributable commercial app at all.

| Source | Licence as published | Verdict for redistribution |
| --- | --- | --- |
| **Sounds of Speech** (University of Iowa) | No Creative Commons licence. The app is published by the University of Iowa Research Foundation (App Store seller and artist name; bundle `edu.uiowa.enterprise.soundsofspeech`, copyright line © 2014); the web app footer reads "© {year} The University of Iowa | Developed by …", with `uirf@uiowa.edu` and 2800 University Capitol Centre, Iowa City IA 52242 | **Do not bundle.** Permission required. The IPA dictionaries inside the app are credited to `ipa-dict` (MIT), but that covers the dictionaries, not the app's own material |
| **Seeing Speech** and **SpeechSTAR** | **CC BY-NC-ND 4.0** — "unadapted form only, for non-commercial purposes only, and you must give appropriate credit to the creators" | **Do not bundle.** Non-commercial and no-derivatives both fail a commercial app |
| **UCSB "How Languages Work"** | "Copyright © 2026 The Regents of the University of California. All Rights Reserved." No CC licence | **Do not bundle.** It also embeds textbook-copyrighted audio |
| **UCL phonetics resources** (including VTDemo) | No open licence found. UCL's own copyright advice states the "illustration for instruction" exception is **non-commercial only**, requires acknowledgement, and that images found on the web remain protected unless openly licensed | **Do not bundle.** Permission required |
| **Praat** | The site footer reads "(This page: © Paul Boersma & David Weenink 1992–2026, CC-BY-SA 4.0)" for the page. The manual's pages carry only "© Paul Boersma 2003,…" and the manual sources (`fon/manual_*.cpp`) carry GPL headers | The **site pages** are BY-SA; the **manual text and images** are not. Generate our own spectrograms — Chimera already does this in `tools/spectrogram.ts` |

## What each licence permits

The decision table. "Bundle" means shipping the asset inside the app.

| Source | Bundle in a commercial app? | Obligation |
| --- | --- | --- |
| IPA chart files (BY-SA 4.0) | **yes** | attribute; share-alike if adapted; keep the IPA's attribution block |
| IPA Sans | **yes** | attribute; share-alike on adaptations |
| Doulos SIL / Charis SIL | **yes** | SIL OFL: keep the licence and reserved-name rules |
| CC0 diagram set | **yes** | none legally; keep the credit line as courtesy |
| PanPhon, Epitran | **yes** | keep the MIT notice |
| pHOIBLE | **yes, after resolving the licence conflict** | attribute at minimum; share-alike if the BY-SA reading governs |
| ipa-dict `en_US` | **yes** | keep the MIT notice |
| ipa-dict `en_UK` | **no, as-is** | `ipacards` is GPL 3.0 — copyleft reaches the redistributed data file; get the `en_GB` wording from another source or ask |
| ipa-dict German and the other language sets | case by case | read that dataset's own licence in the README |
| `unitipa` / `tipa` fonts | **no** | GPL and LPPL are the wrong licence shape for a shipped font; use Doulos SIL or IPA Sans |
| IPA i-chart audio | **no** | republication and commercial use expressly prohibited; link instead |
| IPA Handbook | **no** | membership access, not an open licence |
| Sounds of Speech | **no** | permission required |
| Seeing Speech / SpeechSTAR | **no** | non-commercial, no-derivatives |
| UCSB "How Languages Work" | **no** | all rights reserved |
| UCL resources | **no** | permission required |
| Praat manual text and images | **no** | not CC-licensed; draw our own |

## Licence discrepancies

Where the same organisation says two different things, or a host and a file disagree.

| # | Discrepancy | Reading to apply |
| --- | --- | --- |
| 1 | The IPA's current chart page says CC BY-SA 4.0; its legacy full-chart page says CC BY-SA 3.0 Unported | cite the page you actually took the file from; the newer page governs the files it serves |
| 2 | On the four-fonts page the per-file panel says BY-SA 4.0 for the chart in all fonts and formats; the page footer says the material on the webpage is NC-ND unless indicated otherwise | the chart files are BY-SA; the interactive page's own material and its audio are NC-ND |
| 3 | pHOIBLE's repository metadata says `CC-BY-4.0`; phoible.org's footer says CC BY-SA 3.0 Unported | treat the **stricter** BY-SA as the floor until the project answers; BY-SA imposes share-alike on adaptations, BY does not |
| 4 | Commons copies of the same chart are CC BY-SA 3.0, CC BY-SA 4.0, CC0 or public domain, file by file | never inherit a licence from the category; read `extmetadata` per file |
| 5 | `File:IPA vowel trapezium.svg` reports `cc-by-sa-3.0` in the API while its wikitext lists GFDL plus cc-by-sa-2.5, 2.0 and 1.0 | treat as multi-licensed and carry the notice, or use a cleaner file |
| 6 | ipa-dict's repository is MIT while the datasets inside it carry GPL, CC BY-SA, CC BY-NC and CC BY-NC-SA licences | the repository licence covers the tooling; each dataset keeps its own |

## Corrections

Two claims from the earlier pass were wrong and are corrected here against the source.

**The CC0 set's fricative files.** The earlier note said `/θ/` was present only as `eth.svg` and
that `eth.svg` was voiceless. Both halves were wrong. Reading the SVG paths shows `θ.svg` carries
the same voiceless larynx marker as `s_apical.svg`, and `eth.svg` carries the same voiced marker as
`z_apical.svg` — confirmed by rendering both. So `θ.svg` is the voiceless /θ/ and `eth.svg` is the
voiced /ð/, and both focus phones are covered. The real gap in that set is **/ə/**, which is
absent because the set's vowels are `æ a ɛ i ɪ u ʊ`.

**The UChicago reference book.** The earlier note cited *A Guide to the IPA* (Beckman, University
of Chicago Press, 2016). No catalogue record could be found for it — OpenLibrary returns nothing,
Crossref has no match, the publisher's own catalogue 404s on it, and Google Books rate-limited the
check. The University of Chicago Press's phonetics reference is *Phonetic Symbol Guide* by
Pullum and Ladusaw, second edition, 1996, 358 pages, with 375 line drawings. That is the book to
cite.

## What this does not settle

The open items, kept here so they are not mistaken for settled facts.

- The **per-recording** licences inside the IPA i-chart audio. The page-level terms are clear;
  the individual files are not enumerated.
- **Dynamic Dialects** — the exact reuse terms were not confirmed.
- There is **no official UCL "Multimedia Articulation Project"**, and the authorship of the
  third-party Flash "IPA Chart with Sounds" that surfaces under UCL's name is unverified — the
  site itself asks visitors to identify its developer.
- The **IPA Kiel font file's own terms** are not stated on the pages read. The chart is licensed
  BY-SA in all fonts, which covers the chart, not necessarily the font binary.
- **Which pHOIBLE licence governs** — see discrepancy 3.

## Where the rest lives

The document to read for each question this page does not answer.

| Question | Document |
| --- | --- |
| What was decided about the curriculum, and which phones are in scope? | [[lat.md/product/curriculum]] |
| Which licences already apply to the code and corpus? | [[lat.md/research/feasibility]] |
| Which corpus is the reference? | [[lat.md/adr/0004-tsp-as-reference-corpus]] |
| What does Chimera expose? | [[lat.md/research/chimera-capabilities]] |
| How is the app built? | [[lat.md/architecture/overview]] |
| How is any of it proven? | [[lat.md/qa/verification]] |
