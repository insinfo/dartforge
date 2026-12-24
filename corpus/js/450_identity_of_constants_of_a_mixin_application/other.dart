import 'shapes.dart' as s;

const fromOther = s.E.k(1);
const list = [s.E(1), s.H<int>.k(2)];
const map = {s.E(1): s.H<num>(2)};
const s.H<num> inferred = s.H(1);
Object unnamed() => const s.E(10);
Object closure() => (() => const s.HI.k(3))();
