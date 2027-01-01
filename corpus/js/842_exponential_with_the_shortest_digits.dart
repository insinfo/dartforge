// `toStringAsExponential` without digits has the digits of `toString`: halfway between two shortest
// candidates, the even one.
void main() {
  for (final x in [1658206780088562.25, -26829767983277.3125, 5e-324, 1.7976931348623157e308, 2.5, 1e21, 0.1 + 0.2]) {
    print('${x.toStringAsExponential()} $x');
  }
}
