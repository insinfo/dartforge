import 'package:ngx_next/core.dart';

@Component(
  selector: 'events-probe',
  template: r'''
<button (click)="save()">1</button>
<button (click)="count = count + 1; save()">2</button>
<button (click)="count += 2">3</button>
<button (click)="total.set($event)" (dblclick)="$event.preventDefault()">4</button>
<button (click)="flag ? save() : null" (keydown.shift.enter)="save()">5</button>
<button (window:resize)="onResize($event)" (document:keyup.escape)="user?.close()">6</button>
<button (click)="list[0] = 'x'" (blur)="user.name = 'y'">7</button>
<button (click)="flag && save()" (focus)="items.add({a: count, b: [1, 2]})">8</button>
<input #box (input)="name = box.value" (change)="pick(box)">
''',
)
class EventsProbe {
  int count = 0;
  bool flag = false;
  final total = signal<Object?>(0);
  dynamic user;
  String name = '';
  List<String> list = [''];
  List<Object> items = [];
  void save() {}
  void onResize(Object event) {}
  void pick(Object box) {}
}
