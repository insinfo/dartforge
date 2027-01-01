// The type of a `super.x` parameter without a written type comes from the
// constructor it forwards to, twelve classes up (FE111: a fixed depth of 8
// gave `dynamic`).

class K0 { final int x; K0(this.x); }
class K1 extends K0 { K1(super.x); }
class K2 extends K1 { K2(super.x); }
class K3 extends K2 { K3(super.x); }
class K4 extends K3 { K4(super.x); }
class K5 extends K4 { K5(super.x); }
class K6 extends K5 { K6(super.x); }
class K7 extends K6 { K7(super.x); }
class K8 extends K7 { K8(super.x); }
class K9 extends K8 { K9(super.x); }
class K10 extends K9 { K10(super.x); }
class K11 extends K10 { K11(super.x); }
class K12 extends K11 { K12(super.x); }
void main() {
  Object f = K12.new;
  print(f is K12 Function(int));
  print(f is K12 Function(String));
  print(K12(5).x);
}
