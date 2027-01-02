The int, double or bool result of a function value without a box (N205, N213)

The call of a local variable or parameter of a function type gives the result in
the representation of the static return type; only the uniform path unboxes it.

Case: corpus/native/1082.

Part of #172
Part of #180
