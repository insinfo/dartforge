Native: loops one after the other do not cost the rest of the function (N247)

The analysis that decides where the length read from an object has to be
kept followed, for each branch, the arm that goes on to the end of the
function. With a thousand loops in a row that is the square of them.

What the paths from a block find up to the end is now known for each
block, so the search ends where a single arm goes on. And the blocks of a
loop come one after the other in the order of the analysis: with the code
after the loop before its body, two arms went side by side to the end.

The index of the blocks replaces a search through all of them at each
constant branch and at each `await` with values to save.

Tests: the answers against the walk of every path, in random functions
with and without loops; the steps for each block in loops with an early
return, which grew with the function before.

Closes #238
