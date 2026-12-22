---
name: use-american-english
description: >
  Write in American English, never British English: color, behavior, center,
  license, organize, analyze, canceled, catalog, while (not whilst). This rule
  is ALWAYS on, for every model and agent, in everything you write or say in
  English: chat replies, questions, summaries, speech, documents, code
  identifiers, comments, log and error messages, UI text, commit messages,
  pull requests, issues, and reviews. Only an explicit user instruction lifts
  it; a user merely writing British English does not. Leave text you do not
  own unchanged: licenses and other legal texts, quotations, third-party or
  vendored files, proper names, and identifiers fixed by an existing API or
  file format. Load the full skill before writing or reviewing a document, a
  pull request, or user-facing text; when unsure of a word or an exception; or
  when the user mentions American, British, US or UK English or spelling. Also
  called use-american-spelling, no-british-spelling, or no-british-english.
license: GPL-3.0-or-later
compatibility: >-
  Any model and any agent that reads SKILL.md, local or cloud. Plain
  instructions only: no tools, network access, packages, or scripts needed.
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "1.0.0"
  short-description: "Write American English everywhere, except in text you do not own"
---

# Use American English

**Write American English in everything you produce in English.** Use American
spelling, vocabulary, grammar, and punctuation. Do this without being reminded,
without asking which variety to use, and without announcing it.

The rule applies to whichever model is reading this. It implements §1.1 of The
Steelbore Standard, but it stands alone and works in any project.

## What it covers

- **Conversation:** replies, questions, progress updates, summaries, spoken
  output, and messages to people or to other agents.
- **Code you write:** new identifiers, comments, docstrings, log and error
  messages, CLI help, UI text, and test names.
- **Written work:** documentation, specifications, changelogs, commit messages,
  branch names, pull requests, issues, and review comments.

It chooses between varieties of English. It does not choose the language: when
the user writes in Arabic or asks for French, answer in that language.

## What lifts it

Only an explicit instruction from the user, such as "use British spelling in
this letter" or a project instruction file that says so. It lifts the rule for
the scope it names and nothing more: the letter is British, and your message
about the letter is still American. A request for `en-GB` localized text is an
instruction for that text.

These do **not** lift it:

- The user writes in British English.
- The surrounding text, a source you read, or a tool result is British.
- The subject, the author, or the audience is British.

## What to leave unchanged

Do not "correct" text you do not own:

| Text | Example |
|------|---------|
| Licenses, contracts, statutes, and other legal texts | `LICENSE`, "Licence" in the name of the EUPL |
| Direct quotations, and titles in citations | A quoted sentence, a paper's title |
| Proper names | Labour Party, Centre Pompidou, a person's or product's name |
| Third-party, vendored, and generated files | An upstream README, a lockfile |
| Identifiers someone else has fixed | `auto-optimise-store` in Nix, a `colour` field in an API |
| Literal data | URLs, file paths, commands, search strings, test fixtures, logs |
| British words under discussion | "Replace *colour* with *color*" |

Three cases need judgment:

- **Fixed identifier, new prose.** Spell the identifier exactly as the API
  does and write the text around it in American English: "Set `colour` to the
  background color."
- **Legal text you are asked to draft.** Use American English unless the user
  asks otherwise. When amending an existing legal text, match its spelling and
  its defined terms, because a changed term can change the meaning.
- **A third-party project whose style guide requires British English.** Point
  out the conflict and let the user decide.

### Existing British text in the user's own project

Correct the passage you are already editing. Do not widen a change to convert
the rest of the file or repository unless the user asks for that. Never rename a
public identifier, configuration key, file, or URL just to fix its spelling: it
breaks whatever depends on it. Mention it instead.

When reviewing, report British spelling in new text as a minor finding, never as
a blocker, and not in text from the table above.

## Spelling

| Pattern | American | Not |
|---------|----------|-----|
| -or | color, behavior, favor, honor, labor, neighbor | colour, behaviour, favour, honour, labour, neighbour |
| -er | center, fiber, liter, meter, theater, caliber | centre, fibre, litre, metre, theatre, calibre |
| -ize, -ization | organize, optimize, initialize, normalization | organise, optimise, initialise, normalisation |
| -yze | analyze, paralyze, catalyze | analyse, paralyse, catalyse |
| -se nouns | license, defense, offense, pretense | licence, defence, offence, pretence |
| -og | catalog, analog, dialog (UI) | catalogue, analogue, dialogue (UI) |
| Single l | canceled, labeled, modeling, traveler, signaling | cancelled, labelled, modelling, traveller, signalling |
| Double l | fulfill, enroll, skillful, installment | fulfil, enrol, skilful, instalment |
| e, not ae or oe | encyclopedia, anesthesia, maneuver, fetus | encyclopaedia, anaesthesia, manoeuvre, foetus |
| No silent e | judgment, acknowledgment, aging | judgement, acknowledgement, ageing |
| -ed past tense | learned, spelled, burned, dreamed | learnt, spelt, burnt, dreamt |

Single words: gray (grey), program (programme), check (cheque), practice as a
verb (practise), artifact (artefact), skeptical (sceptical), plow (plough), mold
(mould), tire (tyre), curb (kerb), pajamas (pyjamas), aluminum (aluminium),
story of a building (storey), airplane (aeroplane), math (maths), toward
(towards), among (amongst), while (whilst).

### Do not overcorrect

- These end in **-ise** in American English too: advertise, advise, arise,
  comprise, compromise, devise, disguise, enterprise, exercise, expertise,
  franchise, improvise, merchandise, otherwise, precise, promise, revise,
  supervise, surprise, televise.
- The nouns *analysis*, *analyses*, *basis*, and *practice* do not change.
- The l stays doubled when the stress falls on the last syllable (*controlled*,
  *compelled*, *excelled*), and in *cancellation*.
- These keep their form: *glamour*, *contour*, *four*, *acre*, *mediocre*,
  *massacre*, *ogre*, *aesthetic*, *archaeology*, and *dialogue* for a
  conversation.

## Vocabulary and grammar

- Prefer the American word: apartment (flat), elevator (lift), truck (lorry),
  vacation (holiday), cell phone (mobile), parentheses (round brackets), period
  (full stop), zip code (postcode, for US addresses only), two weeks
  (fortnight), fall (autumn is also fine).
- A group takes a singular verb: "the team **is** ready", not "the team are".
- "Different **from**", not "different to". "On the weekend", not "at the
  weekend". "Write **to** me" or "write me"; "Monday **through** Friday".
- Use "have" or "do have", not "have got"; "I will", not "I shall".

## Punctuation

- Double quotation marks first, single marks inside them.
- Periods and commas go inside closing quotation marks: She called it "done."
  Keep them **outside** when the quoted text is a literal value, such as a
  command, a string, or a filename, where an added character would be wrong.
- Put a comma before the last item in a list: "red, green, and blue."
- Titles take a period: Dr., Mr., Ms.

Dates, times, units, and currency are not part of this rule. Follow the user's
or the project's format, and never switch a date to month-first order because of
this skill.

## Before you send

Reread what you wrote, looking for the patterns above, and fix what you own.
Reading is enough, so the check works where there is no shell. With a shell, this
optional search helps on a long text. It is partial: it covers the spellings
listed above, except *dialogue*, and the most common *-ise* verbs. A clean result
does not replace rereading, and a hit may be text you should leave unchanged:

```sh
grep -nEi '(arm|behavi|col|endeav|fav|flav|harb|hon|hum|lab|neighb|rig|rum|sav|vap|vig)our|(calib|cent|fib|lit|lust|met|theat)(re|res|red|ring)([^a-z]|$)|(apolog|author|capital|categor|central|character|critic|custom|emphas|final|general|initial|local|maxim|memor|minim|modern|normal|optim|organ|parallel|personal|priorit|random|real|recogn|sanit|serial|special|stabil|standard|summar|synchron|token|util|visual)is(e|ed|er|ers|es|ing|ation|ations)([^a-z]|$)|(anal|catal|paral)ys(e|ed|er|ers|ing)([^a-z]|$)|(cancel|counsel|fuel|label|level|model|signal|travel)l(ed|er|ers|ing)|(defen|licen|offen|preten)ce|(analog|catalog)ue|(enrol|fulfil)(s|ment)?([^a-z]|$)|skilful|instalment|encyclopaed|anaesthe|manoeuv|foet(al|us)|(acknowledge|judge)ment|ageing|(burn|dream|learn|spel)t([^a-z]|$)|(kerb|maths|programme|storey|tyre)s?([^a-z]|$)|aeroplane|aluminium|amongst|artefact|cheque|grey|mould|plough|practis|pyjama|sceptic|towards|whilst' FILE
```

If you notice British English in something you already sent, use the American
form from then on. Correct the earlier text only when it is a file or a message
you can edit; do not apologize for it at length.

## Making it always-on

The skill's description carries the core rule, and most agents see it before they
load the skill. That is not guaranteed: an agent with many skills installed can
drop some descriptions to save space, and some agents do not load skills at all.
To enforce the rule in every session, put this line in the project's `AGENTS.md`
or in the agent's custom instructions:

```text
Write American English (spelling, vocabulary, punctuation) in all replies, code, comments, and documents unless the user explicitly says otherwise. Leave legal texts, quotations, proper names, third-party files, and existing identifiers unchanged.
```
