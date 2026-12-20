import 'package:ngx_next/core.dart';

class Address {
  String city = 'Rio';
}

class User {
  final String name = '';
  String? nick = 'nick';
  Address? address = Address();
  bool active = true;
}

@Directive(selector: '[hosted]', host: {
  '[title]': "user ? user.name : 'none'",
  '(click)': 'user && pick(user)',
  '(focus)': 'user; pick(user)',
  '[attr.x]': 'user && user.nick || user',
})
class Hosted {
  @Input('hosted')
  User? user;
  void pick(User? user) {}
}

@Component(
  selector: 'expression-narrowing',
  template: r"""@if (user && user.active) {[if]}@if (!user || !user.active) {[unless]}
[{{ user ? user.name : 'none' }}]
[{{ user == null ? 'none' : upper(user.name) }}]
[{{ user?.address ? user.address.city : 'nowhere' }}]
[{{ user && user.nick && upper(user.nick) }}]
[{{ (user || other) && user }}][{{ !(user == null) && (other ?? user).name }}][{{ user && apply((x) => user) }}]
[{{ user !== null && other !== null ? user.name + other.name : user }}][{{ user === null || user.name }}]
[{{ users[0] && users[0].name }}][{{ this.user && this.user.name && user.name }}][{{ user! && user.name }}]
@for (u of users; track $index) {[{{ u ? u.name : '-' }}]@if (u) { {{ u && u.name }} }}
@let v = user;[{{ v !== null ? v.name.length : 0 }}]
<p [hosted]="user && user" [class.a]="user && user.active" [style.width]="user ? user.name : null"
  (focus)="user && pick(user)" (blur)="user ? pick(user) : other && pick(other)"></p>""",
  imports: [Hosted],
)
class ExpressionNarrowing {
  User? user = User();
  User? other;
  List<User?> users = [User(), null];
  Object? apply(Object? Function(dynamic) f) => null;
  String upper(String v) => v.toUpperCase();
  void pick(User user) {}
}
