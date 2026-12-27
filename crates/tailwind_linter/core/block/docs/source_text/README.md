# The source text

Before the scanner searches, `mask_comments` turns every comment into blanks of the same length. So a quote
or a bracket in a comment neither opens a class nor closes a block, and every offset remains valid for the
original text. Line comments, nested block comments and literals with escapes are the regions it knows.
