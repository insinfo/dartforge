Native: the position of each call in a symbolic stack trace (N105)

The line and the column of a frame were another place of the statement when the error came
from the check of a condition that is not a `bool`, from the conversion of a `dynamic` value,
from the call of a value (`f(1)` with `f` a variable), from `f()()`, `a += b`, `x++` or a write.

`lower/positions.rs` now has the position of every form, the one that the official front end
gives the node. Nothing changes in a program without symbolic traces.

Test: symbolic_stack_trace, six programs of calls, writes, conditions and conversions beside
the VM.

Closes #82
