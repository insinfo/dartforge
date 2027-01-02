Native: a conditional sum of doubles leaves its branch (N240)

LLVM turns `if (c) s += v` into a selection between `s + v` and `s`, so the
chain of an accumulating loop had an addition and a selection per element.
The phi now joins `v` and `-0.0` (`0.0` in a subtraction) and the addition
goes after it. Only where the branch does nothing else, and where the
accumulator comes from constants and arithmetic: a signalling NaN read from
bytes would lose its bits.

Case: corpus/native 952.

Closes #244

