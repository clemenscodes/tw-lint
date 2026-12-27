# The finding

| Finding | What it is |
|---|---|
| `Suggestion` | a statement and the replacement with the shorter spelling, which `--fix` writes |
| `Conflict` | two classes that set the same properties of CSS, of which a person chooses one |

The language server reports a conflict once from each of its classes. `sort_classes` brings both to the
same value, so a report shows the conflict once. A program never chooses between two classes, because only
a person knows which of them is the intention.
