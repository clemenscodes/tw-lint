# The batch

The linter reads one file after another and collects their blocks into batches of `BATCH_SIZE`. The server
waits half a second after every change of a document before it judges it, so small batches spend their time
waiting. The time for one document grows faster than its length, so a large batch is slow as well. The size
is the best of both, and it bounds the memory for a tree of any size.

A fix and a resolution read the tree twice. The first pass collects the findings and changes no file, so the
second pass scans the same blocks and finds each one by its file and its offset.
