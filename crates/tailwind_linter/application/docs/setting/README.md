# The setting

A `SettingLayer` states what one source names, and every value in it is optional. `|` joins two layers, and
the left one wins. For a list, the left one wins where it is not empty.

The complete `Setting` needs a style sheet and at least one source pattern. A container expression needs a
class expression, and only the first class expression counts then. The root is `.` and the server is
`tailwindcss-language-server` where no layer names them.
