Mixins: `super != x` needs no member named `!=` in the superclass (FE178)

A valid program was refused on every target: a class that applies a mixin with
`super != other` was said to have no implementation of a setter `!`. `super != x` is
`!(super == x)`, and every class has `==`. The check of the application looks for a member
with the text of the operator, as `dart analyze` does; only our `analyze` does it now.

Docs: UP272 is new.

Case: a program in emit_js/tests/rejection/cfe_3_6_2.txt.

Closes #674
