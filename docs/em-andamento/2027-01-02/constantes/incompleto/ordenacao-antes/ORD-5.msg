The sort of the numeric lists of dart:typed_data reads and writes them directly (N282)

The class of the list is looked at once, at the entry of the sort, and the copies
for integers and for doubles read and write the elements by the kind of the list.

Case: corpus/native/1129.

Closes #293
