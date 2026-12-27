# The arguments

| Option | What it states |
|---|---|
| `--config` | a TOML file with the values of the options below |
| `--root` | the root of the source tree, `.` without the option |
| `--css` | the style sheet Tailwind CSS starts from, relative to the root |
| `--source` | a glob below the root; repeatable |
| `--class-container` | the container expression, which selects the scope of blocks |
| `--class-regex` | the class expression; repeatable for documents |
| `--include-lang` | a pair such as `rust=html` for documents; repeatable |
| `--server` | the program of the language server |
| `--node` | a program of Node.js that starts the server |
| `--fix` | the mode `Fix` |
| `--resolve` | the mode `Resolution`, which wins over `--fix` for blocks |
