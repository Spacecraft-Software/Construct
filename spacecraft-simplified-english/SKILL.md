---
name: spacecraft-simplified-english
description: >
  Write clear, unambiguous technical English with rules informed by
  ASD-STE100 Simplified Technical English. Use it to write, revise, or review
  procedures, runbooks, install steps, warnings, error messages, AGENTS.md
  rules, SKILL.md steps, tool descriptions, and handoffs between agents. It
  sets short sentence limits, one instruction per sentence, active voice,
  simple tenses, the condition before the command, and one term for one thing.
  It also covers a project term file and an optional linter. Load it when the
  user asks for simple, simplified, plain, or controlled English, mentions STE
  or ASD-STE100, or wants text that is easy to translate or that other agents
  must follow exactly. Do not apply it in full to chat, design rationale, or
  code review. Never apply it to code, quotations, or legal text. It does not
  certify STE compliance. Also called use-simple-english,
  use-simplified-english, or use-plain-english.
license: GPL-3.0-or-later
compatibility: >-
  Any model and any agent that reads SKILL.md, local or cloud. The rules need
  no tools. The optional linter needs a shell and a Rust toolchain.
maintainer: Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
website: https://Construct.SpacecraftSoftware.org/
metadata:
  spdx: "SPDX-License-Identifier: GPL-3.0-or-later"
  author: "Mohamed Hammad & Spacecraft Software"
  version: "1.0.0"
  short-description: "Write short, clear technical English with one meaning per word"
---

# Spacecraft Simplified English

Write instructions that a reader cannot misunderstand. The reader can be a
person who is new to English, a translator, or another agent.

The rules here are original text, informed by ASD-STE100 Issue 9. This skill is
not a copy of that standard, and ASD does not endorse it. Refer to
[`CREDITS.md`](CREDITS.md).

## Choose the level

Decide how much of the skill applies before you write.

| Text | Level |
|------|-------|
| Procedures, runbooks, install steps, warnings, error messages | **Full**: all the rules |
| `SKILL.md` steps, `AGENTS.md` rules, tool descriptions, handoffs | **Full**, but use normal technical words freely |
| Design rationale, code review, chat, reports | **Light**: short sentences and constant terms only |
| The `description` field of a skill | **None**: it needs the synonyms that users type |
| Code, quotations, legal text, text you do not own | **None** |

If the user asks for a different level, use that level. If a project has its own
style guide, the style guide wins.

## Keep the meaning

A short sentence that lost a fact is worse than a long one. These rules come
before all the others:

- Keep each condition, number, limit, exception, and warning.
- Keep the strength of each requirement. "Must," "should," and "can" are
  different.
- Keep each doubt. "The write may have failed" must not become "the write
  failed." Do not add a cause or a fact that the source does not give.
- If the source is ambiguous, ask or flag it. Do not guess and then write the
  guess clearly.
- If a rule makes a sentence wrong or unnatural, break the rule.

## The rules

### Words

1. Use one term for one thing, and use it every time. Do not change a term for
   variety.
2. Give each word one meaning. If "check" is a CI job in your text, do not also
   use it as a verb.
3. Prefer the short, common word: "use," "start," "show," "help."
4. Use the established technical term when there is one. Do not simplify
   "mutex" or "rebase."
5. Do not use slang, idioms, or Latin abbreviations. Write "for example" and
   "that is."
6. Replace a phrasal verb if one exact verb exists. Write "examine," not
   "look into."
7. Put no more than three nouns together. Write "the timeout of the cache
   lock," not "the cache lock acquisition timeout value."

### Verbs

1. Use the active voice, and name who or what does the action.
2. Use the passive voice only in descriptive text, when nobody knows the agent.
3. Use simple tenses. Write "the build failed," not "the build has failed."
4. Put the action in a verb. Write "install the package," not "do the
   installation of the package."
5. Be careful with words that end in "-ing," because they can have two
   readings.

### Sentences

1. Write no more than 20 words in an instruction.
2. Write no more than 25 words in a descriptive sentence.
3. Write about one topic in each sentence.
4. Do not use semicolons or contractions.
5. Keep the small words, such as "the," "a," and "that." Write "make sure that
   the file exists."
6. Use a list when a sentence has more than three parallel items.
7. Make sure that "it" and "this" can refer to only one thing. If not, repeat
   the noun.

Count code, a quotation, a URL, a number with its unit, or a hyphenated word as
one word. A group in parentheses adds one word to the sentence around it. Check
the length of the group separately.

### Procedures

1. Start each instruction with a command verb.
2. Give one instruction in each step. Join two actions only if the reader does
   them at the same time.
3. Put the condition first, then a comma, then the command. Write "If the test
   fails, stop."
4. Put the steps in the order in which the reader does them.
5. Put facts in notes and instructions in steps. Do not hide an instruction in a
   note.
6. If the correct action depends on the situation, write one line for each case.
   Do not put an exception in a later sentence, because an agent can miss it.

For example, do not write "Close a stale ticket. Ask first if a customer opened
it." Write the two cases:

- If a customer opened the ticket, ask before you close it.
- If your team opened the ticket, close it.

### Descriptive text

1. Start each paragraph with its topic.
2. Keep one topic in each paragraph, and no more than six sentences.
3. Give information in small amounts. Say what a thing is before you say how it
   behaves.

### Warnings

1. Put the warning before the step that it is about.
2. Label it with its level. Use "Warning" for injury, data loss, or a security
   risk. Use "Caution" for damage that the user can repair.
3. Start with the command or the condition.
4. Then say what can happen.

## How to work

1. Write the draft in your normal way, and get the facts right first.
2. If the project has a term file, read it.
3. Revise the draft with the rules above.
4. Compare the revision with the draft. Look for a lost condition, number, or
   exception.
5. If the linter is available, run it. Correct the errors, and use your judgment
   on the warnings.

Do not think or plan in simplified English. The rules are for the final text.

### What to return

When the user or another agent asks you to rewrite text, return only the new
text. Do not add an introduction, a list of changes, or a closing offer. There
are two exceptions:

- If you found an ambiguity or kept a long sentence on purpose, add one short
  note after the text.
- If the reader asks what you changed, explain the changes.

### Test text that agents follow

Shorter sentences do not always make an agent obey a rule more often. In a test
on two skills, the rewrite alone gave no general gain, and agents followed two
rules less often. Separate lines for each case corrected both rules.

Before you replace important agent instructions, test them:

1. Write some short scenarios, with one or more for each important rule.
2. Run each scenario several times with the old text and with the new text. Use
   the models that will read the text.
3. If the new text does worse on a rule, rewrite that rule and test again. Use
   some new scenarios in that test.

If you cannot run a test, tell the user that the new text is not tested.

When you revise text that somebody else owns, change only what the user asked
you to change. When you review text, report an ambiguous instruction first and a
long sentence last.

## Example

<!-- simple-english: off -->
Before:

> Once the migration has been completed the old volume can be removed, however
> it should be ensured that a backup exists; otherwise data may be lost.
<!-- simple-english: on -->

After:

> **Warning:** Make sure that you have a backup before you delete the old
> volume. If you do not have one, you can lose data.
>
> 1. Run the migration.
> 2. When the migration is complete, make sure that a backup exists.
> 3. Delete the old volume.

The revision puts the risk first and gives one action in each step. It also uses
one verb, "delete," for the action that cannot be undone.

## Term file

A term file lists the approved terms of a project and the words that they
replace. It usually helps more than any other rule, because agents often change
terms without a reason. Read [`references/term-file.md`](references/term-file.md)
before you write one.

## Linter

`simple-english-lint` checks the rules that a script can decide. Its source is
in the
[Construct repository](https://github.com/Spacecraft-Software/Construct/tree/main/tools/simple-english-lint).
From a clone of that repository, run:

```sh
cargo run --release --manifest-path tools/simple-english-lint/Cargo.toml -- \
  --terms terms.toml FILE.md
```

| It reports | As |
|------------|----|
| Long sentences and paragraphs, semicolons, contractions, replaced terms | Errors |
| Possible passive voice, complex tenses, Latin abbreviations | Warnings |

It does not find long noun groups, two instructions in one step, a late
condition, or a wrong meaning. You must look for those yourself. It can also
count a proper noun of many words as more than one word.

To keep a bad example in a file, put `<!-- simple-english: off -->` before it and
`<!-- simple-english: on -->` after it. Put each marker on its own line.

## The official standard

ASD-STE100 also has a controlled dictionary, which this skill does not contain.
The standard is free to read, but its license and its copyright notice do not
let you put its text into other work. To cite it, use the DOI
[10.5281/zenodo.23666006](https://doi.org/10.5281/zenodo.23666006).

- If the user needs real STE, ask for the path to their own copy, and use its
  dictionary.
- If they have no copy, send them to the
  [download page](https://www.asd-ste100.org/STE_downloads.html).
- Do not copy its text, its examples, or its dictionary into a repository, a
  skill, or a published page.
- Do not write that a text "complies with ASD-STE100." Write "informed by
  ASD-STE100," unless a trained person examined the text.
