# The class document

A batch of class lists becomes one document of HTML with a line `<div class="…"></div>` for every list, so
the line of a diagnostic is the index of its list. The session opens this document once and replaces its text
for every batch.

The server judges a document some time after it changes and reports the end of the work with
`textDocument/publishDiagnostics`. That message names no version, and the server also sends one for an earlier
text, such as after its start. A session that trusts the first message reports a clean tree under load,
although the tree has conflicts.

So the last line of every batch is a marker, `<style> @tailwind twlint-3;</style>` for the third version. The
directive does not exist, so the diagnostics for this text, and for no other, contain an error that names the
marker. The session waits for it and removes it from the findings. The marker depends on no class, so it works
with any prefix and any design system.
