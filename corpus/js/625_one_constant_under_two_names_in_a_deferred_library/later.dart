import 'shapes.dart';

const byAnotherName = top;
const names = <Object, String>{top<int>: 'top', Box<int>.new: 'Box'};

int Function(int) function() => byAnotherName;
Box<int> Function(int) constructor() => Box.new;
Holder held() => const Holder(top);
String? nameOf(Object? f) => names[f];
