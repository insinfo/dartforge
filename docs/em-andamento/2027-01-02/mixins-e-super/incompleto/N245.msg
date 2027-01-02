Native: a pattern compares a value promoted to a number without its box (N245)

In `case int v && > 5` over an `Object?` the value of `> 5` is an `int`, but it
stayed in its box and the operator went through the dynamic dispatch. The
value is now unboxed when the matched type that inference recorded is `int` or
`double` and the other side is a number.

Case: corpus/native 954.

Closes #ISSUE245

