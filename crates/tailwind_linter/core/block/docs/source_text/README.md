# The source text

`mask_comments` turns every comment into blanks of the same length. So a quote or a bracket in a comment
neither opens a class nor closes a block, and every offset remains valid for the original text. Line comments,
nested block comments and literals with escapes are the regions it knows.

`maybe_block_span` searches the closing bracket of a block. No regular expression balances brackets, and the
classes of Tailwind CSS are full of them: `mobile:**:[[role=button]]:touch-manipulation` or `w-[26cqi]`. A
bracket inside a literal counts for nothing.
