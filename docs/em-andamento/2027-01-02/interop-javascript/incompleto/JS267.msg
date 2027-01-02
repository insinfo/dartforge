World: a name that an instance member hides keeps only the member (JS267)

In a class with a method `helper`, the call `helper()` also kept the function
`helper` of the library, with everything it uses, because the world looked the
name up again after the inference had already resolved it. A name without a
receiver that resolves to an instance member of a class or an extension now uses
only that member. Names with no resolution still keep everything of the name.

`Zone.run` in the 3.14.5 SDK does this with `_runZoned`, so every program with
`async` carried the zones that a program can fork.

Closes #331
