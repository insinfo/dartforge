// A `final` class of another library with a trusted public `late` field:
// main.dart reads and writes it by name, also through `dynamic`.
final class Holder {
  @pragma('dart2js:late:trust')
  late final String label;
  @pragma('dart2js:late:trust')
  late int count;
  Holder();
  Holder.named(this.label);
}

String describe(Holder h) => '${h.label}:${h.count}';
