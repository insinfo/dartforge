const other = #_value;
const shared = #value;
const qualified = #_a.b;
const nested = [(#_value, key: #value)];

void invoke(dynamic target) {
  target._read(key: #_value);
  target._value;
  target._value = 1;
}
