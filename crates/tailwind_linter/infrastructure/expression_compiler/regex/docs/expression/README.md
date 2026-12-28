# The expression

An expression has the syntax of the crate `regex`. A match yields the offsets it covers, and a group is the
text of the first group of a match. A match without a first group yields no group.

The time of a search grows with the length of the text alone, whatever the expression is, because the engine
never goes back in a text. So an expression of a person never makes a lint endless.
