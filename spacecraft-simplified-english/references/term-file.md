# Term file

A term file tells writers and agents which word to use for each concept in a
project. The linter reads the same file.

## Format

The file is TOML. Each approved term is one table:

```toml
[terms.delete]
part = "verb"
meaning = "Remove something permanently"
avoid = ["erase", "wipe", "get rid of"]

[terms."pull request"]
part = "noun"
meaning = "A proposed change on the Git host"
avoid = ["merge request", "patch request"]
```

| Key | Use |
|-----|-----|
| `avoid` | Required. The words and phrases that the term replaces, on one line |
| `part` | Optional. The part of speech |
| `meaning` | Optional. The one meaning that the term has in this project |

The linter accepts only this subset of TOML. It stops with an error on any other
key, so a typing error cannot turn a term off.

The linter compares whole words and ignores letter case. It does not know the
other forms of a word. If you want it to find "erased," add "erased" to the
list.

## How to build one

1. Collect the nouns and verbs that occur most often in the project.
2. Find the groups of words that mean the same thing.
3. Select one word from each group. Prefer the word that the code or the user
   interface already uses.
4. Put the other words of the group in `avoid`.
5. Run the linter on the project, and read the findings.
6. If a word in `avoid` also has a correct use, take it out of the list.

Start with approximately ten terms. A short list that writers obey is better
than a long list that they ignore.

## What to leave out

- Do not list a word only because it is long or formal.
- Do not list a word that has a second, correct meaning in the project. For
  example, "remove" can be correct where "delete" is wrong.
- Do not copy entries from the ASD-STE100 dictionary.
