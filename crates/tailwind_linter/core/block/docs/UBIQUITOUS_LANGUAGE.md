# The ubiquitous language

| Word | What it means |
|---|---|
| Block | The classes between the brackets of one container, with their line and their span. |
| Block Comment | A comment between `/*` and `*/`, and its depth. |
| Block Rewrite | The span of a block and the text that takes over from it. |
| Block Span | The offsets between the brackets of a block. |
| Byte | A byte of a source text. |
| Code | The region outside of literals and comments. |
| Comment | A part of a source text the compiler skips. |
| Compose Indentation | To return the indentation of the line around an offset. |
| Compose Rewrite | To return the rewrite of a block for a list of classes. |
| Compute Delimiter Region | To return the region a delimiter opens. |
| Compute Next Region | To return the region of the byte after a byte. |
| Container | The opener of a block, such as `tw![`. |
| Container Offset | The offset of the first byte of a container. |
| Count Line Breaks | To return the count of the lines before an offset. |
| Delimiter | Two bytes that open or close a comment. |
| Depth | The count of brackets or comments that are open. |
| Descending Rewrite | A rewrite in an order from the end of the text to its start. |
| End Offset | The offset of the bracket that closes a block. |
| Indentation | The blanks before the first word of a line. |
| Line | A line of a source text, counted from one. |
| Line Comment | The region between `//` and the end of the line. |
| Literal | The region between two quotes. |
| Literal Escape | The region of the byte after a backslash in a literal. |
| Mask Byte | To return a byte, or a blank for a byte of a comment. |
| Mask Comments | To return a source text whose comments are blank. |
| Masked Byte | A byte of a masked text. |
| Masked Text | A source text whose comments are blank. |
| Maybe Block Span | The span of a container that has a closing bracket. |
| Offset | The count of bytes before a position of a source text. |
| Region | What a byte of a source text belongs to: code, a literal or a comment. |
| Rewrite | The module of the rewrites of a block. |
| Rewrite Blocks | To return a source text with the texts of the rewrites. |
| Select Text | To return the text of a span. |
| Source Text | The text of one source file. |
| Span | The offsets a block fills. |
| Start Offset | The offset of the first byte of a block. |
| Tailwind Linter Core Block | The crate tailwind_linter_core_block, the class blocks of a source text. |
