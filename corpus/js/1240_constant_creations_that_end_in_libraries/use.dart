import 'cell.dart';

const two = Cell(2);

void use() {
  print(two.below!.below!.depth);
  print(two.below!.below!.below);
  print(identical(two.below, const Cell(1)));
}
