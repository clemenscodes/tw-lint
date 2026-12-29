# The lint

A `Lint` has a scope and a mode.

| Scope | What the linter inspects |
|---|---|
| `Blocks` | the class list of every block a container expression matches |
| `Documents` | every file as it is; the server extracts the classes itself |

| Mode | What it does |
|---|---|
| `Check` | reports every finding, and any suggestion or conflict is a violation |
| `Fix` | writes every suggestion, removes duplicates and formats every block |
| `Resolution` | removes duplicates, requests a choice for every conflict and removes the class that loses |

A duplicate is no conflict between two classes, so no choice is requested for it. The server reports a
duplicate in front of any other conflict of its list, so a fix and a resolution remove the duplicates before
the server inspects the list. After the end of the dialogue a block without a choice remains as it is.

Documents know no resolution, so a resolution of documents is a check.

The classes of a macro such as `tw!["block", "flex"]` are literals of their own. A server that extracts them
from the file sees lists of one class and reports neither the conflict nor most suggestions. The scope of
blocks joins them into the list they are at run time, and is the scope for such a macro.

A tree without a single block is an error: the container expression is wrong then, and a check that inspects
nothing never succeeds.
