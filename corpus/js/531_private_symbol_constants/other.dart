const key = #_x;
const shared = #x;
const qualified = #_a.b;
const publicFirst = #a._b;
const plus = #+;
const put = #[]=;
const list = [key];
const map = {key: #x};
const set = {key};
const record = (key, named: [key]);
const box = Box();

class Box {
  final Symbol value;
  const Box([this.value = #_x]);
}

Symbol defaultKey({Symbol key = #_x}) => key;
