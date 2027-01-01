// @dart=3.14
extension type const E.new(int v) {}
extension type F.new(int v) {}
void main() { const a = E(1); const b = E.new(2); const c = F(3); print('$a $b $c'); }
