import 'dart:html';

void main() {
  window.on['made'].listen((e) {
    final canvas = document.querySelector('canvas') as CanvasElement;
    try {
      print('true ${canvas.context2D.getImageData(0, 0, 1, 1).width}');
    } catch (e) {
      print('false $e'.split('\n').first);
    }
    final nodes = (document.querySelector('slot') as SlotElement).assignedNodes();
    print('true ${nodes.length}');
  });
}
