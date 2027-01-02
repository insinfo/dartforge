Native: a loop whose body has a switch is proved like one with a `case` (N236)

The proof that a counted loop over a list calls nothing refused every
`switch`, so the loop read the length, the class and the shape of the list at
each access. Switch statements and expressions are now followed, with the
variables and the `when` of each case. A constant pattern calls the `==` of
the constant, so constants of the core library and of enums are accepted over
any value; a relation still needs a number. Nullable numbers are accepted too.

Case: corpus/native 950.

Closes #ISSUE236

