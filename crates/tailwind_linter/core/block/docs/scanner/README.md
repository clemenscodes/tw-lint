# The scanner

A `BlockPattern` names two regular expressions. The container expression matches the opener of a block and
nothing else, such as `tw!\s*\[`. The class expression matches one class inside a block, and its first group
is the class.

The scanner searches the closing bracket itself. No regular expression of the engine balances brackets, and
the classes of Tailwind CSS are full of them: `mobile:**:[[role=button]]:touch-manipulation` or `w-[26cqi]`.
A bracket inside a literal counts for nothing.

A block without a class is no block.
