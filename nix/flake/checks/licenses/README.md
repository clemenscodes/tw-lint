# licenses

The check `licenses` runs `cargo deny check licenses`. It reads the SPDX license of every crate in the
graph and refuses one that the list of `deny.toml` does not allow.

It is a check because a wrong license breaks nothing: the program works and the tests pass, and the promise
of the repository to everybody who takes it under MIT is false. This program is also part of products that
are sold. GPL, AGPL and LGPL are absent from the list, which is what refuses them. MPL-2.0 is on it, because
it is copyleft for each file, so an unmodified crate under it brings no obligation beyond attribution.

`deny.toml` is part of the source the check reads. Without the file `cargo deny` uses rules of its own and
passes for a reason that has nothing to do with the policy. The crates of the workspace are judged like every
other, since a crate of our own under a license a product cannot have is what this check exists for.
