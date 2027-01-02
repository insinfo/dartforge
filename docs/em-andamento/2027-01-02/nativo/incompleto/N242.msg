Native: chained blocks are joined in one pass (N242)

After each pair of blocks that became one, the search started again from
the first block. A literal or a long list of calls has thousands of pairs.
Every pair is known from the start, and each chain is now joined at once.

Tests: random graphs against one pair at a time, and 200,000 blocks.

Closes #234
