# The dialogue

A question names the file, the line and both classes, and waits for an answer:

```
src/card.rs:42
    1  block
    2  flex
  choice [1/2/s/q]: 
```

| Answer | Choice |
|---|---|
| `1`, `2` | this class remains |
| `s` or an empty line | the conflict remains |
| `q` or the end of the input | no further question, and every choice so far is written |

Any other answer repeats the prompt.
