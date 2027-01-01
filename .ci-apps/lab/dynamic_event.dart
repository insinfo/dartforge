import 'dart:html';

void main() {
  window.on['made'].listen((e) {
    final dynamic d = e;
    print(d.detail is List);
  });
}
