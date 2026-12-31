// The lists that the browser makes, through the classes of dart:html and dart:svg:
// their types, their iteration and their members, against dart2js in the same page.
import 'dart:html';
import 'dart:svg' as svg;

void show(String name, Object? list, String Function(dynamic) text) {
  try {
    if (list is! List) {
      print('$name: no list');
      return;
    }
    final seen = <String>[];
    for (final item in list) {
      seen.add(text(item));
    }
    print('$name: ${list.length} $seen');
    print('  ${list is List<Node>} ${list is List<Element>} ${list is List<int>} ${list is List<String>}');
    print('  ${list.map(text).toList()} ${list.where((_) => true).length} ${list.isEmpty} ${list.toList().length}');
    print('  ${list.contains('nothing')} ${list.indexOf('nothing')} ${list.reversed.length} ${list.skip(1).length}');
    if (list.isNotEmpty) {
      print('  ${text(list.first)} ${text(list.last)} ${text(list[0])} ${text(list.elementAt(0))}');
      print('  ${list.sublist(0, 1).length} ${list.any((_) => true)} ${list.fold<int>(0, (n, _) => n + 1)}');
    }
    try {
      list[0] = list[0];
      print('  written');
    } catch (e) {
      print('  ${e is UnsupportedError}');
    }
    try {
      list.length = 0;
      print('  emptied ${list.length}');
    } catch (e) {
      print('  ${e is UnsupportedError}');
    }
  } catch (e) {
    print('$name: ${e.runtimeType} $e');
  }
}

String node(dynamic n) => '${n.nodeName}:${n.text}';

void main() {
  final root = new DivElement();
  document.body!.append(root);
  root.setInnerHtml(
      '<p class="a b" id="one">1<b>2</b>3</p><p class="a">4</p>'
      '<form><input type="radio" name="r" value="x"><input type="radio" name="r" value="y">'
      '<select><option value="o1">O1</option><option value="o2">O2</option></select>'
      '<input type="file"></form>',
      treeSanitizer: NodeTreeSanitizer.trusted);
  final p = root.querySelector('p')!;
  show('childNodes', p.childNodes, node);
  show('nodes', p.nodes, node);
  show('children', root.children, node);
  show('querySelectorAll', root.querySelectorAll('p'), node);
  show('getElementsByTagName', document.getElementsByTagName('p'), node);
  show('getElementsByClassName', root.getElementsByClassName('a'), node);
  show('getElementsByName', document.getElementsByName('r'), node);
  show('empty', new DivElement().childNodes, node);
  final select = root.querySelector('select') as SelectElement;
  show('options', select.options, (o) => o.value as String);
  show('selectedOptions', select.selectedOptions, (o) => o.value as String);
  final file = root.querySelector('input[type=file]') as FileUploadInputElement;
  show('files', file.files, (f) => f.name as String);
  show('getClientRects', p.getClientRects(), (r) => '${r.height > 0}');
  show('styleSheets', document.styleSheets, (s) => '$s');
  final style = new StyleElement()..text = 'p { color: red } b { color: blue }';
  document.head!.append(style);
  final sheet = style.sheet as CssStyleSheet;
  show('cssRules', sheet.cssRules, (r) => r.cssText as String);
  print(p.classes.toList());
  print(p.classes.contains('b'));
  p.classes.add('c');
  print([for (final c in p.classes) c.toUpperCase()]);
  final attributes = p.attributes;
  print([for (final k in attributes.keys) '$k=${attributes[k]}']);
  final image = new svg.SvgElement.svg(
      '<svg><g transform="translate(1 2) scale(3)"><polygon points="1,2 3,4"/><text x="1 2">t</text></g></svg>');
  root.append(image);
  final g = image.querySelector('g') as svg.GElement;
  show('transform', g.transform!.baseVal, (t) => '${t.type}');
  final polygon = image.querySelector('polygon') as svg.PolygonElement;
  final points = polygon.points!;
  print([for (var i = 0; i < points.numberOfItems!; i++) points.getItem(i).x]);
  final text = image.querySelector('text') as svg.TextElement;
  show('x', text.x!.baseVal, (l) => '${l.value}');
  show('svg children', image.children, (e) => e.tagName as String);
  final TouchList? touches = new TouchEvent('touchstart').touches;
  show('touches', touches, (t) => '$t');
  print('done');
}
