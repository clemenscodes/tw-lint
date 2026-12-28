# The scanner

A `BlockPattern` names two regular expressions. The container expression matches the opener of a block and
nothing else, such as `tw!\s*\[`. The class expression matches one class inside a block, and its first group
is the class. The port `ExpressionCompiler` compiles both before the lint reads a file, and an expression that
does not compile is an error.

The scanner blanks the comments of a source text, lists the matches of the container expression and searches
the closing bracket of each. The groups of the class expression between the brackets are the classes of the
block. A block without a class is no block.
