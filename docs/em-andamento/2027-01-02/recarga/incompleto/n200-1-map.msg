Skip the reference map when a field store cannot change it

Every store into a field rewrote the map word in the header of the object. The
bit of a declared field has one value for the whole life of the object, or goes
once from 0 to 1, so the store now leaves the map alone or tests the bit first.

Part of #167
