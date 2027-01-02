part of 'main.dart';

class Row {
  final Object? next;
  const Row(bool more) : next = more ? const Row(false) : null;
}

void fromPart() => print((const Row(true).next as Row).next);
