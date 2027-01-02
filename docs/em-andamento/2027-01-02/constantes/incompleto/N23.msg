Native: the stores into globals that nothing reads leave, and the allocations nothing reads (N23)

A top-level variable or static field that no function loads kept its stores, and
the lists and objects stored in it. They leave after the pruning, as in the
official compiler; what the stored value does stays. An allocation that is only
filled in leaves with what fills it, also when it is inside another one.

Case: corpus/native/1066.

Closes #69
Part of #70
