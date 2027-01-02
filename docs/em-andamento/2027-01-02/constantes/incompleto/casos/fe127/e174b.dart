class L { const L(); bool operator <(String s) => true; int operator >(String s) => 1; }
extension type const N(int i) { bool operator <(String s) => true; int operator >(String s) => 1; }
void main() {
  const l = L();
  print(switch (l) { < 1 => 1, _ => 4 });
  print(switch (const N(1)) { < 1 => 1, _ => 4 });
}
