The sort moves the elements without the box and the check of each write (N205, N213, N282)

The functions of the sort only store values that they read from the same list,
so a reference goes back without the check of `[]=`. `List<double>` has its copy
of the algorithm, as `List<int>` had, and `List<String>` and `List<num>` a typed
comparator. The access that leaves the fast path is one function for all.

Case: corpus/native/1129.

Closes #172
Closes #180
