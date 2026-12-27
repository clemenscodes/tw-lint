# The diagnostic

| Diagnostic | Finding |
|---|---|
| code `suggestCanonicalClasses`, ``The class `w-[100%]` can be written as `w-full` `` | a suggestion |
| a warning or an error with two names in quotes, `'block' applies the same CSS properties as 'flex'.` | a conflict |
| anything else | none |

The server reports an unknown class, such as a misspelled one, in no diagnostic at all, so the linter does
not find it either.
