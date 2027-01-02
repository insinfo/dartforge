Native: constant strings of patterns are compared in place (N237)

`case 'text'` went through the general `==` of two objects. It now uses the
comparison of the expression `s == 'text'`: identity, length, hash and then
the code units, which are read eight bytes at a time. A loop over a list of
strings whose body only compares them is proved to call nothing.

Case: corpus/native 951.

Closes #ISSUE237

