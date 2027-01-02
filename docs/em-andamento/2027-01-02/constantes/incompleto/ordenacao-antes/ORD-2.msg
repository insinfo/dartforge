String.compareTo eight bytes at a time (N214)

Two strings of the same width are compared by words, and the first different
unit decides; the others by unit. The dynamic and torn-off calls keep the check
of the argument.

Case: corpus/native/1080.

Closes #181
