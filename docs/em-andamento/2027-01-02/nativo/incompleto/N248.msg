Native: what lives through a long function stays in its frame (N248)

LLVM joins and assigns registers by the whole life of each value, and does
it again each time a life changes. In an optimized function with thousands
of blocks, a list read by each loop, the sum they add to and a thousand
variables used at the end took minutes.

The text of such a function is now seen in parts of 400 blocks. A value
that goes from one part to another is stored once, where it is computed,
and loaded where it is used: in each block out of the loops, and for a
loop in the block that enters it. No loop has a load or a store for this.
Shorter functions do not change.

Not with the roots in stack maps, which would not see the values, and never
an address into an object.

Tests: random functions have the same code but for the array, with each
load after its store, before its uses and out of the loops; no life goes
through more than a part of a function of thousands of loops.

Part of #239: four thousand variables still take longer than with the
official compiler.
