import 'package:ngx_next/core.dart';

class Task {
  final String title;
  final Task? next;
  Task(this.title, [this.next]);
  Task? follow() => next;
}

@Component(
  selector: 'switch-narrowing',
  template: r'''
    @switch (current) {
      @case (null) { <span>none</span> }
      @case (other) { <span>other {{ current.title }}</span> }
      @default { <span>{{ current.title }} {{ current.next?.title }}</span> }
    }
    @switch (mode) {
      @default { <span>mode: {{ mode }}</span> }
      @case ('a') { <span>mode a: {{ mode.length }}</span> }
      @case ('bb')
      @case ('cc') { <span>mode b or c: {{ mode.length }}</span> }
    }
    @switch (current?.next?.title) {
      @case ('x') { {{ current.next.title }} <button (click)="pick(current.next)"></button> }
      @case (null)
      @case (1) { {{ current?.next }} }
      @default { @if (current.next; as n) { {{ n.title }} {{ current.title }} } }
    }
    @switch (count) {
      @case (1) { {{ count }} }
      @case (-1) { {{ count }} }
      @case (true) { {{ count }} }
      @case (mode) { {{ count }} }
    }
    @let task = current;
    @switch (task) {
      @case (null) {}
      @default { {{ task.title }} @for (t of list; track t) { {{ task.title }} } }
    }
    @switch ((current)) {
      @case ((null)) {}
      @case ('y') { {{ current.title }} }
      @default { {{ current.title }} }
    }
    @switch (current?.follow()?.title) {
      @case (null) {}
      @default { {{ current.title }} }
    }
  ''',
)
class SwitchNarrowing {
  Task? current = Task('current');
  Task? other;
  String? mode = 'cc';
  int? count;
  List<int> list = [];
  void pick(Task? t) {}
}
