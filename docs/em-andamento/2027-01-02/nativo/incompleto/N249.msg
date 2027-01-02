Native: a class asks less of a long chain of superclasses (N249)

Each class made the whole chain twice to find that it applies no mixin,
with a search through the chain at each step, and asked all its supertypes
about each member it inherits. A program with a chain of a thousand
classes took more than thirty seconds.

A class without mixins has none to list. A long chain keeps the classes it
has seen in a set. With many supertypes, a question about a member looks at
the classes that declare one of that name.

Part of #241: the table of types still has each supertype of each class.
