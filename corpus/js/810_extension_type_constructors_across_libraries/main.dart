// A torn-off constructor of an extension type is one constant in the whole program.
import 'shapes.dart';
import 'other.dart';
const mine = <Object>[E.new, E<int>.new, P.new, P.named, P.make];
void main() {
  for (var i = 0; i < mine.length; i++) {
    print('$i ${mine[i] == others[i]} ${identical(mine[i], others[i])} ${mine[i].hashCode == others[i].hashCode}');
  }
  print('${E<int>.new == E<int>.new} ${E.new == E.new} ${P.new == P.new}');
  final d = dynamicOnes as List;
  print('${d[0] == E<int>.new} ${d[1] == P.new} ${identical(d[1], P.new)}');
  print({...mine, ...others}.length);
  print(const {E.new: 1, P.new: 2}[others[0]]);
}
