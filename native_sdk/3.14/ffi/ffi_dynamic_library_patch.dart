// `DynamicLibrary.codeAsset` (Dart 3.14). No build hook registers a code asset
// with this compiler, so no id has one: the error is the VM's.

DynamicLibrary _codeAsset(String assetId) => throw ArgumentError(
  "No asset with id '$assetId' found. No available native assets.",
);
