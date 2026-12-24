import 'shapes.dart' as s;

const map = {s.E(1): s.H<num>(2), 'k': s.C.k(3)};
const set = {s.C(10), s.E.k(1)};
Object closure() => (() => const {'a': s.C.k(1)})();
