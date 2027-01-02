Hot reload: a closure keeps the code that knows the types it captured

The body of a closure was replaced by the one of the new version even when
the new version captured a variable of another type, or took a promotion or
a type parameter for granted that the captured value does not have. The name
of the body now says the types it relies on, so a closure made before the
reload keeps its own body when one of them changes. Only programs compiled
for reload carry this.

Closes #476
