Address declared fields straight from their object

A load or store of a declared field selected a fallback address for null on each
access. The member was resolved in the class of the receiver, so it is an object.
DARTFORGE_CHECK_FIELDS=1 builds code that checks this before each access.

Part of #167
