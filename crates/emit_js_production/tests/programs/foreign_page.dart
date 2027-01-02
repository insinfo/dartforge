// JS240, JS219: an object of the browser works as in dart2js when it comes from another window, or is of a
// class that is no global, whatever the first thing that the program does with it.
import 'dart:collection';
import 'dart:html';
import 'dart:js_util' as js_util;

Element element(String name) => document.querySelector(name)!;
void fire(Element e, String type) =>
    js_util.callMethod<void>(js_util.globalThis, 'fire', [e, type]);

void check(String name, Object? Function() f) {
  String r;
  try {
    r = '${f()}';
  } catch (e) {
    r = 'throws ${e is RangeError ? 'RangeError' : e is ConcurrentModificationError ? 'ConcurrentModificationError' : e is TypeError ? 'TypeError' : 'another error'}';
  }
  print('$name: $r');
}

/// Out of range: -O4 reads what the list has there, as dart2js.
void range(String name, Object? Function() f) => check('range $name', f);

int calls = 0;
List<Node> nodesOf(Element e) {
  calls++;
  return e.childNodes;
}

NodeList listOf(Element e) {
  calls++;
  return e.childNodes as NodeList;
}

int next() => calls += 10;

int visits = 0;
void visit(List<Node> nodes, int length) {
  visits++;
  if (visits == 2) js_util.setProperty(nodes, 'length', length);
}

/// An operator of the program that changes the list.
class Shrink {
  final List<Node> nodes;
  Shrink(this.nodes);
  int operator [](int i) {
    js_util.setProperty(nodes, 'length', 1);
    return i;
  }
}

/// A list of Dart.
class Two extends ListBase<Node> {
  @override
  int get length => 2;
  @override
  set length(int value) {}
  @override
  Node operator [](int i) => element('of Dart $i');
  @override
  void operator []=(int i, Node value) {}
}

/// Members with the names of the native ones, which are of the program.
extension type Wrapped(Element e) {
  List<Node> get childNodes => Two();
  List<Node> getElementsByClassName(String name) => Two();
  Node? get firstChild {
    js_util.setProperty(e.childNodes, 'length', 1);
    return null;
  }
}
extension type Step(Element e) implements Element {}
extension type Count(int value) {
  static late Element shrunk;
  int operator +(int other) {
    js_util.setProperty(shrunk.childNodes, 'length', 1);
    return value + other;
  }
}

void main() {
  check('canvas', () {
    final c = element('canvas') as CanvasElement;
    return c.context2D.getImageData(0, 0, 1, 1).width;
  });
  check('bytes of an image', () {
    final c = element('canvas') as CanvasElement;
    return c.context2D.getImageData(0, 0, 1, 1).data.last;
  });
  check('list of a slot', () => (element('slot') as SlotElement).assignedNodes().length);
  check('node of a slot', () => (element('slot') as SlotElement).assignedNodes()[0].nodes.length);
  check('classes', () {
    final e = element('div');
    e.classes.add('a');
    return e.classes.contains('a');
  });
  check('cascade', () => (element('div')..classes.add('a')..text = 'b').text);
  // The class of the first element is above the one of the second, which has its own member.
  check('class above', () {
    final e = element('plain');
    final above = e.classes.join(',');
    return '$above ${e.nextElementSibling!.classes.join(',')}';
  });
  check('classes written', () {
    final e = element('plain');
    e.classes.length;
    final below = e.nextElementSibling!;
    below.classes = ['p', 'q'];
    return '${below.classes.join(',')} ${below.getAttribute('class')}';
  });
  check('tag', () => element('div').tagName);
  check('attribute', () {
    final e = element('div')..setAttribute('a', 1);
    return e.getAttribute('a')! + e.getAttribute('b').toString();
  });
  check('rectangles', () {
    final all = element('div').getClientRects();
    return '${all.length} ${all[0].left} ${all[1].left} ${[for (final r in all) r.width]}';
  });
  check('event', () {
    final seen = <Object?>[];
    final e = element('div');
    e.onClick.listen((event) => seen.add('${event.target == e} ${event.type}'));
    fire(e, 'click');
    return seen;
  });
  check('items of an event', () {
    Object? seen;
    final e = element('div');
    e.addEventListener('paste', (event) => seen = (event as ClipboardEvent).clipboardData!.items![0].kind);
    fire(e, 'paste');
    return seen;
  });
  check('fonts', () => document.fonts!.check('12px serif'));
  check('event of the fonts', () => document.fonts!.onLoadingDone is Stream<FontFaceSetLoadEvent>);
  // Direct reads of a list of the browser.
  check('length', () => element('div').childNodes.length);
  check('empty', () => '${element('div').childNodes.isEmpty} ${element('div').childNodes.isNotEmpty}');
  check('for', () {
    var s = '';
    for (final n in element('div').childNodes) {
      s += n.text!;
    }
    return s;
  });
  check('for of a local', () {
    final nodes = element('div').childNodes;
    return [for (final n in nodes) n.text].join();
  });
  // A body that only reads the page leaves the length out of the loop, as in dart2js.
  check('only reads', () {
    final nodes = element('div').childNodes;
    var s = 0;
    for (var i = 0; i < nodes.length; i++) {
      if (nodes[i].firstChild == null) s += i;
    }
    for (final n in nodes) {
      if (n.firstChild == null) s++;
    }
    return s;
  });
  check('a name hidden', () {
    final list = element('div').childNodes;
    final nodes = list;
    final shrink = Shrink(nodes);
    var steps = 0;
    for (var i = 0; i < nodes.length; i++) {
      final list = shrink;
      list[0];
      steps++;
    }
    return steps;
  });
  check('of an extension type', () {
    final w = Wrapped(element('div'));
    final names = w.childNodes;
    return [
      for (final n in w.childNodes) n.text,
      for (final n in names) n.text,
      w.childNodes.length,
      w.getElementsByClassName('a')[1].text,
      for (final n in Step(element('div')).childNodes) n.text,
    ];
  });
  check('a getter of an extension type', () {
    final e = element('div'), nodes = e.childNodes;
    final w = Wrapped(e);
    var steps = 0;
    for (var i = 0; i < nodes.length; i++) {
      if (w.firstChild == null) steps++;
    }
    return steps;
  });
  check('an operator of an extension type', () {
    final e = Count.shrunk = element('div'), nodes = e.childNodes;
    final count = Count(1);
    var steps = 0;
    for (var i = 0; i < nodes.length; i++) {
      steps = steps + (count + 1) - 1;
    }
    return steps;
  });
  check('a count of an extension type', () {
    final e = Count.shrunk = element('div'), nodes = e.childNodes;
    var steps = 0;
    for (var i = 0; i < nodes.length; i++) {
      var count = Count(1);
      count + 1;
      steps++;
    }
    return steps;
  });
  check('writes', () {
    final nodes = element('div').childNodes;
    for (final n in nodes) {
      n.text = '${n.text}!';
    }
    return nodes.last.text;
  });
  check('index with an effect', () {
    final nodes = element('div').childNodes;
    var i = 0;
    return '${nodes[i++].text}${nodes[i++].text}$i';
  });
  check('call and index with effects', () {
    final e = element('div');
    calls = -9;
    final n = nodesOf(e)[next() - 1];
    return '${n.text} $calls';
  });
  check('call of a list and index with effects', () {
    final e = element('div');
    calls = -9;
    final n = listOf(e)[next() - 1];
    return '${n.text} $calls';
  });
  for (final length in [1, 5]) {
    visits = 0;
    check('changed to $length', () {
      final nodes = element('div').childNodes;
      for (final _ in nodes) {
        visit(nodes, length);
      }
      return 'finished';
    });
    print('changed to $length: $visits visits');
  }
  range('beyond', () => element('div').childNodes[7].text);
  range('negative', () => element('div').childNodes[-1].text);
  range('named', () => element('div').getElementsByClassName('a')[-1].text);
  range('named beyond', () => element('div').getElementsByClassName('a')[4294967295].text);
  range('named in a variable', () {
    final all = element('div').getElementsByClassName('a');
    final i = all.length - 2;
    return all[i].text;
  });
  check('each operand once', () {
    final e = element('div');
    final n = e.childNodes[1];
    return '${n.text} ${js_util.getProperty<int>(e, 'reads')}';
  });
  check('list written', () {
    element('div').childNodes[0] = element('div');
    return 'written';
  });
  // Functions of Dart as arguments and the tear-off of a native method.
  check('tear-off', () {
    final e = element('div');
    final f = e.append;
    final n = f(element('div')..text = 'n');
    return '${n.text} ${e.childNodes.length}';
  });
  check('tear-offs are equal', () {
    final e = element('div');
    return e.getAttribute == e.getAttribute;
  });
  check('frame', () {
    num? seen;
    final id = window.requestAnimationFrame((t) => seen = t);
    return '$id $seen';
  });
  check('listener', () {
    Object? seen;
    void listener(Event e) => seen = e.type;
    final e = element('div')..addEventListener('click', listener);
    fire(e, 'click');
    return seen;
  });
}
