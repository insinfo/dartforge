import 'types.dart';

int number() => Number(5).twice + Number(6)();
String cast() => Cast(7).text;
int bound() => Bound<int>([8]).first;
Named made() => Named(9);
CallableHeir callable() => CallableHeir(10);
CallableHeir get getter => CallableHeir(11);
final CallableHeir field = CallableHeir(12);
