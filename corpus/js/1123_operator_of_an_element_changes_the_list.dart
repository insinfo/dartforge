late List<dynamic> list;
late Map<int, dynamic> map;

/// Each operator changes the list and the map that hold the element.
class Element {
  Element(this.added);
  final int added;

  Element change() {
    if (list.length < 2) {
      for (var k = 0; k < added; k++) {
        list.add(Element(0));
      }
    }
    if (map.length < 4) map[map.length] = Element(0);
    return this;
  }

  Element operator +(int n) => change();
  Element operator -(int n) => change();
  Element operator ^(int n) => change();
  int operator *(int n) => change().added;

  Element operator ~/(int n) {
    list.length = 1;
    return this;
  }
}

/// How many turns each form of assignment to an element makes.
int turns(String form, int added) {
  list = [Element(added)];
  map = {0: Element(added)};
  final a = list;
  var n = 0;
  switch (form) {
    case '+=':
      for (var i = 0; i < a.length; i++) {
        a[i] += 1;
        n += 1;
      }
    case '*=':
      for (var i = 0; i < a.length; i++) {
        a[i] *= 1;
        n += 1;
      }
    case '++':
      for (var i = 0; i < a.length; i++) {
        a[i]++;
        n += 1;
      }
    case '--':
      for (var i = 0; i < a.length; i++) {
        --a[i];
        n += 1;
      }
    case 'if':
      for (var i = 0; i < a.length; i++) {
        if (n < 500) a[i] ^= 1;
        n += 1;
      }
    case '~/=':
      a.addAll([1, 2, 3]);
      for (var i = 0; i < a.length; i++) {
        a[i] ~/= 1;
        n += 1;
      }
    case '??=':
      for (var i = 0; i < a.length; i++) {
        a[i] ??= 1;
        n += 1;
      }
    case 'map':
      final m = map;
      for (var i = 0; i < m.length; i++) {
        m[i] += 1;
        n += 1;
      }
  }
  return n;
}

// The `length` read once for a whole loop: what changes the list inside it.
int shorter(List<int> a) {
  var n = 0;
  for (var i = 0; i < a.length; i++) {
    a.length--;
    n += 1;
  }
  return n;
}

int shorterBeforeTheRead(List<int> a) {
  var n = 0;
  for (var i = 0; i < a.length; i++) {
    --a.length;
    n += a[i] * 10 + 1;
  }
  return n;
}

int longer(List<int?> a) {
  var n = 0;
  for (var i = 0; i < a.length; i++) {
    if (a.length < 9) a.length++;
    n += 1;
  }
  return n;
}

void main() {
  for (final form in '+= *= ++ -- if ~/= ??= map'.split(' ')) {
    print('$form ${turns(form, 1)} ${turns(form, 100)}');
  }
  const six = [1, 2, 3, 4, 5, 6];
  print('${shorter([...six])} ${shorterBeforeTheRead([...six])}');
  print(longer([1, 2, 3]));
  final numbers = <num>[1, 2.5, 3], names = ['a', 'b'];
  for (var i = 0; i < numbers.length; i++) {
    numbers[i] += 1;
  }
  for (var i = 0; i < numbers.length; i++) {
    numbers[i]++;
  }
  for (var i = 0; i < names.length; i++) {
    names[i] *= 2;
  }
  print('$numbers $names');
}
