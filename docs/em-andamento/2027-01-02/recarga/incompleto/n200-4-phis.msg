Native: a value of one iteration does not stay alive in the next one (N329)

A phi that only another phi reads was kept when the two read each other, as the ones at the
head of a loop and after an `if` do. The collector counted it as a use, and an object that
only one branch of an iteration used was kept through the next iteration.
