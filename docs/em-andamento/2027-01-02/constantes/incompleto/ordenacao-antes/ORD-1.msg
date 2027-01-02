compareTo of two doubles and of two nums without the SDK member (N205)

`a.compareTo(b)` with both sides `double` is the order of an integer key:
-0.0 before 0.0, every NaN after the numbers. With `num` on the two sides, the
pairs of small integers, of doubles and of an integer within 2^53 and a double
are compared without the dispatch.

Case: corpus/native/1077.

Part of #172
