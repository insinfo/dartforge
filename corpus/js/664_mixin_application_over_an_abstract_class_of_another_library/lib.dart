abstract class Base<T> {
  final values = <T>[];
  final _secret = 'secret';
  String get secret => _secret;
}

abstract class Private<T> {
  final T value;
  final String how;
  Private._(this.value) : how = 'private';
  Private.open(this.value) : how = 'open';
}

mixin Tag {
  String tag = 'tag';
}

class HereMixed<T> = Private<T> with Tag;
class HereAgain = HereMixed<int> with Tag;

HereMixed<T> make<T>(T value) => HereMixed._(value);
HereAgain again(int value) => HereAgain._(value);
final makePrivate = HereMixed<String>._;

abstract class Service {
  factory Service() = Local;
  factory Service.named(int size) = Local.sized;
  int get size;
}

class Local extends Base<int> implements Service {
  final int size;
  Local() : size = 1;
  Local.sized(this.size);
}

abstract class Redirects<T> {
  factory Redirects() = Target<T>;
  T? get item;
}

abstract class Store<T> {
  T? item;
}

class Target<T> = Store<T> with Tag implements Redirects<T>;
