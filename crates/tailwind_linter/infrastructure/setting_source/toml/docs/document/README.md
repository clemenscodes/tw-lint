# The document

Every field is optional, and an option of the command line wins over it.

| Field | What it states |
|---|---|
| `root` | the root of the source tree |
| `css` | the style sheet Tailwind CSS starts from |
| `source` | the globs for the files |
| `include_lang` | pairs such as `rust=html` |
| `class_regex` | the class expressions |
| `class_container` | the container expression |
| `server` | the program of the language server |
| `node` | the program of Node.js |

An unknown field changes nothing.
