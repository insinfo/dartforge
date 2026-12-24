part of 'main.dart';

int _inPart = 1;
int get inPart => _inPart;
set inPart(int v) {
  print('inPart $v');
  _inPart = v;
}

void fromPart() {
  pair += 1;
  inPart++;
  split += 2;
}
