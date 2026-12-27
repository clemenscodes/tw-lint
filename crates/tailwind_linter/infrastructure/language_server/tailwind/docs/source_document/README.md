# The source document

A file of the scope of documents opens under its own address. A server with a `diagnosticProvider` returns its
diagnostics on request. For any other server the session requests `textDocument/documentColor`, whose answer
arrives after the publication.

A fix requests `textDocument/codeAction` for every diagnostic and joins the edits of all actions, whose
positions all refer to the original text. A position counts units of UTF-16.
