Native: a number leaves its box once (N252)

Every `case` of a `switch` over an `int?` unboxed the same value again, with a
check of the pending exception after it. LLVM keeps each one, since the slow
path is a call. An unboxing of a value that was already unboxed on every path,
without an exception, is now the result of the first.

Case: corpus/native 957.

Closes #ISSUE252

