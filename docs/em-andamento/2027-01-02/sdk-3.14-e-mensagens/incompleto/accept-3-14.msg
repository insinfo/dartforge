SDK: the libraries of Dart 3.14 are accepted for JavaScript and native code

WebAssembly still takes only those of 3.6. Development JavaScript links the runtime
of the DDC of the same SDK, in the folder of its version; without it, the error says
where it goes and the command that writes it. `--sdk-ddc` and `--verify-stub` still
take only Dart 3.6.
