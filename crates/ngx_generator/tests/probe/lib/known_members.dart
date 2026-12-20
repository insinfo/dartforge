import 'package:ngx_next/core.dart';
import 'dart:collection';

import 'known_members_barrel.dart';

typedef Alias = User;

class Box<User> {
  Box(this.value);
  User value;
}

mixin Mixed {
  String mixed = '';
}

extension AppX on KnownMembers {
  int get extra => 1;
}

class Factory {
  static Entity make() => User();
}

enum Color { red }

extension type Meters(int value) {
  int get twice => value * 2;
}

class Mock {
  @override
  dynamic noSuchMethod(Invocation i) => 1;
}

class Items extends ListBase<int> {
  @override
  int length = 1;
  @override
  int operator [](int i) => i;
  @override
  void operator []=(int i, int v) {}
}

@Directive(selector: '[isUser]')
class IsUser {
  @Input()
  Entity? isUser;
  static User ngTemplateGuard_isUser(IsUser dir, Entity? value) => value as User;
}

@Component(
  selector: 'known-members',
  imports: [IsUser],
  template: r"""
{{ id }}{{ mixed }}{{ user.id }}{{ user.hashCode }}{{ runtimeType }}{{ toString() }}<p (click)="user.password = title"></p>
<input #box>{{ box }}@for (title of users; track title.name; let i = $index) { {{ title.name }}{{ i }}{{ $last }} }
{{ apply((user) => user.anything) }}<p (click)="save($event)"></p>{{ $any(user).nme }}
{{ user.loud }}{{ extra }}{{ any.foo }}{{ record.first }}{{ alias.name }}{{ boxed.value.name }}
{{ made.name }}{{ color.index }}{{ color.name }}{{ meters.value }}{{ meters.twice }}{{ title.length }}{{ users.isEmpty }}
{{ items.first }}{{ mock.foo }}{{ mock?.bar }}<p *isUser="entity">{{ entity.name }}</p>
""",
)
class KnownMembers extends Entity with Mixed {
  String title = '';
  User user = User();
  List<User> users = [];
  void save(Object? value) {}
  Object? apply(Object? Function(dynamic) f) => null;
  dynamic any = User();
  ({int first, int second}) record = (first: 1, second: 2);
  Alias alias = User();
  Box<dynamic> boxed = Box(1);
  final made = Factory.make();
  Color color = Color.red;
  Meters meters = Meters(1);
  Items items = Items();
  Mock mock = Mock();
  Entity entity = User();
}
