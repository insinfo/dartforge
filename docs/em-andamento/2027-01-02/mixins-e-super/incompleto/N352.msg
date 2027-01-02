Native: an accessor that some class keeps in a field goes by the class of the object (N352)

A getter or a setter that one class implements with a field, and others with a body,
always went through the method table. The static class of the receiver now limits the
classes that are asked: with one implementation the access is direct, with two to four
it is chosen by the class of the object, and only then the table. A direct write of a
field checks the value only where the type of the field depends on the type arguments
of the object.

Case: corpus/native/1254.

Closes #451
