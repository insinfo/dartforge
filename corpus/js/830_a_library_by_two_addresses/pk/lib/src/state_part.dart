part of '../state.dart';

mixin Named {
  String get name => 'named by the part ${partCalls++}';
}

int partCalls = 0;

class WithPart = Object with Named;
