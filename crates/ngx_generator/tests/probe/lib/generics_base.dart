import 'package:ngx_next/core.dart';
import 'generics_types.dart';

abstract class Injected<A, S> {
  Injected(this.service);
  final S service;
}

abstract class Middle<S> extends Injected<int, S> {
  Middle(super.service, {this.missing});
  final Missing? missing;
}

abstract class Named {
  Named(Missing other) : service = null, missing = other;
  Named.named(this.service, this.missing);
  final Service? service;
  final Missing? missing;
}

@Directive()
abstract class Values<V> {
  @Input()
  V? value;
  @Input()
  Box<V>? box;
  final sig = input<V?>(null);
}

@Directive()
abstract class Lists<E> extends Values<List<E>> {}

@Directive()
abstract class Redeclared {
  final sig = input(1);
  final both = model(1);
  final event = output<int>();
  final query = viewChild<Object?>('a');
  @Input('alias')
  String? first;
}
