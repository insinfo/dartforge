import 'package:ngx_next/core.dart';

typedef Alias = WritableSignal<int>;

typedef Apply = int Function(int);

abstract class State<T> {
  final count = signal(1);
  int plain = 2;
  String? nullable;
  late T generic;
  WritableSignal<int>? maybe;
  Alias alias = signal(3);
  final Signal<int> total = signal(4);
  Object? top;
  dynamic anything;
  final fixed = 'fixed';

  int method() => 1;
}

class Address {
  String city = '';
  final zip = signal('');
  WritableSignal<String>? maybe;
}

class Person {
  final Address address = Address();
  Address? other;
  List<Address> all = [];
}

mixin Reader {
  int get size => _size;
  int _size = 4;
  set size(int value) => _size = value;
}

String describe(Apply apply) => apply(1).toString();

T generic<T>(T value) => value;

class BaseContext<T> {
  NonNullInTemplate<T>? item;
  NonNullInTemplate<T>? other;

  NonNullInTemplate<T>? get computed => null;
}
