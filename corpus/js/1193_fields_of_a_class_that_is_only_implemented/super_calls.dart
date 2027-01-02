// `super.f(x)` of a field that holds a function: the function is read before
// the arguments, whichever of the types after `on` declares it.
class Marker {}

class Box {
  int Function(int) f = (x) => 1;

  int replace() {
    f = (x) => 2;
    return 0;
  }
}

class Parent extends Box implements Marker {}

mixin Later on Marker, Box {
  int call1() => super.f(replace());
}

mixin Sooner on Box, Marker {
  int call1() => super.f(replace());
}

class First extends Parent with Later {}

class Second extends Parent with Sooner {}

class Third extends Parent with Later {
  @override
  int Function(int) get f => (x) => 3;
}

class Fourth extends Parent {
  int call1() => super.f(replace());
}

void run() {
  print([First().call1(), Second().call1(), Third().call1(), Fourth().call1()]);
}
