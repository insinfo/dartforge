Native: the summaries of the SDK are read in parallel (N244)

Each compilation reads a dozen summaries, 10 MB of text, one after the
other. Each thread now takes the next one. The order and the error of the
first file with one are the same.
