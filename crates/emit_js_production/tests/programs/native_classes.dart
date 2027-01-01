// Native classes of objects without a global constructor, static native members
// and mocks of native interfaces: `native_classes.cjs` gives the host objects.
// ignore_for_file: deprecated_member_use, non_constant_identifier_names
import 'dart:html';
import 'dart:js_interop';
import 'dart:svg' show SvgElement;

@JS()
external JSAny? make(String kind);

/// The most specific of a few classes that [value] has.
String kinds(Object? value) => [
      if (value is Node) 'Node',
      if (value is Element) 'Element',
      if (value is HtmlElement) 'HtmlElement',
      if (value is DivElement) 'DivElement',
      if (value is SvgElement) 'SvgElement',
      if (value is FileSystem) 'FileSystem',
      if (value is Entry) 'Entry',
      if (value is FileEntry) 'FileEntry',
      if (value is Blob) 'Blob',
      if (value is EventTarget) 'EventTarget',
      if (value is FileWriter) 'FileWriter',
    ].join(' ');

/// The names of the host, as members of a Dart class.
class SameNames {
  int MediaSource = 1, CSS = 2, Notification = 3;
  int isTypeSupported = 4, supports = 5, permission = 6, escape = 7;
}

class Mock {
  @override
  dynamic noSuchMethod(Invocation i) {
    final arguments = i.positionalArguments.join(',');
    print('  ${i.isSetter ? 'set' : i.isGetter ? 'get' : 'call'} $arguments');
    if (i.memberName == #name) return 'mock';
    if (i.memberName == #confirm) return i.positionalArguments.first == 'yes';
    return null;
  }
}

class FakeWindow extends Mock implements Window {
  @override
  String? get status => 'real';
}

void check(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } catch (error) {
    print(
        '$label: throws ${error is TypeError ? 'TypeError' : error is NoSuchMethodError ? 'NoSuchMethodError' : 'other'}');
  }
}

Future<void> main() async {
  // JS217: an interface without a global constructor below one that has it. First,
  // since an object of no known class makes dart2js stop looking at the tag of
  // the next one without a constructor.

  // dart2js knows only the classes that a live member of the browser gives.
  if (make('plain') == null) await window.requestFileSystem(1);
  check('writer', () => kinds(make('writer')));
  check('writer cast', () => (make('writer') as FileWriter).position);
  check('writer dynamic', () => (make('writer') as dynamic).position);
  check('target', () => kinds(make('target')));
  check('page target', () => kinds(make('page target')));
  check('writer again', () => kinds(make('writer')));
  // Nothing looks for the class of the root before its first member.
  final root = (make('files') as FileSystem).root!;
  final file = await root.createFile('a.txt');
  check('created file', () => '${root.name} ${kinds(file)}');
  final created = await (file as FileEntry).createWriter();
  check('created writer', () => '${kinds(created)} ${created.position}');
  check('of an entry', () => file.filesystem!.name);

  // An object that wraps a number has the members of a Dart number in its
  // prototype and no class of the browser.
  check('wrapped number', () => '(${kinds(make('number'))})');
  check('wrapped number, dynamic', () {
    try {
      (make('number') as dynamic).length;
    } on NoSuchMethodError {
      // dart2js; here the property of the object of JavaScript is read.
    }
    return 'read';
  });

  // No global constructor: the tag alone names the class.
  check('file system', () => kinds(make('DOMFileSystem')));
  check('cast', () => (make('DOMFileSystem') as FileSystem).name);
  check('alias', () => (make('WebKitFileSystem') as FileSystem).name);
  // The dynamic call is the first use of the object.
  check('dynamic read', () {
    final dynamic entry = make('FileSystemFileEntry');
    return '${entry.name} ${entry.isFile}';
  });
  check('subinterface', () => kinds(make('FileSystemFileEntry')));
  // Another frame: its own prototypes, a superinterface first.
  for (final kind in [
    'HTMLElement',
    'HTMLDivElement',
    'HTMLElement',
    'HTMLFutureElement',
    'Element',
    'HTMLDivElement',
    'HTMLFutureElement',
    'Blob',
  ]) {
    check('frame $kind', () => kinds(make('frame:$kind')));
  }
  check('member', () => (make('frame:HTMLDivElement') as DivElement).id);
  check('dynamic call', () {
    final dynamic div = make('frame:HTMLDivElement');
    return div.getAttribute('title');
  });
  check('dynamic write', () {
    final dynamic div = make('frame:HTMLDivElement:write');
    div.id = 'written';
    return div.id;
  });
  // Not native: a plain object, one without a prototype, an unknown tag, a
  // proxy, and the types of the language in another frame.
  for (final kind in [
    'plain',
    'bare',
    'unknown',
    'proxy',
    'frame:error',
    'frame:string'
  ]) {
    check(kind, () => '[${kinds(make(kind))}]');
  }
  check('unknown cast', () => make('unknown') as Node);

  // JS184: static members of a native class live on the host's object.
  check('static method', () => MediaSource.isTypeSupported('text/html'));
  check('renamed', () => Css.supportsCondition('grid'));
  check('two names', () => Css.supports('display', 'grid'));
  check('tear-off', () {
    final escape = Css.escape;
    return [
      escape('a'),
      ...['b', 'c'].map(Css.escape)
    ].join(',');
  });
  check('getter', () => Notification.permission);
  final names = SameNames()..supports += int.parse('1');
  check(
      'same names',
      () => [
            names.MediaSource,
            names.CSS,
            names.Notification,
            names.isTypeSupported,
            names.supports,
            names.permission,
            names.escape
          ]);
  check('null getter', () => Notification.maxActions);

  // A mock of a native interface forwards what it does not declare.
  final fake = FakeWindow();
  final Window window_ = fake;
  final dynamic untyped = fake;
  check('mock getter', () => '${fake.name} ${window_.name} ${untyped.name}');
  check('mock setter', () => window_.name = 'typed');
  check('mock dynamic setter', () => untyped.name = 'dynamic');
  // Nobody reads this one.
  check('mock setter alone', () => window_.defaultStatus = 'alone');
  check('mock method',
      () => '${window_.confirm('yes')} ${untyped.confirm('no')}');
  check('mock null', () => window_.closed);
  check('mock own member', () => '${window_.status} ${untyped.status}');
}
