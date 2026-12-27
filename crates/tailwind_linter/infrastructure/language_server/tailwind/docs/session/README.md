# The session

The server never reads the options of `initialize`. It requests its configuration with
`workspace/configuration` for the section `tailwindCSS`, and the connection answers with the object of
`ServerConfiguration`. Every other request of the server receives `null`.

At most one document is open. The server retains every open document, and a tree of many files exhausts its
memory otherwise.

The session never waits without a limit. A thread reads the messages of the server, and the session ends with an
error once the server sends nothing for the silence limit. A style sheet that the server cannot load ends the
session at once, because the server only reports it as a log message and never judges a document afterwards.
The process of the server ends with the session, also after an error.
