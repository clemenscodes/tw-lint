# The record

The core is private to the application, so no type of it crosses a port. A `ClassListRecord` is the texts of the
classes of one list in their order, and a `FindingRecord` is a suggestion or a conflict in plain values. The
language server and the cache know these records alone, and the linter translates them.
