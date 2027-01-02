Native: the numbers of a `ByteData` are read and written in place (N22)

`getX`, `setX` and `lengthInBytes` were three calls of the library in each step
of a loop. With the static type `ByteData` and the byte order written in the
call, the access is one test of the offset and one load or store, with the bytes
swapped when the order is not the machine's. Out of range, or in an unmodifiable
view, the library throws the same error.

Case: corpus/native/1046.

Part of #68
