// The names of the arguments of a dynamic call that only a `noSuchMethod`
// receives: the `Invocation` shows them as they were written.
class Recorder {
  @override
  dynamic noSuchMethod(Invocation invocation) {
    final named = invocation.namedArguments;
    return '${invocation.memberName == #missing} '
        '${invocation.positionalArguments} '
        '${named[#onlyInInvocation]} ${named.containsKey(#absentName)}';
  }
}

int declared({int onlyInDynamicCall = 1}) => onlyInDynamicCall;

void main() {
  final dynamic recorder = Recorder();
  print(recorder.missing(1, 2, onlyInInvocation: 'x'));
  print(recorder.missing());
  final dynamic f = declared;
  print(f(onlyInDynamicCall: 9));
}
