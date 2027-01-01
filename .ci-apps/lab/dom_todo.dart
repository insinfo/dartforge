// The DOM of the page itself: a list with an input, a button, classes and storage.
import 'dart:convert';
import 'dart:html';

class Item {
  Item(this.title, this.done);
  final String title;
  bool done;
  Map<String, Object> toJson() => {'title': title, 'done': done};
}

final items = <Item>[];

void show() {
  final list = querySelector('#list') as UListElement;
  list.children.clear();
  for (final item in items) {
    final box = CheckboxInputElement()..checked = item.done;
    box.onChange.listen((_) {
      item.done = box.checked!;
      show();
    });
    list.append(LIElement()
      ..classes.toggle('done', item.done)
      ..append(box)
      ..appendText(item.title));
  }
  window.localStorage['items'] = jsonEncode(items);
  querySelector('#count')!.text = '${items.where((i) => !i.done).length} of ${items.length}';
}

void main() {
  final input = querySelector('#title') as InputElement;
  querySelector('#add')!.onClick.listen((event) {
    event.preventDefault();
    items.add(Item(input.value!, false));
    input.value = '';
    show();
  });
  document.onKeyDown.listen((e) {
    if (e.keyCode == KeyCode.ENTER && e.target == input) print(items);
  });
  show();
}
