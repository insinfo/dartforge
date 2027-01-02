Native: a long function is cut into parts (N173)

LLVM's time grows faster than the length of a function, and a program with
a few functions of tens of thousands of instructions took minutes in the
production build. Such a function is now cut into parts of about the size
where that growth begins, each one called once.

Only in production, without debug information, reference counting or
exceptions by tables, which describe the blocks of each function. A part
that may fail checks the stack, and one that may not fits in the room that
the last check left.

Tests: split.rs, stack_need.rs, and corpus/native 377.
