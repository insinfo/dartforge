JS production: a class of the browser is installed when its first object comes (JS400)

Each class of `dart:html` and the other web libraries was put on the
constructor of the page while the program loaded. To read that constructor
makes the browser build the interface, and a small program did that for
hundreds of them. Now the program only records the class by its tag. The first
object of it installs the class, after the ones above it, by the same lookup
that already served an interface without a global and the objects of another
window. A browser without `Symbol.toStringTag` on the prototypes installs them
at the start, as before.

The `dynamic` access of a name that the emitter gives to another
(`constructor`, a private name that a `@JS` class declares) asked whether the
receiver is a JavaScript object before anybody had looked for its class. It was
wrong for an object of another window, and is right now.

Development does not change, nor does a program without a web library.

Closes #645
