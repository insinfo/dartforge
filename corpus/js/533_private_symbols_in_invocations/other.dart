void callFromOther(dynamic target) {
  target._method(key: #_field);
  target._field;
  target._field = #_field;
}
