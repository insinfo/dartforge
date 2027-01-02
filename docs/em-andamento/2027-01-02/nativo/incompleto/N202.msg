Native: a switch on an enum selects by the index (N202)

A `switch` expression that names the constants of its enum (`add => …`, also inside the
enum) called `==` for each case. It now uses the plan that the statement already had: one
jump by the index, also under ARC. In an optimized program an exhaustive `switch` takes
its last case without a test, so no error remains at the end. `E.values` is read in place
once it exists.

An enum with an `==` of its own, a mixin, or constants added by an augmentation keeps the
comparison of each case, and so does the code that a hot reload may replace.

Case: corpus/native 897.

Closes #169
