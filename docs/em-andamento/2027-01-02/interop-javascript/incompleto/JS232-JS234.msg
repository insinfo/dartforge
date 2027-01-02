JS production: the program has the classes of the browser that an object of it can show (JS232, JS234)

A `dynamic` use of a browser object whose class the program does not name gave
a `NoSuchMethodError`, and a test for its superclass could give `false`:
`(event as dynamic).client`, `sheet.cssRules`, and
`animation.effect is AnimationEffectReadOnly`. dart2js keeps every native
subclass of the types that live native code gives, as the result of a member or
the parameter of a callback. Now the program has them too, when something
tells them from their superclass: a `dynamic` use of one of their members, a
member written in Dart, a test of an interface that the superclass lacks, or
`runtimeType` when one of their members is live.

The other way round, a test for `ParentNode` brought every class with that
interface: 218 classes for a call of `window.fetch`. Such a class now waits
until live native code may give an object of it, and is left out when its
superclass answers the test.

A program without a web library is the same, byte by byte.

Closes #237
Closes #247
