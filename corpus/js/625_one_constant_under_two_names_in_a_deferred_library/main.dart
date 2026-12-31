// One constant that the initial program and a deferred library create under
// different names, alone and inside another constant.
import 'later.dart' deferred as later;
import 'shapes.dart';

const copy = top;
const make = Box.new;

int Function(int) function() => copy;
Box<int> Function(int) constructor() => make;

String compare(Object? a, Object? b) => '${a == b} ${identical(a, b)}';

void main() async {
  final before = function(), created = constructor();
  await later.loadLibrary();
  print('function ${compare(before, later.function())}');
  print('constructor ${compare(created, later.constructor())}');
  print('holder ${compare(const Holder(copy), later.held())}');
  print('inside ${compare(before, later.held().function)}');
  print('key ${later.nameOf(before)} ${later.nameOf(created)}');
  print('again ${compare(function(), later.function())} ${before(3)}');
}
