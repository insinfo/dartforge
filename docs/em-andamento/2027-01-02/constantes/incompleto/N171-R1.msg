Native: an access outside a typed list leaves the loop for good (N171)

`xs[i]` of a `dart:typed_data` list with the index out of range, or a write to
an unmodifiable view, can only throw. The code came back to the loop after that
call, so LLVM read the fields and the lists again in every step. Nothing follows
the call now. The error, its text and its stack are the same.

Case: corpus/native/1044.

Part of #112
