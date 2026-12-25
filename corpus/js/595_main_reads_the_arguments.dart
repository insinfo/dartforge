// An optional parameter of `main` receives the list too, not its default value.
void main([Iterable<Object>? args, Object? message]) {
  print(args == null);
  print(message == null);
}
