# The finding cache

A project has one file in the directory of the cache. The root, the style sheet and the source patterns form
its name. The file contains a revision and the findings of every class list of the last lint. A list that no
source contains any more leaves the file with the next lint. A new file replaces the last one in one step, so
two runs at once never read half a file.

## The revision

The revision is a checksum of everything the findings depend on:

- the program `tw-lint` itself
- the language server, and Node.js where the setting names it
- the style sheet and every style sheet it imports
- the version of `tailwindcss` in a `node_modules` above a style sheet, and the file `.pnp.cjs`

Another revision makes every stored finding void. The adapter computes the revision again before it writes, and
writes nothing after a change, not even after a change that was taken back in the meantime.

An import resolves as the language server resolves it: first the file beside the style sheet, then the package
`tailwindcss`.

## A project without a cache

Some projects depend on files the adapter cannot name for certain. It then stores nothing, the server inspects
every class list as it would without a cache, and the report states the reason:

- a style sheet with `@plugin` or `@config`, because a program may import any other file
- a style sheet that imports a package other than `tailwindcss`, an address or an absent file

Where a wrapper script starts the language server, the script is an input and the server is none. A new version
behind an unchanged wrapper leaves the revision as it is. The wrapper of a Nix package names the path of its server, so it
changes with every version.
