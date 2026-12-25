// Relational patterns select the operator of the matched static type, including
// inherited and ordinary extension operators. A list subpattern uses the
// element type as its receiver. A dynamically typed operator result is checked
// as a bool.
extension type Mask<T>(int value) {
  bool operator <(int rhs) => T == num;
  bool operator >=(int rhs) => rhs == value;
}
extension type More(int value) implements Mask<num> {}

extension After<T> on Mask<T> {
  bool operator >(int rhs) => T == int;
}

extension type Unchecked(int value) {
  dynamic operator <(Object rhs) => value;
}

void main() {
  print(switch (More(4)) { < 0 => 'selected', _ => 'miss' });
  print(switch (Mask<int>(4)) { < 8 => 'selected', _ => 'miss' });
  print(switch (Mask<int>(4)) { > 8 => 'selected', _ => 'miss' });
  print(switch ([Mask<int>(4)]) { [>= 3] => 'selected', _ => 'miss' });
  try {
    print(switch (Unchecked(2)) { < 0 => 'selected', _ => 'miss' });
  } on TypeError {
    print('type error');
  }
}
