class Entity {
  int id = 0;
}

class User extends Entity {
  String name = '';
  List<User> friends = [];
  set password(String v) {}
}

extension on Never {}

extension Shout on User {
  String get loud => name;
}
