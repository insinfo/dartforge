Production: a collection literal with a loop is written before its statement (JS35)

`[for (final x in l) if (x.v > k) x]` was a function called on the spot, which costs
its creation and call, and keeps in a context the variables that the loop reads. When
the literal is the first thing that the statement evaluates, always and once, its
statements now come before that statement, as dart2js writes them.

Cases: corpus/js/857, corpus/js/1271.

Closes #26
