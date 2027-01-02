const map = <int, String>{1: 'a'};
const mapToo = map;
const set = <int>{1, 2};
const setToo = set;
void main() {
  print(const <int, String>{...mapToo});
  print(identical(const <int, String>{...mapToo}, map));
  print(const <int>{...setToo});
  print(identical(const <int>{...setToo}, set));
  print(const <int>[...setToo]);
  print(const <int>{...<int>[1, 2]});
}
