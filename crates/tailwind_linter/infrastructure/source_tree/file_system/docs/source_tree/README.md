# The source tree

Every source pattern is a glob below the root, such as `src/**/*.rs`. A file that matches two patterns is
one source, in the order of the patterns. The root loses its symbolic links first, because the language
server compares addresses.

An absent root, an invalid glob, a directory or a file that is not readable: each is a `SourceTreeError`.
