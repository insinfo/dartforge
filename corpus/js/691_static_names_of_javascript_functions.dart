// JS119. Static members, enum values and constructors with the names that every
// JavaScript function has (`length`, `caller`, `arguments`…).
enum E { length, prototype, __proto__, arguments, caller, callee, name, constructor, apply, bind, call }
class S {
  static int caller = 1; static int arguments = 2; static int name = 3; static int length = 4;
  static int prototype = 5; static final int bind = int.parse('6'); static const apply = 7;
  static int callee() => 8; static int call() => 9; static int toString_() => 10; static int hasOwnProperty() => 11;
  static int get isPrototypeOf => 12; static late int displayName; static int valueOf() => 13;
}
class F { F.caller(); F.arguments(); F.name(); F.length(); F.prototype(); F.call(); F.apply(); F.bind(); F.callee(); factory F.toString_() => F.caller(); }
class I { int caller = 1; int arguments = 2; int prototype = 3; int name = 4; int length = 5; int apply() => 6; int bind() => 7; }
extension X on int { static int caller = 20; static int name() => 21; }
void main() {
  for (final e in E.values) { print('$e ${e.name} ${e.index}'); }
  print(E.caller == E.values[4]);
  print([S.caller++, S.caller, S.arguments, S.name, S.length, S.prototype, S.bind, S.apply, S.callee(), S.call(), S.toString_(), S.hasOwnProperty(), S.isPrototypeOf, S.valueOf()]);
  S.displayName = 14; print(S.displayName);
  print([F.caller(), F.arguments(), F.name(), F.length(), F.prototype(), F.call(), F.apply(), F.bind(), F.callee(), F.toString_()]);
  final fs = [F.caller, F.name, F.call]; print(fs.map((f) => f() is F).toList());
  dynamic i = I(); print([i.caller, i.arguments, i.prototype, i.name, i.length, i.apply(), i.bind()]);
  print([X.caller, X.name()]);
}
