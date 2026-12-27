# The rewrite

A rewrite gives every class a line of its own, one level deeper than the line of the block:

```
base: tw![
    "flex",
    "gap-2",
],
```

rustfmt formats no body of a macro, so this layout is the format of a block. A comment between two classes
is not part of a class list, and a rewrite removes it.
