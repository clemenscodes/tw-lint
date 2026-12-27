# The session

The server never reads the options of `initialize`. It requests its configuration with
`workspace/configuration` for the section `tailwindCSS`, and the connection answers with the object of
`ServerConfiguration`. Every other request of the server receives `null`.

The capabilities state that the client watches the files. Otherwise every server watches the complete tree by
itself, with the build output in it, which costs more than the lint of a large tree. The session never
reports a change, because one lint judges one state of the style sheet.

At most one document is open. The server retains every open document, and a tree of many files exhausts its
memory otherwise.

The session never waits without a limit. One thread reads the messages of the server and another one writes the
messages to it, so neither side blocks the other. The session ends with an error once the server sends nothing for
the silence limit. A style sheet that the server cannot load ends the
session at once, because the server only reports it as a log message and never judges a document afterwards.
The process of the server ends with the session, also after an error. The session never requests a shutdown and
never waits for one: every finding has arrived by then, and a server that starts anew at this moment never answers.

The class document opens before the connection answers the first request for the configuration. The server
starts its project only after this answer. It never inspects a document that opens between the start of its
projects and the end of its own start.

## Several servers

A server works on one processor, and it spends its time on the shorter spellings: for every class with an
arbitrary value it tries every utility of the design system. So the session removes equal class lists from a
batch and divides the others among several servers, which work at the same time. The findings return in the
order of the batch.

Every server prepares its tables of all utilities first, which takes about as long as the work on
`SERVER_LIST_COUNT` class lists. So a small tree starts one server, and `SERVER_LIMIT` bounds the count for a
large one, because more servers only repeat this preparation. A further server starts with the first batch
that needs it and serves every later batch.
