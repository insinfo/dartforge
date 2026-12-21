enum Planet { mercury, venus, earth }

class Orbit {
  final Planet p;
  const Orbit(this.p);
}

const Orbit home = Orbit(Planet.earth);
final List<String> visited = [];
final Planet first = Planet.values.first;

String tour() {
  visited.add(Planet.venus.name);
  return '${visited.length} ${visited[0]} ${home.p.name} ${first.index}';
}
