# The list

A `ClassList` is the classes of one element in their order. It reads as its classes with a space between
them, which is the value of an attribute `class`.

Tailwind CSS judges a list and never a class alone. `pt-4 pb-4` becomes `py-4`, and `block flex` is a
conflict, only because both classes belong to the same list.

`replace_classes` works on the characters of that text. A `Replacement` states characters of the original
list, and the last one goes first, so no replacement moves another. `remove_duplicates` preserves the first
of all equal classes, and `remove_classes` removes every surplus class.
