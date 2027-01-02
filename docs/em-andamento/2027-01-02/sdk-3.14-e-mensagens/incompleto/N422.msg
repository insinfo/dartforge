Native: an object that isolates share lives while one of them holds it (N422)

An object that cannot change is one object in all the isolates, but each has
its copy, and the copy died with what its own isolate held: a `WeakReference`
became null, an `Expando` lost its value and a `Finalizer` ran while another
isolate, or a message on its way, still had the object.

The number of such an object is now counted: each isolate that holds the
object, and each message, has a reference to it. A collection that finds an
object that this isolate only observes keeps it while the count is not zero.
At zero the object is dead in all of them. An isolate that ends, in any way,
holds nothing more, and the message that started one ends when it is read.

Closes #617
