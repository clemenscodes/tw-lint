# The exit code

| Code | Outcome |
|---|---|
| 0 | a check without a violation, a fix or a resolution |
| 1 | a check with a violation, or an error, which the error output states |
| 2 | an option that does not exist |

A conflict never fails a fix, because `--fix` decides no conflict. A check after it reports what remains.
